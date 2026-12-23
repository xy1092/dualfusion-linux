import { DialogButton, Dropdown } from "@decky/ui";
import { useState } from "react";
import { api, type ProfilePatch } from "../bridge";
import { Choice } from "./Choice";
import { EdgeToggle, Switch, type ProfileProps } from "./Controls";

// Indices are dualfusion_proto button bits; bit 19 is reserved.
const names = ["Up", "Right", "Down", "Left", "Square", "Cross", "Circle", "Triangle",
  "L1", "R1", "L2", "R2", "Create", "Options", "L3", "R3", "PS", "Touch click", "Mute", "",
  "Fn L", "Fn R", "Left Paddle", "Right Paddle"];
const buttons = names.map((label, data) => ({ label, data })).filter(b => b.label);
const targets = [{ label: "Pass through", data: -1 }, { label: "Disabled", data: 0 },
  ...buttons.map(({ label, data }) => ({ label, data: 1 << data }))];

export function BindingsPanel({ profile, change }: ProfileProps) {
  const [source, setSource] = useState(5);
  const { bindings } = profile.button_map;
  const patch = (fields: ProfilePatch) => void change(api.profilePatch(fields, profile.id));

  function mapping(index: number) {
    const current = bindings[index];
    return <div className="df-choice">
      <span>{names[index]}</span>
      <Dropdown menuLabel={names[index] + " target"} rgOptions={targets}
        selectedOption={current.hybrid_key ? undefined : current.base ?? -1}
        strDefaultLabel={current.hybrid_key ? "Shortcut" : "Custom mask"}
        onChange={({ data }) => {
          const next = bindings.slice();
          next[index] = { ...current, base: data === -1 ? null : data, hybrid_key: null };
          patch({ button_map: { bindings: next } });
        }} />
    </div>;
  }

  const light = profile.lightbar_mode;
  return <div className="df-grid df-cards">
    <section>
      <h2>Button bindings</h2>
      <div className="df-choice"><span>Source</span>
        <Dropdown menuLabel="Source button" selectedOption={source} rgOptions={buttons}
          onChange={({ data }) => setSource(data)} /></div>
      {mapping(source)}
      <small>Choosing a target replaces the base shortcut, not hold or combo actions.</small>
      <h2>DualSense Edge · 0DF2</h2>
      <EdgeToggle profile={profile} change={change} />
      {mapping(22)}{mapping(23)}{mapping(20)}{mapping(21)}
    </section>
    <section>
      <h2>Touchpad &amp; output</h2>
      <Choice label="Touchpad mode" value={profile.touchpad.mode}
        options={{ Native: "Native", Mouse: "Mouse", DialScroll: "Dial" }}
        onChange={mode => patch({ touchpad: { mode } })} />
      <Switch label="Split touchpad click" checked={profile.touchpad.touch_split_click}
        onChange={touch_split_click => patch({ touchpad: { touch_split_click } })} />
      <Choice label="Guide method" value={profile.guide_method}
        options={{ Auto: "Auto", Native: "Native", Disabled: "Disabled" }}
        onChange={guide_method => patch({ guide_method })} />
      <Choice label="Lightbar" value={typeof light === "string" ? light : undefined} fallback="Custom RGB"
        options={{ Off: "Off", Blue: "Blue", Emerald: "Emerald", Purple: "Purple", Red: "Red",
          BatteryGradient: "Battery gradient" }}
        onChange={lightbar_mode => patch({ lightbar_mode })} />
      <DialogButton onClick={() => void change(api.desktopPreset(profile.id), "Desktop preset applied")}>
        Apply desktop keyboard &amp; mouse preset
      </DialogButton>
      <small>Replaces keyboard bindings and enables touchpad mouse.</small>
    </section>
  </div>;
}
