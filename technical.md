# X6 Control - Documentación técnica completa

Este documento recoge **todo** lo que se sabe del protocolo del ratón Attack Shark X6 y de cómo está construida esta aplicación. Está escrito para poder seguir desarrollando **sin volver a hacer ingeniería inversa**.

Cada dato está etiquetado así:

- **[OBS]** observado directamente en el binario original (dirección indicada);
- **[INF]** inferido a partir de evidencia indirecta;
- **[?]** desconocido o sin confirmar.

Las direcciones (`0x41xxxx`) se refieren al ejecutable original *después* de deshacer el filtro de Inno Setup (ver §10). Su SHA-256 se indica en §10.

---

## Índice

1. [Resumen rápido](#1-resumen-rápido)
2. [Identificación USB / HID](#2-identificación-usb--hid)
3. [Transporte: cómo se envían los reportes](#3-transporte-cómo-se-envían-los-reportes)
4. [Formato común de los reportes de configuración](#4-formato-común-de-los-reportes-de-configuración)
5. [Reportes de configuración, byte a byte](#5-reportes-de-configuración-byte-a-byte)
6. [Tabla de funciones de botón](#6-tabla-de-funciones-de-botón)
7. [Eventos de estado (input report 0x03)](#7-eventos-de-estado-input-report-0x03)
8. [Valores de fábrica y rangos](#8-valores-de-fábrica-y-rangos)
9. [Arquitectura de esta aplicación](#9-arquitectura-de-esta-aplicación)
10. [Cómo se obtuvo todo (reproducible sin REA)](#10-cómo-se-obtuvo-todo-reproducible-sin-rea)
11. [Mapa del software original (referencia)](#11-mapa-del-software-original-referencia)
12. [Incógnitas y trabajo pendiente](#12-incógnitas-y-trabajo-pendiente)
13. [Cómo verificar o descubrir más sin REA](#13-cómo-verificar-o-descubrir-más-sin-rea)
14. [Bluetooth LE](#14-bluetooth-le-obs-sub_405880)
15. [Lectura de la configuración (experimental)](#15-lectura-de-la-configuración-experimental)
16. [Seguridad: reportes bloqueados](#16-seguridad-reportes-bloqueados)
17. [Contraste con proyectos de código abierto](#17-contraste-con-proyectos-de-código-abierto)

---

## 1. Resumen rápido

| Concepto | Valor |
|---|---|
| Vendor ID | `0x1D57` |
| PID receptor 2.4 GHz | `0xFA60` |
| PID ratón por cable | `0xFA61` |
| BLE (detección del original) | VID `0x045E`, PID `0x0040` |
| Colección de configuración | Usage Page `0x000B`, Usage `0x0000` → **feature reports** |
| Colección de estado | Usage Page `0x000A`, Usage `0x0000` → **input report id 0x03** |
| Mecanismo | `HidD_SetFeature` (Windows) = `send_feature_report` (hidapi) |
| Lectura de configuración | El original nunca lee; existe un *handshake* `0xA0` (experimental, §15) |
| Bluetooth LE | GATT: escritura en `0xFEE3`, notificaciones en `0xFEE4` (§14) |
| Checksum | Suma de 16 bits de los bytes desde el offset 3, **big-endian** |

En Linux, observado con el receptor real conectado (`x6ctl list`):

```
1d57:fa60 iface=0 usage_page=0x0001 usage=0x0006 /dev/hidraw0   (teclado)
1d57:fa60 iface=1 usage_page=0x0001 usage=0x0002 /dev/hidraw1   (ratón)
1d57:fa60 iface=2 usage_page=0x0001 usage=0x0080 /dev/hidraw2   (system control)
1d57:fa60 iface=2 usage_page=0x000c usage=0x0001 /dev/hidraw2   (consumer)
1d57:fa60 iface=2 usage_page=0x000a usage=0x0000 /dev/hidraw2   ← estado
1d57:fa60 iface=2 usage_page=0x000b usage=0x0000 /dev/hidraw2   ← configuración
1d57:fa60 iface=3 usage_page=0x0001 usage=0x0006 /dev/hidraw3
```

En Linux, las colecciones `0x0A` y `0x0B` comparten el mismo nodo hidraw (interfaz 2). En Windows cada colección es un *device interface* distinto.

### 1.1 Descriptor HID real del receptor [OBS en hardware]

Leído de `/sys/class/hidraw/hidraw2/device/report_descriptor` (no requiere permisos). Tamaños con el byte de id incluido:

| Página | Id | Tipo | Tamaño | Uso en esta app |
|---|---|---|---|---|
| 0x0001 | 0x01 | Input | 2 | system control |
| 0x000C | 0x02 | Input | 3 | consumer |
| **0x000A** | **0x03** | Input | **5** | eventos de estado (§7) |
| 0x000B | **0x04** | Feature | **52** | DPI (§5.1) |
| 0x000B | **0x05** | Feature | **13** | luz (§5.2) |
| 0x000B | **0x06** | Feature | **9** | polling (§5.3) |
| 0x000B | 0x07 | Feature | 8 | [?] |
| 0x000B | **0x08** | Feature | **59** | botones (§5.5) |
| 0x000B | **0x09** | Feature | **64** | trozos de macro (§5.6) |
| 0x000B | 0x0A, 0x0B | Feature | 8 | [?] |
| 0x000B | **0x0C** | Feature | **6** | reset (§5.4) |
| 0x000B | 0x10, 0xA0 | Feature | 8 | [?] |
| 0x000B | 0x22, 0x28, 0x2A, 0x2D | Feature | 132 | [?] (¿macros largas / otros modelos?) |
| 0x000B | 0x23 | Feature | 262 | [?] |
| 0x000B | 0x29 | Feature | 129 | [?] |
| 0x000B | 0x24, 0x27, 0x2B | Feature | 8 | [?] |
| 0x000B | 0x25 | Feature | 13 | [?] (mismo tamaño que 0x05) |
| 0x000B | 0x26 | Feature | 9 | [?] (mismo tamaño que 0x06) |
| 0x000B | 0x2C | Feature | 4 | [?] |
| 0x000B | 0x2E | Feature | 5 | [?] |

Consecuencias:

- El software original envía algunos reportes **con relleno** (0x04 con 56 bytes, 0x05 con 15, 0x0C con 10). Todos los bytes con contenido, checksum incluido, caben exactamente en el tamaño del descriptor. Esto confirma de forma independiente los layouts de §5.
- Esta app envía siempre el **tamaño exacto del descriptor** (`packets::wire_bytes`). En Windows, hidapi rellena por su cuenta hasta `FeatureReportByteLength`.
- Los ids 0x07, 0x0A, 0x0B, 0x10, 0xA0 y 0x22–0x2E existen en el firmware pero el software del X6 **no los usa**. Son candidatos a explorar con `GetFeature` (§12). La serie 0x22–0x2E parece una versión "extendida" del protocolo (0x25 ≈ 0x05, 0x26 ≈ 0x06) **[INF]**.

---

## 2. Identificación USB / HID

### 2.1 Selección de dispositivo [OBS]

El original carga dos veces la misma DLL (`hiddriver_1.dll` y `hiddriver_2.dll`, byte a byte idénticas) con distinto VID/PID (`Set_VIDPID`):

| DLL | VID/PID (`0x407443..`) | Significado | Mensajes ventana |
|---|---|---|---|
| `hiddriver_1.dll` | `1D57:FA60` | receptor 2.4 GHz | `0x52D` (input), `0x52E` (conexión) |
| `hiddriver_2.dll` | `1D57:FA61` | cable USB | `0x52F` (input), `0x530` (conexión) |

Filtro de colección en `hiddriver.dll` `0x10001d70` [OBS]:

```
CreateFile(path) → HidD_GetAttributes → HidP_GetCaps
  modo "monitor"  : caps.UsagePage == 0x0A && caps.Usage == 0 && VID/PID coinciden
  modo "feature"  : caps.UsagePage == 0x0B && caps.Usage == 0 && VID/PID coinciden
```

BLE: el original llama a `hid_enumerate(0x045E, 0x0040)` (`0x40f420`) y comprueba las cadenas `VID&02045e` / `PID&0040` en las notificaciones `DBT_DEVICEARRIVAL`. Si encuentra el dispositivo, envía la configuración por **Bluetooth GATT** (`sub_405880`, APIs `BluetoothGATT*`). **No implementado aquí** (§12).

### 2.2 Prioridad [OBS] (`0x413940`)

1. Si hay ratón por cable (`this+0x3dc == 1`), se usa la ruta por cable.
2. Si no, si hay receptor (`this+0x3d8`) **y** el ratón está despierto/vinculado (`this+0x3ec`), se usa la ruta inalámbrica.
3. Si no, si hay BLE (`this+0x3e0`), se usa GATT. El reporte de *polling* (0x06) **no** se envía por BLE.

---

## 3. Transporte: cómo se envían los reportes

Función original `sub_413940(buf, len)` [OBS]. Implementado en `crates/x6-hid/src/lib.rs`.

### 3.1 Cable (PID FA61)

- Reporte normal: `SetFeature(buf, len)` una vez y después `Sleep(500 ms)` si tuvo éxito.
- Macro (id 0x09): se trocea en 3 reportes de 64 bytes (§5.6). Cada trozo: `SetFeature(chunk, 0x40)` y `Sleep(200 ms)`. Al final, `Sleep(500 ms)`.

### 3.2 Receptor 2.4 GHz (PID FA60) y ACK

Cada SET_FEATURE se responde (cable **y** receptor) con un evento de estado ACK:

```
03 <device_id> 50 <0 = ok | 1 = rechazado> <report id>
```

[OBS en hardware, capturas de blak0p/rust-shark; p. ej. `03 10 50 00 04` = ACK del 0x04].

- Original [OBS]: borra el flag de ACK y hasta **10 intentos**: `SetFeature` + `Sleep(500 ms)`.
  ⚠ El original sólo daba por bueno el ACK si **todo el valor** (`p1 | p2<<8`) valía 0, cosa que nunca ocurre porque `p2` lleva el id del reporte. En la práctica reenviaba cada reporte 10 veces.
- Esta app: espera el ACK **cuyo `p2` coincide con el id enviado**. `p1 = 0` → OK; `p1 = 1` → `Error::Rejected`; sin respuesta → reintenta (2.4 GHz, máx. 10) o continúa (cable, como el original).
- Macro: hasta 10 intentos; en cada uno se envían los 3 trozos con `Sleep(1000 ms)` entre ellos (200 ms por cable). En la ruta inalámbrica el **byte 1 del último trozo vale `0x0C`**.

Los tiempos están en `x6_hid::Timing::default()`.

### 3.3 Linux

- hidapi con backend `linux-native` (hidraw).
- Hacen falta permisos sobre `/dev/hidraw*` → `packaging/linux/70-x6-control.rules` (`TAG+="uaccess"`). Sin la regla, `open` falla con `Permission denied` (comprobado).
- `send_feature_report(buf)` con `buf[0] = report id` equivale exactamente a `HidD_SetFeature`.

---

## 4. Formato común de los reportes de configuración

```
byte 0   report id (= comando)
byte 1   longitud total del reporte
byte 2   0x01   (en macros: número de botón, 1-based)
byte 3…  datos
…        checksum  = Σ bytes[3 .. N) como u16, guardado big-endian (hi, lo)
```

| Id | Long. | Contenido | Constructor original | Rust |
|---|---|---|---|---|
| `0x04` | 56 | DPI + flags del sensor | `0x4143a0` | `packets::dpi` |
| `0x05` | 15 | Iluminación + reposo + debounce | `0x414060` | `packets::lighting` |
| `0x06` | 9 | Polling rate | `0x414060` | `packets::polling` |
| `0x08` | 59 | Asignación de 18 botones | `0x4149b0` | `packets::key_map` |
| `0x09` | 131 → 3×64 | Macro de un botón | `0x414700` | `packets::macro_report` + `macro_chunks` |
| `0x0C` | 10 (6 en cable) | Selección de perfil interno (1 de 1) | `0x414060` | `packets::profile_select` |

Orden de envío del botón "Aplicar" original [OBS] (`0x414060`): `0x0C` (en sincronización completa) → DPI → luz → polling → botones → macros (sólo los botones cuya función es macro y que cambiaron). Cada sección tiene su flag de "sucio" (`this+0xf1` DPI, `+0xfb` luz, `+0xf6` polling, `+0x100` botones, `+0x109+i` macro i). Esta app calcula las diferencias comparando los bytes generados con el último perfil aplicado (`packets::diff`).

---

## 5. Reportes de configuración, byte a byte

Los offsets `P+0x…` son campos del *struct* de perfil del original (`this+0x5dba4` apunta a él; tamaño 0x80E0). Están aquí sólo como referencia cruzada.

### 5.1 `0x04` - DPI y sensor (56 bytes) [OBS]

| Byte | Valor | Origen |
|---|---|---|
| 0 | `0x04` | |
| 1 | `0x38` | |
| 2 | `0x01` | |
| 3 | `(LOD << 4) \| angle snap` (el original sólo escribe angle snap) | `P+0x944` ⚠ |
| 4 | ripple control (0/1) | `P+0x940` |
| 5 | máscara de niveles habilitados (bit i = nivel i) | `P+0x904..0x920` |
| 6 | angle snap (0/1) | `P+0x944` ⚠ |
| 7 | motion sync (0/1) | `P+0x948` |
| 8..15 | byte bajo de `dpi_i/50 − 1`, i = 0..7 | `P+0x8c4 + 4i` |
| 16..23 | byte alto de `dpi_i/50 − 1` | |
| 24 | nivel actual + 1 (1..8) | `P+0x934` |
| 25..48 | RGB de cada nivel: `r,g,b` × 8 | `P+0x960 + 4i` |
| 49 | `0x01` | |
| 50..51 | checksum Σ[3..50) (hi, lo) | |
| 52..55 | `0x00` | |

- DPI: el slider original va de 1 a 520 y se muestra ×50 (50–26000 DPI). En el cable va `slider − 1` en 16 bits partido en dos arrays (bajo/alto). Si el valor fuera negativo, ambos bytes quedan a 0.
- ⚠ **Rareza observada:** el original escribe *angle snap* en los bytes 3 **y** 6, y **nunca envía la distancia de levantamiento (LOD, `P+0x8b4`)**, aunque sí la guarda y la compara para marcar DPI como "sucio". Es posible que el byte 3 debiera ser LOD (bug del original) **[INF]**. Esta app replica el comportamiento observado. Para probar la hipótesis, cambia `b[3]` en `packets::dpi` por `s.lift_off` y comprueba con un sniffer o con el comportamiento físico.

Ejemplo (perfil de fábrica):
```
04 38 01 00 00 3f 00 01 0f 17 1f 3f 6f 07 00 00 00 00 00 00 00 02 00 00 02 ff 00 00 00 ff 00 00 00 ff ff ff 00 00 ff ff ff 00 ff ff 40 00 ff ff ff 01 0e 72 00 00 00 00
```

### 5.2 `0x05` - Iluminación, reposo y debounce (15 bytes) [OBS]

| Byte | Valor | Origen |
|---|---|---|
| 0..2 | `05 0F 01` | |
| 3 | `modo << 4` | `P+0x94c` |
| 4 | `(deep_sleep & 0xF0) \| (9 − velocidad)` | `P+0x92c`, `P+0x928` |
| 5 | `((deep_sleep & 0x0F) << 4) \| nivel`, donde nivel = brillo si modo ∈ {1, 9}, si no `8` | `P+0x92c`, `P+0x924` |
| 6, 7, 8 | color R, G, B | `P+0x95c..0x95e` |
| 9 | tiempo de reposo (unidades de 0,5 min) | `P+0x930` |
| 10 | debounce (valor del slider) | `P+0x958` |
| 11..12 | checksum Σ[3..11) (hi, lo) | |
| 13..14 | `0x00` | |

- *Deep sleep* (1–60 min) se reparte en dos nibbles: el alto en el byte 4 y el bajo en el byte 5.
- Velocidad: slider 4–8 en el original, por lo que viajan los valores 5..1.
- Etiquetas: "Sleep Time: X Min" muestra `P+0x930 × 0.5` (`sub_4101f0`); "Deep Sleep Time: N Min" muestra `P+0x92c` (`sub_410070`).
- Debounce: slider 2–25; la etiqueta original muestra `valor × 2` ms.

Modos (índice → nombre en `lan/EN.xml`):

| # | Modo | # | Modo |
|---|---|---|---|
| 0 | LED Off | 6 | Breathing DPI |
| 1 | Static | 7 | Rainbow Wave |
| 2 | Breathing | 8 | Lightning |
| 3 | Neon | 9 | Static Mixed Color |
| 4 | Color Breathing | 10 | Marquee |
| 5 | Static DPI | 11 | Marquee 2 |

En BLE, el original usa otro combo con sólo los 6 primeros modos (`P+0x950`), enviado por GATT.

**¿Qué ilumina?** **[INF]** El X6 no tiene zonas RGB: solo un LED (el punto bajo los botones centrales). El modo por defecto 5 ("Static DPI") hace que ese punto muestre el color del nivel DPI, y los colores de §5.1 son los de ese LED. La iluminación RGB de la base de carga es independiente (botón táctil de la base) y no se controla por este protocolo.

Ejemplo de fábrica: `05 0f 01 50 03 a8 00 ff 00 01 04 01 ff 00 00`

### 5.3 `0x06` - Polling rate (9 bytes) [OBS]

`06 09 01 v ~v 00 00 00 00`, donde `v` es el intervalo en ms:

| Índice UI | Etiqueta original | Hz | v |
|---|---|---|---|
| 0 | Power Saving | 125 | 8 |
| 1 | Office | 250 | 4 |
| 2 | Gaming | 500 | 2 |
| 3 | E-sports | 1000 | 1 |

Sin checksum; el byte 4 es el complemento a uno de `v`. Un índice fuera de rango envía 2.

### 5.4 `0x0C` - Selección de perfil interno (10 bytes lógicos, 6 en el cable) [OBS + comunidad]

`0c 0a 01 fe 01 fe` = **perfil actual 1** (y su complemento `fe`), **número de perfiles 1** (y su complemento).

- **No** es un reset de fábrica (corregido respecto a la primera versión de este documento). El original lo envía al arrancar, al cambiar de perfil, al importar y al restaurar, **seguido de todas las secciones**.
- "Restaurar fábrica" = `0x0C` + `0x04` + `0x05` + `0x06` + `0x08` con el perfil por defecto (`reset_device`).
- ⚠ Rust-shark documenta que pasar a 2 perfiles y volver a 1 **resetea el perfil 1**. Esta app sólo envía `01/01`.
- El byte 2 de 0x04/0x05/0x08 es el número de perfil (siempre 1 en el original).

### 5.5 `0x08` - Asignación de botones (59 bytes) [OBS]

```
08 3B 01  [b0 b1 b2] × 18  chk_hi chk_lo
          offset 3 + 3·slot
checksum = Σ bytes[3 .. 0x39) en 0x39 (hi) y 0x3A (lo)
```

Para cada ranura (0..17):
1. `(b0, b1, b2) = TABLA[función]` (§6); si no se encuentra: `00 00 00`.
2. Si la función es `0x10` (tecla/combinación): `b1 = modificadores`, `b2 = uso HID`.
3. Si la función es `0x11` (macro): `b1 = 0`, `b2 = slot + 1` (número de macro = número de botón).

Modificadores (bitmask HID): `0x01` Ctrl, `0x02` Shift, `0x04` Alt, `0x08` Win.

Funciones por defecto de cada ranura (`0x41d9d0`) [OBS]:

| Ranura | Función | Ranura | Función |
|---|---|---|---|
| 0 | `0x01` clic izq. | 8 | `0x34` (?) |
| 1 | `0x02` clic der. | 9–15 | `0x00` desactivado |
| 2 | `0x03` clic rueda | 16 | `0x0C` rueda abajo |
| 3 | `0x06` ciclo DPI | 17 | `0x0B` rueda arriba |
| 4 | `0x07` DPI+ | | |
| 5 | `0x08` DPI− | | |
| 6 | `0x04` adelante | | |
| 7 | `0x05` atrás | | |

**Mapa físico [OBS]** (layout `MS/MS_1` + iconos `skins/ms_1/mouse/1..7.png` del software oficial; el X6 tiene **7 botones**):

| Nº en el diagrama oficial | Botón físico | Ranura firmware (0-based) | Control oficial | Función por defecto |
|---|---|---|---|---|
| 1 | Clic izquierdo | 0 | `ms_1_btn_key_1` | 0x01 |
| 2 | Clic derecho | 1 | `ms_1_btn_key_2` | 0x02 |
| 3 | Clic de rueda | 2 | `ms_1_btn_key_3` | 0x03 |
| 4 | Lateral delantero | 6 | `ms_1_btn_key_7` | 0x04 adelante |
| 5 | Lateral trasero | 7 | `ms_1_btn_key_8` | 0x05 atrás |
| 6 | Central delantero (detrás de la rueda) | 4 | `ms_1_btn_key_5` | 0x07 DPI+ |
| 7 | Central trasero | 5 | `ms_1_btn_key_6` | 0x08 DPI− |

Las ranuras **3** (ciclo DPI), **8** (0x34 "tecla de modo") y **9–17** tienen `visible="false"` en el layout oficial: **no son botones físicos del X6**, y asignarles algo no tiene efecto (comprobado: Play/Pausa en la ranura 3 no hace nada). La app solo muestra las 7 físicas (`x6_protocol::PHYSICAL_BUTTONS`), y las demás quedan tras "Mostrar ranuras ocultas".

Ejemplo de fábrica:
```
08 3b 01 02 00 00 03 00 00 04 00 00 0d 00 00 0e 00 00 0f 00 00 06 00 00 05 00 00 3c 00 00 01 00 00 … 0a 00 00 09 00 00 00 94
```

### 5.6 `0x09` - Macro (131 bytes lógicos) [OBS]

Struct de botón del original: base `P+0x9a0`, *stride* `0x4F8`, 18 entradas.

| Byte | Valor | Origen / evidencia |
|---|---|---|
| 0, 1 | `09 83` | |
| 2 | número de botón (slot + 1) | |
| 3 | `kind`: el original copia `+0x0C`; según capturas comunitarias el software oficial escribe **2** | [OBS] campo, [INF] valor |
| 4, 5, 6 | **modo de repetición** (mismo byte ×3): 0 = N veces, 1 = hasta pulsar otra tecla, 2 = mientras se mantiene | [OBS] diálogo `0x4170e0` (3 opciones; el campo de veces sólo está activo con la opción 0) + rust-shark |
| 7 | **veces** (1–255; 0 → 1) | [OBS] diálogo (limita a 1..255) |
| 8..27 | 0 (ATKsoft dice "nombre UTF-8, 20 bytes"; el original no lo escribe) | |
| 28 | nº total de entradas (eventos + entradas de retardo largo) | |
| 29.. | entradas de 2 bytes `[tiempo, código]` | |
| 0x81..0x82 | checksum Σ[3..0x81) (hi, lo) | |

**Byte de tiempo**: bits 0..6 = retardo en unidades de 10 ms y bit 7 = **soltar** (0 = pulsar). El original calcula `trunc(d/10 + 0.5)` y hace **OR** con `0x01` (pulsar) o `0x81` (soltar); se replica tal cual (el bit 0 sólo afecta 10 ms).

```
si d ≤ 1270:      [tbyte(d), code]
si d > 1270:      q = d / 200, r = d − 200·q
                  [tbyte(r), code], después [q, 0x03]   (retardo extra q·200 ms, máx. 10 entradas así)
```

**Códigos** [OBS, tabla de nombres `0x402910` / salto `0x404650`]: uso HID de teclado (0x04..0x65, 0xE0..0xE7), `0x82` Sleep, `0x88` Kana y **ratón**:

| Código | Botón |
|---|---|
| `0xF1` | Izquierdo |
| `0xF2` | Derecho |
| `0xF3` | Central |
| `0xF4` | Atrás |
| `0xF5` | Adelante |

**Transporte USB** (`0x413940`): `cuerpo = bytes[3..131)` (128 bytes, relleno con ceros), trozo i ∈ {0,1,2} de 64 bytes: `[09, 40 (inalámbrico y i == 2: 0C), botón, i, cuerpo[60i .. 60i+60)]`.
**Transporte BLE**: los 131 bytes de una vez (§14).

## 6. Tabla de funciones de botón

### 6.1 Tabla de traducción a firmware (`0x41d498`, 63 entradas de 20 bytes) [OBS]

Formato de cada entrada: `u32 id, u32 b0, u32 b1, u32 b2, u32 extra` (sólo se usan `id` y los tres bytes bajos). La búsqueda recorre toda la tabla y se queda con la **última** coincidencia. Está copiada literalmente en `crates/x6-protocol/src/actions.rs` (`FIRMWARE_TABLE`).

### 6.2 Id interno ↔ menú original (`0x412860`) [OBS salvo indicación]

| Id | Menú | Bytes firmware |
|---|---|---|
| 0x00 | button_off | 01 00 00 |
| 0x01 | click (izq.) | 02 00 00 |
| 0x02 | menu (der.) | 03 00 00 |
| 0x03 | scroll (rueda) | 04 00 00 |
| 0x04 | forward | 06 00 00 |
| 0x05 | backward | 05 00 00 |
| 0x06 | dpi_cycle | 0D 00 00 |
| 0x07 | dpi_up | 0E 00 00 |
| 0x08 | dpi_down | 0F 00 00 |
| 0x09 | double_click | 07 00 00 |
| 0x0A | fire_button | 08 00 00 |
| 0x0B | scroll_up | 09 00 00 |
| 0x0C | scroll_down | 0A 00 00 |
| 0x0D | tilt_left | 0B 00 00 |
| 0x0E | tilt_right | 0C 00 00 |
| 0x10 | shortcut (tecla) | 11 mod key |
| 0x11 | select_macro | 12 00 slot+1 |
| 0x16 | easy_aim | 10 00 03 |
| 0x17 | led_loop | 29 00 03 |
| 0x40 | media_player | 15 00 00 |
| 0x41 | play_pause | 18 00 00 |
| 0x42 | media_stop | 19 00 00 |
| 0x43 | pre_track | 16 00 00 |
| 0x44 | next_track | 17 00 00 |
| 0x45 | volume_up | 1B 00 00 |
| 0x46 | volume_down | 1C 00 00 |
| 0x47 | mute | 1A 00 00 |
| 0x50 | browser_home | 25 00 00 |
| 0x51 | browser_favorites | 11 03 12 (= Ctrl+Shift+O) |
| 0x52 | browser_forward | 20 00 00 |
| 0x53 | browser_backward | 21 00 00 |
| 0x54 | browser_stop | 22 00 00 |
| 0x55 | browser_refresh | 24 00 00 |
| 0x56 | browser_search | 26 00 00 |
| 0x57 | email | 1E 00 00 |
| 0x58 | calculator | 1D 00 00 |
| 0x59 | my_computer | 23 00 00 |
| 0x20 | cut | 11 01 1B (Ctrl+X) |
| 0x21 | copy | 11 01 06 (Ctrl+C) |
| 0x22 | paste | 11 01 19 (Ctrl+V) |
| 0x23 | open | 11 01 12 (Ctrl+O) |
| 0x24 | save | 11 01 16 (Ctrl+S) |
| 0x25 | find | 11 01 09 (Ctrl+F) |
| 0x26 | redo | 11 01 1C (Ctrl+Y) |
| 0x27 | undo **[INF]** | 11 01 1D (Ctrl+Z) |
| 0x28 | select_all | 11 01 04 (Ctrl+A) |
| 0x29 | print | 11 01 13 (Ctrl+P) |
| 0x2A | close_window | 11 04 3D (Alt+F4) |
| 0x2B | swap_windows | 11 04 2B (Alt+Tab) |
| 0x2C | show_desktop | 11 08 07 (Win+D) |
| 0x2D | run_command | 11 08 15 (Win+R) |
| 0x2E | lock_pc | 11 08 0F (Win+L) |
| 0x2F | **[INF]** nuevo | 11 01 11 (Ctrl+N) |
| 0x30 | **[INF]** zoom + | 11 01 2E (Ctrl+=) |
| 0x31 | **[INF]** zoom − | 11 01 2D (Ctrl+-) |
| 0x32 | screen_capture | 11 0A 16 (Win+Shift+S) |
| 0x34 | **[?]** (por defecto en ranura 8) | 3C 00 00 |
| 0x36 / 0x37 / 0x38 | **[INF]** perfil ciclo / + / − | 34 / 35 / 36 |
| 0x13 / 0x15 / 0x73 | **[?]** | 13 / 2B / 14 |

Patrón firmware **[INF]**: `b0` es el código de acción; `b0 = 0x11` significa "tecla con modificador `b1` y uso HID `b2`", y `b0 = 0x12` significa "macro nº `b2`".

---

## 7. Eventos de estado (input report 0x03)

Formato real (5 bytes, colección `0x0A`) [OBS en hardware según capturas comunitarias, coherente con la DLL]:

```
03 <device_id> <evento> <p1> <p2>
```

- `device_id`: **0x10** en unas unidades X6 y **0x85** en otras. El original compara `code = b[1] | b[2]<<8` contra 0x1010, 0x4010… y por eso **sólo funciona con 0x10**. Esta app decide sólo por el byte de evento.
- La DLL [OBS `0x10001a70`] hace `PostMessage(code = b1|b2<<8, value = b3|b4<<8)`.

| Evento | p1 | p2 | Significado |
|---|---|---|---|
| `0x10` | nivel 1..8 | – | Nivel de DPI cambiado con el botón del ratón |
| `0x20` | intervalo ms | – | Polling cambiado desde el ratón **[INF]** |
| `0x40` (`0x41`) | estado: 1 batería, 2 lleno, 3 cargando | nivel 0..10 (×10 %) | Latido de batería (~1–2 s). Algunas unidades marcan 10 siempre en batería |
| `0x50` | 0 OK / 1 error | id de reporte | **ACK** de SET_FEATURE |
| `0x60` | nivel 1..10 | – | Nivel de batería (poco frecuente) |
| `0x70` | modo << 4 | – | Modo de luz cambiado desde el ratón |
| `0x80` | perfil | – | Perfil interno cambiado |
| `0x11` | – | 0..3 | Vibración (ATKsoft, otros modelos) **[?]** |

La conexión y desconexión de receptor/cable las notifica la DLL (`0x7F00` + 1/2); esta app sondea cada 2 s.

## 8. Valores de fábrica y rangos

Reset de perfil original `0x415a70` [OBS] → `Profile::default()`.

| Campo | Fábrica | Rango UI original |
|---|---|---|
| DPI niveles 1–8 | 800, 1200, 1600, 3200, 5600, 26000, inactivo, inactivo | 50–26000, paso 50 |
| Niveles activos | 1–6 | ≥ 1 |
| Nivel actual | 2 (índice 1) | |
| Colores DPI | rojo, verde, azul, amarillo, cian, magenta, naranja `#FF4000`, blanco | |
| Polling | 1000 Hz | 4 opciones |
| Modo de luz | 5 (Static DPI) | 0–11 |
| Modo de luz BLE | 3 | 0–5 |
| Brillo | 8 | 1–8 |
| Velocidad | 6 | 4–8 |
| Color de luz | verde `#00FF00` | |
| Reposo | 1 (= 0,5 min) | 1–60 (×0,5 min) |
| Reposo profundo | 10 min | 1–60 min |
| Debounce | 4 | 2–25 |
| LOD | 1 mm | 1 / 2 mm |
| Ripple / Angle snap / Motion sync | off / off / **on** | |
| Retardo por defecto de macro | 0x232 = 562 (campo `+0x06`) **[?]** | |

Los rangos proceden de `MS/MS_1/*.xml` (DuiLib) incluidos en el instalador.

---

## 9. Arquitectura de esta aplicación

```
x6-control/
├── Cargo.toml                 workspace
├── crates/
│   ├── x6-protocol/           protocolo puro (sin I/O), 100 % testeable
│   │   ├── profile.rs         modelo Profile + validate() + valores de fábrica
│   │   ├── packets.rs         constructores de reportes, checksum, troceado de macros, diff
│   │   ├── actions.rs         tabla firmware + catálogo de acciones
│   │   ├── events.rs          parser del input report 0x03
│   │   └── keys.rs            usos HID de teclado
│   └── x6-hid/                transporte con hidapi (hidraw / Windows HID)
│       ├── lib.rs             Device (USB o BLE), Link, MonitorMsg, lista de reportes permitidos
│       ├── hid.rs             discover(), HidDevice (ACK por id, reintentos, lectura 0xA0)
│       ├── ble.rs             BleDevice (GATT 0xFEE3/0xFEE4, btleplug)
│       └── bin/x6ctl.rs       CLI: list | ble | packets | default-profile | catalog | apply | reset | read | monitor
├── src-tauri/                 aplicación Tauri v2
│   ├── src/lib.rs             estado, hilo hotplug, comandos, eventos
│   ├── src/store.rs           perfiles en JSON (app_config_dir/profiles.json)
│   └── tauri.conf.json        bundles Linux (deb/rpm/appimage) y Windows (nsis/msi)
├── ui/                        frontend Vite + TypeScript sin framework
│   └── src/
│       ├── main.ts            vistas: DPI, Botones/Macros, Luz, Rendimiento, Energía, Perfiles, Avanzado
│       ├── api.ts             invoke/listen (+ mock si no hay Tauri)
│       ├── mock*.{ts,json}    backend falso para diseñar en el navegador
│       ├── i18n.ts            ES / EN
│       ├── fx/                 efectos visuales y controles animados
│       └── styles.css
├── packaging/linux/70-x6-control.rules
├── tools/re/                  scripts usados para extraer el instalador (§10)
└── technical.md
```

### 9.1 Contrato UI ↔ backend

Comandos (`invoke`):

| Comando | Args | Devuelve |
|---|---|---|
| `get_catalog` | - | `{actions, keys, light_modes}` |
| `get_status` | - | `Status` |
| `get_store` | - | `{active, profiles[{id, profile}], last_applied}` |
| `save_profile` | `id, profile` | - (valida) |
| `create_profile` | `name, profile?` | `id` |
| `delete_profile` | `id` | - |
| `set_active` | `id` | - |
| `apply_profile` | `id, full` | nº de reportes enviados (`full = false` → sólo diferencias) |
| `reset_device` | - | - (0x0C + perfil de fábrica completo) |
| `read_from_device` | - | `Profile` (experimental, §15) |
| `fix_permissions` | - | - (Linux: instala la regla udev con `pkexec`) |
| `preview_packets` | `profile` | `[(sección, hex)]` |

Eventos (`listen`): `device-status` (`Status`), `device-event` (`MonitorMsg`), `apply-progress` (`{done, total}`).

### 9.2 Modelo JSON del perfil

Se obtiene con `x6ctl default-profile`. Las acciones de botón usan `{"type":"function","id":N}`, `{"type":"shortcut","modifiers":M,"key":K}` o `{"type":"macro"}` junto a `macro_def`.

### 9.3 Compilar

```bash
npm ci
npm run tauri dev          # desarrollo
npm run tauri build        # paquetes
cargo test -p x6-protocol  # tests del protocolo
cargo run -p x6-hid --bin x6ctl -- list
npm run dev                # sólo UI en el navegador (backend mock)
```

Consulta los [requisitos de Windows y Linux](README.md) y la [guía de desarrollo](docs/development.md) para instalar dependencias, generar paquetes y verificar cambios.

### 9.4 Cómo añadir una función nueva

1. Si cambia el protocolo: edita `x6-protocol` y añade un test con los bytes esperados.
2. Si es un campo de perfil: añádelo a `Profile` (con `#[serde(default)]` para no romper perfiles guardados), a `types.ts` y a la vista.
3. Si es un reporte nuevo: añade una variante a `Section`, un constructor en `packets.rs` y súmalo a `full_profile` y `diff`.

---

## 10. Cómo se obtuvo todo (reproducible sin REA)

Instalador: `ATTACK SHARK X6 SOFT.exe`, Inno Setup 6.1 (Unicode), SHA-256 `7ebfefbbfea632830f31490126240e089ad64b441ab6c37102b8eb3add94d283`.

1. **Descomprimir** (`tools/re/inno_lzma_carve.py`): busca la firma de chunk `zlb\x1a`, lee las propiedades LZMA1 (5 bytes) y descomprime en crudo con el `lzma` de Python. Sale un único chunk sólido de 8 085 057 bytes con todos los ficheros concatenados.
2. **Separar PEs** (`tools/re/carve_pe.py`): localiza cabeceras MZ/PE y corta por la sección final. Salen ISTask.dll, hiddriver ×2, hidapi.dll, **la app principal (637 440 bytes)**, DuiLib.dll, DuiLib_d.dll, Hook.dll y los runtimes MSVC. Entre medias hay recursos sueltos: XML de interfaz (incluidos los idiomas `lan/*.xml`), PNG y `CONFIG.ini`.
3. **Deshacer el filtro de llamadas de Inno** (`tools/re/inno_unfilter_calls.py`): Inno ≥ 5.2 transforma los operandos E8/E9 (bloques de 64 KiB, dirección relativa al bloque, conmutación del byte alto si el bit 23 está activo). Sin este paso las llamadas apuntan a basura.
   - App principal tras el filtro: SHA-256 `154b825d700231f980883376f332fe78b93d295aa5ce8ef839ab41341aba8f6e`
   - hiddriver tras el filtro: `f9efbf0630218b3e13e894b132d77ceb16113acef1bc841e25af8ce57eac39f4`
4. Desensamblado de esos binarios (§11) y lectura de tablas `.rdata` con `struct` de Python.

```bash
python3 tools/re/inno_lzma_carve.py "ATTACK SHARK X6 SOFT.exe" out/
python3 tools/re/carve_pe.py out/chunk_0012ce00.bin out/
python3 tools/re/inno_unfilter_calls.py out/pe_002a7ffc.bin main.exe
```

Cualquier desensamblador gratuito (Ghidra, Cutter/rizin, IDA Free) sirve para seguir a partir de aquí con las direcciones de §11.

---

## 11. Mapa del software original (referencia)

App principal (`main.exe` tras el filtro, base 0x400000, x86, DuiLib):

| Dirección | Función |
|---|---|
| `0x40e870` | Inicialización de la ventana: busca controles, carga `hiddriver_*.dll`, `Set_VIDPID`, `Open_DevMonitor`, `hid_enumerate` BLE |
| `0x407443..0x40745e` | Constantes VID/PID (`mov [esi+0x60..0x6c]`) |
| `0x4089d0` | WndProc (mensajes `0x52D`–`0x531`, `0x468`, …) |
| `0x40f670` | Refresca la UI desde el perfil (mapa campo → control) |
| `0x4101f0` / `0x410070` | Etiquetas de reposo / reposo profundo |
| `0x411510` | Manejador de opciones: niveles DPI, polling, LOD, ripple, angle, motion |
| `0x412860` | Menú de botón: nombre → id interno |
| `0x413300` / `0x413430` | Conexión del receptor / cable + eventos |
| `0x4135f0` | Decodificador de eventos `0x1010..0x8010` |
| `0x413940` | **Envío** (cable / inalámbrico / BLE, troceado de macros, reintentos) |
| `0x413cf0` | Compara perfil actual y guardado → flags de sucio |
| `0x414060` | **Aplicar** (reset, luz 0x05, polling 0x06, orquestación) |
| `0x4143a0` | Constructor DPI 0x04 |
| `0x414700` | Constructor macro 0x09 |
| `0x4149b0` | Constructor botones 0x08 |
| `0x415a70` | Perfil de fábrica |
| `0x405880` | Envío por BLE GATT |
| `0x41d498` | Tabla de funciones → firmware |
| `0x41d988` / `0x41d9d0` | Valores por defecto de los botones |

`hiddriver.dll` (base 0x10000000): `exp_Set_VIDPID 0x10002370`, `exp_Open_FeatureDevice 0x10002320`, `exp_SetFeature 0x10002340` (= `HidD_SetFeature`), `exp_GetFeature 0x10001f20`, `exp_Open_DevMonitor 0x10002150`, filtro de colección `0x10001d70`, lector de input `0x10001a70`.

Exports de la DLL: `Set_VIDPID(vid, pid)`, `Open_DevMonitor(hwnd, inputMsg, deviceMsg)`, `Close_DevMonitor()`, `Open_FeatureDevice()`, `Close_FeatureDevice()`, `SetFeature(buf, len)`, `GetFeature(buf, len)`.

Otros ficheros del original: `CONFIG.ini` (`[SETTING] lanId`), perfiles `ms_1\pro.data` y macros `ms_1\macro.data` (binario propio; **no** se reutilizan, esta app usa JSON), `Hook.dll` (hook de ratón/teclado global para grabar macros con eventos de ratón; **no** se usa).

---

## 12. Incógnitas y trabajo pendiente

| # | Tema | Estado |
|---|---|---|
| 1 | LOD | El original nunca lo envía. Esta app lo pone en el nibble alto del byte 3 de 0x04 (comunidad: 0 = 1 mm, 1 = 2 mm, 2 = 0,7 mm). Rust-shark midió **sin efecto** en el X6 → marcado como experimental |
| 2 | Byte 3 de macro (`kind`) | Se usa 2 (valor citado por la comunidad); el campo viene de `+0x0C` |
| 3 | Byte 49 de 0x04 (indicador DPI) | El original fija 1. Comunidad: 1 = 3 parpadeos / 2 = fijo / 3 = apagado (o 0/1/2 según ATKsoft) **[?]** |
| 4 | Ids `0x13`, `0x15`, `0x73` | **[?]**; `0x34` → firmware `0x3C` = "tecla de modo" (ATKsoft), `0x36/37/38` → firmware `0x34/35/36` = perfil ciclo / + / − |
| 5 | Modo de luz en BLE | Se envía `ble_light_mode` en el byte 3 cuando el enlace es BLE **[INF]** (el original tiene un combo aparte) |
| 6 | Lectura de configuración (`0xA0`) | Implementada como experimental; no confirmada en este hardware |
| 7 | Ids de feature 0x07, 0x0A, 0x22–0x2E | Sin uso; **0x10 = bootloader** y **0x0B = desvincular receptor** → bloqueados |
| 8 | Firmware PID alternativos | rust-shark menciona `0xFA62`/`0xFA56`, y otro registro X6 con PID cable `0x2055` / BLE `0x0085`. No soportados aún |
| 9b | Evento `0x01` (p1 = p2 = 0) | Llega al abrir el dispositivo; significado **[?]** |
| 9 | Verificación en hardware | DPI y luz **coinciden byte a byte** con capturas reales (tests). **En hardware real (receptor 1d57:fa60, device id 0x10)**: los reportes 0x0C, 0x04, 0x05, 0x06 y 0x08 se enviaron y el ratón los confirmó todos con ACK `ok` (`03 10 50 00 <id>`). El latido de batería llega como `state=1, level=10` en batería (esta unidad siempre reporta 10). Las macros aún no se han probado en hardware |

## 13. Cómo verificar o descubrir más sin REA

- **Sniffer USB en Windows** con el software original: USBPcap + Wireshark, filtro `usbhid.setup.bRequest == 0x09` (SET_REPORT). Cada cambio de la UI original produce los reportes de §5; compáralos con `x6ctl packets perfil.json`.
- **Sniffer en Linux** (por ejemplo, con el original en una VM con passthrough USB): `modprobe usbmon` y Wireshark sobre `usbmonN`.
- **Eventos**: `x6ctl monitor` imprime cada input report decodificado (`MonitorMsg::Event`) o en crudo (`MonitorMsg::Raw`) si no es el id 0x03.
- **Pruebas de hipótesis**: el protocolo es puro y está testeado. Cambia el constructor, añade el test con los bytes esperados y pruébalo con `x6ctl apply`.
- **Descriptor HID**: `cat /sys/class/hidraw/hidraw2/device/report_descriptor | xxd`, o `hid-decode` de *hid-tools*, para conocer los tamaños exactos de cada feature report por id.

---

## 14. Bluetooth LE [OBS `sub_405880`]

- El original enumera `GUID_BLUETOOTHLE_DEVICE_INTERFACE` (`6e3bb679-4372-40c8-9eaa-4509df260cd8`), recorre todos los servicios GATT y elige la característica con UUID corto **`0xFEE3`** (`if (uuid == 0xfee3)`).
- Escribe el **reporte lógico completo** (56 bytes para 0x04, 15 para 0x05, 59 para 0x08, 131 para 0x09…) dentro de una transacción *reliable write* (`BluetoothGATTBeginReliableWrite` → `SetCharacteristicValue` → `EndReliableWrite`).
- Notificaciones en **`0xFEE4`**: `<device_id> <evento> <p1> <p2>` (como el input report 0x03 sin el id). Por BLE **no hay ACK**.
- El polling (0x06) no se envía por BLE.
- El original reconoce la conexión BLE por VID `0x045E` / PID `0x0040`.
- Implementación (`crates/x6-hid/src/ble.rs`, btleplug, Linux/BlueZ y Windows): sólo considera periféricos **ya conectados** por el sistema que expongan 0xFEE3, así que nunca se conecta a dispositivos ajenos. Escribe con *write with response* (BlueZ/WinRT hacen la escritura larga automáticamente). Prioridad de la app: cable > receptor > BLE (BLE se sondea cada 10 s).
- Primero hay que emparejar y conectar el ratón desde la configuración Bluetooth del sistema.

## 15. Lectura de la configuración (experimental)

El software oficial **nunca** lee la configuración (`GetFeature` está exportado pero sin llamadas). La comunidad (ATKsoft, rust-shark) documenta este *handshake*:

```
SET_FEATURE  a0 <id> <len lógica> 00 <param> 00 00 00   (param: 1 = perfil; id de macro para 0x09; 0 para 0x0C)
esperar ~250 ms
GET_FEATURE  a0          → byte 1 == 0x01 ⇒ concedido
GET_FEATURE  <id>        → reporte con el mismo layout que la escritura
```

- Implementado en `HidDevice::read_report` / `read_profile` y decodificado en `packets::decode_*` (con tests de ida y vuelta).
- ⚠ Rust-shark informa de que varias lecturas seguidas (o dos programas leyendo a la vez) **bloquean el receptor ~1 minuto**. Por eso en la UI está en "Avanzado", con confirmación y 400 ms entre lecturas.

## 16. Seguridad: reportes bloqueados

`packets::WRITABLE_REPORTS = [0x04, 0x05, 0x06, 0x08, 0x09, 0x0C, 0xA0]`. El transporte rechaza cualquier otro id (`Error::Forbidden`):

| Id | Riesgo (comunidad) |
|---|---|
| `0x10` | Entra en **modo bootloader** |
| `0x0B` | Versión al leer; al escribir **desvincula el receptor** |
| `0x0A` | Blob de perfil (128 bytes), desconocido |
| `0x07` | "Wake" o vibración, desconocido |

## 17. Contraste con proyectos de código abierto

Proyectos revisados (solo se han usado hechos, sin copiar código):

| Proyecto | Licencia | Aporta / confirma |
|---|---|---|
| [blak0p/attack-shark-linux](https://github.com/blak0p/attack-shark-linux) | MIT | **Capturas USB reales** del software oficial: el 0x04 de fábrica `04380100003f00010f171f3f6f07…010e72` y el 0x05 `050f015003a800ff00010401ff` coinciden **byte a byte** con nuestro encoder (tests `*_matches_hardware_capture`). Formato del ACK, transferencia de 52 bytes |
| [Abosmra/rust-shark](https://github.com/Abosmra/rust-shark) | MIT | Formato `03 dev evt p1 p2`, modos de repetición de macro, códigos de ratón F1/F2, LOD en el nibble alto sin efecto, peligro de 0x10/lecturas, `0x0C` = perfiles |
| [grivia0/ATKsoft](https://github.com/grivia0/ATKsoft) | MIT | Handshake de lectura `0xA0`, códigos F1–F5, acciones firmware (0x34/35/36 perfil, 0x3C modo, 0x40 ciclo de polling), 56 bytes → EPIPE en Linux. Su DPI con tabla PAW3311 **no** coincide con el X6 (el X6 es lineal) |
| [lucasbrito-wdt/attack-shark-configurator](https://github.com/lucasbrito-wdt/attack-shark-configurator) | GPL-3.0 | BLE: 0xFEE3 (reliable write) y 0xFEE4 (notify), confirmado por nuestra decompilación |
| [alexandrewillame/shark-deck](https://github.com/alexandrewillame/shark-deck) | GPL-3.0 | 0x10 = bootloader, 0x0B = desvincular, X6 con device id 0x10 o 0x85 |

Discrepancias resueltas con evidencia del binario oficial:
- **DPI**: lineal `dpi/50 − 1` [OBS `0x4143a0` + captura], no la tabla PAW3311.
- **Byte 3/6 de 0x04**: angle snap (original); LOD sólo en el nibble alto.
- **Velocidad de luz**: `9 − velocidad` [OBS].
- **Debounce**: valor del slider 2–25, con la etiqueta ×2 ms [OBS].
- **Checksum de 0x08**: 16 bits big-endian en 0x39–0x3A [OBS] (ATKsoft sólo escribe el byte bajo).
