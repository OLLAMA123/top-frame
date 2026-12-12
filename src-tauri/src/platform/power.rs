//! Battery and keep-awake on Windows and Linux. macOS has its own readers (`iokit`, `tools`).
//!
//! Keep-awake is a child process, the same shape as macOS `caffeinate`: the app holds the child and
//! ends it to stop. Windows holds the sleep block inside a copy of this executable started with
//! `--keep-awake` (the execution state belongs to a thread, so it needs a process that lives as
//! long as the block). Linux asks systemd-logind through `systemd-inhibit`.

use crate::iokit::Battery;
use std::{io, process::Child};

fn quiet(c: &mut std::process::Command) -> &mut std::process::Command {
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
}

/// The battery, when the machine has one. `None` on a desktop or when the platform hides it.
pub fn battery() -> Option<Battery> {
    #[cfg(target_os = "linux")]
    return linux::battery();
    #[cfg(windows)]
    return win::battery();
    #[cfg(not(any(target_os = "linux", windows)))]
    None
}

/// Starts a block on idle sleep for `secs` seconds (or until the child is killed). `display` is
/// only honoured where the platform can block display sleep too.
pub fn keep_awake_child(display: bool, secs: Option<u64>) -> io::Result<Child> {
    let _ = display;
    #[cfg(target_os = "linux")]
    {
        let duration = secs.map_or_else(|| "infinity".to_string(), |s| s.to_string());
        let mut c = std::process::Command::new("systemd-inhibit");
        c.args(["--what=idle:sleep", "--who=Top Frame", "--why=Keep awake", "--mode=block", "sleep", &duration]);
        quiet(&mut c).spawn()
    }
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()?;
        let mut c = std::process::Command::new(exe);
        c.arg("--keep-awake");
        if display {
            c.arg("--display");
        }
        if let Some(s) = secs {
            c.arg(s.to_string());
        }
        quiet(&mut c).spawn()
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = secs;
        Err(io::Error::other("keep awake is not available on this platform"))
    }
}

/// The `--keep-awake [--display] [secs]` mode on Windows: holds the execution state until the
/// process is ended or the time runs out. Never returns when no time is given.
#[cfg(windows)]
pub fn run_keep_awake(args: &[String]) -> ! {
    use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
    let display = args.iter().any(|a| a == "--display");
    let secs = args.iter().find_map(|a| a.parse::<u64>().ok());
    let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
    if display {
        flags |= ES_DISPLAY_REQUIRED;
    }
    // SAFETY: plain state change for this thread, cleared when the process exits.
    unsafe { SetThreadExecutionState(flags) };
    match secs {
        Some(s) => std::thread::sleep(std::time::Duration::from_secs(s)),
        None => loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        },
    }
    std::process::exit(0)
}

#[cfg(target_os = "linux")]
mod linux {
    use crate::iokit::Battery;
    use std::{fs, path::Path};

    fn read(path: &Path) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    }

    fn num(path: &Path) -> Option<f64> {
        read(path)?.parse().ok()
    }

    pub fn battery() -> Option<Battery> {
        let root = Path::new("/sys/class/power_supply");
        let mut bat = None;
        let mut ac = false;
        for entry in fs::read_dir(root).ok()?.flatten() {
            let dir = entry.path();
            match read(&dir.join("type")).as_deref() {
                Some("Battery") if bat.is_none() && read(&dir.join("present")).as_deref() != Some("0") => bat = Some(dir),
                Some("Mains") | Some("USB") if read(&dir.join("online")).as_deref() == Some("1") => ac = true,
                _ => {}
            }
        }
        let dir = bat?;
        let percent = num(&dir.join("capacity"))? as f32;
        let status = read(&dir.join("status")).unwrap_or_default();
        let charging = status == "Charging";
        let full = status == "Full";
        let discharging = status == "Discharging";
        // Full-charge and design energy (or charge) give the health the macOS reader reports.
        let health = match (num(&dir.join("energy_full")), num(&dir.join("energy_full_design"))) {
            (Some(now), Some(design)) if design > 0.0 => Some((now / design * 100.0) as f32),
            _ => match (num(&dir.join("charge_full")), num(&dir.join("charge_full_design"))) {
                (Some(now), Some(design)) if design > 0.0 => Some((now / design * 100.0) as f32),
                _ => None,
            },
        };
        // Sysfs reports the current in microamps and the time in seconds for most packs.
        let amperage_ma = num(&dir.join("current_now")).map(|ua| {
            let ma = (ua / 1000.0).round() as i32;
            if discharging {
                -ma.abs()
            } else {
                ma.abs()
            }
        });
        let minutes = if discharging {
            num(&dir.join("time_to_empty_now"))
        } else if charging {
            num(&dir.join("time_to_full_now"))
        } else {
            None
        }
        .map(|s| (s / 60.0).round() as u32);
        Some(Battery {
            percent,
            charging,
            plugged: ac || !discharging,
            full: full || (ac && percent >= 99.5 && !charging),
            cycles: num(&dir.join("cycle_count")).map(|c| c as u32),
            health,
            temp_c: None,
            adapter_watts: None,
            watts: num(&dir.join("power_now")).map(|uw| (uw / 1_000_000.0) as f32),
            minutes,
            amperage_ma,
            on_ac: ac,
            design_mah: num(&dir.join("charge_full_design")).map(|c| (c / 1000.0) as u32),
            design_mv: num(&dir.join("voltage_min_design")).map(|uv| (uv / 1000.0) as u32),
            design_cycles: None,
            acc_energy: None,
            acc_power: None,
            acc_count: None,
            sys_mw: None,
        })
    }
}

#[cfg(windows)]
mod win {
    use crate::iokit::Battery;
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    /// `BatteryFlag` bits and the sentinels Windows uses for "unknown" / "no battery".
    const FLAG_NO_BATTERY: u8 = 128;
    const FLAG_CHARGING: u8 = 8;
    const UNKNOWN_U8: u8 = 255;
    const UNKNOWN_TIME: u32 = u32::MAX;

    pub fn battery() -> Option<Battery> {
        // SAFETY: GetSystemPowerStatus writes into the zeroed struct we pass.
        let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut s) } == 0 {
            return None;
        }
        if s.BatteryFlag & FLAG_NO_BATTERY != 0 || s.BatteryFlag == UNKNOWN_U8 || s.BatteryLifePercent == UNKNOWN_U8 {
            return None;
        }
        let percent = f32::from(s.BatteryLifePercent.min(100));
        let plugged = s.ACLineStatus == 1;
        let charging = s.BatteryFlag & FLAG_CHARGING != 0;
        let minutes = (s.BatteryLifeTime != UNKNOWN_TIME).then_some(s.BatteryLifeTime / 60);
        Some(Battery {
            percent,
            charging,
            plugged,
            full: plugged && !charging && percent >= 99.5,
            minutes,
            on_ac: plugged,
            ..Battery::default()
        })
    }
}
