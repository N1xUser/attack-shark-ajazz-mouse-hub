# Attack Shark X6 Hub

![Attack Shark X6 Hub banner with a white gaming mouse and cyan lighting](docs/banner.jpg)

An open-source replacement for the official **Attack Shark X6** software on Windows and Linux. The desktop app is called X6 Control. Adjust DPI, remap buttons, create macros, and configure lighting, sensor options, and sleep timers. Depending on the mouse revision, it supports USB, the 2.4 GHz receiver, and Bluetooth LE.

## Screenshots

![Button configuration and all eight DPI stages](docs/screenshots/buttons-dpi.png)

![Sensor and DPI settings](docs/screenshots/sensor.png)

## Windows

Download the x64 `*-setup.exe` installer and run it. [GitHub Releases](../../releases/latest)

To build from source on 64-bit Windows 10 or 11, install Node.js 22, stable Rust with the `x86_64-pc-windows-msvc` target, Visual Studio Build Tools with the **Desktop development with C++** workload, and Microsoft Edge WebView2 Runtime. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#windows)

```powershell
rustup default stable-x86_64-pc-windows-msvc
npm ci
npm run tauri build -- --bundles nsis
```

The installer is written to `target/release/bundle/nsis/`. To create an MSI on Windows, run `npm run tauri build -- --bundles msi`. [Tauri installers](https://v2.tauri.app/distribute/windows-installer/)

The USB cable and receiver use the Windows HID driver. For BLE, pair and connect the mouse in Windows Settings before opening the app.

## Linux

Download the package for your distribution. Use `.deb` for Debian-based systems, `.rpm` for RPM-based systems, or make the portable `.AppImage` executable and run it. The AppImage uses the udev setup below for USB access. [GitHub Releases](../../releases/latest)

Install Node.js 22, stable Rust, Tauri's system dependencies, and the udev and D-Bus libraries. On Ubuntu 24.04:

```bash
sudo apt update
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libudev-dev libdbus-1-dev
npm ci
npm run tauri build -- --no-bundle
./target/release/x6-control
```

To generate packages, run `npm run tauri build -- --bundles deb,rpm,appimage`. The files are written to `target/release/bundle/`. Use your distribution's package manager to install the equivalent dependencies. [Tauri prerequisites for Linux](https://v2.tauri.app/start/prerequisites/#linux)

If the app reports a permissions problem with the cable or receiver, click **Grant access** and reconnect the device. You can also install the udev rule manually.

```bash
sudo install -Dm0644 packaging/linux/70-x6-control.rules /etc/udev/rules.d/70-x6-control.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --action=change --subsystem-match=hidraw
```

For BLE, connect the mouse from the system Bluetooth settings. The backend uses BlueZ on Linux and WinRT on Windows.

## Usage

1. Connect the X6 and check its status in the title bar. When several connections are available, the app tries USB, the receiver, and BLE in that order.
2. Under **Buttons**, select a hotspot on the mouse diagram or a button from the list, then assign an action, shortcut, or macro.
3. The eight **DPI** stages appear below the editor. Adjust a stage with its slider or numeric field, click its name to make it active, and use the switch to turn it on or off. One or more stages must stay enabled. The light bulb opens the LED color picker for that stage.
4. Use **LED**, **Sensor**, and **Power** to adjust lighting, polling rate, lift-off distance (LOD), sensor filtering, debounce, and sleep timers.
5. Click **Apply** or press `Ctrl+S` to send changes to the mouse. Use **Profiles** to save, import, or export JSON profiles. **Factory reset** writes the default settings to the device.

The terminal shows recent operations, each prefixed with `$`. Profiles are stored at `%APPDATA%\dev.x6control.app\profiles.json` on Windows and `${XDG_CONFIG_HOME:-$HOME/.config}/dev.x6control.app/profiles.json` on Linux. Reading settings from the mouse is experimental. See the [technical reference](technical.md) for protocol details and known firmware variants.

## Development and diagnostics

```sh
npm ci
npm run dev
npm run tauri dev
npm run build
cargo test --workspace --locked
cargo run -p x6-hid --bin x6ctl -- list
cargo run -p x6-hid --bin x6ctl -- default-profile
```

`npm run dev` opens the UI in a browser with test data. `npm run tauri dev` starts the desktop app with hardware access. [Development and verification guide](docs/development.md)

## Credits

Attack Shark X6 Hub is an independent project. Its interface effects adapt components by David Haz. [React Bits](https://github.com/DavidHDev/react-bits) · [License notice](docs/react-bits-license.md)
