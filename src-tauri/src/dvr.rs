//! Opt-in local recordings. Idle instances allocate no history buffers.
use crate::{
    history,
    stats::{Proc, Snapshot, TopProcs},
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

const DAY: u64 = 86_400;
const MAX_FILE: u64 = 15 * 1024 * 1024;

#[derive(Serialize)]
pub struct Bucket<'a> {
    pub ts: u64,
    cpu: f32,
    gpu: Option<f32>,
    mem: u64,
    read: f64,
    write: f64,
    down: f64,
    up: f64,
    battery: Option<f32>,
    temp: Option<f32>,
    system_watts: Option<f32>,
    charger_watts: Option<f32>,
    marks: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top: Option<&'a TopProcs>,
}

// Disk deserialization uses the payload as a value because bookmarks are static on the writer side.
fn rows<T: DeserializeOwned>(path: &Path) -> io::Result<Vec<T>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    if file.metadata()?.len() > MAX_FILE {
        return Err(io::Error::other("recording exceeded its size cap"));
    }
    let mut out = Vec::new();
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        if let Ok(item) = serde_json::from_str(line.trim_end()) {
            out.push(item);
        }
        line.clear();
    }
    Ok(out)
}

fn append<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    let mut f = OpenOptions::new().append(true).create(true).mode(0o600).open(path)?;
    if f.metadata()?.len().saturating_add(bytes.len() as u64) > MAX_FILE {
        return Err(io::Error::other("recording reached its size cap"));
    }
    f.write_all(&bytes)
}

#[derive(Serialize, Deserialize)]
pub struct BatteryDay {
    date: String,
    health: Option<f32>,
    cycles: Option<u32>,
    avoided_cycles: Option<f64>,
    charge_limit: Option<u8>,
}

#[derive(Default)]
pub struct Recorder {
    bucket: Option<u64>,
    date: Option<String>,
    pruned_day: Option<u64>,
    marks: u8,
    /// Rising edges seen since the last written sample. Kept across buckets so a condition that
    /// starts between two samples is still marked on the next one (#115).
    pending_marks: u8,
    pub charge_limit: Option<u8>,
    pub top: Option<TopProcs>,
    pub leak_tracker: LeakTracker,
}

impl Recorder {
    pub fn due(&self, now: u64) -> bool {
        self.bucket != Some(now / 10)
    }

    pub fn record(&mut self, dir: &Path, now: u64, s: &Snapshot, outage: bool) -> io::Result<()> {
        let bucket = now / 10;
        let marks =
            u8::from(s.cpu > 90.0) | (u8::from(s.thermal >= 2) << 1) | (u8::from(s.mem_pressure >= 3) << 2) | (u8::from(outage) << 3);
        self.pending_marks |= marks & !self.marks;
        self.marks = marks;
        if self.bucket == Some(bucket) {
            return Ok(());
        }
        let new_marks = self.pending_marks;
        fs::create_dir_all(dir)?;
        let label = ["High CPU", "Thermal pressure", "Critical memory pressure", "Network outage"];
        let battery = s.battery.as_ref();
        let top = self.top.take();
        let sample = Bucket {
            ts: bucket * 10,
            cpu: s.cpu,
            gpu: s.gpu,
            mem: s.mem_used,
            read: s.disk_read,
            write: s.disk_write,
            down: s.net_down,
            up: s.net_up,
            battery: battery.map(|b| b.percent),
            temp: s.cpu_temp,
            system_watts: s.sensors.as_ref().and_then(|sensor| sensor.system_w),
            charger_watts: battery.and_then(|b| b.sys_mw).map(|mw| mw as f32 / 1000.0),
            top: top.as_ref(),
            marks: label.into_iter().enumerate().filter_map(|(i, name)| (new_marks & (1 << i) != 0).then_some(name)).collect(),
        };
        append(&segment(dir, now), &sample)?;
        self.bucket = Some(bucket);
        self.pending_marks = 0;
        if let Some(b) = battery {
            let date = history::local_date(now);
            if self.date.as_deref() != Some(date.as_str()) {
                let path = dir.join("battery_history.jsonl");
                if rows::<BatteryDay>(&path)?.last().is_none_or(|last| last.date != date) {
                    append(
                        &path,
                        &BatteryDay {
                            date: date.clone(),
                            health: b.health,
                            cycles: b.cycles,
                            avoided_cycles: s.cycles.as_ref().map(|c| c.saved_cycles),
                            charge_limit: self.charge_limit,
                        },
                    )?;
                }
                self.date = Some(date);
            }
        }
        let day = now / DAY;
        if self.pruned_day != Some(day) {
            self.pruned_day = Some(day);
            if let Ok(files) = fs::read_dir(dir) {
                for file in files.flatten() {
                    if let Some(day) = file
                        .file_name()
                        .to_str()
                        .and_then(|name| name.strip_prefix("dvr-"))
                        .and_then(|name| name.strip_suffix(".jsonl"))
                        .and_then(|n| n.parse::<u64>().ok())
                    {
                        if day < (now / DAY).saturating_sub(1) {
                            let _ = fs::remove_file(file.path());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct LeakTracker {
    tracked: HashMap<(u32, u64), (u64, u64, u64, bool)>,
}

impl LeakTracker {
    pub fn observe(&mut self, now: u64, hours: u32, procs: &[Proc]) -> Vec<String> {
        let mut leaks = Vec::new();
        if hours == 0 {
            self.tracked.clear();
            return leaks;
        }
        let mut next = HashMap::with_capacity(procs.len());
        for p in procs {
            let id = (p.pid, p.start_secs);
            let mut trend = self.tracked.remove(&id).unwrap_or((now, p.mem, p.mem, false));
            if p.mem < trend.2 || p.start_secs == 0 {
                trend = (now, p.mem, p.mem, false);
            }
            trend.2 = p.mem;
            if !trend.3 && now.saturating_sub(trend.0) >= u64::from(hours) * 3600 && p.mem.saturating_sub(trend.1) >= 32 << 20 {
                trend.3 = true;
                leaks.push(p.name.clone());
            }
            next.insert(id, trend);
        }
        self.tracked = next;
        leaks
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DiskDay {
    date: String,
    device: String,
    status: Option<String>,
    written: Option<u64>,
    written_delta: Option<u64>,
    wear_used_pct: Option<u64>,
}

pub fn disk_history(dir: &Path) -> io::Result<Vec<DiskDay>> {
    rows(&dir.join("disk_history.jsonl"))
}

pub fn record_disk_health(dir: &Path) -> io::Result<bool> {
    let today = history::local_date(history::unix_now());
    let list = crate::tools::run_timeout("/usr/sbin/diskutil", &["list", "-plist", "internal", "physical"], 5).unwrap_or_default();
    let Some(device) = crate::system::parse_whole_disks(&list).into_iter().next() else { return Ok(false) };
    let history = disk_history(dir)?;
    let old = history.iter().rev().find(|v| v.device == device);
    if old.is_some_and(|v| v.date == today) {
        return Ok(false);
    }
    let path = format!("/dev/{device}");
    let status = crate::tools::smart_status();
    let mut stat = DiskDay { date: today, device, status, written: None, written_delta: None, wear_used_pct: None };
    if let Some(bin) = ["/opt/homebrew/sbin/smartctl", "/opt/homebrew/bin/smartctl", "/usr/local/sbin/smartctl"]
        .into_iter()
        .find(|b| Path::new(b).is_file())
    {
        if let Some(value) =
            crate::tools::run_timeout(bin, &["-a", "-j", &path], 5).and_then(|out| serde_json::from_str::<serde_json::Value>(&out).ok())
        {
            let nvme = &value["nvme_smart_health_information_log"];
            stat.written = nvme["data_units_written"].as_u64().map(|n| n.saturating_mul(512_000));
            stat.wear_used_pct = nvme["percentage_used"].as_u64();
        }
    }
    stat.written_delta = stat.written.zip(old.and_then(|x| x.written)).and_then(|(n, prior)| n.checked_sub(prior));
    let degraded = stat.wear_used_pct.zip(old.and_then(|x| x.wear_used_pct)).is_some_and(|(n, prior)| n > prior);
    fs::create_dir_all(dir)?;
    append(&dir.join("disk_history.jsonl"), &stat)?;
    Ok(degraded)
}

fn segment(dir: &Path, now: u64) -> std::path::PathBuf {
    dir.join(format!("dvr-{}.jsonl", now / DAY))
}

pub fn timeline(dir: &Path, now: u64, minutes: u64) -> io::Result<Vec<serde_json::Value>> {
    let since = now.saturating_sub(minutes.clamp(1, 1440) * 60);
    let mut points = Vec::new();
    for day in since / DAY..=now / DAY {
        points.extend(
            rows::<serde_json::Value>(&segment(dir, day * DAY))?
                .into_iter()
                .filter(|v| v["ts"].as_u64().is_some_and(|ts| (since..=now).contains(&ts))),
        );
    }
    Ok(points)
}

pub fn incident(dir: &Path, now: u64, ts: u64, span: u64, kind: &str) -> Result<String, String> {
    if !(now.saturating_sub(DAY)..=now).contains(&ts) {
        return Err("incident is outside the last 24 hours".into());
    }
    let span = span.min(3600);
    let start = ts.saturating_sub(span);
    let end = ts.saturating_add(span).min(now);
    let mut points = timeline(dir, now, 1440).map_err(|e| e.to_string())?;
    points.retain(|point| point["ts"].as_u64().is_some_and(|time| (start..=end).contains(&time)));
    if points.is_empty() {
        return Err("no samples in the selected window".into());
    }
    if kind == "json" {
        return serde_json::to_string_pretty(&serde_json::json!({"from":start,"to":end,"samples":points})).map_err(|e| e.to_string());
    }
    if kind != "md" {
        return Err("use Markdown or JSON".into());
    }
    use std::fmt::Write;
    let stamp = |ts: u64| chrono::DateTime::from_timestamp(ts as i64, 0).map_or("—".to_string(), |t| t.to_rfc3339());
    let mut report = format!(
        "# Top Frame incident\n\n{} to {}\n\n| Time (UTC) | CPU | RAM | Down / up | Events |\n| --- | --- | --- | --- | --- |\n",
        stamp(start),
        stamp(end)
    );
    for point in &points {
        let events = point["marks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str())
            .map(|m| m.replace(['|', '\r', '\n'], " "))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            report,
            "| {} | {:.0}% | {} | {} / {} | {} |",
            stamp(point["ts"].as_u64().unwrap_or(0)),
            point["cpu"].as_f64().unwrap_or(0.0),
            crate::fmt::gb(point["mem"].as_u64().unwrap_or(0)),
            crate::fmt::rate(point["down"].as_f64().unwrap_or(0.0)),
            crate::fmt::rate(point["up"].as_f64().unwrap_or(0.0)),
            events
        );
    }
    Ok(report)
}

pub fn battery(dir: &Path) -> io::Result<Vec<BatteryDay>> {
    rows(&dir.join("battery_history.jsonl"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions_between_buckets_are_retained_once() {
        let dir = std::env::temp_dir().join(format!("topframe-dvr-marks-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut r = Recorder::default();
        let mut s = Snapshot::default();
        r.record(&dir, 1, &s, false).unwrap();
        s.cpu = 95.0;
        r.record(&dir, 2, &s, false).unwrap();
        s.cpu = 0.0;
        r.record(&dir, 3, &s, true).unwrap();
        r.record(&dir, 10, &s, false).unwrap();
        r.record(&dir, 20, &s, false).unwrap();
        let rows = timeline(&dir, 20, 1440).unwrap();
        assert_eq!(rows[1]["marks"], serde_json::json!(["High CPU", "Network outage"]));
        assert_eq!(rows[2]["marks"], serde_json::json!([]));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_sample_per_bucket_and_rolling_query() {
        let dir = std::env::temp_dir().join(format!("topframe-dvr-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut r = Recorder::default();
        let s = Snapshot { cpu: 95.0, ..Snapshot::default() };
        for time in [1, DAY - 10, DAY, DAY + 1] {
            r.record(&dir, time, &s, time == DAY).unwrap();
        }
        let rows = timeline(&dir, DAY + 1, 1440).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["marks"][0], "Network outage");
        fs::remove_dir_all(dir).unwrap();
    }
}
