# Desarrollo de X6 Control

## Organización

| Ruta | Responsabilidad |
| --- | --- |
| `ui/src/main.ts` | Estado de la interfaz, perfiles, menú, DPI, edición de botones, aplicación de cambios y terminal. |
| `ui/src/dom.ts`, `ui/src/styles.css` | Controles DOM reutilizables y estilos. |
| `ui/src/fx/` | MagicBento, Star Border, Wake Slider, Ghost Fibers, Branched Menu y Letter Glitch. |
| `ui/src/api.ts`, `ui/src/mock.ts` | Puente de comandos y eventos de Tauri y simulador para navegador. |
| `ui/src/types.ts`, `ui/src/i18n.ts` | Tipos compartidos con el backend y textos en español e inglés. |
| `src-tauri/` | Ventana nativa, detección del ratón, comandos, perfiles y configuración de instaladores. |
| `crates/x6-protocol/` | Modelo, validación, codificación de reportes, decodificación de eventos y pruebas de protocolo. |
| `crates/x6-hid/` | USB HID, Bluetooth LE y herramienta de diagnóstico `x6ctl`. |
| `packaging/linux/` | Regla udev para los interfaces HID compatibles. |
| `tools/re/` | Herramientas usadas durante el análisis del instalador original. |
| `technical.md` | Protocolo, identificadores, transportes, comandos de Tauri y referencias. |

## Flujo de cambios

La interfaz mantiene una copia editable del perfil activo. Después de editar un campo, guarda esa copia con un breve retraso. **Aplicar** guarda primero el perfil y solicita al backend que envíe las secciones modificadas desde la última aplicación exitosa. El backend valida el perfil, serializa los reportes y publica el progreso. La pestaña **Avanzado** permite volver a enviar el perfil completo.

Los eventos de Tauri actualizan el estado del enlace y el progreso de aplicación. El simulador implementa la misma interfaz de comandos para que se puedan probar los controles en el navegador. Los efectos visuales viven en módulos TypeScript, JavaScript y CSS. Los controles DPI conservan entradas nativas para el teclado y las tecnologías de asistencia.

Para añadir un campo persistente, actualiza el modelo Rust y su tipo TypeScript, y proporciona un valor por defecto compatible con los perfiles anteriores. Si también cambia un reporte, actualiza el codificador y el cálculo de diferencias, y añade una prueba con los bytes esperados. [Formato de los reportes](../technical.md)

## Verificación

- `npm run build` comprueba TypeScript y genera `dist/`.
- `cargo test --workspace --locked` verifica el workspace con las dependencias fijadas.
- `npm run tauri build -- --no-bundle` genera el ejecutable local en `target/release/`.
- El flujo **Build** prueba el workspace en Linux y compila el instalador NSIS en Windows x64 con MSVC. Los tests automatizados usan perfiles y reportes de prueba. La comprobación física requiere conectar un Attack Shark X6.

Para verificar con hardware, exporta el perfil activo, conecta un transporte a la vez y comprueba que la barra superior lo reconoce. Guarda un cambio de DPI, aplica y comprueba el botón físico que recorre los niveles. Repite con los transportes que quieras validar y vuelve a aplicar el perfil exportado al terminar.

## CLI

Usa `cargo run -p x6-hid --bin x6ctl -- <comando>`.

| Comando | Resultado |
| --- | --- |
| `list` | Interfaces USB HID detectadas. |
| `ble` | Periférico BLE compatible conectado mediante el sistema. |
| `monitor` | Eventos recibidos desde el dispositivo. |
| `catalog` | Acciones, teclas y botones disponibles en JSON. |
| `default-profile` | Perfil de fábrica en JSON. |
| `packets [perfil.json]` | Vista previa de los reportes que generaría el perfil. |
| `apply perfil.json` | Escribe el perfil completo en el dispositivo. |
| `reset` | Escribe el perfil de fábrica. |
| `read` | Intenta leer el perfil del ratón. Función experimental. |
