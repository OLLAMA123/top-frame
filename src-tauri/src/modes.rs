use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Gaming,
    Work,
    Meeting,
    BatterySaver,
    Cooldown,
}

impl Mode {
    pub const ALL: [Self; 5] = [Self::Gaming, Self::Work, Self::Meeting, Self::BatterySaver, Self::Cooldown];

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "gaming" => Some(Self::Gaming),
            "work" => Some(Self::Work),
            "meeting" => Some(Self::Meeting),
            "battery" | "battery_saver" | "battery-saver" => Some(Self::BatterySaver),
            "cooldown" => Some(Self::Cooldown),
            _ => None,
        }
    }

    pub fn cost(self) -> Cost {
        match self {
            Self::Work => Cost::Normal,
            Self::Gaming | Self::Meeting => Cost::Reduced,
            Self::BatterySaver | Self::Cooldown => Cost::Minimal,
        }
    }

    pub fn overlay(self, cfg: &mut Settings) {
        let bar: &[&str] = match self {
            Self::Gaming => &["cpu", "gpu", "temp"],
            Self::Work => &["clock", "timer", "ping", "cpu", "mem", "batt"],
            Self::Meeting => &["clock"],
            Self::BatterySaver => &["clock", "batt"],
            Self::Cooldown => &["temp", "batt"],
        };
        cfg.bar = bar.iter().map(|s| (*s).into()).collect();
        if self != Self::Work {
            cfg.ui_keep_s = 0;
        }
    }

    pub fn low_power(self) -> Option<bool> {
        match self {
            Self::Gaming => Some(false),
            Self::BatterySaver => Some(true),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cost {
    Normal,
    Reduced,
    Minimal,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SettingsAuto {
    pub meeting: bool,
    pub battery: bool,
    pub thermal: bool,
}

#[derive(Default)]
pub struct Runtime {
    pub manual: Option<Mode>,
    auto: Option<Mode>,
    proposed: Option<(Mode, Instant)>,
    blocked: Option<Mode>,
}

impl Runtime {
    pub fn requested(&self) -> Option<Mode> {
        self.manual.or(self.auto)
    }

    pub fn effective(&self, powerbank: bool, armed: bool) -> Option<Mode> {
        if powerbank || armed {
            None
        } else {
            self.requested()
        }
    }

    pub fn pending(&self) -> Option<Mode> {
        self.proposed.map(|(m, _)| m)
    }

    /// True while an automatic switch is active or about to happen, i.e. when Undo has something to undo.
    pub fn automatic(&self) -> bool {
        self.manual.is_none() && (self.auto.is_some() || self.proposed.is_some())
    }

    pub fn undo(&mut self) {
        self.blocked = self.pending().or(self.auto);
        self.auto = None;
        self.proposed = None;
    }

    pub fn observe(&mut self, candidate: Option<Mode>, now: Instant) -> Option<Mode> {
        if candidate != self.blocked {
            self.blocked = None;
        }
        if self.auto != candidate {
            self.auto = None;
        }
        let Some(target) = candidate.filter(|m| self.manual.is_none() && self.blocked != Some(*m) && self.auto != Some(*m)) else {
            self.proposed = None;
            return None;
        };
        if let Some((m, when)) = self.proposed {
            if m == target {
                if now >= when {
                    self.auto = Some(target);
                    self.proposed = None;
                }
                return None;
            }
        }
        self.proposed = Some((target, now + Duration::from_secs(3)));
        Some(target)
    }
}

/// Windows and Linux: apps are not hidden by the mode switch (macOS only for now).
#[cfg(not(target_os = "macos"))]
pub fn hide_others() {}

#[cfg(not(target_os = "macos"))]
pub fn unhide_others() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_blocks_overlay_without_losing_manual_selection() {
        let rt = Runtime { manual: Some(Mode::Gaming), ..Default::default() };
        assert_eq!(rt.effective(true, false), None);
        assert_eq!(rt.effective(false, true), None);
        assert_eq!(rt.effective(false, false), Some(Mode::Gaming));
    }

    #[test]
    fn undo_blocks_same_trigger_until_it_clears() {
        let mut rt = Runtime::default();
        let now = Instant::now();
        assert_eq!(rt.observe(Some(Mode::Meeting), now), Some(Mode::Meeting));
        assert!(rt.requested().is_none());
        rt.undo();
        assert!(rt.observe(Some(Mode::Meeting), now + Duration::from_secs(5)).is_none());
        rt.observe(None, now);
        assert_eq!(rt.observe(Some(Mode::Meeting), now), Some(Mode::Meeting));
        rt.observe(Some(Mode::Meeting), now + Duration::from_secs(3));
        assert_eq!(rt.requested(), Some(Mode::Meeting));
    }
}

#[cfg(target_os = "macos")]
thread_local! {
    static HIDDEN_APPS: std::cell::RefCell<Vec<objc2::rc::Retained<objc2_app_kit::NSRunningApplication>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Leave the frontmost app visible and remember exactly which other apps changed.
#[cfg(target_os = "macos")]
pub fn hide_others() {
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    let workspace = NSWorkspace::sharedWorkspace();
    let Some(front) = workspace.frontmostApplication() else { return };
    HIDDEN_APPS.with(|list| {
        let mut list = list.borrow_mut();
        for app in workspace.runningApplications().iter() {
            if !std::ptr::eq(&*app, &*front)
                && app.activationPolicy() == NSApplicationActivationPolicy::Regular
                && !app.isHidden()
                && app.hide()
            {
                list.push(app);
            }
        }
    });
}

#[cfg(target_os = "macos")]
pub fn unhide_others() {
    HIDDEN_APPS.with(|list| {
        for app in list.borrow_mut().drain(..) {
            if !app.isTerminated() && app.isHidden() {
                app.unhide();
            }
        }
    });
}
