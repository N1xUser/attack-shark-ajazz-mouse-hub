//! Tauri shell: owns the device connection and profile store, and exposes
//! commands/events to the web UI. Protocol logic lives in `x6-protocol`,
//! transports in `x6-hid`.

mod store;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use x6_hid::{discover, hidapi::HidApi, Device, Link, MonitorMsg, X6HidDevice};
use x6_protocol::{actions::ACTION_CATALOG, keys, DeviceEvent, Profile, LIGHT_MODES};

use store::{ProfileEntry, Store, StoreData};

const UDEV_RULE: &str = include_str!("../../packaging/linux/70-x6-control.rules");

#[derive(Debug, Clone, Default, Serialize)]
pub struct Status {
    pub connected: bool,
    pub link: Option<Link>,
    pub product: Option<String>,
    /// Device id byte of the status reports (0x10 or 0x85 on known X6 batches).
    pub device_id: Option<u8>,
    /// Battery in percent when known (10 % steps).
    pub battery: Option<u8>,
    pub charging: bool,
    pub dpi_stage: Option<u8>,
    pub busy: bool,
    /// Linux: the device exists but /dev/hidraw* is not accessible.
    pub needs_permission: bool,
    pub error: Option<String>,
}

#[derive(Default)]
struct Inner {
    device: Option<Arc<Device>>,
    status: Status,
    lost: bool,
}

pub struct AppState {
    inner: Arc<Mutex<Inner>>,
    store: Mutex<Store>,
}

fn emit_status(app: &AppHandle, inner: &Inner) {
    let _ = app.emit("device-status", &inner.status);
}

fn on_monitor(app: &AppHandle, inner: &Arc<Mutex<Inner>>, msg: MonitorMsg) {
    let mut g = inner.lock().unwrap();
    match &msg {
        MonitorMsg::Lost => g.lost = true,
        MonitorMsg::Event { device_id, event } => {
            g.status.device_id = Some(*device_id);
            match event {
                DeviceEvent::DpiStage { stage } => g.status.dpi_stage = Some(*stage),
                DeviceEvent::Battery { level } => g.status.battery = Some(level * 10),
                DeviceEvent::Power { level, charging, full, .. } => {
                    g.status.charging = *charging;
                    if *full {
                        g.status.battery = Some(100);
                    } else if (1..=10).contains(level) {
                        g.status.battery = Some(level * 10);
                    }
                }
                _ => {}
            }
        }
        MonitorMsg::Raw { .. } => {}
    }
    emit_status(app, &g);
    drop(g);
    let _ = app.emit("device-event", &msg);
}

fn callback(app: &AppHandle, inner: &Arc<Mutex<Inner>>) -> x6_hid::Callback {
    let (app, inner) = (app.clone(), inner.clone());
    Box::new(move |m| on_monitor(&app, &inner, m))
}

/// Background thread: (re)connects every two seconds. Priority:
/// cable > 2.4 GHz receiver > Bluetooth LE (BLE probed every 10 s).
fn spawn_hotplug(app: AppHandle, inner: Arc<Mutex<Inner>>) {
    thread::Builder::new()
        .name("x6-hotplug".into())
        .spawn(move || {
            let mut api = match HidApi::new() {
                Ok(a) => a,
                Err(e) => {
                    let mut g = inner.lock().unwrap();
                    g.status.error = Some(format!("HID init failed: {e}"));
                    emit_status(&app, &g);
                    return;
                }
            };
            let mut last_ble_probe = Instant::now() - Duration::from_secs(60);
            loop {
                let _ = api.refresh_devices();
                let found = discover(&api);
                let mut g = inner.lock().unwrap();
                if !g.status.busy {
                    let current = g.device.as_ref().map(|d| d.info());
                    let still_there = match &current {
                        Some(i) if i.link == Link::Ble => !g.lost,
                        Some(i) => found.iter().any(|c| c.path == i.path),
                        None => false,
                    };
                    let better = match (&current, found.first()) {
                        (Some(i), Some(c)) => (c.link as u8) < (i.link as u8),
                        _ => false,
                    };
                    if g.device.is_some() && (g.lost || !still_there || better) {
                        g.device = None;
                        g.lost = false;
                        g.status = Status::default();
                        emit_status(&app, &g);
                    }
                }
                if g.device.is_none() && !g.status.busy {
                    if let Some(c) = found.first() {
                        match X6HidDevice::open(&api, c, callback(&app, &inner)) {
                            Ok(dev) => {
                                g.status = Status {
                                    connected: true,
                                    link: Some(c.link),
                                    product: c.product.clone(),
                                    ..Status::default()
                                };
                                g.device = Some(Arc::new(Device::Hid(dev)));
                            }
                            Err(e) => {
                                let msg = e.to_string();
                                g.status = Status {
                                    needs_permission: cfg!(target_os = "linux") && msg.contains("Permission denied"),
                                    error: Some(msg),
                                    ..Status::default()
                                };
                            }
                        }
                        emit_status(&app, &g);
                    } else if last_ble_probe.elapsed() > Duration::from_secs(10) {
                        last_ble_probe = Instant::now();
                        let cb = callback(&app, &inner);
                        drop(g);
                        let ble = probe_ble(cb);
                        g = inner.lock().unwrap();
                        if g.device.is_none() {
                            if let Some(dev) = ble {
                                let info = dev.info();
                                g.status = Status { connected: true, link: Some(Link::Ble), product: info.product, ..Status::default() };
                                g.device = Some(Arc::new(dev));
                                emit_status(&app, &g);
                            } else if g.status.connected || g.status.needs_permission {
                                g.status = Status::default();
                                emit_status(&app, &g);
                            }
                        }
                    }
                }
                drop(g);
                thread::sleep(Duration::from_secs(2));
            }
        })
        .expect("spawn hotplug");
}

#[cfg(feature = "ble")]
fn probe_ble(cb: x6_hid::Callback) -> Option<Device> {
    match x6_hid::ble::discover(cb) {
        Ok(d) => d.map(Device::Ble),
        Err(e) => {
            log::debug!("BLE probe: {e}");
            None
        }
    }
}

#[cfg(not(feature = "ble"))]
fn probe_ble(_cb: x6_hid::Callback) -> Option<Device> {
    None
}

// ---------------------------------------------------------------- commands

#[derive(Serialize)]
struct Catalog {
    actions: &'static [x6_protocol::ActionInfo],
    keys: &'static [keys::KeyInfo],
    mouse_codes: &'static [keys::KeyInfo],
    light_modes: &'static [&'static str],
    physical_buttons: &'static [x6_protocol::PhysicalButton],
    platform: &'static str,
}

#[tauri::command]
fn get_catalog() -> Catalog {
    Catalog {
        actions: ACTION_CATALOG,
        keys: keys::KEYS,
        mouse_codes: keys::MOUSE_CODES,
        light_modes: &LIGHT_MODES,
        physical_buttons: &x6_protocol::PHYSICAL_BUTTONS,
        platform: std::env::consts::OS,
    }
}

#[tauri::command]
fn get_status(state: State<'_, AppState>) -> Status {
    state.inner.lock().unwrap().status.clone()
}

#[tauri::command]
fn get_store(state: State<'_, AppState>) -> StoreData {
    state.store.lock().unwrap().data.clone()
}

#[tauri::command]
fn save_profile(state: State<'_, AppState>, id: String, profile: Profile) -> Result<(), String> {
    profile.validate().map_err(|e| e.to_string())?;
    let mut s = state.store.lock().unwrap();
    let e = s.data.profiles.iter_mut().find(|e| e.id == id).ok_or("unknown profile")?;
    e.profile = profile;
    s.save()
}

#[tauri::command]
fn create_profile(state: State<'_, AppState>, profile: Option<Profile>, name: String) -> Result<String, String> {
    let mut s = state.store.lock().unwrap();
    let id = s.next_id();
    let mut p = profile.unwrap_or_default();
    p.validate().map_err(|e| e.to_string())?;
    p.name = name;
    s.data.profiles.push(ProfileEntry { id: id.clone(), profile: p });
    s.save()?;
    Ok(id)
}

#[tauri::command]
fn delete_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut s = state.store.lock().unwrap();
    if s.data.profiles.len() <= 1 {
        return Err("at least one profile must remain".into());
    }
    s.data.profiles.retain(|e| e.id != id);
    if s.data.active == id {
        s.data.active = s.data.profiles[0].id.clone();
    }
    s.save()
}

#[tauri::command]
fn set_active(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut s = state.store.lock().unwrap();
    s.get(&id).ok_or("unknown profile")?;
    s.data.active = id;
    s.save()
}

fn current_device(state: &AppState) -> Result<Arc<Device>, String> {
    state.inner.lock().unwrap().device.clone().ok_or_else(|| "no device connected".to_string())
}

fn set_busy(app: &AppHandle, state: &AppState, busy: bool) {
    let mut g = state.inner.lock().unwrap();
    g.status.busy = busy;
    emit_status(app, &g);
}

#[derive(Clone, Serialize)]
struct Progress {
    done: usize,
    total: usize,
}

async fn send_packets(app: &AppHandle, dev: Arc<Device>, pkts: Vec<x6_protocol::Packet>) -> Result<(), String> {
    let state = app.state::<AppState>();
    set_busy(app, &state, true);
    let app2 = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        dev.send_all(&pkts, |done, total| {
            let _ = app2.emit("apply-progress", Progress { done, total });
        })
    })
    .await
    .map_err(|e| e.to_string())?;
    set_busy(app, &state, false);
    res.map_err(|e| e.to_string())
}

/// Write a profile to the mouse. `full = false` sends only changed sections.
#[tauri::command]
async fn apply_profile(app: AppHandle, id: String, full: bool) -> Result<usize, String> {
    let state = app.state::<AppState>();
    let dev = current_device(&state)?;
    let (profile, last) = {
        let s = state.store.lock().unwrap();
        (s.get(&id).cloned().ok_or("unknown profile")?, s.data.last_applied.clone())
    };
    profile.validate().map_err(|e| e.to_string())?;
    let pkts = dev.packets_for(&profile, full, last.as_ref());
    let n = pkts.len();
    send_packets(&app, dev, pkts).await?;
    let mut s = state.store.lock().unwrap();
    s.data.last_applied = Some(profile);
    s.save()?;
    Ok(n)
}

/// Factory settings: 0x0C (profile 1 of 1) followed by the default profile,
/// which is what the official "reset" does.
#[tauri::command]
async fn reset_device(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let dev = current_device(&state)?;
    let pkts = dev.packets_for(&Profile::default(), true, None);
    send_packets(&app, dev, pkts).await?;
    let mut s = state.store.lock().unwrap();
    let active = s.data.active.clone();
    if let Some(e) = s.data.profiles.iter_mut().find(|e| e.id == active) {
        let name = e.profile.name.clone();
        e.profile = Profile { name, ..Profile::default() };
    }
    s.data.last_applied = Some(Profile::default());
    s.save()
}

/// EXPERIMENTAL: read the mouse settings into the active profile.
#[tauri::command]
async fn read_from_device(app: AppHandle) -> Result<Profile, String> {
    let state = app.state::<AppState>();
    let dev = current_device(&state)?;
    let (id, base) = {
        let s = state.store.lock().unwrap();
        (s.data.active.clone(), s.get(&s.data.active).cloned().unwrap_or_default())
    };
    set_busy(&app, &state, true);
    let res = tauri::async_runtime::spawn_blocking(move || dev.read_profile(&base))
        .await
        .map_err(|e| e.to_string())?;
    set_busy(&app, &state, false);
    let p = res.map_err(|e| e.to_string())?;
    let mut s = state.store.lock().unwrap();
    if let Some(e) = s.data.profiles.iter_mut().find(|e| e.id == id) {
        e.profile = p.clone();
    }
    s.data.last_applied = Some(p.clone());
    s.save()?;
    Ok(p)
}

/// Linux: install the udev rule with a graphical admin prompt (pkexec).
#[tauri::command]
async fn fix_permissions(app: AppHandle) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("only needed on Linux".into());
    }
    let tmp = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("70-x6-control.rules");
    std::fs::create_dir_all(tmp.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, UDEV_RULE).map_err(|e| e.to_string())?;
    let script = "install -Dm0644 \"$1\" /etc/udev/rules.d/70-x6-control.rules \
                  && udevadm control --reload-rules \
                  && udevadm trigger --action=change --subsystem-match=hidraw";
    let out = tauri::async_runtime::spawn_blocking(move || {
        std::process::Command::new("pkexec").args(["/bin/sh", "-c", script, "sh"]).arg(&tmp).output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("could not run pkexec: {e}"))?;
    if !out.status.success() {
        return Err(format!("pkexec failed ({}): {}", out.status, String::from_utf8_lossy(&out.stderr).trim()));
    }
    // Give udev a moment to apply ACLs; hotplug reconnects on its own.
    thread::sleep(Duration::from_millis(800));
    Ok(())
}

/// Hex dump of what a profile would send (debug panel).
#[tauri::command]
fn preview_packets(profile: Profile) -> Vec<(String, String)> {
    x6_protocol::packets::full_profile(&profile, true)
        .into_iter()
        .map(|p| {
            let wire = x6_protocol::packets::wire_bytes(&p.bytes);
            (format!("{:?}", p.section), wire.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "))
        })
        .collect()
}

pub fn run() {
    env_logger::init();
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let inner = Arc::new(Mutex::new(Inner::default()));
            app.manage(AppState { inner: inner.clone(), store: Mutex::new(Store::load(dir)) });
            spawn_hotplug(app.handle().clone(), inner);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_catalog,
            get_status,
            get_store,
            save_profile,
            create_profile,
            delete_profile,
            set_active,
            apply_profile,
            reset_device,
            read_from_device,
            fix_permissions,
            preview_packets
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
