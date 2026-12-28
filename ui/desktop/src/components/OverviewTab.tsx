import { useCallback, useState } from "react";
import { api, modes, notify, useLive, type Mode, type Profile, type StoredEffect } from "../bridge";
import { useT } from "../i18n";
import { useSettings } from "../useController";
import { DualOrbHero, Switch, UsbPolling, type TabProps } from "./Controls";

const allModes: Mode[] = ["direct", "virtual_ds5", "xbox360", "ds4", "keyboard"];

const lightPresets: { mode: Extract<Profile["lightbar_mode"], string>; zh: string; en: string; swatch: string }[] = [
  { mode: "BatteryGradient", zh: "电量", en: "Batt", swatch: "linear-gradient(135deg,#22C55E,#F59E0B)" },
  { mode: "Blue", zh: "蓝", en: "Blue", swatch: "#3B82F6" },
  { mode: "Emerald", zh: "绿", en: "Green", swatch: "#10B981" },
  { mode: "Purple", zh: "紫", en: "Purple", swatch: "#A855F7" },
  { mode: "Red", zh: "红", en: "Red", swatch: "#EF4444" },
  { mode: "Off", zh: "关", en: "Off", swatch: "#2A303E" },
];

const quickTriggers: { id: string; zh: string; en: string; effect: StoredEffect }[] = [
  { id: "Off", zh: "关闭", en: "Off", effect: "Off" },
  { id: "Feedback", zh: "轻阻尼", en: "Soft", effect: { Feedback: { start_pos: 2, force: 3 } } },
  { id: "Weapon", zh: "步枪墙", en: "Weapon", effect: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } } },
  { id: "Bow", zh: "弓弦", en: "Bow", effect: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } } },
];

function rgbToHex(rgb: [number, number, number]) {
  return "#" + rgb.map(v => Math.max(0, Math.min(255, v)).toString(16).padStart(2, "0")).join("");
}
function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace("#", "");
  return [
    parseInt(clean.slice(0, 2), 16) || 0,
    parseInt(clean.slice(2, 4), 16) || 0,
    parseInt(clean.slice(4, 6), 16) || 0,
  ];
}
function triggerKind(effect: StoredEffect | undefined): string {
  if (!effect || effect === "Off") return "Off";
  return Object.keys(effect)[0] ?? "";
}

export function OverviewTab({ state, profile, change, save, onPulse }: TabProps & {
  save: () => void;
  onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
}) {
  const { t, modeLabel } = useT();
  const readList = useCallback(() => api.profiles(), [state.state_revision]);
  const list = useLive(readList, true, 5000);
  const profiles = list.value?.status === "ok" ? list.value.profiles : [];
  const settings = useSettings(state.state_revision);
  const [importOpen, setImportOpen] = useState(false);
  const [importText, setImportText] = useState("");

  const activeLight = typeof profile.lightbar_mode === "string" ? profile.lightbar_mode : "CustomRgb";
  const customHex = typeof profile.lightbar_mode === "object" ? rgbToHex(profile.lightbar_mode.CustomRgb) : "#DDB898";
  const activeTrig = triggerKind(state.global_triggers?.left ?? profile.adaptive_triggers.left);

  async function pickMode(mode: Mode) {
    const ok = await change(api.mode(mode, state.transport ?? "auto"), `${t("输出模式", "Mode")} · ${modeLabel(mode)}`);
    if (ok && mode !== "direct" && !state.hide_physical) {
      await change(api.hide(true));
    }
  }

  async function exportProfile() {
    const res = await api.profileExport(profile.id);
    if (res.status === "ok") {
      try {
        await navigator.clipboard.writeText(res.data.json);
        notify(t("方案 JSON 已复制到剪贴板", "Profile JSON copied"));
      } catch {
        setImportText(res.data.json);
        setImportOpen(true);
        notify(t("请手动复制下方 JSON", "Copy the JSON below"));
      }
    } else {
      notify(res.message, "err");
    }
  }

  async function importProfile() {
    if (!importText.trim()) return;
    if (await change(api.profileImport(importText.trim()), t("方案已导入", "Profile imported"))) {
      setImportText("");
      setImportOpen(false);
    }
  }

  return <>
    <DualOrbHero state={state} profileName={profile.name} onPulse={onPulse} />

    <section className="df-card">
      <h2>
        {t("输出协议模式", "Output Protocol Mode")}
        <small>{t("切换虚拟模式时自动开启防双输入隔离", "Auto-enables Hide Physical on virtual modes")}</small>
      </h2>
      <div className="df-grid-5">
        {allModes.map(mode => {
          const info = modes[mode];
          const active = state.effective_mode === mode;
          return <button type="button" key={mode}
            className={active ? "df-btn df-active" : "df-btn"}
            style={active ? { borderColor: info.color, background: info.color + "28" } : undefined}
            onClick={() => void pickMode(mode)}>
            <span className="df-dot" style={{ background: info.color, boxShadow: active ? `0 0 8px ${info.color}` : undefined }} />
            {modeLabel(mode)}
          </button>;
        })}
      </div>
    </section>

    <div className="df-grid">
      <section className="df-card">
        <h2>{t("核心硬件开关", "Hardware Controls")}</h2>
        <UsbPolling />
        <Switch
          label={t("隐藏物理手柄 (防双输入)", "Hide Physical (Prevent Double Input)")}
          status={state.hide_physical
            ? (state.isolation_degraded ? t("部分隔离 · 建议重连手柄", "Partial isolation · reconnect controller") : t("已隔离 · 游戏仅见虚拟手柄", "Isolated · virtual controller only"))
            : t("未隔离 · 原生直连模式无需开启", "Off · not needed in Direct mode")}
          checked={state.hide_physical}
          onChange={enabled => void change(api.hide(enabled))} />
        <Switch
          label={t("桌面音频转高清触觉 (A2H)", "Desktop Audio-to-Haptics (A2H)")}
          checked={state.audio_to_haptics.enabled}
          onChange={enabled => void change(api.profilePatch({ audio_to_haptics: { enabled } }, profile.id))} />
        <Switch
          label={t("硬件静音 · 橙灯联动", "Hardware Mute · Orange LED")}
          checked={state.muted}
          onChange={muted => void change(api.mute(muted, state.mute_target))} />
        <div className="df-grid" style={{ gap: 8 }}>
          <Switch label={t("伪装 Edge · 0DF2", "Edge Persona")} checked={profile.edge_persona ?? false}
            onChange={edge_persona => void change(api.profilePatch({ edge_persona }, profile.id))} />
          <Switch label={t("暂停输出", "Pause Output")} checked={state.paused}
            onChange={paused => void change(api.pause(paused))} />
        </div>
      </section>

      <section className="df-card">
        <h2>{t("快捷扳机 · 灯条 · 游戏方案", "Quick Triggers, Lightbar & Profiles")}</h2>
        <div style={{ display: "flex", flexDirection: "column", gap: 5 }}>
          <span className="df-muted">{t("一键自适应扳机", "One-tap Adaptive Triggers")}</span>
          <div style={{ display: "grid", gridTemplateColumns: "repeat(4, minmax(0, 1fr))", gap: 6 }}>
            {quickTriggers.map(item => <button type="button" key={item.id}
              className={activeTrig === item.id ? "df-btn df-primary" : "df-btn"}
              onClick={() => void change(api.profilePatch({
                adaptive_triggers: { sync: true, left: item.effect, right: item.effect },
                override_native_triggers: item.id !== "Off",
              }, profile.id), `${t("扳机", "Triggers")} · ${t(item.zh, item.en)}`)}>
              {t(item.zh, item.en)}
            </button>)}
          </div>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: 5 }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
            <span className="df-muted">{t("灯条颜色", "Lightbar Color")}</span>
            <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12, color: "var(--muted)", cursor: "pointer" }}>
              <span>{t("自定义 RGB", "Custom RGB")}</span>
              <input type="color" value={customHex}
                style={{ width: 24, height: 20, border: "none", background: "transparent", cursor: "pointer" }}
                onChange={e => void change(api.profilePatch({ lightbar_mode: { CustomRgb: hexToRgb(e.target.value) } }, profile.id))} />
            </label>
          </div>
          <div className="df-grid-6">
            {lightPresets.map(item => <button type="button" key={item.mode}
              className={activeLight === item.mode ? "df-swatch-btn df-active" : "df-swatch-btn"}
              onClick={() => void change(api.profilePatch({ lightbar_mode: item.mode }, profile.id))}>
              <span className="df-swatch-dot" style={{ background: item.swatch }} />
              {t(item.zh, item.en)}
            </button>)}
          </div>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: 8, paddingTop: 4, borderTop: "1px solid var(--line)" }}>
          <label className="df-field">
            <span>{t("当前方案", "Active Profile")}</span>
            <select className="df-select" value={profile.id}
              onChange={e => void change(api.profileSelect(e.target.value))}>
              {profiles.map(p => <option key={p.id} value={p.id}>
                {p.name === "Global" ? t("全局默认", "Global") : p.name}
              </option>)}
            </select>
          </label>
          {settings.data && <Switch label={t("按前台游戏/应用自动切换方案", "Auto-switch profile by foreground app")}
            checked={settings.data.auto_switch}
            onChange={auto_switch => void change(api.setAppSettings({ auto_switch }))} />}
          <div className="df-grid-3">
            <button type="button" className="df-btn df-primary" disabled={!state.foreground} onClick={save}>
              {t("保存前台方案", "Save App")}
            </button>
            <button type="button" className="df-btn" onClick={() => void change(api.profileReset(profile.id), t("方案已重置", "Profile reset"))}>
              {t("重置方案", "Reset")}
            </button>
            <button type="button" className="df-btn df-danger" disabled={profile.is_global}
              onClick={() => void change(api.profileDelete(profile.id), t("方案已删除", "Profile deleted"))}>
              {t("删除方案", "Delete")}
            </button>
          </div>
          <div className="df-grid" style={{ gap: 8 }}>
            <button type="button" className="df-btn" onClick={() => void exportProfile()}>{t("导出 JSON", "Export JSON")}</button>
            <button type="button" className="df-btn" onClick={() => setImportOpen(v => !v)}>{t("导入 JSON", "Import JSON")}</button>
          </div>
          {importOpen && <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            <textarea className="df-codebox" rows={4} placeholder={t("粘贴方案 JSON…", "Paste profile JSON…")}
              value={importText} onChange={e => setImportText(e.target.value)} />
            <button type="button" className="df-btn df-primary" onClick={() => void importProfile()}>
              {t("确认导入", "Import")}
            </button>
          </div>}
        </div>
      </section>
    </div>
  </>;
}
