import { DialogButton } from "@decky/ui";
import { api, modes, type Change, type Mode, type Snapshot } from "../bridge";
import { useT } from "../i18n";

export function ModeSelector({ state, change }: { state: Snapshot; change: Change }) {
  const { modeLabel } = useT();
  return <div className="df-modes">
    {(Object.keys(modes) as Mode[]).map(mode => {
      const { color } = modes[mode];
      const active = state.effective_mode === mode;
      return <DialogButton key={mode} aria-pressed={active} style={{
        borderColor: active ? color : undefined, background: active ? color + "28" : undefined,
      }} onClick={() => void change(api.mode(mode, state.transport ?? "auto"))}>
        <i style={{ background: color, boxShadow: active ? "0 0 10px " + color : undefined }} />{modeLabel(mode)}
      </DialogButton>;
    })}
  </div>;
}
