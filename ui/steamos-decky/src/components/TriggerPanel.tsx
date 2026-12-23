import { DialogButton } from "@decky/ui";
import { useEffect, useState } from "react";
import { api, type Axes, type Effect, type Profile, type Scope, type StoredEffect } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";
import { Choice } from "./Choice";
import { ImpulseToggle, Slider, Switch, type ProfileProps } from "./Controls";
import { CurveGraph } from "./CurveGraph";
import { NativeTriggerToggle } from "./NativeTriggerToggle";

function section(start: number, end: number, force: number): StoredEffect {
  return { MultiFeedback: { strengths: Array.from({ length: 10 }, (_, i) =>
    i >= start && i <= end ? force : 0) } };
}

const presets: Record<string, StoredEffect> = {
  Off: "Off",
  Feedback: { Feedback: { start_pos: 2, force: 2 } },
  Section: section(2, 6, 5),
  Weapon: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } },
  Bow: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } },
  Vibration: { Vibration: { start_pos: 2, amplitude: 5, frequency_hz: 24 } },
  SlopeFeedback: { SlopeFeedback: { start_pos: 1, end_pos: 8, start_force: 2, end_force: 8 } },
};

const labels = { Off: "Off", Feedback: "Continuous", Section: "Section", Weapon: "Weapon",
  Bow: "Bow", Vibration: "Vibration", SlopeFeedback: "Slope Feedback" };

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

function asSection(effect: StoredEffect) {
  if (effect === "Off" || !("MultiFeedback" in effect)) return;
  const zones = effect.MultiFeedback.strengths;
  const start = zones.findIndex(Boolean);
  const force = zones[start];
  const end = zones.lastIndexOf(force);
  if (start >= 0 && start < end && zones.every((v, i) => v === (i >= start && i <= end ? force : 0)))
    return { start, end, force };
}

function parameters(effect: StoredEffect, update: (effect: StoredEffect) => void) {
  if (effect === "Off") return null;
  const slider = (label: string, value: number, min: number, max: number, onChange: (v: number) => void) =>
    <Slider label={label} min={min} max={max} value={value} suffix="" onChange={onChange} />;
  const span = (start: number, end: number, min: number, max: number, set: (a: number, b: number) => void) => <>
    {slider("Start zone", start, min, max - 1, v => set(v, Math.max(end, v + 1)))}
    {slider("End zone", end, start + 1, max, v => set(start, v))}
  </>;
  const band = asSection(effect);
  if (band) return <>
    {span(band.start, band.end, 0, 9, (a, b) => update(section(a, b, band.force)))}
    {slider("Force", band.force, 1, 8, v => update(section(band.start, band.end, v)))}
  </>;
  if ("Bow" in effect) {
    const b = effect.Bow;
    return <>
      {span(b.start_zone, b.end_zone, 0, 8, (start_zone, end_zone) => update({ Bow: { ...b, start_zone, end_zone } }))}
      {slider("Force", b.force, 0, 7, force => update({ Bow: { ...b, force } }))}
      {slider("Snap", b.snap, 0, 7, snap => update({ Bow: { ...b, snap } }))}
    </>;
  }
  if ("Weapon" in effect) {
    const w = effect.Weapon;
    return <>
      {span(w.start_pos, w.end_pos, 2, 8, (start_pos, end_pos) => update({ Weapon: { ...w, start_pos, end_pos } }))}
      {slider("Force", w.force, 0, 7, force => update({ Weapon: { ...w, force } }))}
    </>;
  }
  if ("Feedback" in effect) {
    const f = effect.Feedback;
    return <>
      {slider("Start zone", f.start_pos, 0, 9, start_pos => update({ Feedback: { ...f, start_pos } }))}
      {slider("Force", f.force, 1, 8, force => update({ Feedback: { ...f, force } }))}
    </>;
  }
  if ("SlopeFeedback" in effect) {
    const s = effect.SlopeFeedback;
    return <>
      {span(s.start_pos, s.end_pos, 0, 9, (start_pos, end_pos) => update({ SlopeFeedback: { ...s, start_pos, end_pos } }))}
      {slider("Force", s.start_force, 1, 8, start_force => update({ SlopeFeedback: { ...s, start_force } }))}
      {slider("End force", s.end_force, 1, 8, end_force => update({ SlopeFeedback: { ...s, end_force } }))}
    </>;
  }
  if ("Vibration" in effect) {
    const v = effect.Vibration;
    return <>
      {slider("Start zone", v.start_pos, 0, 9, start_pos => update({ Vibration: { ...v, start_pos } }))}
      {slider("Amplitude", v.amplitude, 1, 8, amplitude => update({ Vibration: { ...v, amplitude } }))}
      {slider("Frequency (Hz)", v.frequency_hz, 1, 40, frequency_hz => update({ Vibration: { ...v, frequency_hz } }))}
    </>;
  }
  return null;
}

type Triggers = Profile["adaptive_triggers"];
const shortTravel = Math.round(255 * 0.05);

export function TriggerPanel({ profile, global, change, axes }: ProfileProps & {
  global: Triggers | null; axes?: Axes;
}) {
  const [scope, setScope] = useState<Scope>(global ? "global" : "profile");
  const [draft, setDraft] = useState<Triggers>();
  const saved = scope === "global" && global ? global : profile.adaptive_triggers;
  const triggerKey = JSON.stringify(saved);
  useEffect(() => setDraft(undefined), [scope, triggerKey]);
  const current = draft ?? saved;
  const { sync, left, right } = current;
  const impulse = useSliderPatch(profile.id, change);

  async function apply() {
    const triggers = { sync, left, right: sync ? left : right };
    const request = scope === "global"
      ? api.triggers("global", sync, globalEffect(left), globalEffect(triggers.right))
      : api.profilePatch({ adaptive_triggers: triggers }, profile.id);
    if (await change(request, "Triggers applied")) setDraft(undefined);
  }

  return <>
    <div className="df-grid df-cards">
      {(["left", "right"] as const).map(side => {
        const l2 = side === "left";
        const key = l2 ? "l2_trigger" : "r2_trigger";
        const effect = editable(sync ? left : current[side]);
        const name = effect === "Off" ? "Off" : asSection(effect) ? "Section"
          : Object.keys(labels).find(k => k in effect);
        const update = (value: StoredEffect) => setDraft(sync
          ? { sync, left: value, right: value } : { ...current, [side]: value });
        const toggle = (field: "hair_trigger" | "rapid_trigger", enabled: boolean) =>
          void change(api.profilePatch({ [key]: { [field]: enabled ? shortTravel : null } }, profile.id));
        return <section key={side}>
          <h2>{l2 ? "L2" : "R2"} <small>{sync ? "Synced" : "Independent"}</small></h2>
          <CurveGraph kind="trigger" effect={effect} input={axes && (l2 ? axes.l2 : axes.r2) / 255} />
          <Choice label="Effect" options={labels} value={name} fallback="Custom effect"
            onChange={value => update(presets[value])} />
          {effect !== "Off" && <div className="df-grid df-params">{parameters(effect, update)}</div>}
          <div className="df-grid">
            <Switch label="Hair trigger" checked={profile[key].hair_trigger != null}
              onChange={v => toggle("hair_trigger", v)} />
            <Switch label="Rapid trigger" checked={profile[key].rapid_trigger != null}
              onChange={v => toggle("rapid_trigger", v)} />
          </div>
        </section>;
      })}
    </div>
    <section className="df-deck">
      <Switch label="L2 / R2 Sync" checked={sync} onChange={sync => setDraft({ ...current, sync })} />
      <NativeTriggerToggle profile={profile} change={change} />
      <ImpulseToggle profile={profile} change={change} />
      <Slider label="Impulse Strength" value={impulse.draft?.xbox_impulse_strength ?? profile.xbox_impulse_strength ?? 100}
        onChange={xbox_impulse_strength => impulse.adjust({ xbox_impulse_strength })} />
      <Choice label="Scope" options={{ profile: "Profile", global: "Global" }} value={scope} onChange={setScope} />
      <DialogButton className="df-primary" onClick={apply}>Apply Effects{draft && " *"}</DialogButton>
      <DialogButton disabled={!global} onClick={async () => {
        if (await change(api.clearGlobalTriggers(), "Global override cleared")) setScope("profile");
      }}>{global ? "Clear active global override" : "No global override"}</DialogButton>
      <DialogButton onClick={() => void change(api.test("triggers"))}>Test Trigger Pulse</DialogButton>
    </section>
  </>;
}
