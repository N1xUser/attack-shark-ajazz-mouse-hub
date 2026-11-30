# RAE 04 - Linux Compatibility and Open-Source Cross-Check

## Open-Source GitHub References Reviewed

1. **`grivia0/ATKsoft`** (Python, Linux `/dev/hidrawN`)
   - Confirms direct Linux `hidraw` communication for Attack Shark X6 and X11.
   - Confirms PAW3311 non-linear DPI table mapping and exact HID descriptor report lengths to avoid `EPIPE` on Linux.
2. **`HarukaYamamoto0/attack-shark-x11-driver`** (TypeScript / Node / Bun, Linux)
   - Confirms Attack Shark X11 wired USB VID:PID `1d57:fa55` and 2.4 GHz dongle `1d57:fa60`.
   - Confirms Linux udev rule requirement (`KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="1d57", ATTRS{idProduct}=="fa55", MODE="0660", TAG+="uaccess"`).
3. **`Abosmra/rust-shark`** (Rust)
   - Confirms shared `03 <device_id> <event> <p1> <p2>` status report format across X6 and X11, macro repeat modes, and report safety boundaries (`0x10` bootloader, `0x0B` unpair).
4. **`iago-fragnan/attack-shark-x11-linux`** (Linux / AUR)
   - Confirms native Linux desktop support without Wine or Windows VMs.

## Linux Verification Checklist in Attack Shark Mouse Hub

- **HID Backend**: `crates/x6-hid/Cargo.toml` uses `hidapi` with `linux-native` (hidraw). Both collection `0x0A` (status) and `0x0B` (feature) open via `api.open_path`, supporting Linux's shared `/dev/hidrawN` node on interface 2.
- **Exact Descriptor Lengths**: `packets::wire_bytes` trims/pads every feature report (`0x04` -> 52, `0x05` -> 13, `0x06` -> 9, `0x08` -> 59, `0x09` -> 64, `0x0C` -> 6), preventing `EPIPE` on Linux `hidraw`.
- **Transient Stall Retry**: `OS_ERROR_STALL` is `32` (`EPIPE`) on Linux (`#[cfg(not(windows))]`) and `31` on Windows, with up to 5 retries and 50 ms backoff.
- **udev Rules**: `packaging/linux/70-x6-control.rules` includes `SUBSYSTEM=="hidraw"` rules for all supported PIDs (`fa60`, `fa61`, `2055`, `fa55`, `2111`, `211d`, `2125`), and `fix_permissions` installs them via `pkexec` on Linux.
- **Bluetooth LE**: `btleplug` uses BlueZ on Linux for GATT `0xFEE3` write and `0xFEE4` notify.
