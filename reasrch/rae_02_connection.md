# RAE 02 - Connection, VID/PID, and Device Identification

## Evidence Basis

- Binary: `AttackShark.exe` (SHA-256 `e0d78c3aae2883fb3bd0e3e464d020a1f5d036b5ae9126f7c631bdefd3879daa`), disassembled via GNU objdump (`ev_8c558f700c4835cbb61fe272570ff71eeb45b01a9d2f6acf99296ba3d1975910`).
- `hiddriver_1.dll`..`hiddriver_18.dll`: identical copies of `hiddriver.dll` (SHA-256 `f9efbf0630218b3e13e894b132d77ceb16113acef1bc841e25af8ce57eac39f4`), matching the X6 driver byte-for-byte.

## Observed VID/PID and Event Device IDs

Every model class stores its wired VID/PID at `this+0x60`/`this+0x64` and its 2.4 GHz receiver VID/PID at `this+0x68`/`this+0x6c`. The `device_id` byte in Input Report `0x03` (`03 <device_id> <event> <p1> <p2>`) matches the low byte of the model's BLE PID.

| Model | Class | Constructor VA | Wired VID:PID | 2.4G Receiver VID:PID | BLE VID:PID | Event `device_id` (Event Handler VA) |
|---|---|---|---|---|---|---|
| **X6** (rev2 / unified) | `MS_1` | `0x40d8b1` | `1D57:2055` (+ legacy `1D57:FA61`) | `1D57:FA60` | `045E:0085` (+ legacy `045E:0040`) | `0x85` (`0x484bd9`), legacy `0x10` |
| **X11** | `MS_4` | `0x40de6c` | `1D57:FA55` | `1D57:FA60` | `045E:0055` | `0x55` (`0x4a1699`) |
| **X1** | `MS_6` | `0x40e209` | `1D57:2111` | `1D57:FA60` | `045E:00B1` | `0xB1` (`0x4b61f9`) |
| **X11PRO** | `MS_7` | `0x4bce5a` | `1D57:211D` | `1D57:FA60` | `045E:00BE` | `0xBE` (`0x4c0fd9`) |
| **X11SE** | `MS_10` | `0x41cde7` | `1D57:2125` | `1D57:FA60` | `045E:0007` | `0x07` (`0x421e19`) |

## Transport Summary

1. **USB Wired & 2.4 GHz Receiver (`1D57:FA60`)**:
   - Uses `hiddriver_*.dll` with Usage Page `0x000A` / Usage `0x0000` (monitor input report `0x03`) and Usage Page `0x000B` / Usage `0x0000` (feature reports).
   - Confirmed at `0x413158..0x4132a5`: `hid_enumerate(0x1D57, 0xFA60)` filters `usage_page == 0x0B && usage == 0x00` and `usage_page == 0x0A && usage == 0x00`.
2. **Bluetooth LE**:
   - Uses `VID&02045E` with model-specific `PID&XXXX` strings (and GATT `0xFEE3` write / `0xFEE4` notify).
3. **Input Report `0x03` Event Codes**:
   - Observed identical event dispatch in `MS_1` (`0x484be7`), `MS_4` (`0x4a16a7`), `MS_6` (`0x4b6207`), `MS_7` (`0x4c0fe7`), `MS_10` (`0x421e27`):
     - `0x10` (DPI change), `0x40` (battery heartbeat), `0x50` (SET_FEATURE ACK), `0x60` (battery level), `0x70` (light mode), `0x80` (profile).
4. **Note on `1D57:FA65`**:
   - Observed at `0x415198` and `0x415f58` using Usage Pages `0xFF00` / `0xFF01` (4K receiver used by `hiddriver_4k_1.dll`, not used by X11, X1, X11PRO, X11SE, or X6).
