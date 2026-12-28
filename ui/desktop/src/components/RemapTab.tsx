import { api, type Binding, type Profile } from "../bridge";
import { useT } from "../i18n";
import { Choice, type TabProps } from "./Controls";

const BUTTONS: [number, string][] = [
  [0, "D-Pad ↑"], [1, "D-Pad →"], [2, "D-Pad ↓"], [3, "D-Pad ←"],
  [4, "□ Square"], [5, "× Cross"], [6, "○ Circle"], [7, "△ Triangle"],
  [8, "L1"], [9, "R1"], [10, "L2 Click"], [11, "R2 Click"],
  [12, "Create"], [13, "Options"], [14, "L3"], [15, "R3"],
  [16, "PS / Guide"], [17, "Touchpad"], [18, "Mute"],
  [20, "Edge FnL"], [21, "Edge FnR"], [22, "Edge Left Paddle"], [23, "Edge Right Paddle"],
];

export function RemapTab({ profile, change }: TabProps) {
  const { t } = useT();
  const bindings: Binding[] = profile.button_map?.bindings ?? [];

  function setBase(index: number, next: number | null) {
    const copy = Array.from({ length: Math.max(bindings.length, 26) }, (_, i) => ({
      ...(bindings[i] ?? { base: null }),
    }));
    copy[index] = { ...copy[index], base: next };
    void change(api.profilePatch({ button_map: { bindings: copy } }, profile.id));
  }

  function clearAll() {
    const copy = Array.from({ length: Math.max(bindings.length, 26) }, (_, i) => ({
      ...(bindings[i] ?? { base: null }),
      base: null,
    }));
    void change(api.profilePatch({ button_map: { bindings: copy } }, profile.id), t("已清空全部按键重映射", "Button remaps cleared"));
  }

  return <>
    <section className="df-card">
      <h2>
        {t("物理按键重映射", "Physical Button Remapping")}
        <small>{t("在虚拟输出模式（DS5 / Xbox / DS4 / 键鼠）下生效", "Active in virtual output modes (DS5 / Xbox / DS4 / Keys)")}</small>
      </h2>
      <div className="df-grid" style={{ gap: 10 }}>
        <Choice label={t("PS / Guide 键处理方式", "PS / Guide Button")}
          value={profile.guide_method}
          options={{ Auto: t("自动", "Auto"), Native: t("原生透传", "Native"), Disabled: t("禁用", "Disabled") }}
          onChange={guide_method => void change(api.profilePatch({ guide_method: guide_method as Profile["guide_method"] }, profile.id))} />
        <div style={{ display: "flex", justifyContent: "flex-end" }}>
          <button type="button" className="df-btn df-danger" onClick={clearAll}>
            {t("清空全部重映射", "Reset All Remaps")}
          </button>
        </div>
      </div>
      <div className="df-remap-grid">
        {BUTTONS.map(([idx, label]) => {
          const cur = bindings[idx]?.base ?? null;
          return <div key={idx} className="df-remap-cell">
            <span>{label}</span>
            <select className="df-select" aria-label={label} value={cur === null ? "" : String(cur)}
              onChange={e => setBase(idx, e.target.value === "" ? null : Number(e.target.value))}>
              <option value="">{t("默认", "Default")}</option>
              {BUTTONS.map(([targetIdx, targetLabel]) => (
                <option key={targetIdx} value={String(targetIdx)}>{targetLabel}</option>
              ))}
            </select>
          </div>;
        })}
      </div>
    </section>
  </>;
}
