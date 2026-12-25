import { DialogButton, SliderField } from "@decky/ui";
import { useState } from "react";
import { api, notify, useLive, type Change, type Profile, type Snapshot } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";

export interface ProfileProps { profile: Profile; change: Change }

const icons = {
  hide: "M12 2l9 3v6q0 7-9 11Q3 18 3 11V5z M8 12l3 3 5-6",
  usb: "M12 21V3m-3 3 3-3 3 3M12 17l-6-5V9m6 5 6-5V6m-1 0h2v2h-2z",
  edge: "M7 6h10q3 0 4 5l1 6q-1 4-6-1H8q-5 5-6 1l1-6q1-5 4-5 M6 11h4m-2-2v4m7-1h.1M18 10h.1",
  audio: "M3 10v4m4-8v12m5-16v20m5-16v12m4-8v4",
};

export function Switch({ label, icon, status, checked, disabled, onChange }: {
  icon?: keyof typeof icons; status?: string;
  label: string; checked: boolean; disabled?: boolean; onChange: (enabled: boolean) => void;
}) {
  return <DialogButton disabled={disabled} className="df-switch" onClick={() => onChange(!checked)}>
    {icon && <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d={icons[icon]} /></svg>}
    <span>{label}{status && <small>{status}</small>}</span>
    <i role="switch" aria-label={label} aria-checked={checked} />
  </DialogButton>;
}

export function Slider({ label, value, onChange, min = 0, max = 100, suffix = "%", step = 1 }: {
  label: string; value: number; onChange: (v: number) => void;
  min?: number; max?: number; suffix?: string; step?: number;
}) {
  return <div className="df-slider">
    {min === max ? <span>{label} · {value}{suffix}</span> :
      <SliderField layout="inline" bottomSeparator="none" label={label} min={min} max={max} step={step}
        value={Number(value.toFixed(2))} showValue={value !== -1} valueSuffix={suffix} onChange={onChange} />}
  </div>;
}

export function Levels({ state, profile, change }: ProfileProps & { state: Snapshot }) {
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const volume = draft?.speaker_volume ?? state.speaker_volume ?? -1;
  return <>
    <Slider label="Rumble intensity" value={draft?.rumble_percent ?? state.rumble_percent ?? 100}
      onChange={rumble_percent => adjust({ rumble_percent })} />
    <Slider label={volume === -1 ? "Speaker · Auto" : "Speaker volume"} min={-1} value={volume}
      onChange={speaker_volume => adjust({ speaker_volume })} />
  </>;
}

export function EdgeToggle({ profile, change }: ProfileProps) {
  return <Switch icon="edge" label="Edge · 0DF2" checked={profile.edge_persona ?? false}
    onChange={edge_persona => void change(api.profilePatch({ edge_persona }, profile.id))} />;
}

export function ImpulseToggle({ profile, change }: ProfileProps) {
  return <Switch label="Xbox · 0B13 Impulse Triggers" checked={profile.xbox_impulse_triggers ?? true}
    onChange={xbox_impulse_triggers => void change(api.profilePatch({ xbox_impulse_triggers }, profile.id))} />;
}

export function Isolation({ state, change }: { state: Snapshot; change: Change }) {
  return <div>
    <Switch icon="hide" label="Hide Physical" checked={state.hide_physical}
      onChange={enabled => void change(api.hide(enabled))} />
    {state.hide_physical && state.isolation_degraded &&
      <small role="alert">Partial isolation · games may still see the physical controller.</small>}
  </div>;
}

export function UsbPolling({ detail = false }: { detail?: boolean }) {
  const [sending, setSending] = useState(false);
  const poll = useLive(api.pollInfo, !sending);
  const info = poll.value?.status === "ok" ? poll.value.data : undefined;
  const error = poll.error || (poll.value?.status === "error" && poll.value.message);
  if (!info) return <small>{error || "Reading USB polling…"}</small>;

  // A requested interval is not evidence of a measured 1 kHz link.
  const enabled = info.active_module_jspoll === 1;
  const oc = info.oc_module_loaded == null ? "OC ?" : info.oc_module_loaded ? "OC loaded" : "No OC";
  const rate = !info.wired ? "Not wired" : info.measured_hz ? info.measured_hz + " Hz" : "Waiting";
  const status = `${oc} · jspoll ${info.active_module_jspoll ?? "?"}\n${info.simulated ? "Simulated" : "Measured"} · ${rate}`;
  const busy = sending || info.pending;
  async function toggle() {
    setSending(true);
    try {
      const reply = await api.setUsbPolling(!enabled);
      if (reply.status === "error") notify(reply.message);
      else poll.setValue(reply);
    } catch (err) {
      notify(String(err));
    } finally {
      setSending(false);
    }
  }

  return <div>
    <Switch icon="usb" label={busy ? "USB · Applying…" : "USB 1000 Hz"} status={status} checked={enabled}
      disabled={busy || !info.can_toggle || !!error || info.active_module_jspoll == null}
      onChange={() => void toggle()} />
    {!info.can_toggle && <small>USB polling unavailable · check helper permissions.</small>}
    {info.can_toggle && info.active_module_jspoll == null && <small>Runtime jspoll unknown.</small>}
    {(error || info.toggle_error) && <small role="alert">{error || info.toggle_error}</small>}
    {detail && <small>Boot jspoll · {info.requested_boot_jspoll ?? "unset"}
      {info.simulated ? " · No system change" : " · Runtime only; USB may reconnect."}</small>}
  </div>;
}
