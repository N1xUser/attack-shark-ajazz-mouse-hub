# X6 Control development

## Project layout

| Path | Responsibility |
| --- | --- |
| `ui/src/main.ts` | UI state, profiles, navigation, DPI stages, button editing, applying changes, and terminal history. |
| `ui/src/dom.ts`, `ui/src/styles.css` | Shared DOM controls and styles. |
| `ui/src/fx/` | MagicBento, Star Border, Wake Slider, Ghost Fibers, Branched Menu, and Letter Glitch. |
| `ui/src/api.ts`, `ui/src/mock.ts` | Tauri command and event bridge, plus the browser simulator. |
| `ui/src/types.ts`, `ui/src/i18n.ts` | Types shared with the backend, plus English and Spanish strings. |
| `src-tauri/` | Native window, device discovery, commands, profiles, and installer settings. |
| `crates/x6-protocol/` | Profile model, validation, report encoding, event decoding, and protocol tests. |
| `crates/x6-hid/` | USB HID, Bluetooth LE, and the `x6ctl` diagnostic tool. |
| `packaging/linux/` | udev rule for compatible HID interfaces. |
| `tools/re/` | Tools used to analyze the original installer. |
| `technical.md` | Protocol, identifiers, transports, Tauri commands, and references. |

## Applying changes

The UI keeps an editable copy of the active profile and saves it shortly after a field changes. **Apply** saves the profile first, then asks the backend to send the sections that changed since the last successful apply. The backend validates the profile, serializes the reports, and emits progress events. **Advanced** can resend the full profile.

Tauri events update the connection status and apply progress. The simulator implements the same command interface for browser testing. Visual effects live in TypeScript, JavaScript, and CSS. DPI sliders use native range inputs for keyboard and assistive technology support.

To add a persistent field, update the Rust model and its TypeScript type, and supply a default for existing profiles. If a report changes, update the encoder and diff logic and add a test with the expected bytes. [Report formats](../technical.md)

## Verification

- `npm run build` checks TypeScript and generates `dist/`.
- `cargo test --workspace --locked` tests the workspace with its locked dependencies.
- `npm run tauri build -- --no-bundle` builds the local executable in `target/release/`.
- The **Build** workflow tests the workspace and packages DEB, RPM, and AppImage builds on Linux. It runs the protocol tests and generates the x64 NSIS installer with MSVC on Windows. The automated tests use fixture profiles and reports. Hardware verification requires a physical Attack Shark X6.

To verify against hardware, export the active profile, connect each transport individually, and check the title bar for the recognized connection. Change one DPI stage, apply the change, and test the physical DPI button. Reapply the exported profile when finished.

## CLI

Run `cargo run -p x6-hid --bin x6ctl -- <command>`.

| Command | Result |
| --- | --- |
| `list` | Detected USB HID interfaces. |
| `ble` | Compatible BLE peripheral connected through the operating system. |
| `monitor` | Events received from the device. |
| `catalog` | Available actions, keys, and buttons in JSON. |
| `default-profile` | Factory profile in JSON. |
| `packets [profile.json]` | Preview of reports for the profile. |
| `apply profile.json` | Writes the full profile to the mouse. |
| `reset` | Writes the factory profile. |
| `read` | Attempts to read the current mouse settings. Experimental. |
