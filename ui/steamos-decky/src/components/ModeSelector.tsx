import { DialogButton, Focusable } from "@decky/ui";
import { api, modes, type Change, type Mode, type Snapshot } from "../bridge";
import { useT } from "../i18n";

const steamModes: Mode[] = ["direct", "virtual_ds5"];

export function ModeSelector({ state, change }: { state: Snapshot; change: Change }) {
  const { t } = useT();
  const labels: Record<string, string> = {
    direct: t("原生直连", "Direct"),
    virtual_ds5: t("虚拟 DS5", "Virtual DS5"),
  };
  return <Focusable flow-children="row" navEntryPreferPosition={2} className="df-modes">
    {steamModes.map(mode => {
      const { color } = modes[mode];
      const active = state.effective_mode === mode;
      return <DialogButton key={mode} aria-pressed={active} style={{
        borderColor: active ? color : undefined, background: active ? color + "28" : undefined,
      }} onClick={async () => {
        const ok = await change(api.mode(mode, state.transport ?? "auto"));
        if (ok && mode === "virtual_ds5" && !state.hide_physical) {
          await change(api.hide(true));
        }
      }}>
        <i style={{ background: color, boxShadow: active ? "0 0 10px " + color : undefined }} />{labels[mode]}
      </DialogButton>;
    })}
  </Focusable>;
}
