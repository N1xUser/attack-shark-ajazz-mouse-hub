//! HID keyboard usages (USB HID Usage Tables, page 0x07) for the shortcut and
//! macro editors. Names match the `key_*` strings of the original app.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct KeyInfo {
    pub usage: u8,
    pub name: &'static str,
}

const fn k(usage: u8, name: &'static str) -> KeyInfo {
    KeyInfo { usage, name }
}

/// Mouse codes accepted inside macros (code -> name table at 0x402910 of the
/// original: L_Button 0xF1, R_Button 0xF2, M_Button 0xF3, Backward 0xF4,
/// Forward 0xF5).
pub const MOUSE_CODES: &[KeyInfo] = &[
    k(0xF1, "Mouse Left"),
    k(0xF2, "Mouse Right"),
    k(0xF3, "Mouse Middle"),
    k(0xF4, "Mouse Back"),
    k(0xF5, "Mouse Forward"),
];

pub const MOD_CTRL: u8 = 0x01;
pub const MOD_SHIFT: u8 = 0x02;
pub const MOD_ALT: u8 = 0x04;
pub const MOD_WIN: u8 = 0x08;

pub const KEYS: &[KeyInfo] = &[
    k(0x04, "A"), k(0x05, "B"), k(0x06, "C"), k(0x07, "D"), k(0x08, "E"), k(0x09, "F"),
    k(0x0A, "G"), k(0x0B, "H"), k(0x0C, "I"), k(0x0D, "J"), k(0x0E, "K"), k(0x0F, "L"),
    k(0x10, "M"), k(0x11, "N"), k(0x12, "O"), k(0x13, "P"), k(0x14, "Q"), k(0x15, "R"),
    k(0x16, "S"), k(0x17, "T"), k(0x18, "U"), k(0x19, "V"), k(0x1A, "W"), k(0x1B, "X"),
    k(0x1C, "Y"), k(0x1D, "Z"),
    k(0x1E, "1"), k(0x1F, "2"), k(0x20, "3"), k(0x21, "4"), k(0x22, "5"),
    k(0x23, "6"), k(0x24, "7"), k(0x25, "8"), k(0x26, "9"), k(0x27, "0"),
    k(0x28, "Enter"), k(0x29, "Esc"), k(0x2A, "Backspace"), k(0x2B, "Tab"), k(0x2C, "Space"),
    k(0x2D, "-"), k(0x2E, "="), k(0x2F, "["), k(0x30, "]"), k(0x31, "\\"),
    k(0x33, ";"), k(0x34, "'"), k(0x35, "`"), k(0x36, ","), k(0x37, "."), k(0x38, "/"),
    k(0x39, "Caps Lock"),
    k(0x3A, "F1"), k(0x3B, "F2"), k(0x3C, "F3"), k(0x3D, "F4"), k(0x3E, "F5"), k(0x3F, "F6"),
    k(0x40, "F7"), k(0x41, "F8"), k(0x42, "F9"), k(0x43, "F10"), k(0x44, "F11"), k(0x45, "F12"),
    k(0x46, "Print Screen"), k(0x47, "Scroll Lock"), k(0x48, "Pause"), k(0x49, "Insert"),
    k(0x4A, "Home"), k(0x4B, "Page Up"), k(0x4C, "Delete"), k(0x4D, "End"), k(0x4E, "Page Down"),
    k(0x4F, "Right"), k(0x50, "Left"), k(0x51, "Down"), k(0x52, "Up"),
    k(0x53, "Num Lock"), k(0x54, "Num /"), k(0x55, "Num *"), k(0x56, "Num -"), k(0x57, "Num +"),
    k(0x58, "Num Enter"), k(0x59, "Num 1"), k(0x5A, "Num 2"), k(0x5B, "Num 3"), k(0x5C, "Num 4"),
    k(0x5D, "Num 5"), k(0x5E, "Num 6"), k(0x5F, "Num 7"), k(0x60, "Num 8"), k(0x61, "Num 9"),
    k(0x62, "Num 0"), k(0x63, "Num ."), k(0x64, "\\ (ISO)"), k(0x65, "Menu"),
    k(0x82, "Sleep"), k(0x88, "Kana/Roma"),
    k(0xE0, "Left Ctrl"), k(0xE1, "Left Shift"), k(0xE2, "Left Alt"), k(0xE3, "Left Win"),
    k(0xE4, "Right Ctrl"), k(0xE5, "Right Shift"), k(0xE6, "Right Alt"), k(0xE7, "Right Win"),
];
