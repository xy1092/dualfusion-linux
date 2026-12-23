import { DialogButton } from "@decky/ui";
import { api, modes, type Change, type Mode, type Snapshot } from "../bridge";

export function ModeSelector({ state, change }: { state: Snapshot; change: Change }) {
  return <div className="df-modes">
    {(Object.keys(modes) as Mode[]).map(mode => {
      const { color, label, glyph } = modes[mode];
      const active = state.effective_mode === mode;
      return <DialogButton key={mode} style={{
        borderColor: color, background: active ? color + "38" : "#222630",
        boxShadow: active ? "0 0 12px " + color + "66" : "none",
      }} onClick={() => void change(api.mode(mode, state.transport ?? "auto"))}>
        <span style={{ color }}>{glyph}</span>{label}
      </DialogButton>;
    })}
  </div>;
}
