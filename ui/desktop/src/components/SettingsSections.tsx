import { useCallback, useEffect, useState } from "react";
import { api, notify, run, useLive, type AppSettings, type Change, type Profile, type Snapshot } from "../bridge";
import { useT } from "../i18n";
import { ACCENTS, type AccentPreset, type SurfaceStyle, type UiScale } from "../theme";
import { useProfiles, useSettings } from "../useController";
import { Choice, FluentSelect, Slider, Switch, UsbPolling } from "./Controls";
import { ControllerMap } from "./ControllerMap";

const LIGHT_PRESETS: Array<{ mode: Extract<Profile["lightbar_mode"], string>; zh: string; en: string; swatch: string }> = [
  { mode: "BatteryGradient", zh: "电量", en: "Batt", swatch: "linear-gradient(135deg,#22C55E,#F59E0B)" },
  { mode: "Blue", zh: "蓝", en: "Blue", swatch: "#3B82F6" },
  { mode: "Emerald", zh: "绿", en: "Green", swatch: "#10B981" },
  { mode: "Purple", zh: "紫", en: "Purple", swatch: "#A855F7" },
  { mode: "Red", zh: "红", en: "Red", swatch: "#EF4444" },
  { mode: "Off", zh: "关", en: "Off", swatch: "#323236" },
];

function rgbToHex(rgb: [number, number, number]) {
  return "#" + rgb.map(v => Math.max(0, Math.min(255, v)).toString(16).padStart(2, "0")).join("");
}

function HealthRow({ label, ok, detail }: { label: string; ok: boolean; detail?: string }) {
  return (
    <div className="wf-srow">
      <span>{label}</span>
      <span style={{ color: ok ? "#4ADE80" : "#FBBF24", fontWeight: 600, fontSize: 12 }}>
        {ok ? "✓ " : "! "}
        {detail ?? (ok ? "OK" : "—")}
      </span>
    </div>
  );
}

export function SettingsGeneral({ state, change }: { state: Snapshot; change: Change }) {
  const { t } = useT();
  const { data: settings } = useSettings(state.state_revision);
  if (!settings) return <div className="wf-group"><small className="df-muted">{t("加载设置中…", "Loading settings…")}</small></div>;
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));

  return (
    <>
      <div className="wf-sec-label">{t("语言与方案", "Language & Profiles")}</div>
      <div className="wf-group">
        <Choice
          label={t("界面语言", "Language")}
          value={settings.language}
          options={{ system: t("跟随系统", "System"), zh_cn: "简体中文", en: "English" }}
          onChange={language => update({ language })}
        />
        <Switch
          label={t("按前台游戏自动切换方案", "Auto-switch profile by active game")}
          checked={settings.auto_switch}
          onChange={auto_switch => update({ auto_switch })}
        />
      </div>

      <div className="wf-sec-label">{t("游戏内浮窗与快捷轮盘", "HUD & Radial Overlay")}</div>
      <div className="wf-group">
        <Switch
          label={t("状态变更浮窗 (HUD)", "Status Toast HUD")}
          checked={settings.hud_enabled}
          onChange={hud_enabled => update({ hud_enabled })}
        />
        <Choice
          label={t("状态浮窗位置", "HUD Anchor")}
          value={settings.hud_anchor}
          options={{
            bottom_center: t("底部居中", "Bottom Center"),
            bottom_right: t("右下角", "Bottom Right"),
            bottom_left: t("左下角", "Bottom Left"),
            top_center: t("顶部居中", "Top Center"),
            top_right: t("右上角", "Top Right"),
            top_left: t("左上角", "Top Left"),
            center: t("屏幕中央", "Center"),
          }}
          onChange={hud_anchor => update({ hud_anchor })}
        />
        <Choice
          label={t("快捷轮盘呼出键", "Radial Trigger")}
          value={settings.radial_trigger}
          options={{
            MuteHold: t("长按静音键", "Hold Mute"),
            PsOptions: "PS + Options",
            PsCreate: "PS + Create",
            TouchOptions: t("触控板 + Options", "Touch + Options"),
            L1R1Options: "L1 + R1 + Options",
            Disabled: t("禁用", "Disabled"),
          }}
          onChange={radial_trigger => update({ radial_trigger })}
        />
        <Choice
          label={t("快捷轮盘位置", "Radial Anchor")}
          value={settings.radial_anchor}
          options={{
            center: t("屏幕中央", "Center"),
            top_left: t("左上", "Top Left"),
            top_center: t("顶部居中", "Top Center"),
            top_right: t("右上", "Top Right"),
            bottom_left: t("左下", "Bottom Left"),
            bottom_center: t("底部居中", "Bottom Center"),
            bottom_right: t("右下", "Bottom Right"),
          }}
          onChange={radial_anchor => update({ radial_anchor })}
        />
        <Choice
          label={t("轮盘滚轮调节项", "Radial Slider Target")}
          value={settings.slider_target}
          options={{
            rumble: t("震动强度", "Rumble"),
            speaker_vol: t("扬声器音量", "Speaker Volume"),
            a2h_gain: t("A2H 触觉增益", "A2H Gain"),
          }}
          onChange={slider_target => update({ slider_target })}
        />
      </div>
    </>
  );
}

export function SettingsAppearance({ state, change }: { state: Snapshot; change: Change }) {
  const { t } = useT();
  const { data: settings } = useSettings(state.state_revision);
  const [flyoutAnchor, setFlyoutAnchor] = useState("auto");
  useEffect(() => {
    void api.windowGetPrefs().then(res => {
      if (res.status === "ok") setFlyoutAnchor(res.data.anchor);
    });
  }, []);
  if (!settings) return <div className="wf-group"><small className="df-muted">{t("加载外观设置…", "Loading appearance…")}</small></div>;
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));
  const activeAccent = settings.accent_preset ?? "champagne";

  return (
    <>
      <div className="wf-sec-label">{t("浮窗位置与材质", "Flyout Position & Surface")}</div>
      <div className="wf-group">
        <Choice
          label={t("浮窗贴靠位置", "Flyout Anchor")}
          value={flyoutAnchor}
          options={{
            auto: t("跟随托盘图标（自动）", "Follow Tray Icon (Auto)"),
            bottom_right: t("右下角（任务栏旁）", "Bottom Right"),
            top_right: t("右上角（顶栏旁）", "Top Right"),
            bottom_left: t("左下角", "Bottom Left"),
            top_left: t("左上角", "Top Left"),
            bottom_center: t("底部居中", "Bottom Center"),
            top_center: t("顶部居中", "Top Center"),
            center: t("屏幕居中", "Center"),
          }}
          onChange={next => {
            setFlyoutAnchor(next);
            void api.windowSetAnchor(next);
          }}
        />
        <Choice
          label={t("玻璃材质", "Surface Style")}
          value={settings.surface_style ?? "solid"}
          options={{ solid: t("实底（默认）", "Solid (Default)"), frosted: t("磨砂", "Frosted"), ultra: t("极透", "Ultra Clear") }}
          onChange={v => update({ surface_style: v as SurfaceStyle })}
        />
        <Choice
          label={t("界面缩放", "UI Scale")}
          value={settings.ui_scale ?? "standard"}
          options={{ compact: t("紧凑", "Compact"), standard: t("标准（默认）", "Standard"), comfortable: t("舒适", "Comfortable") }}
          onChange={v => update({ ui_scale: v as UiScale })}
        />
      </div>

      <div className="wf-sec-label">{t("主题强调色", "Accent Color")}</div>
      <div className="wf-group">
        <div className="wf-accent-grid">
          {(Object.keys(ACCENTS) as AccentPreset[]).map(key => {
            const item = ACCENTS[key];
            const active = activeAccent === key;
            return (
              <button
                type="button"
                key={key}
                data-accent={key}
                className={active ? "wf-accent-btn wf-accent-on" : "wf-accent-btn"}
                onClick={() => update({ accent_preset: key })}
              >
                <span className="wf-accent-swatch" style={{ background: item.color }} />
                <span>{t(item.zh, item.en)}</span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="wf-group">
        <button
          type="button"
          className="df-btn df-danger"
          onClick={() => void change(api.resetAppSettings(), t("已恢复默认软件设置", "Settings reset"))}
        >
          {t("恢复默认软件设置", "Reset Default Settings")}
        </button>
      </div>
    </>
  );
}

export function SettingsSystem({ state, change }: { state: Snapshot; change: Change }) {
  const { t } = useT();
  const { data: settings } = useSettings(state.state_revision);
  const system = useLive(api.systemHealth, true, 4000);
  const daemonHealth = useLive(api.health, true, 4000);
  const checks = system.value?.status === "ok" ? system.value.data : undefined;
  const health = daemonHealth.value?.status === "ok" ? daemonHealth.value : undefined;

  return (
    <>
      <div className="wf-sec-label">{t("USB 1000Hz 回报率超频", "USB 1000Hz Polling Overclock")}</div>
      <div className="wf-group">
        <UsbPolling />
      </div>

      {settings && (
        <>
          <div className="wf-sec-label">{t("蓝牙音频与麦克风", "Bluetooth Audio & Mic")}</div>
          <div className="wf-group">
            <Switch
              label={t("蓝牙音频路由至 3.5mm 耳机", "Route BT audio to 3.5mm headset")}
              checked={settings.bt_audio_headset}
              onChange={bt_audio_headset => void change(api.setAudioRoute(bt_audio_headset))}
            />
            <Switch
              label={t("启用手柄蓝牙麦克风", "Enable controller BT microphone")}
              checked={settings.allow_bt_mic}
              onChange={allow_bt_mic => void change(api.setAppSettings({ allow_bt_mic }))}
            />
          </div>
        </>
      )}

      <div className="wf-sec-label">{t("Linux 内核与权限自检", "Linux Driver & Permission Health")}</div>
      <div className="wf-group">
        {checks ? (
          <>
            <HealthRow label="UHID (虚拟 DualSense)" ok={checks.uhid_accessible} detail={checks.uhid_accessible ? t("就绪", "Ready") : t("无权限", "No access")} />
            <HealthRow label="uinput (Xbox / DS4 / 键鼠)" ok={checks.uinput_accessible} detail={checks.uinput_accessible ? t("就绪", "Ready") : t("无权限", "No access")} />
            <HealthRow label="hidraw 节点" ok={checks.hidraw_count > 0} detail={`${checks.hidraw_count}`} />
            <HealthRow label="PipeWire 4ch 音频" ok={checks.pipewire_online} detail={checks.pipewire_online ? t("在线", "Online") : t("离线", "Offline")} />
            <HealthRow label="USB 4ch Sink" ok={checks.usb_sink_ready} detail={checks.usb_sink_ready ? t("已挂载", "Mounted") : t("未连接", "Standby")} />
            <HealthRow label="ACL 防双输入辅助" ok={checks.acl_helper_present} detail={checks.acl_helper_present ? t("已安装", "Installed") : t("缺失", "Missing")} />
            <HealthRow label="usbhid.jspoll" ok={checks.jspoll_ready} detail={checks.jspoll_ready ? t("支持切换", "Toggleable") : t("受限", "Limited")} />
            <HealthRow label={t("轮盘叠加进程", "Overlay Daemon")} ok={health?.overlay === "active"} detail={health?.overlay ?? "—"} />
          </>
        ) : (
          <small className="df-muted">{t("正在读取系统状态…", "Checking system health…")}</small>
        )}
        {health?.warnings?.map(w => <div key={w} className="df-alert">{w}</div>)}
      </div>
    </>
  );
}

export function SettingsDebug() {
  const { t } = useT();
  const [report, setReport] = useState("");
  const debug = useLive(api.debug, true, 1200);
  const opsRead = useCallback(() => api.opsLog(18), []);
  const ops = useLive(opsRead, true, 1500);
  const d = debug.value?.status === "ok" ? debug.value.data : undefined;
  const entries = ops.value?.status === "ok" ? ops.value.data : [];

  async function copyReport() {
    const res = await api.diagnosticsReport();
    if (res.status === "ok") {
      setReport(res.data.report);
      try {
        await navigator.clipboard.writeText(res.data.report);
        notify(t("脱敏诊断报告已复制", "Report copied"));
      } catch {
        notify(t("诊断报告已生成", "Report generated"));
      }
    } else {
      notify(res.message, "err");
    }
  }

  return (
    <>
      <div className="wf-sec-label">{t("4ch 音频链路实时计数", "4ch Link Packet Counters")}</div>
      <div className="wf-group">
        <div className="wf-metric-grid">
          <div className="wf-metric"><small>0x31 状态</small><b>{d?.packets_31 ?? 0}</b></div>
          <div className="wf-metric"><small>0x32 触觉</small><b>{d?.packets_32 ?? 0}</b></div>
          <div className="wf-metric"><small>0x36 扬声器</small><b>{d?.packets_36 ?? 0}</b></div>
          <div className="wf-metric"><small>0xD4 麦/错</small><b>{d?.mic_packets ?? 0} / {d?.write_errors ?? 0}</b></div>
        </div>
      </div>

      <div className="wf-sec-label">{t("诊断报告与输入日志", "Diagnostics & Input Log")}</div>
      <div className="wf-group">
        <div className="wf-btnrow">
          <button type="button" className="df-btn df-primary" onClick={() => void copyReport()}>
            {t("复制诊断报告", "Copy Report")}
          </button>
          <button
            type="button"
            className="df-btn"
            onClick={async () => {
              if (await run(api.clearOpsLog(), t("日志已清空", "Log cleared"))) ops.reload();
            }}
          >
            {t("清空日志", "Clear Log")}
          </button>
        </div>
        {report && <pre className="df-codebox">{report}</pre>}
        <pre className="df-codebox">
          {entries.length === 0
            ? t("暂无最近输入与控制记录。", "No recent control or input events.")
            : entries.slice().reverse().map(e => `${Math.floor(e.timestamp_us / 1000)} ms · ${e.raw_input} → ${e.mapped_output}`).join("\n")}
        </pre>
      </div>
    </>
  );
}

export function SettingsAbout() {
  const { t } = useT();
  const system = useLive(api.systemHealth, true, 10000);
  const ver = system.value?.status === "ok" ? system.value.data.version : "0.1.0";
  return (
    <>
      <div className="wf-sec-label">{t("关于 DualFusion Linux", "About DualFusion Linux")}</div>
      <div className="wf-group">
        <div className="wf-srow"><span>{t("版本", "Version")}</span><b>v{ver}</b></div>
        <div className="wf-srow"><span>{t("架构", "Stack")}</span><span>Rust · PipeWire · UHID · WebKitGTK</span></div>
        <div className="wf-srow"><span>{t("开源协议", "License")}</span><span>MIT License</span></div>
        <div className="wf-srow"><span>{t("适配桌面", "Desktops")}</span><span>KDE · GNOME · Niri · Hyprland · SteamOS</span></div>
      </div>
    </>
  );
}

export function ProfilesPanel({ state, profile, change, save }: {
  state: Snapshot;
  profile: Profile;
  change: Change;
  save: () => void;
}) {
  const { t } = useT();
  const { list } = useProfiles(state.state_revision);
  const { data: settings } = useSettings(state.state_revision);
  const [importOpen, setImportOpen] = useState(false);
  const [importText, setImportText] = useState("");
  const fg = state.foreground?.title || state.foreground?.app_id || t("无前台游戏", "None");

  async function exportJson() {
    const res = await api.profileExport(profile.id);
    if (res.status === "ok") {
      try {
        await navigator.clipboard.writeText(res.data.json);
        notify(t("方案 JSON 已复制到剪贴板", "Profile JSON copied"));
      } catch {
        setImportText(res.data.json);
        setImportOpen(true);
        notify(t("请手动复制下方 JSON", "Copy JSON below"));
      }
    } else {
      notify(res.message, "err");
    }
  }

  async function importJson() {
    if (!importText.trim()) return;
    if (await change(api.profileImport(importText.trim()), t("方案已导入", "Profile imported"))) {
      setImportText("");
      setImportOpen(false);
    }
  }

  return (
    <>
      <div className="wf-sec-label">{t("当前游戏方案", "Active Profile")}</div>
      <div className="wf-group">
        <div className="df-field">
          <span>{t("选择方案", "Profile")}</span>
          <FluentSelect
            ariaLabel={t("选择方案", "Profile")}
            value={profile.id}
            options={list.map(p => ({ value: p.id, label: p.name === "Global" ? t("全局默认", "Global") : p.name }))}
            onChange={id => void change(api.profileSelect(id))}
          />
        </div>
        <div className="wf-srow">
          <span>{t("当前前台应用", "Foreground App")}</span>
          <span className="df-muted">{fg}</span>
        </div>
        {settings && (
          <Switch
            label={t("按前台游戏自动切换", "Auto-switch by foreground app")}
            checked={settings.auto_switch}
            onChange={auto_switch => void change(api.setAppSettings({ auto_switch }))}
          />
        )}
        <div className="wf-btnrow3">
          <button type="button" className="df-btn df-primary" disabled={!state.foreground} onClick={save}>
            {t("绑定前台", "Bind App")}
          </button>
          <button type="button" className="df-btn" onClick={() => void change(api.profileReset(profile.id), t("方案已重置", "Profile reset"))}>
            {t("重置", "Reset")}
          </button>
          <button
            type="button"
            className="df-btn df-danger"
            disabled={profile.is_global}
            onClick={() => void change(api.profileDelete(profile.id), t("方案已删除", "Profile deleted"))}
          >
            {t("删除", "Delete")}
          </button>
        </div>
      </div>

      <div className="wf-sec-label">{t("方案导入与导出", "Import & Export")}</div>
      <div className="wf-group">
        <div className="wf-btnrow">
          <button type="button" className="df-btn" onClick={() => void exportJson()}>{t("导出 JSON", "Export JSON")}</button>
          <button type="button" className="df-btn" onClick={() => setImportOpen(v => !v)}>{t("导入 JSON", "Import JSON")}</button>
        </div>
        {importOpen && (
          <>
            <textarea
              className="df-codebox"
              rows={4}
              placeholder={t("粘贴方案 JSON…", "Paste profile JSON…")}
              value={importText}
              onChange={e => setImportText(e.target.value)}
            />
            <button type="button" className="df-btn df-primary" onClick={() => void importJson()}>
              {t("确认导入", "Import")}
            </button>
          </>
        )}
      </div>
    </>
  );
}

export function LightbarPanel({ profile, change }: { profile: Profile; change: Change }) {
  const { t } = useT();
  const activeLight = typeof profile.lightbar_mode === "string" ? profile.lightbar_mode : "CustomRgb";
  const currentRgb: [number, number, number] =
    typeof profile.lightbar_mode === "object" ? profile.lightbar_mode.CustomRgb : [221, 184, 152];
  const [rgb, setRgb] = useState<[number, number, number]>(currentRgb);
  useEffect(() => {
    if (typeof profile.lightbar_mode === "object") setRgb(profile.lightbar_mode.CustomRgb);
  }, [profile.lightbar_mode]);

  const setChannel = (idx: 0 | 1 | 2, val: number) => {
    const next: [number, number, number] = [...rgb] as [number, number, number];
    next[idx] = val;
    setRgb(next);
    void change(api.profilePatch({ lightbar_mode: { CustomRgb: next } }, profile.id));
  };

  return (
    <>
      <div className="wf-sec-label">{t("灯条颜色", "Lightbar Color")}</div>
      <div className="wf-group">
        <div className="wf-accent-grid">
          {LIGHT_PRESETS.map(item => (
            <button
              type="button"
              key={item.mode}
              className={activeLight === item.mode ? "wf-accent-btn wf-accent-on" : "wf-accent-btn"}
              onClick={() => void change(api.profilePatch({ lightbar_mode: item.mode }, profile.id))}
            >
              <span className="wf-accent-swatch" style={{ background: item.swatch }} />
              <span>{t(item.zh, item.en)}</span>
            </button>
          ))}
        </div>
        <div className="wf-srow">
          <span>{t("自定义 RGB 色彩", "Custom RGB")}</span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12, color: "#D4D4D8" }}>
            <span style={{ width: 16, height: 16, borderRadius: 4, background: rgbToHex(rgb), border: "1px solid #ffffff30" }} />
            <code>{rgbToHex(rgb).toUpperCase()}</code>
          </span>
        </div>
        <Slider label="R" min={0} max={255} step={5} suffix="" value={rgb[0]} onChange={v => setChannel(0, v)} />
        <Slider label="G" min={0} max={255} step={5} suffix="" value={rgb[1]} onChange={v => setChannel(1, v)} />
        <Slider label="B" min={0} max={255} step={5} suffix="" value={rgb[2]} onChange={v => setChannel(2, v)} />
      </div>

      <div className="wf-sec-label">{t("高级虚拟身份", "Virtual Identity")}</div>
      <div className="wf-group">
        <Switch
          label={t("伪装 DualSense Edge (PID 0DF2)", "DualSense Edge Persona (0DF2)")}
          status={t("解锁游戏中原生 Edge 背键与设置菜单", "Exposes Edge PID in Virtual DS5 mode")}
          checked={profile.edge_persona ?? false}
          onChange={edge_persona => void change(api.profilePatch({ edge_persona }, profile.id))}
        />
      </div>
    </>
  );
}

export function TestMapPanel({ state, profile, pulseKind, onPulse }: {
  state: Snapshot;
  profile: Profile;
  pulseKind: string | null;
  onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
}) {
  const { t } = useT();
  return (
    <>
      <ControllerMap state={state} profile={profile} pulseKind={pulseKind} />
      <div className="wf-group">
        <div className="wf-btnrow3">
          <button type="button" className="df-btn" onClick={() => onPulse("haptics_both")}>{t("触觉脉冲", "Haptics")}</button>
          <button type="button" className="df-btn" onClick={() => onPulse("triggers")}>{t("扳机脉冲", "Triggers")}</button>
          <button type="button" className="df-btn" onClick={() => onPulse("speaker")}>{t("扬声器音", "Speaker")}</button>
        </div>
      </div>
    </>
  );
}
