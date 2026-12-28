import { useCallback, useState } from "react";
import { api, notify, run, useLive, type AppSettings } from "../bridge";
import { useT } from "../i18n";
import { ACCENTS, type AccentPreset, type SurfaceStyle, type UiScale } from "../theme";
import { useSettings } from "../useController";
import { Choice, type TabProps } from "./Controls";
import { ControllerMap } from "./ControllerMap";

function Check({ label, ok }: { label: string; ok: boolean }) {
  return <span style={{ color: ok ? "#6EE7B7" : "#FDBA74" }}>{ok ? "✓" : "!"} {label}</span>;
}

export function DiagnosticsTab({ state, profile, change, pulseKind, onPulse }: TabProps & {
  pulseKind: string | null;
  onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
}) {
  const { t } = useT();
  const { data: settings } = useSettings(state.state_revision);
  const system = useLive(api.systemHealth, true, 5000);
  const daemonHealth = useLive(api.health, true, 5000);
  const opsRead = useCallback(() => api.opsLog(12), []);
  const ops = useLive(opsRead, true, 2000);
  const [reportText, setReportText] = useState("");

  const checks = system.value?.status === "ok" ? system.value.data : undefined;
  const health = daemonHealth.value?.status === "ok" ? daemonHealth.value : undefined;
  const entries = ops.value?.status === "ok" ? ops.value.data : [];

  const updateApp = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));

  async function fetchReport() {
    const res = await api.diagnosticsReport();
    if (res.status === "ok") {
      setReportText(res.data.report);
      try {
        await navigator.clipboard.writeText(res.data.report);
        notify(t("脱敏诊断报告已生成并复制", "Privacy-safe report copied"));
      } catch {
        notify(t("脱敏诊断报告已生成", "Privacy-safe report loaded"));
      }
    } else {
      notify(res.message, "err");
    }
  }

  return <>
    <ControllerMap state={state} profile={profile} pulseKind={pulseKind} />

    <div className="df-grid">
      <section className="df-card">
        <h2>
          {t("系统健康与自检", "System Health & Self-Test")}
          <small>{checks ? `v${checks.version}` : "—"}</small>
        </h2>
        <div className="df-grid-3">
          <button type="button" className="df-btn" onClick={() => onPulse("haptics_both")}>{t("触觉脉冲", "Haptics")}</button>
          <button type="button" className="df-btn" onClick={() => onPulse("triggers")}>{t("扳机脉冲", "Triggers")}</button>
          <button type="button" className="df-btn" onClick={() => onPulse("speaker")}>{t("扬声器音", "Speaker")}</button>
        </div>
        {checks && <div className="df-checks">
          <Check label="uhid" ok={checks.uhid_accessible} />
          <Check label="uinput" ok={checks.uinput_accessible} />
          <Check label={`hidraw (${checks.hidraw_count})`} ok={checks.hidraw_count > 0} />
          <Check label="PipeWire" ok={checks.pipewire_online} />
          <Check label="acl-helper" ok={checks.acl_helper_present} />
          <Check label="jspoll" ok={checks.jspoll_ready} />
          <Check label={t("USB 音频节点", "USB audio sink")} ok={checks.usb_sink_ready} />
          <Check label={`${t("轮盘叠加", "Overlay")}: ${health?.overlay ?? "?"}`} ok={health?.overlay === "active"} />
        </div>}
        {health?.warnings?.map(w => <div key={w} className="df-alert">{w}</div>)}
        <div className="df-grid" style={{ gap: 8 }}>
          <button type="button" className="df-btn df-primary" onClick={() => void fetchReport()}>
            {t("生成并复制诊断报告", "Copy Diagnostics Report")}
          </button>
          <button type="button" className="df-btn" onClick={async () => {
            if (await run(api.clearOpsLog(), t("日志已清空", "Log cleared"))) ops.reload();
          }}>{t("清空输入日志", "Clear Ops Log")}</button>
        </div>
        {reportText && <pre className="df-codebox">{reportText}</pre>}
        <pre className="df-codebox">
          {entries.length === 0
            ? t("暂无控制与输入日志。", "No recent control/input events.")
            : entries.slice().reverse().map(e => `${Math.floor(e.timestamp_us / 1000)} ms · ${e.raw_input} → ${e.mapped_output}`).join("\n")}
        </pre>
      </section>

      <section className="df-card">
        <h2>{t("软件界面与轮盘设置", "Appearance & Overlay Settings")}</h2>
        {settings && <>
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            <span className="df-muted">{t("主题强调色", "Accent Color")}</span>
            <div className="df-grid-5">
              {(Object.keys(ACCENTS) as AccentPreset[]).map(key => {
                const item = ACCENTS[key];
                const active = (settings.accent_preset ?? "champagne") === key;
                return <button type="button" key={key} data-accent={key}
                  className={active ? "df-swatch-btn df-active" : "df-swatch-btn"}
                  onClick={() => updateApp({ accent_preset: key })}>
                  <span className="df-swatch-dot" style={{ background: item.color }} />
                  {t(item.zh, item.en)}
                </button>;
              })}
            </div>
          </div>
          <Choice label={t("卡片材质", "Surface Style")} value={settings.surface_style ?? "frosted"}
            options={{ solid: t("实底", "Solid"), frosted: t("磨砂", "Frosted"), ultra: t("极透", "Clear") }}
            onChange={v => updateApp({ surface_style: v as SurfaceStyle })} />
          <Choice label={t("界面字号", "Text Scale")} value={settings.ui_scale ?? "standard"}
            options={{ compact: t("紧凑", "Compact"), standard: t("标准", "Standard"), comfortable: t("舒适", "Large") }}
            onChange={v => updateApp({ ui_scale: v as UiScale })} />
          <Choice label={t("界面语言", "Language")} value={settings.language}
            options={{ system: t("跟随系统", "System"), zh_cn: "简体中文", en: "English" }}
            onChange={language => updateApp({ language })} />
          <Choice label={t("游戏内轮盘呼出键", "Radial Wheel Trigger")} value={settings.radial_trigger}
            options={{
              MuteHold: t("长按静音键", "Hold Mute"),
              PsOptions: "PS + Options",
              PsCreate: "PS + Create",
              TouchOptions: t("触控板 + Options", "Touch + Options"),
              L1R1Options: "L1 + R1 + Options",
              Disabled: t("禁用", "Disabled"),
            }}
            onChange={radial_trigger => updateApp({ radial_trigger })} />
          <Choice label={t("轮盘位置", "Radial Anchor")} value={settings.radial_anchor}
            options={{
              center: t("屏幕居中", "Center"),
              top_left: t("左上", "Top Left"),
              top_center: t("顶部居中", "Top Center"),
              top_right: t("右上", "Top Right"),
              bottom_left: t("左下", "Bottom Left"),
              bottom_center: t("底部居中", "Bottom Center"),
              bottom_right: t("右下", "Bottom Right"),
            }}
            onChange={radial_anchor => updateApp({ radial_anchor })} />
          <Choice label={t("轮盘滑条控制项", "Radial Slider Target")} value={settings.slider_target}
            options={{
              rumble: t("震动强度", "Rumble"),
              speaker_vol: t("手柄扬声器音量", "Speaker Volume"),
              a2h_gain: t("A2H 触觉增益", "A2H Gain"),
            }}
            onChange={slider_target => updateApp({ slider_target })} />
          <button type="button" className="df-btn df-danger" style={{ marginTop: "auto" }}
            onClick={() => void change(api.resetAppSettings(), t("已恢复默认软件设置", "App settings reset"))}>
            {t("恢复默认软件设置", "Reset App Settings")}
          </button>
        </>}
      </section>
    </div>
  </>;
}
