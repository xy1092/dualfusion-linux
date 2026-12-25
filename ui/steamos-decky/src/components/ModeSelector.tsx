import { DialogButton } from "@decky/ui";
import { api, modes, type Change, type Mode, type Snapshot } from "../bridge";

export function ModeSelector({ state, change }: { state: Snapshot; change: Change }) {
  return <div className="df-modes">
    {(Object.keys(modes) as Mode[]).map(mode => {
      const { color, label } = modes[mode];
      const active = state.effective_mode === mode;
      return <DialogButton key={mode} aria-pressed={active} style={{
        borderColor: active ? color : undefined, background: active ? color + "28" : undefined,
      }} onClick={() => void change(api.mode(mode, state.transport ?? "auto"))}>
        <i style={{ background: color, boxShadow: active ? "0 0 10px " + color : undefined }} />{label}
      </DialogButton>;
    })}
  </div>;
}
