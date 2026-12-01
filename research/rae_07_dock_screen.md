# RAE 07: Ajazz AJ159 APEX Charging Dock TFT LCD Screen Protocol

## 1. Source Artifact
- Extracted Electron renderer bundle from `AJ159_APEX_PAW3950_Win_driver.zip` (`resources/app/dist/static/js/main_ace02afb.js`).
- Device entries in bundle:
  - `dangle_3950b` (`id: 2350`, `displayName: "APEX"`, `type: "dangle"`, `company: "AJAZZMOUSE"`)
  - `common_dangle` (`id: 1759`, `id: 1770`, `displayName: "APEX"`, `type: "dangle"`, `company: "AJAZZMOUSE"`)
- Handler class: `qpa` (Royuan PAN1080 dongle/dock subclass).

## 2. USB HID Endpoint
The charging dock screen exposes a dedicated HID interface separate from the mouse wireless/wired interface:

| Interface | VID | PID | Usage Page | Usage | Report Size |
|---|---|---|---|---|---|
| AJ159 APEX Mouse (8K Wireless) | `0x3151` | `0x5008` | `0xFFFF` | `0x0002` | 65 bytes (Report ID `0x00` + 64 bytes) |
| AJ159 APEX Mouse (Wired) | `0x3151` | `0x4026` | `0xFFFF` | `0x0002` | 65 bytes (Report ID `0x00` + 64 bytes) |
| **AJ159 APEX Dock Screen** | **`0x3151`** | **`0x5007`** | **`0xFFFF`** | **`0x0002`** | **65 bytes (Report ID `0x00` + 64 bytes)** |

All feature reports use the Royuan `BIT7` checksum:
```
buf[7] = (255 - (sum(buf[0..7]) & 0xFF)) & 0xFF
```

## 3. Display Hardware Parameters (`otherSetting.LED`)
- Resolution: `128 x 128` pixels (`kbW: 128`, `kbH: 128`)
- Color depth: `16`-bit RGB565 (`isRgb: "16"`)
- Picture slots (`layer`): 5 slots (`0..4`, labeled `1..5` in the vendor UI)
- Clock sync supported: `date: true`

## 4. Pixel Buffer Encoding (`kan` + `Zm`)
Given an RGBA image cropped/resized to `128 x 128` (or a sub-rectangle `[left, top, right, bottom)`):
1. Convert each pixel `(R, G, B)` to 16-bit RGB565:
   ```
   rgb565 = ((R >> 3) << 11) | ((G >> 2) << 5) | (B >> 3)
   ```
2. Traverse pixels in **column-major** order (`x` outer loop `0..width`, `y` inner loop `0..height`).
3. Serialize each `u16` pixel in **big-endian** byte order (`[hi, lo]`).
4. Full `128 x 128` frame size = `32,768` bytes (`586` chunks of 56 bytes).

## 5. HID Feature Report Commands

### 5.1 Sync Clock & Date (`FEA_CMD_SET_OLEDCLOCK = 0x28`)
Single 64-byte feature report:

| Byte | Value |
|---|---|
| `0` | `0x28` (40) |
| `1..6` | `0x00` |
| `7` | `BIT7` checksum (`0xD7`) |
| `8` | `(year >> 8) & 0xFF` |
| `9` | `year & 0xFF` |
| `10` | `month` (`1..12`) |
| `11` | `day` (`1..31`) |
| `12` | `hour` (`0..23`) |
| `13` | `minute` (`0..59`) |
| `14` | `second` (`0..59`) |
| `15..63` | `0x00` |

### 5.2 Image Upload Handshake (`FEA_CMD_GETTFTLCDDATA = 0xA5`)
Sent before streaming image chunks to announce slot, frame count, total byte length, and bounding rectangle:

| Byte | Value |
|---|---|
| `0` | `0xA5` (165) |
| `1` | `slot` (`0..4` for static image) |
| `2` | `frame_count` (`1` for static image) |
| `3` | `frame_delay` (`0` for static image) |
| `4..5` | `total_len & 0xFFFF` (`u16 LE`) |
| `6` | `0x00` |
| `7` | `BIT7` checksum |
| `8..11` | `left & 0xFF`, `top & 0xFF`, `right & 0xFF`, `bottom & 0xFF` |
| `12..15` | `left >> 8`, `top >> 8`, `right >> 8`, `bottom >> 8` |
| `16..17` | `(total_len >> 16) & 0xFFFF` (`u16 LE`) |
| `18..63` | `0x00` |

After sending, read a 64-byte feature report (`readRawFeatureCmd`, retrying up to 10 times with 100 ms intervals) until `resp[1] == 1` (dock ready). Then pause 100 ms before streaming chunks.

### 5.3 Image Data Chunks (`FEA_CMD_SETTFTLCDDATA = 0x25`)
Stream the encoded RGB565 byte buffer in 56-byte chunks (`chunk_idx = 0..ceil(len / 56)`), pacing 3 ms between feature reports:

| Byte | Value |
|---|---|
| `0` | `0x25` (37) |
| `1` | `slot` (`0..4`) |
| `2` | `frame_count` (`1`) |
| `3` | `frame_delay` (`0`) |
| `4..5` | `chunk_idx` (`u16 LE`) |
| `6` | `chunk_len` (`1..56`) |
| `7` | `BIT7` checksum |
| `8..63` | `chunk_bytes[0..chunk_len]`, zero-padded to 56 bytes |

### 5.4 Flash Erase (`FEA_CMD_SET_FLASHCHIPERASSE = 0x2C`)
Optional reset/erase of dock flash:
- Send `buf[0] = 0x2C`, `buf[7] = 0xD3`, rest `0x00`.
- Read feature report; dock acknowledges with `resp[0] == 0x2C` and `resp[1..5] == [0xAA, 0xAA, 0x55, 0x55]`.
