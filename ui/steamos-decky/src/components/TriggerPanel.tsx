import { ButtonItem, DropdownItem, PanelSection, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { useEffect, useState } from "react";
import { api, type Change, type Effect, type Profile, type Scope, type StoredEffect } from "../bridge";
import { Choice } from "./Choice";
import { NativeTriggerToggle } from "./NativeTriggerToggle";

const presets: Record<string, StoredEffect> = {
  Off: "Off",
  Feedback: { Feedback: { start_pos: 2, force: 2 } },
  "Hair Trigger": { Feedback: { start_pos: 0, force: 8 } },
  Weapon: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } },
  Bow: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } },
  Vibration: { Vibration: { start_pos: 2, amplitude: 5, frequency_hz: 24 } },
  "Slope Feedback": { SlopeFeedback: { start_pos: 1, end_pos: 8, start_force: 2, end_force: 8 } },
};

function globalEffect(stored: StoredEffect): Effect {
  if (stored === "Off") return { mode: "off" };
  if ("Feedback" in stored) {
    const { start_pos, force } = stored.Feedback;
    return { mode: "feedback", position: start_pos, strength: force };
  }
  if ("Weapon" in stored) {
    const { start_pos, end_pos, force } = stored.Weapon;
    return { mode: "weapon", position: start_pos, end_position: end_pos, strength: force };
  }
  if ("Bow" in stored) {
    // set_triggers v1 has no Bow variant. Match AdaptiveTriggerEffect::encode.
    const { start_zone, end_zone, force, snap } = stored.Bow;
    if (start_zone >= end_zone || end_zone > 8) return { mode: "off" };
    const mask = (1 << start_zone) | (1 << end_zone);
    const strength = Math.min(force, 7) | (Math.min(snap, 7) << 3);
    return { mode: "raw", bytes: [0x22, mask & 255, mask >> 8, strength, 0, 0, 0, 0, 0, 0, 0] };
  }
  if ("Vibration" in stored) {
    const { start_pos, amplitude, frequency_hz } = stored.Vibration;
    return { mode: "vibration", position: start_pos, amplitude, frequency_hz };
  }
  if ("SlopeFeedback" in stored) {
    const { start_pos, end_pos, start_force, end_force } = stored.SlopeFeedback;
    return { mode: "slope_feedback", position: start_pos, end_position: end_pos,
      strength: start_force, end_strength: end_force };
  }
  // Preserve effects authored elsewhere when editing only the other side.
  if ("MultiFeedback" in stored) return { mode: "multi_feedback", ...stored.MultiFeedback };
  if ("MultiVibration" in stored) return { mode: "multi_vibration", ...stored.MultiVibration };
  return { mode: "raw", bytes: stored.Raw };
}

// Recognize only canonical Bow blocks on global readback. Leave other raw effects intact.
function editable(effect: StoredEffect): StoredEffect {
  if (effect === "Off" || !("Raw" in effect)) return effect;
  const [mode, lo, hi, strength, ...rest] = effect.Raw;
  if (mode !== 0x22 || hi > 1 || strength > 63 || rest.some(Boolean)) return effect;
  const mask = lo | (hi << 8);
  const zones = [];
  for (let i = 0; i <= 8; i++) if (mask & (1 << i)) zones.push(i);
  if (zones.length !== 2) return effect;
  return { Bow: { start_zone: zones[0], end_zone: zones[1], force: strength & 7, snap: strength >> 3 } };
}

function presetName(effect: StoredEffect) {
  if (effect === "Off") return "Off";
  if ("Feedback" in effect && effect.Feedback.start_pos === 0 && effect.Feedback.force === 8)
    return "Hair Trigger";
  if ("SlopeFeedback" in effect) return "Slope Feedback";
  return Object.keys(presets).find(name => name in effect);
}

function parameters(effect: StoredEffect, update: (effect: StoredEffect) => void) {
  if (effect === "Off") return null;
  const slider = (label: string, value: number, min: number, max: number, onChange: (v: number) => void) =>
    <PanelSectionRow>
      {min >= max ? <span>{label} · {max}</span> :
        <SliderField label={label} value={value} min={min} max={max} step={1} showValue onChange={onChange} />}
    </PanelSectionRow>;
  const span = (start: number, end: number, min: number, max: number, set: (a: number, b: number) => void) => <>
    {slider("Start position", start, min, max - 1, v => set(v, Math.max(end, v + 1)))}
    {slider("End position", end, start + 1, max, v => set(start, v))}
  </>;
  if ("Bow" in effect) {
    const b = effect.Bow;
    return <>
      {span(b.start_zone, b.end_zone, 0, 8, (start_zone, end_zone) => update({ Bow: { ...b, start_zone, end_zone } }))}
      {slider("Strength", b.force, 0, 7, force => update({ Bow: { ...b, force } }))}
      {slider("Snap", b.snap, 0, 7, snap => update({ Bow: { ...b, snap } }))}
    </>;
  }
  if ("Weapon" in effect) {
    const w = effect.Weapon;
    return <>
      {span(w.start_pos, w.end_pos, 2, 8, (start_pos, end_pos) => update({ Weapon: { ...w, start_pos, end_pos } }))}
      {slider("Strength", w.force, 0, 7, force => update({ Weapon: { ...w, force } }))}
    </>;
  }
  if ("Feedback" in effect) {
    const f = effect.Feedback;
    return <>
      {slider("Start position", f.start_pos, 0, 9, start_pos => update({ Feedback: { ...f, start_pos } }))}
      {slider("Strength", f.force, 1, 8, force => update({ Feedback: { ...f, force } }))}
    </>;
  }
  if ("SlopeFeedback" in effect) {
    const s = effect.SlopeFeedback;
    return <>
      {span(s.start_pos, s.end_pos, 0, 9, (start_pos, end_pos) => update({ SlopeFeedback: { ...s, start_pos, end_pos } }))}
      {slider("Strength", s.start_force, 1, 8, start_force => update({ SlopeFeedback: { ...s, start_force } }))}
      {slider("End strength", s.end_force, 1, 8, end_force => update({ SlopeFeedback: { ...s, end_force } }))}
    </>;
  }
  if ("Vibration" in effect) {
    const v = effect.Vibration;
    return <>
      {slider("Start position", v.start_pos, 0, 9, start_pos => update({ Vibration: { ...v, start_pos } }))}
      {slider("Amplitude", v.amplitude, 1, 8, amplitude => update({ Vibration: { ...v, amplitude } }))}
      {slider("Frequency (Hz)", v.frequency_hz, 1, 40, frequency_hz => update({ Vibration: { ...v, frequency_hz } }))}
    </>;
  }
  return null;
}

type Triggers = Profile["adaptive_triggers"];

export function TriggerPanel({ profile, global, change }: {
  profile: Profile; global: Triggers | null; change: Change;
}) {
  const [scope, setScope] = useState<Scope>("profile");
  const [side, setSide] = useState<"left" | "right">("left");
  const [draft, setDraft] = useState<Triggers>();
  const saved = scope === "global" && global ? global : profile.adaptive_triggers;
  // Unrelated revisions (e.g. native override) return fresh objects with identical effects.
  const triggerKey = JSON.stringify(saved);
  useEffect(() => setDraft(undefined), [profile.id, triggerKey]);
  const current = draft ?? saved;
  const { sync, left, right } = current;
  const editing = sync ? "left" : side;
  const effect = editable(current[editing]);
  const update = (value: StoredEffect) => setDraft({ ...current, [editing]: value });

  function apply() {
    // set_triggers(profile) follows the daemon's editing ID, not necessarily this game.
    const triggers = { sync, left, right: sync ? left : right };
    const request = scope === "global"
      ? api.triggers("global", sync, globalEffect(left), globalEffect(triggers.right))
      : api.profilePatch({ adaptive_triggers: triggers }, profile.id);
    void change(request, "Triggers applied");
  }

  return <PanelSection title="Adaptive triggers">
    <NativeTriggerToggle profile={profile} change={change} />
    <PanelSectionRow>
      <ButtonItem layout="below" disabled={!global} description={global ? "Global override active" : "No global override"}
        onClick={() => void change(api.clearGlobalTriggers(), "Global override cleared")}>
        Clear global triggers
      </ButtonItem>
    </PanelSectionRow>
    <Choice label="Apply to" options={{ profile: "Current profile", global: "Global override" }}
      value={scope} onChange={setScope} />
    <PanelSectionRow>
      <ToggleField label="Sync L2 and R2" checked={sync} onChange={sync => setDraft({ ...current, sync })} />
    </PanelSectionRow>
    {!sync && <Choice label="Edit trigger" value={side} options={{ left: "L2", right: "R2" }}
      onChange={setSide} />}
    <PanelSectionRow>
      <DropdownItem layout="below" label={sync ? "L2 + R2 effect" : side === "left" ? "L2 effect" : "R2 effect"}
        selectedOption={presetName(effect)} strDefaultLabel="Custom effect"
        rgOptions={Object.keys(presets).map(data => ({ data, label: data }))}
        onChange={({ data }) => update(presets[data])} />
    </PanelSectionRow>
    {parameters(effect, update)}
    <PanelSectionRow>
      <ButtonItem layout="below" onClick={apply} description={scope === "global"
        ? "Override all profiles until cleared or the daemon restarts." : "Save both triggers to this profile."}>
        Apply triggers
      </ButtonItem>
    </PanelSectionRow>
  </PanelSection>;
}
