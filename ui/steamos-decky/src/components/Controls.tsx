import { DialogButton, SliderField } from "@decky/ui";
import { useState } from "react";
import { api, notify, useLive, type Change, type Profile, type Snapshot } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";

export interface ProfileProps { profile: Profile; change: Change }

export function Switch({ label, checked, disabled, onChange }: {
  label: string; checked: boolean; disabled?: boolean; onChange: (enabled: boolean) => void;
}) {
  return <DialogButton disabled={disabled} className="df-switch" onClick={() => onChange(!checked)}>
    <span>{label}</span><i role="switch" aria-label={label} aria-checked={checked} />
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
  return <Switch label="Edge Persona · 0DF2" checked={profile.edge_persona ?? false}
    onChange={edge_persona => void change(api.profilePatch({ edge_persona }, profile.id))} />;
}

export function ImpulseToggle({ profile, change }: ProfileProps) {
  return <Switch label="Xbox Series · 0B13 Impulse Triggers" checked={profile.xbox_impulse_triggers ?? true}
    onChange={xbox_impulse_triggers => void change(api.profilePatch({ xbox_impulse_triggers }, profile.id))} />;
}

export function Isolation({ state, change }: { state: Snapshot; change: Change }) {
  return <div>
    <Switch label="Hide Physical Controller" checked={state.hide_physical}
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

  const enabled = info.active_module_jspoll === 1;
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
    <Switch label={busy ? "USB · Applying…" : "USB 1000 Hz"} checked={enabled}
      disabled={busy || !info.can_toggle || !!error || info.active_module_jspoll == null}
      onChange={() => void toggle()} />
    {info.simulated && <small>Simulated · no system change</small>}
    {!info.can_toggle && <small>USB polling unavailable · check helper permissions.</small>}
    {info.can_toggle && info.active_module_jspoll == null && <small>Runtime jspoll unknown.</small>}
    {(error || info.toggle_error) && <small role="alert">{error || info.toggle_error}</small>}
    {detail && <small>Boot jspoll · {info.requested_boot_jspoll ?? "unset"} · Runtime · {info.active_module_jspoll ?? "unknown"}
      {" · USB measured · "}{!info.wired ? "not wired" : info.measured_hz ? info.measured_hz + " Hz" : "waiting"}
      {!info.simulated && " · Runtime only; USB may reconnect."}</small>}
  </div>;
}
