//! Attack Shark X6 vendor protocol, reconstructed from the official Windows
//! configuration software (see `docs/PROTOCOL.md` for evidence and caveats).
//!
//! This crate performs no I/O. It turns a [`Profile`] into the exact feature
//! report byte sequences the original software sends, and decodes the
//! asynchronous input reports the mouse emits.

pub mod actions;
pub mod events;
pub mod keys;
pub mod model;
pub mod packets;
pub mod profile;

pub use actions::{ActionInfo, ButtonAction, ACTION_CATALOG};
pub use events::DeviceEvent;
pub use model::{
    DpiEncoding, ModelSpec, MouseModel, ProtocolFamily, MODEL_SPECS, PID_ROYUAN_DOCK_SCREEN, USAGE_PAGE_ROYUAN,
    USAGE_ROYUAN, VENDOR_ID_COMPX_A, VENDOR_ID_COMPX_B, VENDOR_ID_ROYUAN,
};
pub use packets::{Packet, Section};
pub use profile::*;

/// USB vendor id used by both the wired cable and the 2.4 GHz dongle.
pub const VENDOR_ID: u16 = 0x1D57;
/// Product id of the 2.4 GHz receiver (`hiddriver_1.dll` in the original app).
pub const PID_DONGLE: u16 = 0xFA60;
/// Product id of the mouse when connected by USB cable (`hiddriver_2.dll`).
pub const PID_WIRED: u16 = 0xFA61;
/// Ids the original app looks for to detect the Bluetooth (BLE) connection.
pub const BLE_VENDOR_ID: u16 = 0x045E;
pub const BLE_PRODUCT_ID: u16 = 0x0040;

/// HID usage page of the top-level collection that accepts feature reports.
pub const USAGE_PAGE_FEATURE: u16 = 0x000B;
/// HID usage page of the top-level collection that emits status input reports.
pub const USAGE_PAGE_MONITOR: u16 = 0x000A;
/// Report id of the status input report.
pub const INPUT_REPORT_ID: u8 = 0x03;

/// Number of remappable button slots in the firmware table.
pub const BUTTON_SLOTS: usize = 18;

/// A button that physically exists on the X6.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct PhysicalButton {
    /// Number shown on the official diagram (skins/ms_1/mouse/N.png).
    pub number: u8,
    /// Firmware slot (0-based index in report 0x08).
    pub slot: u8,
    pub key: &'static str,
}

/// The 7 buttons of the X6, in the order of the official UI. Recovered from
/// `MS/MS_1` layout XML: `ms_1_btn_key_{1,2,3,7,8,5,6}` are visible next to
/// icons 1..7; keys 4 (DPI cycle), 9 (mode key) and 10..18 are hidden because
/// they do not exist on this model.
pub const PHYSICAL_BUTTONS: [PhysicalButton; 7] = [
    PhysicalButton { number: 1, slot: 0, key: "btn_left" },
    PhysicalButton { number: 2, slot: 1, key: "btn_right" },
    PhysicalButton { number: 3, slot: 2, key: "btn_wheel" },
    PhysicalButton { number: 4, slot: 6, key: "btn_side_front" },
    PhysicalButton { number: 5, slot: 7, key: "btn_side_rear" },
    PhysicalButton { number: 6, slot: 4, key: "btn_top_front" },
    PhysicalButton { number: 7, slot: 5, key: "btn_top_rear" },
];
/// Number of DPI stages.
pub const DPI_STAGES: usize = 8;
