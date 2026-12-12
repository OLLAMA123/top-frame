//! Windows and Linux stand-in for `iokit` (the macOS IORegistry reader). Same types, so the shared
//! code compiles unchanged. The battery comes from the platform's own power API; Bluetooth device
//! levels have no portable source and are empty.
#![allow(dead_code)]

use serde::Serialize;

/// Same fields as the macOS reader fills. Values the platform does not report stay `None`.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Battery {
    pub percent: f32,
    pub charging: bool,
    pub plugged: bool,
    pub full: bool,
    pub cycles: Option<u32>,
    pub health: Option<f32>,
    pub temp_c: Option<f32>,
    pub adapter_watts: Option<u32>,
    pub watts: Option<f32>,
    pub minutes: Option<u32>,
    pub amperage_ma: Option<i32>,
    pub on_ac: bool,
    pub design_mah: Option<u32>,
    pub design_mv: Option<u32>,
    pub design_cycles: Option<u32>,
    pub acc_energy: Option<u64>,
    pub acc_power: Option<u64>,
    pub acc_count: Option<u64>,
    pub sys_mw: Option<u64>,
}

pub fn battery() -> Option<Battery> {
    crate::platform::power::battery()
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub name: String,
    pub percent: u32,
}

pub fn bluetooth() -> Vec<Device> {
    Vec::new()
}
