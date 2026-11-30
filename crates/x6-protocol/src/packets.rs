//! Feature-report builders and decoders. Layouts and checksums follow the
//! original encoder functions byte for byte (addresses refer to the shipped
//! `main.exe`, see technical.md):
//!
//! | id   | logical len | wire len | content | original |
//! |------|-----|----|-----------|----------|
//! | 0x04 | 56  | 52 | DPI + sensor flags | 0x4143a0 |
//! | 0x05 | 15  | 13 | lighting, sleep, debounce | 0x414060 |
//! | 0x06 | 9   | 9  | polling rate | 0x414060 |
//! | 0x08 | 59  | 59 | button map | 0x4149b0 |
//! | 0x09 | 131 | 3 x 64 | macro | 0x414700 / 0x413940 |
//! | 0x0c | 10  | 6  | onboard profile select (current / count) | 0x414060 |
//!
//! Byte 0 is the report id, byte 1 the logical length, byte 2 the onboard
//! profile number (always 1 in the official app; for macros: button number).
//! Checksums are a big-endian 16-bit sum of the bytes starting at offset 3.

use serde::Serialize;

use crate::actions::ButtonAction;
use crate::model::{paw3311_decode_stage, paw3311_encode_stage, DpiEncoding, MouseModel};
use crate::profile::{Macro, PollingRate, Profile, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "slot", rename_all = "snake_case")]
pub enum Section {
    /// 0x0C: select onboard profile 1 of 1. Sent first on a full sync.
    ProfileSelect,
    Dpi,
    Lighting,
    Polling,
    KeyMap,
    /// Macro for button slot (0-based).
    Macro(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub section: Section,
    pub bytes: Vec<u8>,
}

impl Packet {
    pub fn report_id(&self) -> u8 {
        self.bytes[0]
    }
}

/// Report ids this software is allowed to SET. Everything else is refused by
/// the transport: 0x10 enters the bootloader and 0x0B unpairs the receiver
/// (community findings), the rest are undocumented.
pub const WRITABLE_REPORTS: [u8; 7] = [0x04, 0x05, 0x06, 0x08, 0x09, 0x0C, READ_REQUEST_ID];
/// Report used for the read-back handshake.
pub const READ_REQUEST_ID: u8 = 0xA0;

/// Feature report sizes (report id included) declared by the device's HID
/// report descriptor (read from the 2.4 GHz receiver, collection 0x0B).
pub const fn descriptor_len(report_id: u8) -> Option<usize> {
    Some(match report_id {
        0x04 => 52,
        0x05 => 13,
        0x06 => 9,
        0x07 => 8,
        0x08 => 59,
        0x09 => 64,
        0x0A => 8,
        0x0B => 8,
        0x0C => 6,
        0xA0 => 8,
        _ => return None,
    })
}

/// Bytes to put on the wire: the logical report trimmed or zero-padded to
/// the size declared in the HID descriptor.
pub fn wire_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut v = bytes.to_vec();
    if let Some(n) = descriptor_len(bytes[0]) {
        v.resize(n, 0);
    }
    v
}

fn sum16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0u16, |acc, &b| acc.wrapping_add(b as u16))
}

fn put_checksum(buf: &mut [u8], range: std::ops::Range<usize>, at: usize) {
    let s = sum16(&buf[range]);
    buf[at] = (s >> 8) as u8;
    buf[at + 1] = s as u8;
}

fn checksum_ok(buf: &[u8], range: std::ops::Range<usize>, at: usize) -> bool {
    buf.len() > at + 1 && sum16(&buf[range]) == ((buf[at] as u16) << 8 | buf[at + 1] as u16)
}

// ------------------------------------------------------------------ encoders

/// 0x0C. `0c 0a 01 fe 01 fe`: current profile 1 (and its complement),
/// profile count 1 (and its complement). Do NOT send other values unless you
/// know what you are doing: switching to 2 profiles and back resets profile 1.
pub fn profile_select() -> Packet {
    let mut b = vec![0u8; 10];
    b[..6].copy_from_slice(&[0x0C, 0x0A, 0x01, 0xFE, 0x01, 0xFE]);
    Packet { section: Section::ProfileSelect, bytes: b }
}

pub fn dpi(p: &Profile) -> Packet {
    dpi_for(p, MouseModel::X6)
}

pub fn dpi_for(p: &Profile, model: MouseModel) -> Packet {
    let mut b = vec![0u8; 0x38];
    b[0] = 0x04;
    b[1] = 0x38;
    b[2] = 0x01;
    let s = &p.sensor;
    let enabled_mask = p
        .dpi
        .stages
        .iter()
        .enumerate()
        .fold(0u8, |m, (i, st)| if st.enabled { m | (1 << i) } else { m });
    b[5] = enabled_mask;

    match model.dpi_encoding() {
        DpiEncoding::Linear26k => {
            b[3] = (s.lift_off & 0x0F) << 4 | s.angle_snap as u8;
            b[4] = s.ripple_control as u8;
            b[6] = s.angle_snap as u8;
            b[7] = s.motion_sync as u8;
            for (i, st) in p.dpi.stages.iter().enumerate() {
                let w = (st.dpi.min(26_000) / crate::profile::DPI_STEP).saturating_sub(1);
                b[8 + i] = w as u8;
                b[16 + i] = (w >> 8) as u8;
            }
            b[49] = 0x01;
        }
        DpiEncoding::Split40k => {
            b[3] = (s.lift_off & 0x0F) << 4 | s.ripple_control as u8;
            b[4] = (s.angle_snap as u8) << 4 | s.motion_sync as u8;
            let mut over_26k = 0u8;
            for (i, st) in p.dpi.stages.iter().enumerate() {
                let d = st.dpi.clamp(50, 40_000);
                let w = if d > 26_000 {
                    over_26k |= 1 << i;
                    (d / 100).saturating_sub(1)
                } else {
                    (d / 50).saturating_sub(1)
                };
                b[8 + i] = w as u8;
                b[16 + i] = (w >> 8) as u8;
            }
            b[6] = over_26k;
            b[7] = 0;
            b[49] = 0x02;
        }
        DpiEncoding::Paw3311 { max_dpi } => {
            b[3] = s.angle_snap as u8;
            b[4] = s.ripple_control as u8;
            let mut over_12k = 0u8;
            for (i, st) in p.dpi.stages.iter().enumerate() {
                let (lo, hi, is_over) = paw3311_encode_stage(st.dpi, max_dpi);
                if is_over {
                    over_12k |= 1 << i;
                }
                b[8 + i] = lo;
                b[16 + i] = hi;
            }
            b[6] = over_12k;
            b[7] = over_12k;
            b[49] = 0x02;
        }
    }

    b[24] = p.dpi.current + 1;
    for (i, st) in p.dpi.stages.iter().enumerate() {
        b[25 + 3 * i] = st.color.r;
        b[26 + 3 * i] = st.color.g;
        b[27 + 3 * i] = st.color.b;
    }
    put_checksum(&mut b, 3..50, 50);
    Packet { section: Section::Dpi, bytes: b }
}

pub fn lighting(p: &Profile) -> Packet {
    let l = &p.lighting;
    let deep = p.power.deep_sleep_minutes;
    let mut b = vec![0u8; 0x0F];
    b[0] = 0x05;
    b[1] = 0x0F;
    b[2] = 0x01;
    b[3] = l.mode << 4;
    b[4] = (deep & 0xF0) | (9u8.wrapping_sub(l.speed) & 0x0F);
    let level = if l.mode == 1 || l.mode == 9 { l.brightness } else { 8 };
    b[5] = (deep << 4) | (level & 0x0F);
    b[6] = l.color.r;
    b[7] = l.color.g;
    b[8] = l.color.b;
    b[9] = p.power.sleep_half_minutes;
    b[10] = p.sensor.debounce;
    put_checksum(&mut b, 3..11, 11);
    Packet { section: Section::Lighting, bytes: b }
}

pub fn polling(p: &Profile) -> Packet {
    let v = p.polling.interval_ms();
    let mut b = vec![0u8; 9];
    b[..5].copy_from_slice(&[0x06, 0x09, 0x01, v, !v]);
    Packet { section: Section::Polling, bytes: b }
}

pub fn key_map(p: &Profile) -> Packet {
    let mut b = vec![0u8; 0x3B];
    b[0] = 0x08;
    b[1] = 0x3B;
    b[2] = 0x01;
    for (slot, btn) in p.buttons.iter().take(crate::BUTTON_SLOTS).enumerate() {
        let off = 3 + slot * 3;
        b[off..off + 3].copy_from_slice(&btn.action.firmware_bytes(slot));
    }
    put_checksum(&mut b, 3..0x39, 0x39);
    Packet { section: Section::KeyMap, bytes: b }
}

/// Maximum 2-byte macro entries that fit before the checksum.
pub const MACRO_MAX_ENTRIES: usize = 50;

/// Delay byte: bits 0..6 = delay in 10 ms units, bit 7 = release. The
/// official encoder ORs 0x01 (press) / 0x81 (release); reproduced as is.
fn delay_byte(delay: u16, down: bool) -> u8 {
    let d = delay.max(1) as f32;
    let units = (d / 10.0) as f64 + 0.5;
    (units as i32 as u8) | if down { 0x01 } else { 0x81 }
}

/// Encode the 131-byte logical macro report for `slot` (0-based).
pub fn macro_report(slot: u8, m: &Macro) -> Packet {
    let mut b = vec![0u8; 0x83];
    b[0] = 0x09;
    b[1] = 0x83;
    b[2] = slot + 1;
    b[3] = m.kind;
    b[4] = m.repeat_mode;
    b[5] = m.repeat_mode;
    b[6] = m.repeat_mode;
    b[7] = if m.loops == 0 { 1 } else { m.loops };

    let mut entries: Vec<[u8; 2]> = Vec::new();
    let mut extra = 0u8;
    for ev in &m.events {
        let d = ev.delay_ms;
        if d <= 0x4F6 {
            entries.push([delay_byte(d, ev.down), ev.code]);
            continue;
        }
        // Long delay: remainder on the event, then a (n*200 ms, 0x03) entry.
        let q = d / 200;
        let r = d - q * 200;
        entries.push([delay_byte(r, ev.down), ev.code]);
        if extra < 10 {
            extra += 1;
            entries.push([q as u8, 0x03]);
        } else {
            // Mirrors the original, which repeats the event once more here.
            entries.push([delay_byte(r, ev.down), ev.code]);
        }
    }
    entries.truncate(MACRO_MAX_ENTRIES);
    b[28] = (m.events.len() as u8).wrapping_add(extra);
    for (i, e) in entries.iter().enumerate() {
        b[29 + 2 * i] = e[0];
        b[30 + 2 * i] = e[1];
    }
    put_checksum(&mut b, 3..0x81, 0x81);
    Packet { section: Section::Macro(slot), bytes: b }
}

/// Split a macro report into the three 64-byte feature reports actually sent
/// over USB. `wireless` sets the length byte of the last chunk to 0x0c, as
/// the original does for the 2.4 GHz path. (Over BLE the 131-byte report is
/// written whole.)
pub fn macro_chunks(report: &Packet, wireless: bool) -> Vec<Vec<u8>> {
    let mut body = [0u8; 180];
    body[..128].copy_from_slice(&report.bytes[3..131]);
    (0..3u8)
        .map(|i| {
            let mut c = vec![0u8; 0x40];
            c[0] = 0x09;
            c[1] = if wireless && i == 2 { 0x0C } else { 0x40 };
            c[2] = report.bytes[2];
            c[3] = i;
            let s = i as usize * 60;
            c[4..64].copy_from_slice(&body[s..s + 60]);
            c
        })
        .collect()
}

pub fn full_profile(p: &Profile, with_profile_select: bool) -> Vec<Packet> {
    full_profile_for(p, MouseModel::X6, with_profile_select)
}

pub fn full_profile_for(p: &Profile, model: MouseModel, with_profile_select: bool) -> Vec<Packet> {
    let mut v = Vec::new();
    if with_profile_select {
        v.push(profile_select());
    }
    v.push(dpi_for(p, model));
    v.push(lighting(p));
    v.push(polling(p));
    v.push(key_map(p));
    v.extend(macros(p));
    v
}

pub fn macros(p: &Profile) -> Vec<Packet> {
    p.buttons
        .iter()
        .enumerate()
        .filter(|(_, b)| b.action.func_id() == crate::actions::FUNC_MACRO)
        .filter_map(|(i, b)| b.macro_def.as_ref().map(|m| macro_report(i as u8, m)))
        .collect()
}

pub fn diff(old: &Profile, new: &Profile) -> Vec<Packet> {
    diff_for(old, new, MouseModel::X6)
}

pub fn diff_for(old: &Profile, new: &Profile, model: MouseModel) -> Vec<Packet> {
    let mut v = Vec::new();
    if dpi_for(old, model).bytes != dpi_for(new, model).bytes {
        v.push(dpi_for(new, model));
    }
    if lighting(old).bytes != lighting(new).bytes {
        v.push(lighting(new));
    }
    if old.polling != new.polling {
        v.push(polling(new));
    }
    if key_map(old).bytes != key_map(new).bytes {
        v.push(key_map(new));
    }
    for m in macros(new) {
        let Section::Macro(slot) = m.section else { continue };
        if old.buttons.get(slot as usize) != new.buttons.get(slot as usize) {
            v.push(m);
        }
    }
    v
}

// ------------------------------------------------------------------ read-back (experimental)

/// SET_FEATURE that asks the device to prepare report `report_id` for a
/// following GET_FEATURE (community-documented handshake; not used by the
/// official app). `param` is the profile (1) or the macro id; 0 for 0x0C.
pub fn read_request(report_id: u8, param: u8) -> Vec<u8> {
    let len = match report_id {
        0x04 => 0x38,
        0x05 => 0x0F,
        0x06 => 0x09,
        0x08 => 0x3B,
        0x09 => 0x83,
        0x0C => 0x0A,
        _ => descriptor_len(report_id).unwrap_or(8) as u8,
    };
    vec![READ_REQUEST_ID, report_id, len, 0, param, 0, 0, 0]
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    #[error("report 0x{0:02x}: wrong id or too short")]
    Shape(u8),
    #[error("report 0x{0:02x}: checksum mismatch")]
    Checksum(u8),
}

pub fn decode_dpi(b: &[u8], p: &mut Profile) -> Result<(), DecodeError> {
    decode_dpi_for(b, p, MouseModel::X6)
}

pub fn decode_dpi_for(b: &[u8], p: &mut Profile, model: MouseModel) -> Result<(), DecodeError> {
    if b.len() < 52 || b[0] != 0x04 {
        return Err(DecodeError::Shape(0x04));
    }
    if !checksum_ok(b, 3..50, 50) {
        return Err(DecodeError::Checksum(0x04));
    }
    match model.dpi_encoding() {
        DpiEncoding::Linear26k => {
            p.sensor.lift_off = (b[3] >> 4).min(1);
            p.sensor.angle_snap = b[3] & 1 != 0;
            p.sensor.ripple_control = b[4] & 1 != 0;
            p.sensor.motion_sync = b[7] & 1 != 0;
            for (i, st) in p.dpi.stages.iter_mut().enumerate() {
                st.enabled = b[5] & (1 << i) != 0;
                let w = b[8 + i] as u16 | (b[16 + i] as u16) << 8;
                st.dpi = ((w + 1) * crate::profile::DPI_STEP).clamp(crate::profile::DPI_MIN, crate::profile::DPI_MAX);
                st.color = Rgb::new(b[25 + 3 * i], b[26 + 3 * i], b[27 + 3 * i]);
            }
        }
        DpiEncoding::Split40k => {
            p.sensor.lift_off = (b[3] >> 4).min(1);
            p.sensor.ripple_control = b[3] & 1 != 0;
            p.sensor.angle_snap = (b[4] >> 4) & 1 != 0;
            p.sensor.motion_sync = b[4] & 1 != 0;
            for (i, st) in p.dpi.stages.iter_mut().enumerate() {
                st.enabled = b[5] & (1 << i) != 0;
                let w = b[8 + i] as u16 | (b[16 + i] as u16) << 8;
                let over = b[6] & (1 << i) != 0;
                let raw = if over { (w + 1) * 100 } else { (w + 1) * 50 };
                st.dpi = raw.clamp(50, 40_000);
                st.color = Rgb::new(b[25 + 3 * i], b[26 + 3 * i], b[27 + 3 * i]);
            }
        }
        DpiEncoding::Paw3311 { max_dpi } => {
            p.sensor.angle_snap = b[3] & 1 != 0;
            p.sensor.ripple_control = b[4] & 1 != 0;
            for (i, st) in p.dpi.stages.iter_mut().enumerate() {
                st.enabled = b[5] & (1 << i) != 0;
                let over = b[6] & (1 << i) != 0;
                st.dpi = paw3311_decode_stage(b[8 + i], b[16 + i], over, max_dpi);
                st.color = Rgb::new(b[25 + 3 * i], b[26 + 3 * i], b[27 + 3 * i]);
            }
        }
    }
    p.dpi.current = b[24].saturating_sub(1).min(7);
    Ok(())
}

/// Apply a lighting report (0x05) read from the device onto `p`.
pub fn decode_lighting(b: &[u8], p: &mut Profile) -> Result<(), DecodeError> {
    if b.len() < 13 || b[0] != 0x05 {
        return Err(DecodeError::Shape(0x05));
    }
    if !checksum_ok(b, 3..11, 11) {
        return Err(DecodeError::Checksum(0x05));
    }
    let l = &mut p.lighting;
    l.mode = (b[3] >> 4).min(11);
    l.speed = 9u8.saturating_sub(b[4] & 0x0F).clamp(1, 8);
    if l.mode == 1 || l.mode == 9 {
        l.brightness = (b[5] & 0x0F).clamp(1, 8);
    }
    l.color = Rgb::new(b[6], b[7], b[8]);
    p.power.deep_sleep_minutes = ((b[4] & 0xF0) | (b[5] >> 4)).clamp(1, 60);
    p.power.sleep_half_minutes = b[9].clamp(1, 60);
    p.sensor.debounce = b[10].clamp(2, 25);
    Ok(())
}

pub fn decode_polling(b: &[u8], p: &mut Profile) -> Result<(), DecodeError> {
    if b.len() < 5 || b[0] != 0x06 || b[3] != !b[4] {
        return Err(DecodeError::Shape(0x06));
    }
    p.polling = PollingRate::from_interval_ms(b[3] as u16).ok_or(DecodeError::Shape(0x06))?;
    Ok(())
}

pub fn decode_key_map(b: &[u8], p: &mut Profile) -> Result<(), DecodeError> {
    if b.len() < 59 || b[0] != 0x08 {
        return Err(DecodeError::Shape(0x08));
    }
    if !checksum_ok(b, 3..0x39, 0x39) {
        return Err(DecodeError::Checksum(0x08));
    }
    for (slot, btn) in p.buttons.iter_mut().enumerate().take(crate::BUTTON_SLOTS) {
        let o = 3 + 3 * slot;
        let fw = [b[o], b[o + 1], b[o + 2]];
        btn.action = ButtonAction::from_firmware(fw);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{MacroEvent, Profile};

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn default_dpi_packet_matches_hardware_capture() {
        // Factory 0x04 payload captured from the official app by
        // blak0p/attack-shark-linux (docs/protocol-captures.md).
        let captured = "04380100003f00010f171f3f6f070000000000000002000002ff000000ff000000ffffff0000ffffff00ffff4000ffffff010e72";
        let p = Profile::default();
        let w: String = wire_bytes(&dpi(&p).bytes).iter().map(|x| format!("{x:02x}")).collect();
        assert_eq!(w, captured);
    }

    #[test]
    fn default_lighting_packet_matches_hardware_capture() {
        // Same source: reset template "050f015003a800ff00010401ff".
        let w = wire_bytes(&lighting(&Profile::default()).bytes);
        assert_eq!(hex(&w), "05 0f 01 50 03 a8 00 ff 00 01 04 01 ff");
    }

    #[test]
    fn polling_packet() {
        assert_eq!(hex(&polling(&Profile::default()).bytes), "06 09 01 01 fe 00 00 00 00");
    }

    #[test]
    fn profile_select_packet() {
        assert_eq!(hex(&wire_bytes(&profile_select().bytes)), "0c 0a 01 fe 01 fe");
    }

    #[test]
    fn wire_sizes_keep_all_payload() {
        let p = Profile::default();
        for pkt in full_profile(&p, true) {
            let w = wire_bytes(&pkt.bytes);
            assert!(pkt.bytes[w.len().min(pkt.bytes.len())..].iter().all(|&b| b == 0), "{:?}", pkt.section);
        }
    }

    #[test]
    fn default_keymap() {
        let b = key_map(&Profile::default()).bytes;
        assert_eq!(b.len(), 59);
        assert_eq!(&b[3..12], &[0x02, 0, 0, 0x03, 0, 0, 0x04, 0, 0]);
    }

    #[test]
    fn lift_off_goes_to_high_nibble() {
        let mut p = Profile::default();
        p.sensor.lift_off = 1;
        p.sensor.angle_snap = true;
        let b = dpi(&p).bytes;
        assert_eq!(b[3], 0x11);
        assert_eq!(b[6], 0x01);
    }

    #[test]
    fn decoders_roundtrip() {
        let mut p = Profile::default();
        p.dpi.stages[2].dpi = 4550;
        p.dpi.current = 4;
        p.lighting.mode = 1;
        p.lighting.brightness = 3;
        p.lighting.speed = 5;
        p.power.deep_sleep_minutes = 37;
        p.power.sleep_half_minutes = 9;
        p.sensor.debounce = 11;
        p.polling = PollingRate::Hz500;
        p.buttons[3].action = ButtonAction::Shortcut { modifiers: 1, key: 0x07 };
        p.buttons[4].action = ButtonAction::Function { id: 0x45 };

        let mut q = Profile::default();
        decode_dpi(&wire_bytes(&dpi(&p).bytes), &mut q).unwrap();
        decode_lighting(&wire_bytes(&lighting(&p).bytes), &mut q).unwrap();
        decode_polling(&polling(&p).bytes, &mut q).unwrap();
        decode_key_map(&key_map(&p).bytes, &mut q).unwrap();
        assert_eq!(q.dpi, p.dpi);
        assert_eq!(q.lighting, p.lighting);
        assert_eq!(q.power, p.power);
        assert_eq!(q.sensor, p.sensor);
        assert_eq!(q.polling, p.polling);
        assert_eq!(q.buttons[3].action, p.buttons[3].action);
        assert_eq!(q.buttons[4].action, p.buttons[4].action);
    }

    #[test]
    fn macro_encoding_and_chunks() {
        let m = Macro {
            name: "t".into(),
            loops: 1,
            repeat_mode: 0,
            kind: 2,
            events: vec![
                MacroEvent { code: 0x04, down: true, delay_ms: 50 },
                MacroEvent { code: 0x04, down: false, delay_ms: 1500 },
            ],
        };
        let r = macro_report(2, &m);
        assert_eq!(r.bytes.len(), 131);
        assert_eq!(r.bytes[2], 3);
        assert_eq!(r.bytes[3], 2);
        assert_eq!(r.bytes[28], 3); // 2 events + 1 long-delay entry
        assert_eq!(&r.bytes[29..31], &[5 | 0x01, 0x04]);
        // 1500 = 7*200 + 100 -> event with 100ms, then (7, 0x03)
        assert_eq!(&r.bytes[31..35], &[10 | 0x81, 0x04, 7, 0x03]);
        let c = macro_chunks(&r, true);
        assert_eq!(c.len(), 3);
        assert_eq!(&c[0][..4], &[0x09, 0x40, 3, 0]);
        assert_eq!(c[2][1], 0x0C);
        assert_eq!(c[0][4..], r.bytes[3..63]);
    }

    #[test]
    fn read_request_shape() {
        assert_eq!(read_request(0x04, 1), vec![0xA0, 0x04, 0x38, 0, 1, 0, 0, 0]);
    }

    #[test]
    fn x1_dpi_split_40k_roundtrip() {
        let mut p = MouseModel::X1.default_profile();
        p.dpi.stages[0].dpi = 800;
        p.dpi.stages[1].dpi = 26_000;
        p.dpi.stages[2].dpi = 26_100;
        p.dpi.stages[3].dpi = 40_000;
        p.sensor.lift_off = 1;
        p.sensor.ripple_control = true;
        p.sensor.angle_snap = true;
        p.sensor.motion_sync = true;

        let pkt = dpi_for(&p, MouseModel::X1);
        assert_eq!(pkt.bytes[3], 0x11);
        assert_eq!(pkt.bytes[4], 0x11);
        assert_eq!(pkt.bytes[6], 0b0000_1100);
        assert_eq!(pkt.bytes[7], 0x00);
        assert_eq!(pkt.bytes[49], 0x02);
        assert_eq!(pkt.bytes[8] as u16 | ((pkt.bytes[16] as u16) << 8), 15);
        assert_eq!(pkt.bytes[9] as u16 | ((pkt.bytes[17] as u16) << 8), 519);
        assert_eq!(pkt.bytes[10] as u16 | ((pkt.bytes[18] as u16) << 8), 260);
        assert_eq!(pkt.bytes[11] as u16 | ((pkt.bytes[19] as u16) << 8), 399);

        let mut q = MouseModel::X1.default_profile();
        decode_dpi_for(&wire_bytes(&pkt.bytes), &mut q, MouseModel::X1).unwrap();
        assert_eq!(q.dpi.stages[0].dpi, 800);
        assert_eq!(q.dpi.stages[1].dpi, 26_000);
        assert_eq!(q.dpi.stages[2].dpi, 26_100);
        assert_eq!(q.dpi.stages[3].dpi, 40_000);
        assert_eq!(q.sensor.lift_off, 1);
        assert!(q.sensor.ripple_control);
        assert!(q.sensor.angle_snap);
        assert!(q.sensor.motion_sync);
    }

    #[test]
    fn x11_paw3311_dpi_roundtrip() {
        let mut p = MouseModel::X11.default_profile();
        p.dpi.stages[0].dpi = 800;
        p.dpi.stages[1].dpi = 10_000;
        p.dpi.stages[2].dpi = 11_000;
        p.dpi.stages[3].dpi = 15_000;
        p.dpi.stages[4].dpi = 22_000;
        p.sensor.angle_snap = true;
        p.sensor.ripple_control = true;

        let pkt = dpi_for(&p, MouseModel::X11);
        assert_eq!(pkt.bytes[3], 1);
        assert_eq!(pkt.bytes[4], 1);
        assert_eq!(pkt.bytes[6], 0b0011_1000);
        assert_eq!(pkt.bytes[7], 0b0011_1000);
        assert_eq!(pkt.bytes[49], 0x02);
        assert_eq!(pkt.bytes[8], 18);
        assert_eq!(pkt.bytes[16], 0);
        assert_eq!(pkt.bytes[10], 129);
        assert_eq!(pkt.bytes[18], 1);

        let mut q = MouseModel::X11.default_profile();
        decode_dpi_for(&wire_bytes(&pkt.bytes), &mut q, MouseModel::X11).unwrap();
        assert_eq!(q.dpi.stages[0].dpi, 800);
        assert_eq!(q.dpi.stages[1].dpi, 10_000);
        assert_eq!(q.dpi.stages[2].dpi, 11_000);
        assert_eq!(q.dpi.stages[3].dpi, 15_000);
        assert_eq!(q.dpi.stages[4].dpi, 22_000);
        assert!(q.sensor.angle_snap);
        assert!(q.sensor.ripple_control);
    }

    #[test]
    fn model_identification_matches_observed_ids() {
        assert_eq!(MouseModel::from_wired_pid(0xFA55), Some(MouseModel::X11));
        assert_eq!(MouseModel::from_wired_pid(0x2111), Some(MouseModel::X1));
        assert_eq!(MouseModel::from_wired_pid(0x211D), Some(MouseModel::X11Pro));
        assert_eq!(MouseModel::from_wired_pid(0x2125), Some(MouseModel::X11Se));
        assert_eq!(MouseModel::from_wired_pid(0xFA61), Some(MouseModel::X6));
        assert_eq!(MouseModel::from_wired_pid(0x2055), Some(MouseModel::X6));
        assert_eq!(MouseModel::from_device_id(0x55), Some(MouseModel::X11));
        assert_eq!(MouseModel::from_device_id(0xB1), Some(MouseModel::X1));
        assert_eq!(MouseModel::from_device_id(0xBE), Some(MouseModel::X11Pro));
        assert_eq!(MouseModel::from_device_id(0x07), Some(MouseModel::X11Se));
        assert_eq!(MouseModel::from_device_id(0x85), Some(MouseModel::X6));
        assert_eq!(MouseModel::from_device_id(0x10), Some(MouseModel::X6));
    }
}
