//! Decoder for the status input report (id 0x03, 5 bytes) emitted on the
//! usage-page 0x0A collection:
//!
//! ```text
//! 03 <device_id> <event> <p1> <p2>
//! ```
//!
//! The original driver forwards `code = b[1] | b[2] << 8` and
//! `value = b[3] | b[4] << 8` and the window handler (0x4135f0) compares
//! `code` against 0x1010, 0x4010, ... i.e. it only works for device id 0x10.
//! Other X6 batches report id 0x85 (community captures), so this decoder
//! matches on the event byte alone.

use serde::Serialize;

use crate::profile::PollingRate;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DeviceEvent {
    /// DPI button pressed on the mouse; stage is 0-based.
    DpiStage { stage: u8 },
    /// Polling rate changed on the device (p1 = interval in ms).
    PollingRate { raw: u8, rate: Option<PollingRate> },
    /// Battery heartbeat (~1-2 s). state: 1 on battery, 2 full, 3 charging.
    /// level: 0..=10 (x10 %). Some units always report 10 while on battery.
    Power { state: u8, level: u8, charging: bool, full: bool },
    /// Answer to a SET_FEATURE: `ok` (p1 == 0) for report `report`.
    Ack { ok: bool, report: u8 },
    /// Battery level 1..=10 (event 0x60, rarely seen).
    Battery { level: u8 },
    /// Lighting mode changed on the device.
    LightMode { mode: u8 },
    /// Onboard profile changed (p1 = profile, 0-based).
    Profile { index: u8 },
    Unknown { event: u8, p1: u8, p2: u8 },
}

/// A decoded report together with the device id byte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusReport {
    pub device_id: u8,
    pub event: DeviceEvent,
}

impl DeviceEvent {
    /// Parse a raw input report (including the report id byte).
    pub fn parse(report: &[u8]) -> Option<Self> {
        StatusReport::parse(report).map(|r| r.event)
    }

    pub fn from_parts(event: u8, p1: u8, p2: u8) -> Self {
        match event {
            0x10 if (1..=8).contains(&p1) => Self::DpiStage { stage: p1 - 1 },
            0x20 => Self::PollingRate { raw: p1, rate: PollingRate::from_interval_ms(p1 as u16) },
            0x40 | 0x41 => Self::Power { state: p1, level: p2, charging: p1 == 3, full: p1 == 2 },
            0x50 => Self::Ack { ok: p1 == 0, report: p2 },
            0x60 if (1..=10).contains(&p1) => Self::Battery { level: p1 },
            0x70 => Self::LightMode { mode: p1 >> 4 & 0x0F },
            0x80 => Self::Profile { index: p1 },
            _ => Self::Unknown { event, p1, p2 },
        }
    }
}

impl StatusReport {
    pub fn parse(report: &[u8]) -> Option<Self> {
        if report.len() < 5 || report[0] != crate::INPUT_REPORT_ID {
            return None;
        }
        Some(Self { device_id: report[1], event: DeviceEvent::from_parts(report[2], report[3], report[4]) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dpi_stage() {
        assert_eq!(DeviceEvent::parse(&[0x03, 0x10, 0x10, 0x03, 0x00]), Some(DeviceEvent::DpiStage { stage: 2 }));
        // Same event from a batch with device id 0x85.
        assert_eq!(DeviceEvent::parse(&[0x03, 0x85, 0x10, 0x01, 0x00]), Some(DeviceEvent::DpiStage { stage: 0 }));
    }

    #[test]
    fn parses_power() {
        let e = DeviceEvent::parse(&[0x03, 0x10, 0x40, 0x01, 0x07]).unwrap();
        assert_eq!(e, DeviceEvent::Power { state: 1, level: 7, charging: false, full: false });
    }

    #[test]
    fn parses_ack_with_report_id() {
        assert_eq!(DeviceEvent::parse(&[0x03, 0x10, 0x50, 0x00, 0x04]), Some(DeviceEvent::Ack { ok: true, report: 4 }));
        assert_eq!(DeviceEvent::parse(&[0x03, 0x10, 0x50, 0x01, 0x05]), Some(DeviceEvent::Ack { ok: false, report: 5 }));
    }

    #[test]
    fn rejects_other_reports() {
        assert_eq!(DeviceEvent::parse(&[0x01, 0, 0, 0, 0]), None);
    }
}
