//! Dimble part: hide menu bar icons.
//!
//! macOS 27 hides menu bar items per app through an "assessment mode" assertion in the
//! private MenuBarClientCore framework (the same mechanism Dimble uses). While the
//! assertion is held, everything that is not allow-listed disappears; releasing it brings
//! every icon back. The assertion belongs to this process, so quitting or crashing can
//! never leave the bar hidden.
//!
//! Older macOS versions have no such mechanism and the old "push icons off screen with a
//! huge status item" trick no longer works on macOS 27, so `supported()` is false there.

use crate::settings::HideSettings;
use serde::Serialize;
use std::{
    sync::atomic::{AtomicU8, Ordering::Relaxed},
    time::{Duration, Instant},
};

/// Bundle id of the bundled app: must always stay visible or the user loses the menu.
// The bundle id keeps the old name: changing it would cut existing installs off from updates.
pub const OWN_ID: &str = "io.github.ollama123.barwatch";
/// Legacy menu extras (Siri, Time Machine, VPN...) live in this one bundle.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const SYSTEM_UI_SERVER: &str = "com.apple.systemuiserver";

/// What the menu bar shows right now.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Only the Visible section.
    Hidden,
    /// Visible + Hidden sections (everything except Always Hidden).
    Revealed,
    /// Everything; nothing is held back.
    All,
}

static MODE: AtomicU8 = AtomicU8::new(2);

pub fn mode() -> Mode {
    match MODE.load(Relaxed) {
        0 => Mode::Hidden,
        1 => Mode::Revealed,
        _ => Mode::All,
    }
}

fn set_mode(m: Mode) {
    MODE.store(m as u8, Relaxed);
}

#[derive(Serialize, Clone, Debug)]
pub struct Status {
    pub supported: bool,
    pub active: bool,
    pub mode: Mode,
    pub backend: &'static str,
    pub note: String,
    /// Input Monitoring granted. Without it hover, click-away and middle-click never fire (#114).
    pub input_monitoring: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    /// 32 px icon as a `data:` URL, for the layout editor (only when asked for).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// Standard base64 (for `data:` URLs).
pub fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Apps worth listing for the menu bar: Apple's background helpers (loginwindow, coreautha,
/// WebKit's processes...) only add noise; Apple's own menu extras are the system items.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn listed(id: &str, regular: bool) -> bool {
    regular || !id.starts_with("com.apple.")
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_major(version: &str) -> u32 {
    version.split('.').next().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

/// Every system item (clock, Control Center, Wi-Fi...): a reveal brings them all back.
const ALL_SYSTEM_ITEMS: [i32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

/// (allowed system items, allowed bundle ids) for `mode`. Our own bundle id is always included.
/// `known` are the bundle ids of apps that are or may be running (see `known`): a reveal allows
/// all of them except the Always Hidden section, and with `show_new` hiding allows every one
/// that is not in Hidden or Always Hidden.
pub fn allowlist(cfg: &HideSettings, own: &str, mode: Mode, known: &[String]) -> (Vec<i32>, Vec<String>) {
    let mut ids = vec![own.to_string()];
    let mut add = |id: &String| {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    };
    cfg.visible.iter().for_each(&mut add);
    let revealed = mode == Mode::Revealed;
    if revealed || cfg.show_new.unwrap_or(true) {
        known.iter().filter(|id| !cfg.always_hidden.contains(id) && (revealed || !cfg.hidden.contains(id))).for_each(&mut add);
    }
    (if revealed { ALL_SYSTEM_ITEMS.to_vec() } else { cfg.system_items.clone() }, ids)
}

/// What putting an allow-list in place did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// The allow-list is live (or already was).
    Done,
    /// The assertion was released so a hidden icon can come back: hide again once macOS has
    /// placed the icons (`SETTLE`).
    Released,
}

/// How long macOS takes to put icons back after a release, before hiding again.
pub const SETTLE: Duration = Duration::from_millis(700);

/// Whether `new` lets in something `old` kept out.
pub fn lets_back(old: &(Vec<i32>, Vec<String>), new: &(Vec<i32>, Vec<String>)) -> bool {
    new.0.iter().any(|i| !old.0.contains(i)) || new.1.iter().any(|id| !old.1.contains(id))
}

/// Whether `new` lets back an icon that is on screen to come back: a system item, or a running
/// app. A newly allowed app that is not running needs no release: it shows when it starts.
pub fn brings_back(old: &(Vec<i32>, Vec<String>), new: &(Vec<i32>, Vec<String>), running: &[String]) -> bool {
    new.0.iter().any(|i| !old.0.contains(i)) || new.1.iter().any(|id| !old.1.contains(id) && running.contains(id))
}

thread_local! {
    /// When `put` last released the assertion: a retry must wait for the icons to come back.
    static RELEASED_AT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// True while icons are still coming back after a release. Main thread only.
pub fn settling() -> bool {
    RELEASED_AT.with(|r| r.get().is_some_and(|t| t.elapsed() < SETTLE * 2))
}

/// Whether two allow-lists hold the same items and apps, in any order.
pub fn same_list(a: &(Vec<i32>, Vec<String>), b: &(Vec<i32>, Vec<String>)) -> bool {
    !lets_back(a, b) && !lets_back(b, a)
}

/// Puts `list` in place with as little churn as possible. Main thread only.
/// - Same list as the live assertion: nothing to do, unless `force` (every new assertion makes the
///   bar re-layout, which closes open menus).
/// - The new list lets a running icon back in: macOS 27 does not re-place an icon that a new assertion
///   re-allows (#30), so the assertion is released and the caller hides again after `SETTLE`.
/// - Otherwise the assertion is swapped for one with the new list, also when it only adds an app
///   that is not running: left out, that app would start hidden and flash back on a release later.
fn put(list: (Vec<i32>, Vec<String>), force: bool) -> Result<Applied, String> {
    if is_active() {
        if let Some(live) = imp::applied() {
            let running = running_ids();
            if brings_back(&live, &list, &running) {
                imp::deactivate();
                RELEASED_AT.with(|r| r.set(Some(Instant::now())));
                return Ok(Applied::Released);
            }
            if !force && same_list(&list, &live) {
                return Ok(Applied::Done);
            }
        }
    }
    activate(&list.0, &list.1).map(|_| Applied::Done)
}

/// Switches the menu bar to `mode`. `force` re-applies an unchanged list (see `put`). Main thread only.
pub fn apply(cfg: &HideSettings, mode: Mode, force: bool) -> Result<Applied, String> {
    if mode == Mode::All || !cfg.enabled {
        deactivate();
        return Ok(Applied::Done);
    }
    if mode == Mode::Revealed {
        set_mode(Mode::Revealed);
        let running = running_ids();
        if !always_running(cfg, &running) {
            // Nothing must stay hidden: release everything.
            imp::deactivate();
            return Ok(Applied::Done);
        }
        // `put` keeps the Always Hidden apps out while it can (#67). Only when a hidden icon has to
        // come back does it release the assertion (macOS 27 does not re-place a re-allowed icon,
        // #30); the caller then hides Always Hidden again after `SETTLE`, so they can still flash
        // in that case, which no public or private API lets us avoid.
        return put(allowlist(cfg, OWN_ID, Mode::Revealed, &known()), false);
    }
    // Recorded before the call: if it fails, `mode` stays Hidden with no assertion, which is what
    // the retry in app.rs (`Retry`) looks for. Recording it after used to revert the state silently (#119).
    set_mode(mode);
    if hides_nothing(cfg) {
        // No assertion at all: one that allows every known app would still hide an app it has
        // not seen yet.
        imp::deactivate();
        return Ok(Applied::Done);
    }
    put(allowlist(cfg, OWN_ID, mode, &known()), force)
}

/// Meeting mode's bare menu bar: the clock and Top Frame only, whatever the hide settings say.
/// Leaves `mode()` alone, so leaving the meeting goes back to it. Main thread only.
pub fn meeting() -> Result<Applied, String> {
    put((vec![0], vec![OWN_ID.to_string()]), false)
}

/// Hiding is on but nothing is picked to hide: unsorted apps stay visible, no app is in Hidden or
/// Always Hidden, and every system item is allowed.
pub fn hides_nothing(cfg: &HideSettings) -> bool {
    cfg.show_new.unwrap_or(true)
        && cfg.hidden.is_empty()
        && cfg.always_hidden.is_empty()
        && cfg.system_items.len() == ALL_SYSTEM_ITEMS.len()
}

thread_local! {
    /// Bundle ids of every installed app and every app seen running since start. Allowing them all
    /// up front means an app that launches later is already on the list, so its icon shows without
    /// a release (and the flash of hidden icons that comes with it).
    static KNOWN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Installed and seen apps (see `KNOWN`), with the running ones added. Main thread only.
pub fn known() -> Vec<String> {
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.is_empty() {
            *k = imp::installed_ids();
        }
        for id in running_ids() {
            if !k.contains(&id) {
                k.push(id);
            }
        }
        k.clone()
    })
}

/// Backoff for re-applying hiding while the assertion is missing (a failed call, or one macOS
/// dropped). Each attempt waits longer; a live assertion resets it. Main thread only.
#[derive(Default)]
pub struct Retry {
    attempts: u32,
    next: Option<Instant>,
}

impl Retry {
    pub fn due(&self, now: Instant) -> bool {
        self.next.is_none_or(|t| now >= t)
    }
    pub fn attempted(&mut self, now: Instant) {
        self.next = Some(now + retry_delay(self.attempts));
        self.attempts = self.attempts.saturating_add(1);
    }
    pub fn settled(&mut self) {
        *self = Self::default();
    }
}

/// Wait after `attempts` tries: 2, 4, 8... s, at most a minute.
pub fn retry_delay(attempts: u32) -> Duration {
    Duration::from_secs((2u64 << attempts.min(5)).min(60))
}

/// Whether the Mac slept between two checks: the wall clock ran on much further than the
/// monotonic clock, which stops while the Mac sleeps.
pub fn slept(mono: Duration, wall: Duration) -> bool {
    wall > mono + Duration::from_secs(10)
}

/// Whether one of the `running` bundle ids is in Always Hidden, so a reveal must keep an assertion.
pub fn always_running(cfg: &HideSettings, running: &[String]) -> bool {
    running.iter().any(|id| cfg.always_hidden.contains(id))
}

/// After a reveal: hides the running Always Hidden apps again, keeping everything else visible.
/// Does nothing when none of them runs. Main thread only.
pub fn rehide_always(cfg: &HideSettings) -> Result<Applied, String> {
    if mode() != Mode::Revealed || !cfg.enabled {
        return Ok(Applied::Done);
    }
    let running = running_ids();
    if !always_running(cfg, &running) {
        if is_active() {
            // The last Always Hidden app quit: nothing needs hiding any more.
            imp::deactivate();
        }
        return Ok(Applied::Done);
    }
    let r = put(allowlist(cfg, OWN_ID, Mode::Revealed, &known()), false)?;
    set_mode(Mode::Revealed);
    Ok(r)
}

pub fn status() -> Status {
    let supported = imp::supported();
    Status {
        supported,
        active: imp::is_active(),
        mode: mode(),
        backend: if supported { "assessment" } else { "none" },
        note: if supported {
            "Experimental: hides the menu bar items of apps you do not keep visible. Uses a private macOS 27 API (same approach as Dimble)."
                .into()
        } else {
            "Needs macOS 27 or later: older versions have no system hiding mechanism.".into()
        },
        input_monitoring: crate::mouse::input_monitoring(),
    }
}

/// `cfg` with the apps of the menu bar folders added to Always Hidden. A reveal then keeps them
/// out of the bar: their folder's tray item stands in for them, as #72 asks (folder apps must not
/// spill back out on a normal reveal).
pub fn with_folder_apps(cfg: &HideSettings, folder_apps: &[String]) -> HideSettings {
    let mut out = cfg.clone();
    for id in folder_apps {
        out.visible.retain(|visible| visible != id);
        out.hidden.retain(|hidden| hidden != id);
        if !out.always_hidden.contains(id) {
            out.always_hidden.push(id.clone());
        }
    }
    out
}

/// Debounced view of the running apps. Apps launching and quitting change which status items
/// macOS must hide, so the menu bar is re-applied for a change once it has been seen on two
/// checks in a row (#73, #68). The first look is only the baseline.
#[derive(Default)]
pub struct AppWatch {
    seen: Option<Vec<String>>,
    pending: Option<Vec<String>>,
}

impl AppWatch {
    /// One check of the running apps. True when the set changed and the change held.
    pub fn observe(&mut self, mut now: Vec<String>) -> bool {
        now.sort();
        now.dedup();
        if self.seen.is_none() {
            self.seen = Some(now);
            return false;
        }
        if self.seen.as_ref() == Some(&now) {
            self.pending = None;
            false
        } else if self.pending.as_ref() == Some(&now) {
            self.seen = Some(now);
            self.pending = None;
            true
        } else {
            self.pending = Some(now);
            false
        }
    }
}

pub use imp::{activate, is_active, running_apps, running_ids, supported};

/// Brings every icon back. Main thread only. Safe to call when nothing is hidden.
pub fn deactivate() {
    imp::deactivate();
    set_mode(Mode::All);
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use block2::RcBlock;
    use objc2::{
        msg_send,
        rc::Retained,
        runtime::{AnyClass, AnyObject},
        sel,
    };
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    use objc2_foundation::{NSArray, NSError, NSNumber, NSString};
    use std::{
        cell::RefCell,
        sync::{
            atomic::{AtomicBool, Ordering::Relaxed},
            OnceLock,
        },
    };

    static ACTIVE: AtomicBool = AtomicBool::new(false);
    // Only ever touched on the main thread (see `activate`/`deactivate`).
    thread_local! {
        static ASSERTION: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
        /// The allow-list of the live assertion.
        static APPLIED: RefCell<Option<(Vec<i32>, Vec<String>)>> = const { RefCell::new(None) };
    }

    /// The allow-list of the live assertion, if any. Main thread only.
    pub fn applied() -> Option<(Vec<i32>, Vec<String>)> {
        APPLIED.with(|a| a.borrow().clone())
    }

    /// Bundle ids of the apps in the usual app folders, and of the helpers inside them (menu bar
    /// apps often run as a login item in `Contents/Library/LoginItems`). Include Apple apps too:
    /// their app-owned items are not necessarily covered by the system-item switches.
    pub fn installed_ids() -> Vec<String> {
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
        let dirs = [
            "/Applications".into(),
            "/Applications/Utilities".into(),
            "/System/Applications".into(),
            "/System/Applications/Utilities".into(),
            home.join("Applications"),
        ];
        let mut out = vec![];
        let mut add = |app: &std::path::Path| {
            if let Some(id) = bundle_id(app).filter(|id| !out.contains(id)) {
                out.push(id);
            }
        };
        for dir in dirs {
            for app in apps_in(&dir) {
                add(&app);
                for sub in ["Contents/Library/LoginItems", "Contents/Helpers", "Contents/Library/Helpers"] {
                    apps_in(&app.join(sub)).iter().for_each(|h| add(h));
                }
            }
        }
        out
    }

    fn apps_in(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        std::fs::read_dir(dir)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "app")).collect())
            .unwrap_or_default()
    }

    fn bundle_id(app: &std::path::Path) -> Option<String> {
        let cls = AnyClass::get(c"NSBundle")?;
        let path = NSString::from_str(app.to_str()?);
        // SAFETY: documented NSBundle class method and getter; both may return nil.
        unsafe {
            let bundle: Option<Retained<AnyObject>> = msg_send![cls, bundleWithPath: &*path];
            let id: Option<Retained<NSString>> = msg_send![&*bundle?, bundleIdentifier];
            id.map(|s| s.to_string())
        }
    }

    pub fn is_active() -> bool {
        ACTIVE.load(Relaxed)
    }

    fn macos_major() -> u32 {
        let mut buf = [0u8; 32];
        let mut len = buf.len();
        // SAFETY: valid NUL-terminated name and a correctly sized buffer.
        let r =
            unsafe { libc::sysctlbyname(c"kern.osproductversion".as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
        if r != 0 {
            return 0;
        }
        parse_major(&String::from_utf8_lossy(&buf[..len.min(buf.len())]).replace('\0', ""))
    }

    fn classes() -> Option<(&'static AnyClass, &'static AnyClass)> {
        static CLASSES: OnceLock<Option<(&'static AnyClass, &'static AnyClass)>> = OnceLock::new();
        *CLASSES.get_or_init(|| {
            // SAFETY: Apple platform binary in the dyld shared cache; dlopen by path.
            let handle = unsafe {
                libc::dlopen(c"/System/Library/PrivateFrameworks/MenuBarClientCore.framework/MenuBarClientCore".as_ptr(), libc::RTLD_LAZY)
            };
            if handle.is_null() {
                return None;
            }
            Some((AnyClass::get(c"MBAssessmentModeConfiguration")?, AnyClass::get(c"MBAssessmentModeAssertion")?))
        })
    }

    pub fn supported() -> bool {
        macos_major() >= 27 && classes().is_some()
    }

    /// Hides every menu bar item that is not allow-listed. Main thread only.
    pub fn activate(system_items: &[i32], bundle_ids: &[String]) -> Result<(), String> {
        let (config_cls, assertion_cls) = classes().ok_or("the macOS menu bar framework is not available")?;
        deactivate();
        let init = sel!(initWithAllowedSystemItems:allowedBundleIdentifiers:);
        let activate = sel!(activateWithConfiguration:completionHandler:);
        // SAFETY: private API; selectors are checked first so a missing one is an error, not a crash.
        unsafe {
            let has_init: bool = msg_send![config_cls, instancesRespondToSelector: init];
            let has_activate: bool = msg_send![assertion_cls, instancesRespondToSelector: activate];
            if !has_init || !has_activate {
                return Err("this macOS version does not offer the menu bar assessment API".into());
            }
            let items: Vec<Retained<NSNumber>> = system_items.iter().map(|i| NSNumber::new_i32(*i)).collect();
            let ids: Vec<Retained<NSString>> = bundle_ids.iter().map(|s| NSString::from_str(s)).collect();
            let (items, ids) = (NSArray::from_retained_slice(&items), NSArray::from_retained_slice(&ids));
            let config: Option<Retained<AnyObject>> =
                msg_send![msg_send![config_cls, alloc], initWithAllowedSystemItems: &*items, allowedBundleIdentifiers: &*ids];
            let config = config.ok_or("could not create the menu bar configuration")?;
            let assertion: Retained<AnyObject> = msg_send![msg_send![assertion_cls, alloc], init];
            let done = RcBlock::new(|err: *mut NSError| {
                if !err.is_null() {
                    eprintln!("topframe: menu bar assertion failed to activate");
                    ACTIVE.store(false, Relaxed);
                } else if std::env::var_os("TOPFRAME_DEBUG").is_some() {
                    eprintln!("topframe: menu bar assertion active");
                }
            });
            let _: () = msg_send![&*assertion, activateWithConfiguration: &*config, completionHandler: &*done];
            ASSERTION.with(|a| *a.borrow_mut() = Some(assertion));
            APPLIED.with(|a| *a.borrow_mut() = Some((system_items.to_vec(), bundle_ids.to_vec())));
        }
        ACTIVE.store(true, Relaxed);
        Ok(())
    }

    /// Brings every icon back. Main thread only. Safe to call when nothing is hidden.
    pub fn deactivate() {
        ASSERTION.with(|a| {
            if let Some(assertion) = a.borrow_mut().take() {
                // SAFETY: selector checked; `invalidate` takes no arguments.
                unsafe {
                    let invalidate = sel!(invalidate);
                    let ok: bool = msg_send![&*assertion, respondsToSelector: invalidate];
                    if ok {
                        let _: () = msg_send![&*assertion, invalidate];
                    }
                }
            }
        });
        APPLIED.with(|a| *a.borrow_mut() = None);
        ACTIVE.store(false, Relaxed);
    }

    /// All running bundle IDs, not just the curated editor list. Background/login helpers and
    /// Apple processes can own status items too; omitting them hides unrelated icons.
    pub fn running_ids() -> Vec<String> {
        let mut ids = vec![SYSTEM_UI_SERVER.to_string()];
        for app in NSWorkspace::sharedWorkspace().runningApplications().iter() {
            if let Some(id) = app.bundleIdentifier().map(|id| id.to_string()).filter(|id| !ids.contains(id)) {
                ids.push(id);
            }
        }
        ids
    }

    /// Running apps that can own a menu bar item, for the "keep visible" list. `icons` also
    /// renders each app's icon (main thread only).
    pub fn running_apps(icons: bool) -> Vec<AppInfo> {
        let mut out: Vec<AppInfo> = vec![];
        for app in NSWorkspace::sharedWorkspace().runningApplications().iter() {
            if app.activationPolicy() == NSApplicationActivationPolicy::Prohibited {
                continue;
            }
            let (Some(id), Some(name)) = (app.bundleIdentifier(), app.localizedName()) else { continue };
            let id = id.to_string();
            let regular = app.activationPolicy() == NSApplicationActivationPolicy::Regular;
            if id == OWN_ID || id == SYSTEM_UI_SERVER || !listed(&id, regular) || out.iter().any(|a| a.id == id) {
                continue;
            }
            let icon = icons
                .then(|| {
                    // SAFETY: `icon` is a documented NSRunningApplication getter returning an NSImage or nil.
                    let img: *mut AnyObject = unsafe { msg_send![&*app, icon] };
                    // SAFETY: non-null NSImage owned by the running application object.
                    (!img.is_null()).then(|| crate::widget::icon_png(unsafe { &*img }, 32)).flatten()
                })
                .flatten()
                .map(|png| format!("data:image/png;base64,{}", base64(&png)));
            out.push(AppInfo { id, name: name.to_string(), icon });
        }
        out.sort_by_key(|a| a.name.to_lowercase());
        out.insert(0, AppInfo { id: SYSTEM_UI_SERVER.into(), name: "System extras (Siri, Time Machine, VPN…)".into(), icon: None });
        out
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;
    pub fn is_active() -> bool {
        false
    }
    pub fn supported() -> bool {
        false
    }
    pub fn activate(_: &[i32], _: &[String]) -> Result<(), String> {
        Err("hiding menu bar icons is only available on macOS".into())
    }
    pub fn deactivate() {}
    pub fn applied() -> Option<(Vec<i32>, Vec<String>)> {
        None
    }
    pub fn installed_ids() -> Vec<String> {
        vec![]
    }
    pub fn running_apps(_: bool) -> Vec<AppInfo> {
        vec![]
    }
    pub fn running_ids() -> Vec<String> {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn apple_helpers_are_not_listed() {
        assert!(!listed("com.apple.loginwindow", false));
        assert!(listed("com.apple.Safari", true));
        assert!(listed("com.anthropic.claudefordesktop", false));
    }

    #[test]
    fn reveal_keeps_an_assertion_only_for_running_always_hidden_apps() {
        let cfg = HideSettings { always_hidden: vec!["com.secret".into()], ..Default::default() };
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(always_running(&cfg, &ids(&["com.other", "com.secret"])));
        assert!(!always_running(&cfg, &ids(&["com.other"])));
        assert!(!always_running(&HideSettings::default(), &ids(&["com.secret"])));
    }

    #[test]
    fn major_version() {
        assert_eq!(parse_major("27.2.1"), 27);
        assert_eq!(parse_major("26"), 26);
        assert_eq!(parse_major("garbage"), 0);
    }

    #[test]
    fn allowlist_per_mode() {
        let cfg = HideSettings {
            visible: vec!["com.vis".into(), OWN_ID.into()],
            always_hidden: vec!["com.secret".into()],
            system_items: vec![2, 8],
            show_new: Some(false),
            ..Default::default()
        };
        let running: Vec<String> = ["com.vis", "com.other", "com.secret"].iter().map(|s| s.to_string()).collect();
        let (items, hidden) = allowlist(&cfg, OWN_ID, Mode::Hidden, &running);
        assert_eq!(items, vec![2, 8]);
        assert_eq!(hidden, vec![OWN_ID.to_string(), "com.vis".to_string()]);
        let (items, revealed) = allowlist(&cfg, OWN_ID, Mode::Revealed, &running);
        assert_eq!(items, ALL_SYSTEM_ITEMS.to_vec(), "a reveal brings the system items back too");
        assert_eq!(revealed, vec![OWN_ID.to_string(), "com.vis".to_string(), "com.other".to_string()]);
    }

    #[test]
    fn show_new_hides_only_the_picked_apps() {
        let cfg = HideSettings {
            hidden: vec!["com.pick".into()],
            always_hidden: vec!["com.secret".into()],
            show_new: Some(true),
            ..Default::default()
        };
        let known: Vec<String> = ["com.pick", "com.other", "com.secret", "com.notyet"].iter().map(|s| s.to_string()).collect();
        let (_, hidden) = allowlist(&cfg, OWN_ID, Mode::Hidden, &known);
        assert_eq!(hidden, vec![OWN_ID.to_string(), "com.other".to_string(), "com.notyet".to_string()]);
        let (_, revealed) = allowlist(&cfg, OWN_ID, Mode::Revealed, &known);
        assert_eq!(revealed, vec![OWN_ID.to_string(), "com.pick".to_string(), "com.other".to_string(), "com.notyet".to_string()]);
    }

    #[test]
    fn nothing_picked_means_nothing_hidden() {
        let mut cfg = HideSettings { enabled: true, show_new: Some(true), ..Default::default() };
        assert!(hides_nothing(&cfg));
        cfg.hidden.push("com.pick".into());
        assert!(!hides_nothing(&cfg));
        cfg.hidden.clear();
        cfg.system_items.retain(|&i| i != 6);
        assert!(!hides_nothing(&cfg), "a hidden system item");
        let dimble = HideSettings { show_new: Some(false), ..Default::default() };
        assert!(!hides_nothing(&dimble));
    }

    #[test]
    fn letting_an_icon_back_needs_a_release() {
        let l = |items: &[i32], ids: &[&str]| (items.to_vec(), ids.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let live = l(&[2, 8], &["own", "a"]);
        assert!(lets_back(&live, &l(&[2, 8], &["own", "a", "b"])), "a newly visible app");
        assert!(lets_back(&live, &l(&[2, 8, 6], &["own", "a"])), "a newly visible system item");
        assert!(!lets_back(&live, &l(&[2], &["own"])), "hiding more is a plain swap");
        assert!(!lets_back(&live, &l(&[8, 2], &["a", "own"])), "order does not matter");
        let running = ["a".to_string(), "b".to_string()];
        assert!(brings_back(&live, &l(&[2, 8], &["own", "a", "b"]), &running), "a running app comes back");
        assert!(!brings_back(&live, &l(&[2, 8], &["own", "a", "closed"]), &running), "a closed app needs no release");
        assert!(brings_back(&live, &l(&[2, 8, 6], &["own", "a"]), &running), "a system item comes back");
        assert!(same_list(&live, &l(&[8, 2], &["a", "own"])), "order does not matter");
        assert!(!same_list(&live, &l(&[2, 8], &["own", "a", "closed"])), "a closed app newly allowed is a change");
        assert!(!same_list(&live, &l(&[2], &["own", "a"])), "hiding more is a change");
    }

    #[test]
    fn folder_apps_stay_out_of_a_reveal() {
        let cfg = HideSettings {
            visible: vec!["com.folder".into()],
            hidden: vec!["com.folder".into()],
            always_hidden: vec!["com.secret".into()],
            show_new: Some(false),
            ..Default::default()
        };
        let out = with_folder_apps(&cfg, &["com.folder".into(), "com.secret".into()]);
        assert_eq!(out.always_hidden, vec!["com.secret".to_string(), "com.folder".to_string()]);
        assert!(out.visible.is_empty());
        assert!(out.hidden.is_empty());
        let running: Vec<String> = ["com.folder", "com.other"].iter().map(|s| s.to_string()).collect();
        let (_, revealed) = allowlist(&out, OWN_ID, Mode::Revealed, &running);
        assert_eq!(revealed, vec![OWN_ID.to_string(), "com.other".to_string()]);
        assert_eq!(cfg.always_hidden, vec!["com.secret".to_string()], "the saved settings are not changed");
    }

    #[test]
    fn app_changes_count_once_they_settle() {
        let s = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut w = AppWatch::default();
        assert!(!w.observe(s(&["a"])), "the first look is the baseline");
        assert!(!w.observe(s(&["a"])));
        assert!(!w.observe(s(&["a", "b"])), "one check is not enough");
        assert!(w.observe(s(&["b", "a"])), "seen twice in a row (order does not matter)");
        assert!(!w.observe(s(&["b", "a"])), "nothing new since");
        assert!(!w.observe(s(&["a"])), "a change back is a new pending change");
        assert!(!w.observe(s(&["a", "b"])), "flapping resets the debounce");
    }

    #[test]
    fn retry_backs_off_until_the_assertion_holds() {
        let t0 = Instant::now();
        let mut r = Retry::default();
        assert!(r.due(t0), "nothing tried yet");
        r.attempted(t0);
        assert!(!r.due(t0 + Duration::from_secs(1)));
        assert!(r.due(t0 + Duration::from_secs(2)));
        r.attempted(t0 + Duration::from_secs(2));
        assert!(!r.due(t0 + Duration::from_secs(5)), "the second wait is longer");
        assert!(r.due(t0 + Duration::from_secs(6)));
        r.settled();
        assert!(r.due(t0 + Duration::from_secs(2)), "a live assertion starts over");
    }

    #[test]
    fn retry_wait_is_capped() {
        assert_eq!(retry_delay(0), Duration::from_secs(2));
        assert_eq!(retry_delay(1), Duration::from_secs(4));
        assert_eq!(retry_delay(4), Duration::from_secs(32));
        assert_eq!(retry_delay(9), Duration::from_secs(60));
        assert_eq!(retry_delay(u32::MAX), Duration::from_secs(60));
    }

    #[test]
    fn a_wall_clock_gap_without_monotonic_time_is_a_sleep() {
        assert!(slept(Duration::from_secs(2), Duration::from_secs(600)));
        assert!(!slept(Duration::from_secs(2), Duration::from_secs(4)), "normal tick");
        assert!(!slept(Duration::from_secs(600), Duration::from_secs(602)), "both clocks ran");
    }

    #[test]
    fn mode_roundtrip() {
        set_mode(Mode::Revealed);
        assert_eq!(mode(), Mode::Revealed);
        deactivate();
        assert_eq!(mode(), Mode::All);
    }
}
