//! Windows and Linux stand-in for `netapps` (traffic per app, from macOS `nettop`). No per-app
//! byte counters are read here yet, so the lists are empty.
#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq)]
pub struct QuotaAlert {
    pub app: String,
    pub used: u64,
    pub limit: u64,
}

#[derive(Default)]
pub struct Tracker(());

impl Tracker {
    pub fn sample(&mut self) -> Vec<(String, u64, u64)> {
        Vec::new()
    }

    pub fn rates(_secs: f64) -> Vec<crate::tools::NetProc> {
        Vec::new()
    }
}
