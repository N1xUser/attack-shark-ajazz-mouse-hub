type Dict = Record<string, string>;

const es: Dict = {
  app_title: "Attack Shark Mouse Hub",
  app_subtitle: "X6 / X11 / X1",
  model_label: "Modelo",
  link_wired: "Cable USB", link_dongle: "Receptor 2.4 GHz", link_ble: "Bluetooth",
  searching: "Buscando el ratón...", charging: "Cargando", battery: "Batería", battery_unknown: "Nivel desconocido: este ratón solo informa la batería real mientras carga", device_id: "ID",
  tab_dpi: "DPI", tab_buttons: "Botones", tab_lighting: "LED", tab_performance: "Sensor",
  tab_power: "Energía", tab_profiles: "Perfiles", tab_advanced: "Avanzado",
  apply: "Aplicar", applying: "Aplicando", applied: "Configuración aplicada", up_to_date: "Todo sincronizado",
  unsaved: "Cambios pendientes",
  perm_title: "Linux necesita permiso para hablar con el ratón",
  perm_body: "Instala una regla udev que da acceso al receptor y al cable solo a tu usuario. Se te pedirá la contraseña de administrador una vez.",
  perm_btn: "Conceder acceso", perm_ok: "Permisos instalados, reconectando...", perm_manual: "O manualmente:",
  dpi_one_required: "Deja al menos un nivel DPI activo.",
  stage: "Nivel", active_stage: "Nivel activo", color: "Color", dpi_hint: "Arrastra o escribe un valor dentro del rango del sensor.",
  polling: "Frecuencia de sondeo", lod: "Distancia de levantamiento", lod_note: "Disponible en sensores PAW3395 / X1 (experimental en X6).",
  ripple: "Control de ondulación", angle_snap: "Corrección de ángulo", motion_sync: "Motion Sync",
  debounce: "Respuesta de botones", on: "Sí", off: "No",
  mode: "Efecto", brightness: "Brillo", speed: "Velocidad", ble_mode: "Efecto en Bluetooth",
  brightness_note: "El brillo solo se aplica en los efectos estáticos.",
  sleep: "Reposo", deep_sleep: "Reposo profundo", minutes: "min",
  sleep_note: "Tiempo sin uso antes de apagar la luz y, después, de dormir el ratón.",
  profiles: "Perfiles", new_profile: "Nuevo", duplicate: "Duplicar", delete: "Eliminar",
  rename: "Renombrar", import: "Importar", export: "Exportar", reset_device: "Restaurar fábrica",
  reset_confirm: "¿Restaurar el ratón a los valores de fábrica?",
  slot: "Ranura", action: "Acción", key: "Tecla", modifiers: "Modificadores", press_key: "Pulsa una combinación...",
  macro: "Macro", macro_name: "Nombre", loops: "Repeticiones", repeat_mode: "Reproducción",
  rm_0: "N veces", rm_1: "Hasta pulsar otra tecla", rm_2: "Mientras se mantiene",
  record: "Grabar", stop: "Detener", add_mouse: "Añadir clic", clear: "Vaciar", delay: "ms",
  macro_empty: "Graba pulsaciones de teclado o añade clics de ratón.",
  packets: "Reportes HID", packets_note: "Bytes exactos que se enviarán (tamaño del descriptor HID).",
  apply_all: "Reenviar todo", apply_all_note: "Envía todas las secciones aunque no hayan cambiado.",
  read_title: "Leer del ratón", read_btn: "Leer configuración",
  read_warn: "Experimental. El software oficial nunca lee la configuración; algunos usuarios reportan que varias lecturas seguidas bloquean el receptor durante ~1 minuto.",
  read_ok: "Configuración leída del ratón",
  mock_mode: "Modo demo", unconfirmed: "función inferida",
  cat_mouse: "Ratón", cat_dpi: "DPI y luz", cat_keyboard: "Teclado", cat_media: "Multimedia",
  cat_browser: "Navegador", cat_system: "Sistema", cat_edit: "Edición", cat_advanced: "Avanzado",
  hz125: "125 Hz", hz250: "250 Hz", hz500: "500 Hz", hz1000: "1000 Hz",
  hz2000: "2000 Hz", hz4000: "4000 Hz", hz8000: "8000 Hz",
  hz125_d: "Ahorro", hz250_d: "Oficina", hz500_d: "Juego", hz1000_d: "E-sports",
  hz2000_d: "2K", hz4000_d: "4K", hz8000_d: "8K",
  hint_slots: "Haz clic en un botón del ratón.",
  btn_left: "Clic izquierdo", btn_right: "Clic derecho", btn_wheel: "Rueda",
  btn_side_front: "Lateral delantero", btn_side_rear: "Lateral trasero",
  btn_top_front: "Central delantero", btn_top_rear: "Central trasero",
  btn_dpi: "Botón DPI",
  button: "Botón", show_hidden: "Mostrar ranuras ocultas",
  hidden_note: "Ranuras que existen en el firmware pero no son botones físicos de este modelo (el software oficial las oculta).",
  default_was: "Por defecto",
  tab_lighting_x6: "LED",
  led_title: "LED indicador",
  led_note: "Por defecto el LED del ratón muestra el color del nivel DPI. La iluminación RGB de la base de carga es independiente y se controla con su botón táctil.",
  dpi_color: "Color del LED",
  terminal: "Terminal", last_used: "últimas opciones", term_empty: "sin comandos todavía",
  menu_title: "Configuración", menu_device: "Dispositivo", menu_tuning: "Rendimiento", menu_system: "Sistema",
};

const en: Dict = {
  app_title: "Attack Shark Mouse Hub",
  app_subtitle: "X6 / X11 / X1",
  model_label: "Model",
  link_wired: "USB cable", link_dongle: "2.4 GHz receiver", link_ble: "Bluetooth",
  searching: "Looking for the mouse...", charging: "Charging", battery: "Battery", battery_unknown: "Unknown level: this mouse only reports its real battery while charging", device_id: "ID",
  tab_dpi: "DPI", tab_buttons: "Buttons", tab_lighting: "LED", tab_performance: "Sensor",
  tab_power: "Power", tab_profiles: "Profiles", tab_advanced: "Advanced",
  apply: "Apply", applying: "Applying", applied: "Settings applied", up_to_date: "Everything in sync",
  unsaved: "Pending changes",
  perm_title: "Linux needs permission to talk to the mouse",
  perm_body: "Installs a udev rule that grants the receiver and cable to your user only. You will be asked for the admin password once.",
  perm_btn: "Grant access", perm_ok: "Permissions installed, reconnecting...", perm_manual: "Or manually:",
  dpi_one_required: "Keep at least one DPI stage enabled.",
  stage: "Stage", active_stage: "Active stage", color: "Colour", dpi_hint: "Drag or type a value within the sensor range.",
  polling: "Polling rate", lod: "Lift-off distance", lod_note: "Available on PAW3395 / X1 sensors (experimental on X6).",
  ripple: "Ripple control", angle_snap: "Angle snapping", motion_sync: "Motion Sync",
  debounce: "Button response", on: "On", off: "Off",
  mode: "Effect", brightness: "Brightness", speed: "Speed", ble_mode: "Effect over Bluetooth",
  brightness_note: "Brightness only applies to the static effects.",
  sleep: "Sleep", deep_sleep: "Deep sleep", minutes: "min",
  sleep_note: "Idle time before the light turns off and, later, the mouse sleeps.",
  profiles: "Profiles", new_profile: "New", duplicate: "Duplicate", delete: "Delete",
  rename: "Rename", import: "Import", export: "Export", reset_device: "Factory reset",
  reset_confirm: "Reset the mouse to factory settings?",
  slot: "Slot", action: "Action", key: "Key", modifiers: "Modifiers", press_key: "Press a combination...",
  macro: "Macro", macro_name: "Name", loops: "Repeat", repeat_mode: "Playback",
  rm_0: "N times", rm_1: "Until another key", rm_2: "While held",
  record: "Record", stop: "Stop", add_mouse: "Add click", clear: "Clear", delay: "ms",
  macro_empty: "Record keystrokes or add mouse clicks.",
  packets: "HID reports", packets_note: "Exact bytes that will be sent (HID descriptor sizes).",
  apply_all: "Resend everything", apply_all_note: "Sends every section even if unchanged.",
  read_title: "Read from mouse", read_btn: "Read settings",
  read_warn: "Experimental. The official software never reads settings back; some users report that several reads in a row stall the receiver for ~1 minute.",
  read_ok: "Settings read from the mouse",
  mock_mode: "Demo mode", unconfirmed: "inferred function",
  cat_mouse: "Mouse", cat_dpi: "DPI & light", cat_keyboard: "Keyboard", cat_media: "Media",
  cat_browser: "Browser", cat_system: "System", cat_edit: "Edit", cat_advanced: "Advanced",
  hz125: "125 Hz", hz250: "250 Hz", hz500: "500 Hz", hz1000: "1000 Hz",
  hz2000: "2000 Hz", hz4000: "4000 Hz", hz8000: "8000 Hz",
  hz125_d: "Power saving", hz250_d: "Office", hz500_d: "Gaming", hz1000_d: "E-sports",
  hz2000_d: "2K", hz4000_d: "4K", hz8000_d: "8K",
  hint_slots: "Click a button on the mouse.",
  btn_left: "Left click", btn_right: "Right click", btn_wheel: "Wheel",
  btn_side_front: "Side front", btn_side_rear: "Side rear",
  btn_top_front: "Centre front", btn_top_rear: "Centre rear",
  btn_dpi: "DPI button",
  button: "Button", show_hidden: "Show hidden slots",
  hidden_note: "Slots that exist in the firmware but are not physical buttons on this model (the official software hides them).",
  default_was: "Default",
  tab_lighting_x6: "LED",
  led_title: "Indicator LED",
  led_note: "By default the mouse LED shows the colour of the DPI stage. The charging dock RGB is independent and controlled with its touch button.",
  dpi_color: "LED colour",
  terminal: "Terminal", last_used: "last used", term_empty: "no commands yet",
  menu_title: "Configuration", menu_device: "Device", menu_tuning: "Performance", menu_system: "System",
};

const actionsEs: Dict = {
  left_click: "Clic izquierdo", right_click: "Clic derecho", wheel_click: "Clic rueda", forward: "Adelante",
  backward: "Atrás", double_click: "Doble clic", fire_button: "Disparo rápido", easy_aim: "Apuntado fácil",
  scroll_up: "Rueda arriba", scroll_down: "Rueda abajo", tilt_left: "Inclinar izquierda", tilt_right: "Inclinar derecha",
  button_off: "Desactivado", dpi_cycle: "Ciclo DPI", dpi_up: "DPI +", dpi_down: "DPI -", led_loop: "Ciclo de luz",
  shortcut: "Tecla / combinación", macro: "Macro", media_player: "Reproductor", play_pause: "Reproducir / pausa",
  media_stop: "Detener", previous_track: "Pista anterior", next_track: "Pista siguiente", volume_up: "Volumen +",
  volume_down: "Volumen -", mute: "Silencio", browser_home: "Inicio", browser_favorites: "Favoritos",
  browser_forward: "Navegador adelante", browser_backward: "Navegador atrás", browser_stop: "Detener carga",
  browser_refresh: "Recargar", browser_search: "Buscar", email: "Correo", calculator: "Calculadora",
  my_computer: "Mi equipo", cut: "Cortar", copy: "Copiar", paste: "Pegar", open: "Abrir", save: "Guardar",
  find: "Buscar", redo: "Rehacer", undo: "Deshacer", select_all: "Seleccionar todo", print: "Imprimir",
  new: "Nuevo", zoom_in: "Acercar", zoom_out: "Alejar", close_window: "Cerrar ventana",
  swap_windows: "Cambiar ventana", show_desktop: "Mostrar escritorio", run_command: "Ejecutar",
  lock_pc: "Bloquear PC", screen_capture: "Captura de pantalla", profile_cycle: "Ciclo de perfil",
  profile_up: "Perfil +", profile_down: "Perfil -", factory_0x34: "Tecla de modo",
};

const lightEs: Dict = {
  off: "Apagado", static: "Estático", breathing: "Respiración", neon: "Neón", color_breathing: "Respiración color",
  static_dpi: "Color por DPI", breathing_dpi: "Respiración por DPI", rainbow_wave: "Onda arcoíris",
  lightning: "Relámpago", static_mixed: "Multicolor", marquee: "Marquesina", marquee_2: "Marquesina 2",
};

const actionsEn: Dict = {
  dpi_cycle: "DPI cycle", dpi_up: "DPI +", dpi_down: "DPI -", led_loop: "Light cycle", factory_0x34: "Mode key",
  shortcut: "Key / combination", previous_track: "Previous track", play_pause: "Play / pause",
};
const lightEn: Dict = { static_dpi: "DPI colour", breathing_dpi: "Breathing DPI", static_mixed: "Multicolour", color_breathing: "Colour breathing" };

const pretty = (k: string) => k.replace(/_/g, " ").replace(/\b\w/g, (c) => c.toUpperCase());

function storageGet(k: string): string | null {
  try { return localStorage.getItem(k); } catch { return null; }
}

let lang: "es" | "en" = (storageGet("lang") as "es" | "en") ?? (navigator.language.startsWith("es") ? "es" : "en");

export const i18n = {
  get lang() { return lang; },
  set(l: "es" | "en") { lang = l; try { localStorage.setItem("lang", l); } catch {} },
};

export const t = (k: string) => (lang === "es" ? es : en)[k] ?? en[k] ?? k;
export const tAction = (k: string) => (lang === "es" ? actionsEs[k] : actionsEn[k]) ?? pretty(k);
export const tLight = (k: string) => (lang === "es" ? lightEs[k] : lightEn[k]) ?? pretty(k);
