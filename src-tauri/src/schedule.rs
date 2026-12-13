//! Wall-clock occurrences for the scheduled power action.
//!
//! Pure time arithmetic, kept apart from the tray process so the rules (every day, weekdays,
//! weekends, once, a time that has just gone) are easy to test. Local time, because the clock
//! the user types is local. On the two daylight-saving days a nonexistent or repeated wall time
//! resolves to the earliest real instant.

use chrono::{DateTime, Datelike, Duration, Local, NaiveDateTime, NaiveTime, TimeZone};

pub const GRACE_S: i64 = 30;

/// Minutes after midnight as `HH:MM`.
pub fn clock(at_min: u32) -> String {
    format!("{:02}:{:02}", at_min / 60 % 24, at_min % 60)
}

/// `HH:MM` (24-hour) to minutes after midnight; `None` when it is not a real clock time.
pub fn parse_clock(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// A `key` back to the local instant it names.
pub fn parse_key(s: &str) -> Option<DateTime<Local>> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").ok().and_then(|n| Local.from_local_datetime(&n).earliest())
}

/// Monday = 0 … Sunday = 6.
pub fn weekday(d: chrono::NaiveDate) -> u8 {
    d.weekday().num_days_from_monday() as u8
}

pub fn day_matches(repeat: &str, d: chrono::NaiveDate) -> bool {
    match repeat {
        "weekdays" => weekday(d) <= 4,
        "weekends" => weekday(d) >= 5,
        _ => true,
    }
}

/// The local instant of `at_min` on `date`; `None` if that wall time does not exist (the
/// spring-forward hour).
pub fn at(date: chrono::NaiveDate, at_min: u32) -> Option<DateTime<Local>> {
    let time = NaiveTime::from_hms_opt(at_min / 60 % 24, at_min % 60, 0)?;
    Local.from_local_datetime(&NaiveDateTime::new(date, time)).earliest()
}

/// Today's occurrence when today is a matching day, even if its time has passed.
#[cfg(test)]
pub fn today(now: DateTime<Local>, at_min: u32, repeat: &str) -> Option<DateTime<Local>> {
    let date = now.date_naive();
    day_matches(repeat, date).then(|| at(date, at_min)).flatten()
}

/// The first matching occurrence strictly after `now`.
pub fn next(now: DateTime<Local>, at_min: u32, repeat: &str) -> Option<DateTime<Local>> {
    (0..=8).find_map(|days| {
        let date = now.date_naive() + Duration::days(days);
        if !day_matches(repeat, date) {
            return None;
        }
        at(date, at_min).filter(|t| *t > now)
    })
}

/// `next`, but if that occurrence was skipped, the one after it.
pub fn next_unskipped(now: DateTime<Local>, at_min: u32, repeat: &str, skipped: Option<&str>) -> Option<DateTime<Local>> {
    let mut t = next(now, at_min, repeat)?;
    if skipped == Some(key(t).as_str()) {
        t = next(t + Duration::seconds(1), at_min, repeat)?;
    }
    Some(t)
}

/// A stable key for one occurrence, used to remember what has run, been missed or skipped.
pub fn key(t: DateTime<Local>) -> String {
    t.format("%Y-%m-%d %H:%M").to_string()
}

/// "today", "tomorrow" or "on Mon 15 Dec", for a status line.
pub fn day_label(now: DateTime<Local>, t: DateTime<Local>) -> String {
    match (t.date_naive() - now.date_naive()).num_days() {
        0 => "today".into(),
        1 => "tomorrow".into(),
        _ => format!("on {} {} {}", t.format("%a"), t.day(), t.format("%b")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monday, 14 December 2026, 10:00 local.
    fn monday() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 14, 10, 0, 0).single().unwrap()
    }

    #[test]
    fn clock_formats_minutes_after_midnight() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(23 * 60 + 5), "23:05");
        assert_eq!(clock(1439), "23:59");
    }

    #[test]
    fn clock_parsing_accepts_only_real_times() {
        assert_eq!(parse_clock("00:00"), Some(0));
        assert_eq!(parse_clock("7:05"), Some(7 * 60 + 5));
        assert_eq!(parse_clock("23:59"), Some(1439));
        assert_eq!(parse_clock("24:00"), None);
        assert_eq!(parse_clock("12:60"), None);
        assert_eq!(parse_clock("noon"), None);
        assert_eq!(parse_clock("12"), None);
    }

    #[test]
    fn keys_round_trip() {
        let t = Local.with_ymd_and_hms(2026, 12, 14, 23, 30, 0).single().unwrap();
        assert_eq!(parse_key(&key(t)), Some(t));
        assert_eq!(parse_key("not a key"), None);
    }

    #[test]
    fn a_later_time_today_is_the_next_one() {
        let now = monday();
        assert_eq!(next(now, 23 * 60, "daily").unwrap(), Local.with_ymd_and_hms(2026, 12, 14, 23, 0, 0).single().unwrap());
        assert_eq!(next(now, 9 * 60, "daily").unwrap(), Local.with_ymd_and_hms(2026, 12, 15, 9, 0, 0).single().unwrap());
    }

    #[test]
    fn the_minute_itself_belongs_to_the_next_occurrence() {
        let now = Local.with_ymd_and_hms(2026, 12, 14, 23, 0, 0).single().unwrap();
        assert_eq!(next(now, 23 * 60, "daily").unwrap().date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
        assert_eq!(today(now, 23 * 60, "daily").unwrap(), now);
    }

    #[test]
    fn weekdays_skip_the_weekend() {
        let friday = Local.with_ymd_and_hms(2026, 12, 18, 23, 30, 0).single().unwrap();
        let monday = Local.with_ymd_and_hms(2026, 12, 21, 23, 0, 0).single().unwrap();
        assert_eq!(next(friday, 23 * 60, "weekdays").unwrap(), monday);
        assert_eq!(today(friday, 23 * 60, "weekdays").unwrap().date_naive(), friday.date_naive());
        assert_eq!(next(friday, 23 * 60, "weekends").unwrap().date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 19).unwrap());
    }

    #[test]
    fn once_uses_the_next_day_until_it_fires() {
        let now = monday();
        assert_eq!(next(now, 8 * 60, "once").unwrap().date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
        assert_eq!(next(now, 18 * 60, "once").unwrap().date_naive(), chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap());
    }

    #[test]
    fn a_skipped_occurrence_is_stepped_over() {
        let now = monday();
        let first = next(now, 23 * 60, "daily").unwrap();
        let k = key(first);
        let after = next_unskipped(now, 23 * 60, "daily", Some(&k)).unwrap();
        assert_eq!((after - first).num_days(), 1);
        assert_eq!(next_unskipped(now, 23 * 60, "daily", Some("2020-01-01 00:00")), Some(first));
    }

    #[test]
    fn labels_say_today_tomorrow_or_a_date() {
        let now = monday();
        let late = Local.with_ymd_and_hms(2026, 12, 14, 23, 0, 0).single().unwrap();
        let tomorrow = Local.with_ymd_and_hms(2026, 12, 15, 23, 0, 0).single().unwrap();
        let later = Local.with_ymd_and_hms(2026, 12, 18, 23, 0, 0).single().unwrap();
        assert_eq!(day_label(now, late), "today");
        assert_eq!(day_label(now, tomorrow), "tomorrow");
        assert_eq!(day_label(now, later), "on Fri 18 Dec");
    }
}
