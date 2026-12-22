import { ButtonItem, DropdownItem, PanelSection, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { useState } from "react";
import { api, type Change, type Effect, type Profile, type Scope, type StoredEffect } from "../bridge";
import { Choice } from "./Choice";

const presets: Record<string, Effect> = {
  "Off": { mode: "off" },
  "Feedback": { mode: "feedback", position: 2, strength: 2 },
  "Hair Trigger": { mode: "feedback", position: 0, strength: 8 },
  "Weapon": { mode: "weapon", position: 2, end_position: 6, strength: 5 },
  "Vibration": { mode: "vibration", position: 2, amplitude: 5, frequency_hz: 24 },
  "Slope Feedback": { mode: "slope_feedback", position: 1, end_position: 8, strength: 2, end_strength: 8 },
};
const passthrough = "Game Passthrough";

function fromProfile(stored: StoredEffect): Effect {
  if (stored === "Off") return { mode: "off" };
  if ("Feedback" in stored) {
    const { start_pos, force } = stored.Feedback;
    return { mode: "feedback", position: start_pos, strength: force };
  }
  if ("Weapon" in stored) {
    const { start_pos, end_pos, force } = stored.Weapon;
    return { mode: "weapon", position: start_pos, end_position: end_pos, strength: force };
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

function parameters(effect: Effect, update: (effect: Effect) => void) {
  if (!("position" in effect)) return null;
  const slider = (label: string, value: number, min: number, max: number, onChange: (v: number) => void) =>
    <PanelSectionRow>
      {min >= max ? <span>{label} · {max}</span> :
        <SliderField label={label} value={value} min={min} max={max} step={1} showValue onChange={onChange} />}
    </PanelSectionRow>;
  const weapon = effect.mode === "weapon";
  return <>
    {slider("Start position", effect.position, weapon ? 2 : 0, weapon ? 7 : effect.mode === "slope_feedback" ? 8 : 9,
      position => update("end_position" in effect
        ? { ...effect, position, end_position: Math.max(effect.end_position, position + 1) }
        : { ...effect, position }))}
    {"end_position" in effect && slider("End position", effect.end_position, effect.position + 1, weapon ? 8 : 9,
      end_position => update({ ...effect, end_position }))}
    {"strength" in effect && slider("Strength", effect.strength, 1, 8, strength => update({ ...effect, strength }))}
    {effect.mode === "slope_feedback" && slider("End strength", effect.end_strength, 1, 8,
      end_strength => update({ ...effect, end_strength }))}
    {effect.mode === "vibration" && <>
      {slider("Amplitude", effect.amplitude, 1, 8, amplitude => update({ ...effect, amplitude }))}
      {slider("Frequency (Hz)", effect.frequency_hz, 1, 40, frequency_hz => update({ ...effect, frequency_hz }))}
    </>}
  </>;
}

export function TriggerPanel({ profile, change }: { profile: Profile; change: Change }) {
  const stored = profile.adaptive_triggers;
  const [scope, setScope] = useState<Scope>("profile");
  const [sync, setSync] = useState(stored.sync);
  const [side, setSide] = useState<"left" | "right">("left");
  const [left, setLeft] = useState(() => fromProfile(stored.left));
  const [right, setRight] = useState(() => fromProfile(stored.right));
  const [direct, setDirect] = useState(false);
  const editLeft = sync || side === "left";
  const effect = editLeft ? left : right;
  const update = editLeft ? setLeft : setRight;
  const preset = effect.mode === "feedback" && effect.position === 0 && effect.strength === 8
    ? "Hair Trigger" : Object.keys(presets).find(name => presets[name].mode === effect.mode);
  return <PanelSection title="Adaptive triggers">
    {!direct && <>
      <Choice label="Apply to" options={{ profile: "Current profile", global: "Global override" }}
        value={scope} onChange={setScope} />
      <PanelSectionRow>
        <ToggleField label="Sync L2 and R2" checked={sync} onChange={setSync} />
      </PanelSectionRow>
      {!sync && <Choice label="Edit trigger" value={side} options={{ left: "L2", right: "R2" }}
        onChange={setSide} />}
    </>}
    <PanelSectionRow>
      <DropdownItem layout="below" label={direct || sync ? "L2 + R2 effect" : editLeft ? "L2 effect" : "R2 effect"}
        selectedOption={direct ? passthrough : preset} strDefaultLabel="Custom effect"
        rgOptions={[...Object.keys(presets), passthrough].map(data => ({ data, label: data }))}
        onChange={({ data }) => {
          setDirect(data === passthrough);
          if (data !== passthrough) update(presets[data]);
        }} />
    </PanelSectionRow>
    {!direct && parameters(effect, update)}
    <PanelSectionRow>
      <ButtonItem layout="below" description={direct
        ? "Switch the whole controller to Direct. The game controls both triggers."
        : scope === "global" ? "Overrides all profiles until daemon restart." : "Apply both triggers to this profile."}
        onClick={() => direct
          ? void change(api.mode("direct", "auto"), "Switched to Direct")
          : void change(api.triggers(scope, sync, left, sync ? left : right), "Triggers applied")}>
        {direct ? "Switch to Direct" : "Apply triggers"}
      </ButtonItem>
    </PanelSectionRow>
  </PanelSection>;
}
