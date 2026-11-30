# RAE 01 - Overview and Installer Structure

## Targets Analyzed

| File | Size | SHA-256 | Notes |
|---|---|---|---|
| `reaserch/ATTACK SHARK X1 SOFT.exe` | 7,618,008 bytes | `b54043ca726adf5d4aed061283472845efded61a3aef0fca8e7d983a05f3af66` | Byte-for-byte identical to X11 installer |
| `reaserch/ATTACK SHARK X11 SOFT.exe` | 7,618,008 bytes | `b54043ca726adf5d4aed061283472845efded61a3aef0fca8e7d983a05f3af66` | Inno Setup 6.1.0 (u), zlib payload |
| `reaserch/WebDriverSetup.exe` | 4,858,976 bytes | `ec2e171e593f6219af1fca7bc8101bf6967347c0d34855d7bee69acaf6d3c4da` | Inno Setup 6.1.0 (u), WebDriver bridge |

## REA Evidence

- `ev_15ef222c01bdf9a5730f4af31ce2ca745f915b24be8e8be4bda740fa9d6a5979`: `inspect_pe_resources` on `ATTACK SHARK X11 SOFT.exe` confirmed PE32 (x86) with Delphi/Inno Setup resources (`DVCLAL`, `PACKAGEINFO`, resource ID `11111`).
- `ev_8c558f700c4835cbb61fe272570ff71eeb45b01a9d2f6acf99296ba3d1975910`: `inspect_with_objdump` (`section_headers`) on unfiltered `AttackShark.exe` (`e0d78c3aae2883fb3bd0e3e464d020a1f5d036b5ae9126f7c631bdefd3879daa`):
  - `.text`: VMA `0x00401000`, size `0x000e26d1`, file offset `0x00000400`
  - `.rdata`: VMA `0x004e4000`, size `0x0003cace`, file offset `0x000e2c00`
  - `.data`: VMA `0x00521000`, size `0x00001000`, file offset `0x0011f800`
  - `.rsrc`: VMA `0x00532000`, size `0x00070ec0`, file offset `0x00120800`

## Extracted Core Binaries (after Inno E8/E9 unfilter)

- `AttackShark.exe`: SHA-256 `e0d78c3aae2883fb3bd0e3e464d020a1f5d036b5ae9126f7c631bdefd3879daa` (1,725,656 bytes)
- `hiddriver_1.dll`: SHA-256 `f9efbf0630218b3e13e894b132d77ceb16113acef1bc841e25af8ce57eac39f4` (81,408 bytes, byte-for-byte identical to X6 `hiddriver.dll`)
- `hiddriver_4k_1.dll`: SHA-256 `b28a38bb25a5672a9c774abc30ee000ba7a08f8b44ef98adcf96f9168ab97b34` (322,560 bytes)
- `WebDriver.exe`: SHA-256 `0eea3fef04f796332cdf0e07b7c14a8bc0bf427480839db668ea82096e60f1dc` (4,337,368 bytes)

## Unified Device Map (Observed in UI XML at chunk offset `0x85750`)

| Slot | UI Option | Model Name |
|---|---|---|
| `MS_1` | `option_device_1` | X6 Mouse |
| `MS_2` | `option_device_2` | X3 Mouse |
| `MS_3` | `option_device_3` | R1 Mouse |
| `MS_4` | `option_device_4` | X11 Mouse |
| `MS_5` | `option_device_5` | X3MAX Mouse |
| `MS_6` | `option_device_6` | X1 Mouse |
| `MS_7` | `option_device_7` | X11PRO |
| `MS_8` | `option_device_8` | X3PRO |
| `MS_9` | `option_device_9` | V5SE |
| `MS_10` | `option_device_10` | X11SE |
| `MS_11` | `option_device_11` | X8SE |
| `MS_12` | `option_device_12` | X8 Plus |
| `MS_13` | `option_device_13` | X8 PRO |
| `MS_14` | `option_device_14` | G3 |
| `MS_15` | `option_device_15` | G3 PRO |
| `MS_16` | `option_device_16` | V3 PRO |
| `MS_17` | `option_device_17` | V6 |
| `MS_18` | `option_device_18` | V3 |
