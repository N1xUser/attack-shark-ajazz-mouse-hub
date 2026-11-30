# RAE 03 - DPI, Lighting, Polling, Buttons, and Macro Protocol

## Evidence Basis

- Binary: `AttackShark.exe` (SHA-256 `e0d78c3aae2883fb3bd0e3e464d020a1f5d036b5ae9126f7c631bdefd3879daa`), disassembled via GNU objdump (`ev_8c558f700c4835cbb61fe272570ff71eeb45b01a9d2f6acf99296ba3d1975910`).
- UI XML resources inside `chunk_0012ce00.bin` (`MS/MS_1`, `MS/MS_4`, `MS/MS_6`, `MS/MS_7`, `MS/MS_10`).

## Report `0x04` (DPI and Sensor Settings, 56 logical / 52 wire bytes)

Three distinct encoding families were observed:

### 1. X6 (`MS_1`, builder at `0x4859d0`) - Linear PAW3395
- Range: 50..26,000 DPI, step 50 (slider `1..520`).
- Byte 3: `(lift_off << 4) | angle_snap` (official writes `angle_snap`)
- Byte 4: `ripple_control`
- Byte 5: enabled stage bitmask
- Byte 6: `angle_snap`
- Byte 7: `motion_sync`
- Bytes 8..15: `(dpi / 50 - 1) & 0xFF`
- Bytes 16..23: `(dpi / 50 - 1) >> 8`
- Byte 24: `current + 1`
- Bytes 25..48: RGB x 8
- Byte 49: `0x01`
- Bytes 50..51: big-endian 16-bit sum of `bytes[3..50)`

### 2. X1 (`MS_6`, builder at `0x4b6dc0`, display math at `0x4b343c`) - High-DPI Split (up to 40,000 DPI)
- Range: slider `1..660`:
  - `1..520`: `dpi = slider * 50` (50..26,000 DPI, step 50)
  - `521..660`: `dpi = (slider - 260) * 100` (26,100..40,000 DPI, step 100)
- Byte 3: `(lift_off << 4) | ripple_control` (`[ecx+0x8b4] << 4 | [ecx+0x940]`)
- Byte 4: `(angle_snap << 4) | motion_sync` (`[ecx+0x944] << 4 | [ecx+0x948]`)
- Byte 5: enabled stage bitmask
- Byte 6: `over_26k_mask` (bit `i` = 1 when `dpi_i > 26000`)
- Byte 7: `0x00`
- Bytes 8..15 / 16..23:
  - When `dpi <= 26000`: `w = dpi / 50 - 1`
  - When `dpi > 26000`: `w = dpi / 100 - 1`
  - Low byte in `8 + i`, high byte in `16 + i`.
- Byte 24: `current + 1`
- Bytes 25..48: RGB x 8
- Byte 49: `0x02` (`0x4b7105`)
- Bytes 50..51: big-endian 16-bit sum of `bytes[3..50)`

### 3. X11 (`MS_4`, `0x4a2050`), X11PRO (`MS_7`, `0x4c2a60`), X11SE (`MS_10`, `0x422df0`) - PAW3311 Lookup Table
- Slider-to-DPI display (`0x49e8cc`):
  - `1..200`: `dpi = slider * 50` (50..10,000 DPI, step 50)
  - `201..320` (X11 max = 22,000 DPI) or `201..340` (X11PRO / X11SE max = 24,000 DPI): `dpi = (slider - 100) * 100` (10,100..22,000 / 24,000 DPI, step 100)
- Byte 3: `angle_snap`
- Byte 4: `ripple_control`
- Byte 5: enabled stage bitmask
- Byte 6 & Byte 7: `over_12k_mask` (bit `i` = 1 when `slider_i > 220`, i.e., `dpi_i > 12,000`)
- Bytes 8..15 (low) and 16..23 (high):
  - `slider <= 220`: `low = T1[slider - 1]`, `high = 1 if 201 <= slider <= 220 else 0`
  - `221 <= slider <= 300`: `low = T2[slider - 221]`, `high = 0`
  - `slider > 300`: `low = T3[(slider - 300) / 2]`, `high = 1`
  - Tables `T1` (220 entries, VA `0x4ec024+4`), `T2` (80 entries, VA `0x4ebe94+221*4`), `T3` (21 entries, VA `0x4ec344`) are identical across `MS_4`, `MS_7`, and `MS_10`.
- Byte 24: `current + 1`
- Bytes 25..48: RGB x 8
- Byte 49: `0x02` (`0x4a2378`)
- Bytes 50..51: big-endian 16-bit sum of `bytes[3..50)`

## Reports `0x05`, `0x06`, `0x08`, `0x09`, `0x0C`

- `0x05` (Lighting, sleep, debounce): identical across X6 (`0x4857ef`), X11 (`0x4a1e6f`), X1 (`0x4b6bdf`), X11PRO (`0x4c2810`), X11SE (`0x422bd0`).
- `0x06` (Polling rate): identical (`06 09 01 v ~v 00 00 00 00`) across X6, X11, X1, X11SE; X11PRO packs `(mode << 4) | v` where `mode = 0` for standard 125-1000 Hz.
- `0x08` (18-slot button map) and `0x09` (131-byte macro / 3x64 USB chunks): identical format across all models.
- `0x0C` (Profile select `0c 0a 01 fe 01 fe`): identical across all models.

## Physical Button Layouts (Observed in UI XML)

- **X6 (`MS_1`)**: 7 buttons (slots 0, 1, 2, 6, 7, 4, 5)
- **X11 (`MS_4`) / X11SE (`MS_10`)**: 5 buttons (slots 0, 1, 2, 6, 7 - Left, Right, Wheel, Forward, Back)
- **X1 (`MS_6`)**: 6 buttons (slots 0, 1, 2, 3, 4, 5 or 0, 1, 2, 6, 7, 3)
- **X11PRO (`MS_7`)**: 5 buttons (slots 0, 1, 2, 4, 5 or 6, 7)
