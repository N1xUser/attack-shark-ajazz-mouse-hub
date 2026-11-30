# RAE 06 - Ajazz AJ159 Series Protocol Specification

## 1. Royuan PAN1080 Protocol (`0x3151`) - AJ159 PRO & AJ159 APEX

Observed directly in Electron renderer bundle `resources/app/dist/static/js/main_ace02afb.js` (offsets `7357762`, `13469978`, `13472653`, `13476593`) and `iot_driver.exe` (offsets `0x4d7649`, `0x4d7ca3`, `ev_15fb496023095f3b3768496064d195afa8c3f3a02f59611be793919cb0daa55a`).

### USB / HID Identification
- Vendor ID: `0x3151` (`12625`)
- Wired PID: `0x4026` (`16422`)
- 2.4 GHz 8K Receiver / Dock PID: `0x5008` (`20488`, `dongle_common = true`)
- HID Interface: `usage_page = 0xFFFF`, `usage = 0x0002`, `interface_number = 2`
- Feature Report Length: 65 bytes (`[0x00, buf[0..64]]`)

### Checksum (`CheckSumType.BIT7`)
- `buf[7] = 255 - ((buf[0] + buf[1] + buf[2] + buf[3] + buf[4] + buf[5] + buf[6]) & 0xFF)`

### Polling Rate Codes (`_RateToNum` at `13469978`)

| Polling Rate | Wire Code |
|---|---|
| 125 Hz | `0x08` (8) |
| 250 Hz | `0x04` (4) |
| 500 Hz | `0x02` (2) |
| 1000 Hz | `0x01` (1) |
| 2000 Hz | `0x84` (132) |
| 4000 Hz | `0x82` (130) |
| 8000 Hz | `0x81` (129) |

### Command `0x54` (`FEA_CMD_MOUSE_SET_OPTIONPARAM1`) - DPI & Colors
- `buf[0] = 0x54`
- `buf[1] = 0x00` (profile index)
- `buf[2] = current_stage` (0-based)
- `buf[3] = enabled_stage_count` (1..8)
- `buf[7] = bit7_checksum(buf[0..7])`
- `buf[8 + 2*i .. 8 + 2*i + 2]`: `dpi[i]` as `u16 LE`
  - **AJ159 PRO**: 50..32,000 DPI (step 50)
  - **AJ159 APEX**: 50..42,000 DPI (step 50)
- `buf[40 + 3*i .. 40 + 3*i + 3]`: RGB color (`r, g, b`) for stage `i`

### Command `0x53` (`FEA_CMD_MOUSE_SET_OPTIONPARAM0`) - Sensor, Polling, Sleep, Debounce, Light
- `buf[0] = 0x53`, `buf[7] = bit7_checksum(buf[0..7])`
- `buf[8] = 0x00` (profile)
- `buf[9] = rate_code`
- `buf[10] = debounce` (ms, 2..20)
- `buf[12..14]`: flags `u16 LE` (`bit0 = lightOff`, `bit1 = wheelLightOff`, `bit2 = smooth / motion_sync`, `bit3 = ledSelect`, `bit4 = powerSaveMode`)
- `buf[14] = 1`, `buf[15] = 10`, `buf[16] = 10`
- `buf[24..32]`: lighting block (`mode, speed, brightness, option, r, g, b, 0`)
- `buf[40..48]`: sleep timers in seconds `u16 LE` (`time_bt, deep_bt, time_24, deep_24`)
- `buf[50] = 100` (`xSensitivity`), `buf[51] = 100` (`ySensitivity`)
- `buf[52] = lift_off` (`0 = 1 mm`, `1 = 2 mm`)
- `buf[53] = angle_snap` (`0/1`)

### Command `0x04` (`FEA_CMD_SET_REPORT`) - Polling Rate
- `buf[0] = 0x04`, `buf[1] = 0x00`, `buf[2] = rate_code`, `buf[7] = bit7_checksum(buf[0..7])`

## 2. CompX Protocol (`0x248A` / `0x249A`) - AJ159 & AJ159P

Observed in `AJAZZ Driver (X)` `config.xml` (chunk offset `0x1c8400`) and `mouse_aj159.xml` / `mouse_aj159p mc.xml`:
- Vendor IDs: `0x248A` (wired & 2.4G), `0x249A` (2.4G)
- Wired PIDs: `0x5C2E`, `0x5D2E`, `0x5E2E`, `0x5B2E`
- 2.4 GHz PIDs: `0x5C2F`, `0x5B2F`
- HID Interface: `MI_02` (interface 2), 64-byte reports (`Report ID 0x05`)
- DPI: 6 stages (50..26,000 DPI, step 50), polling rates 125..1000 Hz, 6 physical buttons (Left, Right, Wheel, Forward, Back, DPI).
