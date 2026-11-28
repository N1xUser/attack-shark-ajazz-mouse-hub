// Mirrors the serde types of crates/x6-protocol and src-tauri.

export interface Rgb { r: number; g: number; b: number }
export interface DpiStage { enabled: boolean; dpi: number; color: Rgb }
export type PollingRate = "hz125" | "hz250" | "hz500" | "hz1000";
export type Link = "wired" | "dongle" | "ble";

export type ButtonAction =
  | { type: "function"; id: number }
  | { type: "shortcut"; modifiers: number; key: number }
  | { type: "macro" };

export interface MacroEvent { code: number; down: boolean; delay_ms: number }
export interface Macro { name: string; loops: number; repeat_mode: number; kind: number; events: MacroEvent[] }
export interface ButtonBinding { action: ButtonAction; macro_def?: Macro | null }

export interface Profile {
  name: string;
  dpi: { stages: DpiStage[]; current: number };
  polling: PollingRate;
  lighting: { mode: number; brightness: number; speed: number; color: Rgb };
  ble_light_mode: number;
  power: { sleep_half_minutes: number; deep_sleep_minutes: number };
  sensor: { lift_off: number; ripple_control: boolean; angle_snap: boolean; motion_sync: boolean; debounce: number };
  buttons: ButtonBinding[];
}

export interface ProfileEntry { id: string; profile: Profile }
export interface StoreData { active: string; profiles: ProfileEntry[]; last_applied?: Profile | null }

export interface Status {
  connected: boolean;
  link: Link | null;
  product: string | null;
  device_id: number | null;
  battery: number | null;
  charging: boolean;
  dpi_stage: number | null;
  busy: boolean;
  needs_permission: boolean;
  error: string | null;
}

export interface ActionInfo { id: number; key: string; category: string; confirmed: boolean }
export interface KeyInfo { usage: number; name: string }
export interface Catalog {
  actions: ActionInfo[];
  keys: KeyInfo[];
  mouse_codes: KeyInfo[];
  light_modes: string[];
  physical_buttons: { number: number; slot: number; key: string }[];
  platform: string;
}
