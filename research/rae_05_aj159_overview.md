# RAE 05 - Ajazz AJ159 Series Overview and Driver Families

## Targets Analyzed

| Archive | Size | SHA-256 / Contents |
|---|---|---|
| `reaserch/AJ159_AJ159P_Dual_modes_PAW3395_Win_Mouse_Driver.zip` | 6,020,626 bytes | `1cf903d533659963c187c66e28996150c47f749e1830f8216ed59f4642126123` (`ev_c83c9960076506a8809938b13f3d2e433c267dc75a7502f0c9f6794eb529187a`); contains `AJAZZ Driver (X)-V1.0.5.3.exe` (Inno Setup LZMA1) |
| `reaserch/AJ159_PRO_PAW3395_Win_driver.zip` | 157,121,005 bytes | Contains `AJAZZ Driver (R) setup 2.1.94` (NSIS + 7z Electron app) and `iot_driver.exe` (`ev_15fb496023095f3b3768496064d195afa8c3f3a02f59611be793919cb0daa55a`) |
| `reaserch/AJ159_APEX_PAW3950_Win_driver.zip` | 157,121,017 bytes | Same `AJAZZ Driver (R) setup 2.1.94` and `iot_driver.exe` as AJ159 PRO |

## Two Distinct Hardware/Protocol Families

### 1. Driver (X) - CompX (`0x248A` / `0x249A`): AJ159 & AJ159P
Observed in `config.xml` (chunk offset `0x1c8400`):
- **AJ159 (`dev_id="M620"`)**, **AJ159 MC (`M630`)**, **AJ159P MC (`N620`)**
- Wired USB VID:PID: `248A:5C2E`, `248A:5D2E`, `248A:5E2E`, `248A:5B2E` (`MI_02`)
- 2.4 GHz Receiver VID:PID: `248A:5C2F`, `249A:5C2F`, `248A:5B2F` (`MI_02`)
- DPI: 6 stages (default 400 / 800 / 1200 / 1600 / 2400 / 3200), polling up to 1000 Hz.

### 2. Driver (R) - Royuan/Rongyuan PAN1080 (`0x3151`): AJ159 PRO & AJ159 APEX
Observed in Electron bundle `resources/app/dist/static/js/main_ace02afb.js`:
- **AJ159 PRO** (`mouse_pan1080_g62_meetion3395_1k_8k`, PAW3395, 1K/8K):
  - Wired USB: `3151:4026` (`vid=12625, pid=16422`, `id=1754`)
  - 2.4 GHz 8K Receiver: `3151:5008` (`vid=12625, pid=20488`, `id=-2147485402`)
- **AJ159 APEX** (`mouse_pan1080_g62_screen_1k_8k` & `mouse_pan1080_g62b_screen_1k_8k_3950`, PAW3950, 1K/8K + dock screen):
  - Wired USB: `3151:4026` (`vid=12625, pid=16422`, `id=1755` / `2349`)
  - 2.4 GHz 8K Dock Receiver: `3151:5008` (`vid=12625, pid=20488`, `id=-2147485403` / `-2147485997`)
- HID Interface: `usagePage = 0xFFFF` (`65535`), `usage = 0x0002` (`2`), `featureReportByteLength = 65`.
