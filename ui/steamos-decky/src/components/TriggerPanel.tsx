import { ButtonItem, DropdownItem, PanelSection, PanelSectionRow, ToggleField } from "@decky/ui";
import { useState } from "react";
import { api, type Change, type Effect } from "../bridge";

const effects: Record<string, Effect> = {
  "Off": { mode: "off" },
  "Light Resistance": { mode: "feedback", position: 2, strength: 2 },
  "Hair Trigger": { mode: "feedback", position: 0, strength: 8 },
  "Weapon Click": { mode: "weapon", position: 2, end_position: 6, strength: 5 },
  "Machine Pulse": { mode: "vibration", position: 2, amplitude: 5, frequency_hz: 24 },
};
const passthrough = "Game Passthrough";
const options = Object.keys(effects).map(data => ({ data, label: data }));

export function TriggerPanel({ change }: { change: Change }) {
  const [sync, setSync] = useState(true);
  const [left, setLeft] = useState("Off");
  const [right, setRight] = useState("Off");
  // v1 has no passthrough trigger DTO. Native Direct is a whole-controller
  // operation, never a per-side "off" effect or a fabricated wire value.
  const direct = left === passthrough;
  return <PanelSection title="Adaptive trigger presets">
    <PanelSectionRow>
      <DropdownItem label={sync || direct ? "L2 + R2" : "L2"} layout="below" selectedOption={left}
        rgOptions={[...options, { data: passthrough, label: passthrough }]}
        onChange={({ data }) => setLeft(data)} />
    </PanelSectionRow>
    {!direct && <PanelSectionRow>
      <ToggleField label="Sync L2 and R2" checked={sync} onChange={setSync} />
    </PanelSectionRow>}
    {!direct && !sync && <PanelSectionRow>
      <DropdownItem label="R2" layout="below" selectedOption={right} rgOptions={options}
        onChange={({ data }) => setRight(data)} />
    </PanelSectionRow>}
    <PanelSectionRow>
      <ButtonItem layout="below" description={direct
        ? "Switch the whole controller to Direct. The game controls both triggers."
        : "Applies this preset to the current profile."}
        onClick={() => direct
          ? void change(api.mode("direct", "auto"), "Switched to Direct")
          : void change(api.triggers("profile", sync, effects[left], effects[sync ? left : right]),
              "Trigger preset applied")}>
        {direct ? "Switch to Direct" : "Apply preset"}
      </ButtonItem>
    </PanelSectionRow>
  </PanelSection>;
}
