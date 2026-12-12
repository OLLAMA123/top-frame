//! Small persisted history: today's network usage and the outage log. Both are tiny JSON
//! files next to the settings, written rarely (never on the sampling path).

use crate::ping;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::Path};

pub const MAX_OUTAGES: usize = 50;

pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn unix_now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Local calendar date, `YYYY-MM-DD`.
pub fn local_date(unix: u64) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_opt(unix as i64, 0).single() {
        Some(t) => t.format("%Y-%m-%d").to_string(),
        None => String::new(),
    }
}

fn load_json<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_json<T: Serialize>(path: &Path, v: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    replace_file(&path.with_extension("json.tmp"), path, &serde_json::to_vec(v).map_err(io::Error::other)?)
}

/// Writes `bytes` to `tmp`, flushes it to disk, then renames it over `path`. Without the flush a
/// power cut right after the rename can leave an empty file, and the next start reads defaults.
pub fn replace_file(tmp: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    use io::Write;
    let r = fs::File::create(tmp).and_then(|mut f| f.write_all(bytes).and_then(|_| f.sync_all())).and_then(|_| fs::rename(tmp, path));
    if r.is_err() {
        let _ = fs::remove_file(tmp);
    }
    r
}

// ---------------------------------------------------------------- usage

/// An app's traffic: (name, down, up).
pub type AppBytes = (String, u64, u64);

/// Network bytes since local midnight, plus the totals of up to 30 earlier days.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Usage {
    pub date: String,
    pub down: u64,
    pub up: u64,
    /// Earlier days, oldest first: (date, down, up).
    pub days: Vec<(String, u64, u64)>,
    /// Today's traffic per app: name -> (down, up).
    pub apps: BTreeMap<String, (u64, u64)>,
    /// Earlier days' top apps, oldest first: (date, [(app, down, up)]).
    pub app_days: Vec<(String, Vec<AppBytes>)>,
}

/// Days of history kept.
pub const USAGE_DAYS: usize = 30;
/// Apps kept per earlier day.
pub const APPS_PER_DAY: usize = 20;

/// Apps by traffic, largest first.
pub fn top_apps(apps: &BTreeMap<String, (u64, u64)>, n: usize) -> Vec<(String, u64, u64)> {
    if n == 0 || apps.is_empty() {
        return Vec::new();
    }
    let mut v: Vec<(&String, u64, u64)> = apps.iter().map(|(k, (d, u))| (k, *d, *u)).collect();
    let cmp = |a: &(&String, u64, u64), b: &(&String, u64, u64)| (b.1 + b.2).cmp(&(a.1 + a.2)).then_with(|| a.0.cmp(b.0));
    if v.len() > n {
        v.select_nth_unstable_by(n - 1, cmp);
        v.truncate(n);
    }
    v.sort_unstable_by(cmp);
    v.into_iter().map(|(k, d, u)| (k.clone(), d, u)).collect()
}

impl Usage {
    pub fn load(path: &Path) -> Self {
        load_json(path)
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        write_json(path, self)
    }
    /// Adds traffic; a new local day files the old one away and starts from zero. Returns
    /// whether a new day began (the caller saves then).
    pub fn add(&mut self, today: &str, down: u64, up: u64) -> bool {
        // Dates are `YYYY-MM-DD`: a clock or time zone going back a day stays on the current day
        // instead of filing it twice or out of order.
        let new_day = today > self.date.as_str();
        if new_day {
            let apps = std::mem::take(&mut self.apps);
            if !self.date.is_empty() && !apps.is_empty() {
                self.app_days.push((self.date.clone(), top_apps(&apps, APPS_PER_DAY)));
                let extra = self.app_days.len().saturating_sub(USAGE_DAYS);
                self.app_days.drain(..extra);
            }
            if !self.date.is_empty() && self.down + self.up > 0 {
                self.days.push((std::mem::take(&mut self.date), self.down, self.up));
                let extra = self.days.len().saturating_sub(USAGE_DAYS);
                self.days.drain(..extra);
            }
            self.date = today.to_string();
            (self.down, self.up) = (0, 0);
        }
        self.down += down;
        self.up += up;
        new_day
    }

    /// Adds per-app traffic to today (call after `add`, which handles the day change).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn add_apps(&mut self, apps: &[(String, u64, u64)]) {
        for (name, d, u) in apps {
            let e = self.apps.entry(name.clone()).or_default();
            (e.0, e.1) = (e.0 + d, e.1 + u);
        }
        // A long day of short-lived tools could grow this without end.
        if self.apps.len() > 200 {
            self.apps = top_apps(&self.apps, 100).into_iter().map(|(k, d, u)| (k, (d, u))).collect();
        }
    }
}

// ---------------------------------------------------------------- outages

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Outage {
    pub start: u64,
    /// `None` while the outage is still going on.
    pub end: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Started,
    Ended { secs: u64 },
}

/// Detects "every host stopped answering" and "something answers again".
#[derive(Default)]
pub struct Outages {
    pub log: Vec<Outage>,
}

/// All targets have at least 3 probes and the latest 3 all failed.
fn all_down(v: &ping::View) -> bool {
    !v.targets.is_empty() && v.targets.iter().all(|t| t.samples >= 3 && t.hist.iter().rev().take(3).all(|h| h.is_none()))
}

impl Outages {
    pub fn load(path: &Path) -> Self {
        let mut log: Vec<Outage> = load_json(path);
        let excess = log.len().saturating_sub(MAX_OUTAGES);
        if excess > 0 {
            log.drain(..excess);
        }
        // An outage that was open when the app stopped has no known end: close it at its start.
        log.iter_mut().for_each(|o| o.end = o.end.or(Some(o.start)));
        Self { log }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        write_json(path, &self.log)
    }

    /// Share (0-100) of the last `window` seconds the network was up, from the outage log.
    pub fn up_pct(&self, now: u64, window: u64) -> f64 {
        let from = now.saturating_sub(window);
        let down: u64 = self.log.iter().map(|o| o.end.unwrap_or(now).min(now).saturating_sub(o.start.max(from))).sum();
        100.0 * (1.0 - down.min(window) as f64 / window.max(1) as f64)
    }

    pub fn ongoing(&self) -> bool {
        self.log.last().is_some_and(|o| o.end.is_none())
    }

    pub fn observe(&mut self, now: u64, v: &ping::View) -> Option<Event> {
        if !self.ongoing() && all_down(v) {
            while self.log.len() >= MAX_OUTAGES {
                self.log.remove(0);
            }
            self.log.push(Outage { start: now, end: None });
            return Some(Event::Started);
        }
        if self.ongoing() && v.targets.iter().any(|t| t.last.is_some()) {
            let o = self.log.last_mut()?;
            o.end = Some(now);
            let secs = now.saturating_sub(o.start);
            if self.log.len() > MAX_OUTAGES {
                self.log.remove(0);
            }
            return Some(Event::Ended { secs });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_keeps_thirty_days() {
        let mut u = Usage::default();
        assert!(u.add("2026-01-01", 5, 1));
        assert!(!u.add("2026-01-01", 5, 1));
        assert_eq!((u.down, u.up), (10, 2));
        for d in 2..=40 {
            u.add(&format!("2026-01-{d:02}"), 1, 1);
        }
        assert_eq!(u.days.len(), USAGE_DAYS);
        assert_eq!(u.days.last().unwrap().0, "2026-01-39");
        assert_eq!(u.date, "2026-01-40");
        assert!(!u.add("2026-01-39", 1, 1), "a day back is not a new day");
        assert_eq!(u.date, "2026-01-40");
        let old: Usage = serde_json::from_str(r#"{"date":"2026-01-01","down":1,"up":2}"#).unwrap();
        assert!(old.days.is_empty(), "files from older versions still load");
    }

    fn view(hist: &[Option<f32>]) -> ping::View {
        ping::View {
            targets: vec![ping::Summary {
                host: "h".into(),
                last: hist.last().copied().flatten(),
                samples: hist.len(),
                hist: hist.to_vec(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn app_usage_rolls_over_with_the_day() {
        let mut u = Usage::default();
        u.add("2026-03-01", 10, 1);
        u.add_apps(&[("Safari".into(), 5, 1), ("curl".into(), 1, 0)]);
        u.add_apps(&[("Safari".into(), 5, 0)]);
        assert_eq!(top_apps(&u.apps, 1), vec![("Safari".to_string(), 10, 1)]);
        assert!(u.add("2026-03-02", 1, 1));
        assert!(u.apps.is_empty());
        assert_eq!(u.app_days, vec![("2026-03-01".to_string(), vec![("Safari".to_string(), 10, 1), ("curl".to_string(), 1, 0)])]);
        // Files written before per-app counts existed still load.
        let old: Usage = serde_json::from_str(r#"{"date":"2026-01-01","down":1,"up":2,"days":[]}"#).unwrap();
        assert!(old.apps.is_empty() && old.app_days.is_empty());
    }

    #[test]
    fn usage_rolls_over_at_midnight() {
        let mut u = Usage::default();
        u.add("2026-11-28", 10, 5);
        u.add("2026-11-28", 1, 1);
        assert_eq!((u.down, u.up), (11, 6));
        u.add("2026-11-29", 3, 2);
        assert_eq!((u.date.as_str(), u.down, u.up), ("2026-11-29", 3, 2));
    }

    #[test]
    fn outage_lifecycle() {
        let mut o = Outages::default();
        assert_eq!(o.observe(100, &view(&[Some(1.0), None, None])), None); // only two failures
        assert_eq!(o.observe(110, &view(&[Some(1.0), None, None, None])), Some(Event::Started));
        assert!(o.ongoing());
        assert_eq!(o.observe(120, &view(&[None, None, None, None])), None); // still down, no duplicate
        assert_eq!(o.observe(160, &view(&[None, None, None, Some(9.0)])), Some(Event::Ended { secs: 50 }));
        assert!(!o.ongoing());
        assert_eq!(o.log.len(), 1);
        // 50 s down in the last 1000 s; nothing before the window counts.
        assert!((o.up_pct(1100, 1000) - 95.0).abs() < 1e-9);
        assert_eq!(o.up_pct(100_000, 1000), 100.0);
        o.log.push(Outage { start: 1000, end: None }); // still down
        assert!((o.up_pct(1100, 1000) - 85.0).abs() < 1e-9);
    }

    #[test]
    fn outage_log_never_exceeds_limit_on_insert() {
        let mut o = Outages { log: (0..MAX_OUTAGES).map(|i| Outage { start: i as u64, end: Some(i as u64 + 1) }).collect() };
        assert_eq!(o.observe(100, &view(&[None, None, None])), Some(Event::Started));
        assert_eq!(o.log.len(), MAX_OUTAGES);
        assert_eq!(o.log.first().unwrap().start, 1);
    }

    #[test]
    fn date_has_iso_shape() {
        let d = local_date(unix_now());
        assert_eq!(d.len(), 10);
        assert_eq!(&d[4..5], "-");
    }
}
