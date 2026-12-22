import { DropdownItem, PanelSectionRow, ToggleField } from "@decky/ui";
import { api, modes, type Change, type Snapshot } from "../bridge";

const options = Object.entries(modes).map(([data, mode]) => ({
  data, label: <span><span style={{ color: mode.color }}>{mode.glyph}</span>　{mode.label}</span>,
}));

export function ModeSelector({ state, change }: { state: Snapshot; change: Change }) {
  return <>
    <PanelSectionRow>
      <DropdownItem label="Output" layout="below" rgOptions={options} selectedOption={state.effective_mode}
        description={`USB · ${modes[state.wired_mode].label}   /   BT · ${modes[state.bt_mode].label}`}
        onChange={({ data }) => void change(api.mode(data, state.transport ?? "auto"))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label="Pause mapping" checked={state.paused}
        onChange={value => void change(api.pause(value))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label="Hide physical controller" checked={state.hide_physical}
        description={state.hide_physical && state.isolation_degraded
          ? "Partial isolation (evdev only). Games may still see the physical controller."
          : "Prevent double input in virtual modes."}
        onChange={value => void change(api.hide(value))} />
    </PanelSectionRow>
  </>;
}
