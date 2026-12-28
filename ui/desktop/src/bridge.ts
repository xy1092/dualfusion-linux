import { useEffect, useState } from "react";

export const modes = {
  direct: { label: "Direct", color: "#4285F4", glyph: "◎" },
  virtual_ds5: { label: "DS5", color: "#A855F7", glyph: "△" },
  xbox360: { label: "Xbox", color: "#22C55E", glyph: "A" },
  ds4: { label: "DS4", color: "#EF4444", glyph: "○" },
  keyboard: { label: "Keys", color: "#F59E0B", glyph: "K" },
};
export type Mode = keyof typeof modes;
export type Transport = "usb" | "bluetooth";
export type MuteTarget = "controller" | "default_system_mic" | { named_target: string };

export interface Audio {
  enabled: boolean;
  gain: number;
  lowpass_hz: number;
  threshold: number;
  highpass_hz?: number;
  stereo_separation?: number;
}
export interface ControlMeta {
  quick_remap_seq: number;
  radial_open: boolean;
  radial_close_seq: number;
  state_revision: number;
}
export interface PollInfo {
  wired: boolean;
  simulated: boolean;
  requested_boot_jspoll: number | null;
  active_module_jspoll: number | null;
  oc_module_loaded?: boolean;
  measured_hz: number | null;
  can_toggle: boolean;
  pending: boolean;
  toggle_error: string | null;
}
export interface Snapshot extends ControlMeta {
  global_triggers: Profile["adaptive_triggers"] | null;
  model: "dualsense" | "dualsense_edge" | "none";
  transport: Transport | null;
  battery: { percent: number; charging: boolean; full: boolean } | null;
  polling: { hz: number; p50_us: number; p99_us: number };
  active_profile_id: string | null;
  foreground: { app_id: string; title: string; source: string } | null;
  effective_mode: Mode;
  wired_mode: Mode;
  bt_mode: Mode;
  paused: boolean;
  hide_physical: boolean;
  edge_persona?: boolean;
  isolation_degraded?: boolean;
  muted: boolean;
  mute_target: MuteTarget;
  rumble_percent?: number;
  speaker_volume?: number;
  audio_to_haptics: Audio;
  health_warnings: string[];
}
export interface AppSettings {
  auto_switch: boolean;
  hud_enabled: boolean;
  hud_anchor: AppSettings["radial_anchor"];
  language: "zh_cn" | "en" | "system";
  radial_trigger: "MuteHold" | "PsOptions" | "PsCreate" | "TouchOptions" | "L1R1Options" | "Disabled";
  radial_anchor: "center" | "top_left" | "top_center" | "top_right" | "bottom_left" | "bottom_center" | "bottom_right";
  slider_target: "rumble" | "speaker_vol" | "a2h_gain";
  bt_audio_headset: boolean;
  allow_bt_mic: boolean;
  accent_preset?: "champagne" | "aurora" | "cobalt" | "orchid" | "emerald";
  surface_style?: "solid" | "frosted" | "ultra";
  ui_scale?: "compact" | "standard" | "comfortable";
}
export interface ProfileSummary { id: string; name: string; is_global: boolean }
export interface TouchSample { active: boolean; x: number; y: number }
export interface Axes {
  lx: number; ly: number; rx: number; ry: number; l2: number; r2: number;
  buttons?: number;
  touch?: TouchSample[];
  gyro?: [number, number, number];
}
export interface Binding {
  base: number | null;
  hybrid_key?: unknown;
  combo?: number | null;
  hold?: number | null;
  turbo_hz?: number;
}
export interface Trigger {
  hair_trigger: number | null;
  rapid_trigger: number | null;
}
export interface Stick {
  curve: "Linear" | "Precision" | "Dynamic" | "Aggressive" | { Custom: number };
  deadzone: number;
  anti_deadzone: number;
  outer_deadzone: number;
  invert_x?: boolean;
  invert_y?: boolean;
}
export interface Gyro {
  sensitivity: number;
  mode: "Off" | "RightStick" | "Mouse" | "FlickStick";
  activation: "Always" | "HoldL2" | "HoldR2" | "HoldTouch" | "HoldTouchLeft" | "HoldTouchRight" | "ToggleMute";
  trigger_mode: "Hold" | "Suppress" | "Toggle" | "Always";
  bias: [number, number, number];
}
export interface Profile extends ProfileSummary {
  left_stick: Stick;
  right_stick: Stick;
  swap_sticks: boolean;
  button_map: { bindings: Binding[] };
  l2_trigger: Trigger;
  r2_trigger: Trigger;
  gyro: Gyro;
  touchpad: { mode: "Native" | "Mouse" | "DialScroll"; touch_split_click: boolean };
  guide_method: "Auto" | "Native" | "Disabled";
  edge_persona?: boolean;
  xbox_impulse_triggers?: boolean;
  xbox_impulse_strength?: number;
  override_native_triggers: boolean;
  lightbar_mode: "Off" | "Blue" | "Emerald" | "Purple" | "Red" | "BatteryGradient"
    | { CustomRgb: [number, number, number] };
  adaptive_triggers: { sync: boolean; left: StoredEffect; right: StoredEffect };
}
export interface ProfilePatch {
  left_stick?: Partial<Stick>;
  right_stick?: Partial<Stick>;
  swap_sticks?: boolean;
  button_map?: Profile["button_map"];
  l2_trigger?: Partial<Trigger>;
  r2_trigger?: Partial<Trigger>;
  gyro?: Partial<Gyro>;
  touchpad?: Partial<Profile["touchpad"]>;
  guide_method?: Profile["guide_method"];
  edge_persona?: boolean;
  xbox_impulse_triggers?: boolean;
  xbox_impulse_strength?: number;
  override_native_triggers?: boolean;
  adaptive_triggers?: Profile["adaptive_triggers"];
  rumble_percent?: number;
  speaker_volume?: number;
  audio_to_haptics?: Partial<Audio>;
  lightbar_mode?: Profile["lightbar_mode"];
}
export type StoredEffect =
  | "Off"
  | { Feedback: { start_pos: number; force: number } }
  | { Bow: { start_zone: number; end_zone: number; force: number; snap: number } }
  | { Weapon: { start_pos: number; end_pos: number; force: number } }
  | { SlopeFeedback: { start_pos: number; end_pos: number; start_force: number; end_force: number } }
  | { Vibration: { start_pos: number; amplitude: number; frequency_hz: number } }
  | { MultiFeedback: { strengths: number[] } }
  | { MultiVibration: { amplitudes: number[]; frequency_hz: number } }
  | { Raw: number[] };
export type Scope = "profile" | "global";
export type Effect =
  | { mode: "multi_feedback"; strengths: number[] }
  | { mode: "multi_vibration"; amplitudes: number[]; frequency_hz: number }
  | { mode: "raw"; bytes: number[] }
  | { mode: "slope_feedback"; position: number; end_position: number; strength: number; end_strength: number }
  | { mode: "off" }
  | { mode: "feedback"; position: number; strength: number }
  | { mode: "weapon"; position: number; end_position: number; strength: number }
  | { mode: "vibration"; position: number; amplitude: number; frequency_hz: number };

export interface SystemHealth {
  version: string;
  uhid_accessible: boolean;
  uinput_accessible: boolean;
  hidraw_count: number;
  jspoll_ready: boolean;
  pipewire_online: boolean;
  usb_sink_ready: boolean;
  acl_helper_present: boolean;
}
export interface OpsEntry { timestamp_us: number; raw_input: string; mapped_output: string }
export interface Debug {
  packets_31: number;
  packets_32: number;
  packets_36: number;
  mic_packets: number;
  write_errors: number;
  opus_version: string;
  audio_peak_pct?: number;
  haptic_peak_pct?: number;
  mic_peak_pct?: number;
}
export interface Failure { status: "error"; message: string; code: string; hint?: string }
export type Ok = { status: "ok" };
export type Data<T> = Ok & { data: T };
export type State = { status: "state"; data: Snapshot };

// Native wry IPC bridge (window.ipc.postMessage) with HTTP fallback for browser/headless tests.
declare global {
  interface Window {
    ipc?: { postMessage(msg: string): void };
    __DF_REPLY__?: (reqId: number, payload: unknown) => void;
    __DF_REFRESH__?: () => void;
    __DF_SET_PAGE__?: (page: string) => void;
  }
}

let nextReqId = 1;
const pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: unknown) => void; timer: number }>();

window.__DF_REPLY__ = (reqId: number, payload: unknown) => {
  const slot = pending.get(reqId);
  if (!slot) return;
  window.clearTimeout(slot.timer);
  pending.delete(reqId);
  slot.resolve(payload);
};

async function invoke<Result>(method: string, args: unknown[]): Promise<Result | Failure> {
  if (typeof window.ipc?.postMessage === "function") {
    const reqId = nextReqId++;
    return new Promise((resolve, reject) => {
      const timer = window.setTimeout(() => {
        pending.delete(reqId);
        resolve({ status: "error", code: "timeout", message: `RPC timeout: ${method}` });
      }, 4500);
      pending.set(reqId, { resolve: resolve as (v: unknown) => void, reject, timer });
      try {
        window.ipc!.postMessage(JSON.stringify({ reqId, method, args }));
      } catch (err) {
        window.clearTimeout(timer);
        pending.delete(reqId);
        resolve({ status: "error", code: "ipc", message: String(err) });
      }
    });
  }
  const resp = await fetch("/rpc", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ method, args }),
  });
  return resp.json() as Promise<Result | Failure>;
}

function method<Args extends unknown[], Result = Ok>(name: string) {
  return (...args: Args) => invoke<Result>(name, args);
}

export const api = {
  axes: method<[], Data<Axes>>("get_axes"),
  state: method<[], State>("get_state"),
  getControlMeta: method<[], Data<ControlMeta>>("get_control_meta"),
  pollInfo: method<[], Data<PollInfo>>("poll_info"),
  setUsbPolling: method<[enabled: boolean], Data<PollInfo>>("set_usb_polling"),
  start: method<[], State>("start_daemon"),
  profiles: method<[], Ok & { profiles: ProfileSummary[] }>("profile_list"),
  getAppSettings: method<[], Data<AppSettings>>("get_app_settings"),
  setAppSettings: method<[Partial<AppSettings>], Data<AppSettings>>("set_app_settings"),
  resetAppSettings: method<[], Data<AppSettings>>("reset_app_settings"),
  profileGet: method<[profileId?: string], Data<Profile>>("profile_get"),
  profileExport: method<[profileId?: string], Data<{ json: string }>>("profile_export"),
  profileImport: method<[json: string, targetProfileId?: string], Data<Profile>>("profile_import"),
  profilePatch: method<[patch: ProfilePatch, profileId?: string], Data<Profile>>("profile_patch"),
  profileSelect: method<[string], Data<Profile>>("profile_select"),
  profileDelete: method<[string], Data<null>>("profile_delete"),
  desktopPreset: method<[profileId?: string], Data<Profile>>("profile_apply_desktop_preset"),
  clearKeyboardPreset: method<[profileId?: string], Data<Profile>>("profile_clear_keyboard_preset"),
  profileReset: method<[profileId?: string], Data<Profile>>("profile_reset"),
  calibrateGyro: method<[reset?: boolean], Data<Pick<Gyro, "bias">>>("calibrate_gyro"),
  systemHealth: method<[], Data<SystemHealth>>("get_system_health"),
  opsLog: method<[limit?: number], Data<OpsEntry[]>>("get_ops_log"),
  clearOpsLog: method<[], Data<OpsEntry[]>>("clear_ops_log"),
  diagnosticsReport: method<[], Data<{ report: string }>>("get_diagnostics_report"),
  setAudioRoute: method<[headset: boolean]>("set_audio_route"),
  save: method<[string]>("profile_save_for_foreground"),
  mode: method<[Mode, Transport | "auto"]>("set_mode"),
  pause: method<[boolean]>("set_paused"),
  hide: method<[boolean]>("set_hide_physical"),
  rumble: method<[number]>("set_rumble"),
  volume: method<[number]>("set_speaker_volume"),
  muteTarget: method<[MuteTarget], Data<{ muted: boolean }>>("mute_target"),
  mute: method<[boolean, MuteTarget]>("set_mic_mute"),
  audio: method<[boolean, number, number, number, number?, number?]>("set_audio_to_haptics"),
  triggers: method<[Scope, boolean, Effect, Effect]>("set_triggers"),
  clearGlobalTriggers: method<[], Data<null>>("clear_global_triggers"),
  test: method<["haptics_both" | "triggers"]>("trigger_test"),
  chime: method<[]>("speaker_test"),
  debug: method<[], Ok & { data: Debug }>("get_bt_debug"),
  health: method<[], Ok & { overlay: string; warnings: string[] }>("get_daemon_health"),
  windowHide: (): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_hide", [])
      : Promise.resolve({ status: "ok" }),
  windowDrag: (): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_drag", [])
      : Promise.resolve({ status: "ok" }),
  windowSetPin: (pinned: boolean): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_set_pin", [pinned])
      : Promise.resolve({ status: "ok" }),
  windowGetPrefs: (): Promise<Data<{ anchor: string; release_on_hide: boolean }> | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Data<{ anchor: string; release_on_hide: boolean }>>("window_get_prefs", [])
      : Promise.resolve({ status: "ok", data: { anchor: "auto", release_on_hide: true } }),
  windowSetAnchor: (anchor: string): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_set_anchor", [anchor])
      : Promise.resolve({ status: "ok" }),
  windowSetReleaseOnHide: (enabled: boolean): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_set_release_on_hide", [enabled])
      : Promise.resolve({ status: "ok" }),
  windowQuit: (): Promise<Ok | Failure> =>
    typeof window.ipc?.postMessage === "function"
      ? invoke<Ok>("window_quit", [])
      : Promise.resolve({ status: "ok" }),
};

// Lightweight toast pub-sub for desktop notifications.
export interface ToastItem { id: number; text: string; tone?: "ok" | "err" }
let toastSeq = 1;
const toastListeners = new Set<(item: ToastItem) => void>();

export function notify(text: string, tone: "ok" | "err" = "ok") {
  const item: ToastItem = { id: toastSeq++, text, tone };
  for (const listener of toastListeners) listener(item);
}

export function subscribeToasts(listener: (item: ToastItem) => void) {
  toastListeners.add(listener);
  return () => { toastListeners.delete(listener); };
}

export type Change = (operation: Promise<Ok | Failure>, success?: string) => Promise<boolean>;

export function useLive<T>(read: () => Promise<T>, enabled = true, interval = 1000) {
  const [value, setValue] = useState<T>();
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    if (!enabled) return;
    let disposed = false;
    let timer: ReturnType<typeof setTimeout>;
    async function refresh() {
      try {
        const next = await read();
        if (!disposed) {
          setValue(next);
          setError("");
        }
      } catch (err) {
        if (!disposed) setError(String(err));
      } finally {
        if (!disposed && interval > 0) timer = setTimeout(refresh, interval);
      }
    }
    void refresh();
    return () => { disposed = true; clearTimeout(timer); };
  }, [read, enabled, interval, revision]);
  return { value, setValue, error, reload: () => setRevision(n => n + 1) };
}

export async function run(operation: Promise<Ok | Failure>, success?: string) {
  try {
    const reply = await operation;
    if (reply.status === "error") {
      notify(reply.message, "err");
      return false;
    }
    if (success) notify(success, "ok");
    return true;
  } catch (err) {
    notify(String(err), "err");
    return false;
  }
}
