# X6 Control

Configurador para el ratón **Attack Shark X6** en Windows y Linux. Permite cambiar el DPI, reasignar botones, crear macros y ajustar la iluminación, el sensor y los tiempos de reposo. Admite cable USB, receptor de 2,4 GHz y Bluetooth LE, según la versión del ratón.

## Capturas

Capturas de X6 Control en modo demo, con un ratón simulado.

![Configuración de botones y los ocho niveles DPI](docs/screenshots/buttons-dpi.png)

![Ajustes del sensor y del DPI](docs/screenshots/sensor.png)

## Windows

En [Actions](../../actions/workflows/build.yml), abre una ejecución exitosa de **Build**, descarga el artefacto `x6-control-windows-x64`, extrae el ZIP y ejecuta el instalador `*-setup.exe`. GitHub requiere iniciar sesión para descargar artefactos de Actions.

Para compilar en Windows 10 u 11 de 64 bits, instala Node.js 22, Rust estable con el objetivo `x86_64-pc-windows-msvc`, Visual Studio Build Tools con la carga **Desarrollo para el escritorio con C++** y Microsoft Edge WebView2 Runtime. [Requisitos de Tauri](https://v2.tauri.app/start/prerequisites/#windows)

```powershell
rustup default stable-x86_64-pc-windows-msvc
npm ci
npm run tauri build -- --bundles nsis
```

El instalador queda en `target/release/bundle/nsis/`. Para generar un MSI en Windows, ejecuta `npm run tauri build -- --bundles msi`. [Instaladores de Tauri](https://v2.tauri.app/distribute/windows-installer/)

El cable y el receptor usan el controlador HID de Windows. Para BLE, empareja y conecta el ratón desde Configuración antes de abrir la app.

## Linux

Instala Node.js 22, Rust estable, las dependencias de Tauri y las bibliotecas de udev y D-Bus. En Ubuntu 24.04:

```bash
sudo apt update
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libudev-dev libdbus-1-dev
npm ci
npm run tauri build -- --no-bundle
./target/release/x6-control
```

Para generar paquetes, ejecuta `npm run tauri build -- --bundles deb,rpm,appimage`. Los archivos quedan en `target/release/bundle/`. Para compilar en otras distribuciones, consulta las dependencias de tu gestor de paquetes. [Requisitos de Tauri para Linux](https://v2.tauri.app/start/prerequisites/#linux)

Si el receptor o el cable aparece sin permisos, pulsa **Conceder acceso** en la app y vuelve a conectarlo. También puedes instalar la regla manualmente.

```bash
sudo install -Dm0644 packaging/linux/70-x6-control.rules /etc/udev/rules.d/70-x6-control.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --action=change --subsystem-match=hidraw
```

Para BLE, conecta el ratón desde el gestor Bluetooth del sistema. El backend usa BlueZ en Linux y WinRT en Windows.

## Uso

1. Conecta el X6 y comprueba el estado del dispositivo en la barra superior. Si hay más de un transporte disponible, la app prioriza cable, receptor y BLE, en ese orden.
2. En **Botones**, elige una zona de la imagen del ratón o un botón de la lista y asigna una acción, un atajo o una macro.
3. Debajo del editor se muestran los ocho niveles **DPI**. Ajusta el valor con el deslizador o el campo numérico, haz clic en el nombre para elegir el nivel activo y usa el interruptor para activarlo o desactivarlo. Puedes dejar solo un nivel encendido. El icono de bombilla abre el selector del color LED de ese nivel.
4. Usa **LED**, **Sensor** y **Energía** para ajustar la iluminación, el polling rate, la distancia de despegue (LOD), el filtrado del sensor, el debounce y los tiempos de reposo.
5. Pulsa **Aplicar** o `Ctrl+S` para enviar los cambios al ratón. **Perfiles** permite guardar, importar y exportar ajustes JSON. **Restaurar fábrica** reescribe los ajustes del dispositivo.

La mini terminal conserva las últimas operaciones de la interfaz y muestra cada comando después de `$`. Los perfiles se guardan en `%APPDATA%\dev.x6control.app\profiles.json` en Windows y en `${XDG_CONFIG_HOME:-$HOME/.config}/dev.x6control.app/profiles.json` en Linux. La lectura desde el dispositivo es experimental. Los detalles y las variantes de firmware conocidas están en la [documentación técnica](technical.md).

## Desarrollo y diagnóstico

```sh
npm ci
npm run dev
npm run tauri dev
npm run build
cargo test --workspace --locked
cargo run -p x6-hid --bin x6ctl -- list
cargo run -p x6-hid --bin x6ctl -- default-profile
```

`npm run dev` abre la interfaz en el navegador con datos de prueba. `npm run tauri dev` inicia la aplicación con acceso al dispositivo. [Guía de desarrollo y verificación](docs/development.md)

## Créditos

Proyecto independiente para el Attack Shark X6. Los efectos de interfaz adaptan componentes de [React Bits](https://github.com/DavidHDev/react-bits), de David Haz. Sus términos se recogen en [el aviso de licencia](docs/react-bits-license.md).
