import { callable, toaster } from "@decky/api";
import { useEffect, useState } from "react";

export const modes = {
  direct: { label: "Direct", color: "#38BDF8", glyph: "◎" },
  xbox360: { label: "Xbox 360", color: "#10B981", glyph: "A" },
  ds4: { label: "DS4", color: "#F43F5E", glyph: "○" },
  keyboard: { label: "Keyboard", color: "#F59E0B", glyph: "K" },
  virtual_ds5: { label: "Virtual DS5", color: "#6366F1", glyph: "△" },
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
export interface Snapshot {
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
  muted: boolean;
  mute_target: MuteTarget;
  rumble_percent?: number;
  speaker_volume?: number;
  audio_to_haptics: Audio;
  health_warnings: string[];
}
export type Effect =
  | { mode: "off" }
  | { mode: "feedback"; position: number; strength: number }
  | { mode: "weapon"; position: number; end_position: number; strength: number }
  | { mode: "vibration"; position: number; amplitude: number; frequency_hz: number };
interface Debug {
  packets_31: number;
  packets_32: number;
  packets_36: number;
  mic_packets: number;
  write_errors: number;
  opus_version: string;
}
interface Failure { status: "error"; message: string; code: string; hint?: string }
type Ok = { status: "ok" };
type State = { status: "state"; data: Snapshot };
function method<Args extends unknown[], Result = Ok>(name: string) {
  return callable<Args, Result | Failure>(name);
}

export const api = {
  state: method<[], State>("get_state"),
  start: method<[], State>("start_daemon"),
  profiles: method<[], Ok & { profiles: { id: string; name: string }[] }>("profile_list"),
  save: method<[string]>("profile_save_for_foreground"),
  mode: method<[Mode, Transport | "auto"]>("set_mode"),
  pause: method<[boolean]>("set_paused"),
  hide: method<[boolean]>("set_hide_physical"),
  rumble: method<[number]>("set_rumble"),
  volume: method<[number]>("set_speaker_volume"),
  mute: method<[boolean, MuteTarget]>("set_mic_mute"),
  audio: method<[boolean, number, number, number, number?, number?]>("set_audio_to_haptics"),
  triggers: method<["profile", boolean, Effect, Effect]>("set_triggers"),
  test: method<["haptics_both" | "triggers"]>("trigger_test"),
  chime: method<[]>("speaker_test"),
  debug: method<[], Ok & { data: Debug }>("get_bt_debug"),
  health: method<[], Ok & { overlay: string; warnings: string[] }>("get_daemon_health"),
};

export function notify(body: string) {
  toaster.toast({ title: "DualFusion", body });
}

export type Change = (operation: Promise<Ok | Failure>, success?: string) => Promise<boolean>;

// Do not overlap reads on a slow backend or apply stale responses after navigation.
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
  return { value, error, reload: () => setRevision(n => n + 1) };
}

export async function run(operation: Promise<Ok | Failure>, success?: string) {
  try {
    const reply = await operation;
    if (reply.status === "error") {
      notify(reply.message);
      return false;
    }
    if (success) notify(success);
    return true;
  } catch (err) {
    notify(String(err));
    return false;
  }
}
