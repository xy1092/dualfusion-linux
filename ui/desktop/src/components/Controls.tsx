import { useState } from "react";
import { api, modes, notify, useLive, type Change, type Profile, type Snapshot } from "../bridge";
import { useT } from "../i18n";

export interface TabProps {
  state: Snapshot;
  profile: Profile;
  change: Change;
}

export function DualOrbIcon({ size = 24 }: { size?: number }) {
  return <svg viewBox="0 0 32 24" width={size} height={Math.round(size * 0.75)} aria-label="DualFusion">
    <circle cx="9" cy="12" r="7" fill="#5B6EF5" stroke="#A9B3FF" strokeWidth="2" />
    <circle cx="23" cy="12" r="7" fill="none" stroke="var(--gold, #DDB898)" strokeWidth="2" />
    <circle cx="23" cy="12" r="2.5" fill="var(--gold, #DDB898)" />
  </svg>;
}

export function DualOrbHero({ state, profileName, onPulse }: {
  state: Snapshot; profileName: string; onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
}) {
  const { t, modeLabel } = useT();
  const edge = state.model === "dualsense_edge";
  const online = state.model !== "none";
  const charge = state.battery;
  const mode = modes[state.effective_mode];
  const input = edge ? "#9333EA" : "#2563EB";
  const output = online && !state.paused ? mode.color : "#78808E";
  const link = !online
    ? t("未连接手柄", "No controller")
    : `${state.transport === "usb" ? "USB" : "BT 4ch"} · ${state.polling.hz} Hz · p50 ${state.polling.p50_us} μs`;
  const fg = state.foreground?.title || state.foreground?.app_id?.replace(/^steam:/, "") || t("待机", "Idle");

  return <section className="df-card df-hero">
    <svg viewBox="0 0 94 58" aria-label={t("输入与输出", "Input and output")} textAnchor="middle" fill="white">
      <circle cx="27" cy="29" r="25" stroke="#454957" fill="none" strokeWidth="3" />
      {charge && <circle cx="27" cy="29" r="25" pathLength="100" strokeDasharray={charge.percent + " 100"}
        transform="rotate(-90 27 29)" stroke="var(--gold, #DDB898)" strokeWidth="3" fill="none" />}
      <circle cx="27" cy="29" r="21" fill={online ? input : "none"} />
      <circle cx="69" cy="29" r="22" fill={online && state.effective_mode !== "direct" ? output : "#1c202a"}
        stroke={output} strokeWidth="2" />
      <path d="M10 24q17-27 34 0 M52 24q17-27 34 0" fill="white" opacity=".2" />
      <text x="27" y="34" fontSize="13" fontWeight="bold">{online ? (edge ? "Edge" : "DS") : "···"}</text>
      <text x="69" y="36" fontSize="21" fontWeight="bold">{state.paused ? "Ⅱ" : mode.glyph}</text>
    </svg>
    <div className="df-hero-meta">
      <strong>{online ? (edge ? "DualSense Edge" : "DualSense") : t("等待连接手柄", "Waiting for controller")}</strong>
      <div className="df-muted">
        {charge ? `${charge.percent}%${charge.charging ? " ⚡" : ""}` : "—"} · {modeLabel(state.effective_mode)}
        {state.paused && t(" · 已暂停", " · Paused")}
      </div>
      <div style={{ color: "var(--gold)", fontSize: 12.5 }}>{link}</div>
      <div className="df-pills">
        <span>{t("前台", "Active")} · {fg}</span>
        <span>{t("方案", "Profile")} · {profileName === "Global" ? t("全局默认", "Global") : profileName}</span>
      </div>
    </div>
    <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
      <button type="button" className="df-btn" onClick={() => onPulse("haptics_both")}>{t("触觉脉冲", "Haptics")}</button>
      <button type="button" className="df-btn" onClick={() => onPulse("triggers")}>{t("扳机脉冲", "Triggers")}</button>
      <button type="button" className="df-btn" onClick={() => onPulse("speaker")}>{t("扬声器音", "Speaker")}</button>
    </div>
  </section>;
}

export function Switch({ label, status, checked, disabled, onChange }: {
  label: string; status?: string; checked: boolean; disabled?: boolean; onChange: (enabled: boolean) => void;
}) {
  return <button type="button" className="df-switch" disabled={disabled} onClick={() => onChange(!checked)}>
    <span className="df-switch-text">
      <span>{label}</span>
      {status && <small>{status}</small>}
    </span>
    <span className="df-toggle" role="switch" aria-checked={checked} data-on={checked ? "true" : "false"} />
  </button>;
}

export function Slider({ label, value, onChange, min = 0, max = 100, suffix = "%", step = 1, format }: {
  label: string; value: number; onChange: (v: number) => void;
  min?: number; max?: number; suffix?: string; step?: number; format?: (v: number) => string;
}) {
  const display = format ? format(value) : `${Number(value.toFixed(2))}${suffix}`;
  return <div className="df-slider">
    <div className="df-slider-head">
      <span>{label}</span>
      <b>{display}</b>
    </div>
    {min < max && <input type="range" aria-label={label} min={min} max={max} step={step}
      value={Number(value.toFixed(2))} onChange={e => onChange(e.target.valueAsNumber)} />}
  </div>;
}

export function Choice<T extends string>({ label, options, value, fallback, onChange }: {
  label: string; options: Record<T, string>; value: T | undefined; fallback?: string; onChange: (v: T) => void;
}) {
  return <label className="df-field">
    <span>{label}</span>
    <select className="df-select" value={value ?? ""} onChange={e => onChange(e.target.value as T)}>
      {value === undefined && fallback && <option value="" disabled>{fallback}</option>}
      {(Object.keys(options) as T[]).map(key => <option key={key} value={key}>{options[key]}</option>)}
    </select>
  </label>;
}

export function UsbPolling() {
  const { t } = useT();
  const [sending, setSending] = useState(false);
  const poll = useLive(api.pollInfo, !sending, 1500);
  const info = poll.value?.status === "ok" ? poll.value.data : undefined;
  const error = poll.error || (poll.value?.status === "error" && poll.value.message);
  if (!info) return <small className="df-muted">{error || t("正在读取 USB 轮询…", "Reading USB polling…")}</small>;

  const enabled = info.active_module_jspoll === 1;
  const oc = info.oc_module_loaded == null ? "OC ?" : info.oc_module_loaded ? t("超频模块已加载", "OC module loaded") : t("未加载超频模块", "No OC module");
  const rate = !info.wired ? t("未插线", "Unplugged") : info.measured_hz ? `${info.measured_hz} Hz` : t("等待采样", "Measuring");
  const status = `${oc} · jspoll ${info.active_module_jspoll ?? "?"} · ${info.simulated ? t("模拟", "Simulated") : t("实测", "Measured")} ${rate}`;
  const busy = sending || info.pending;

  async function toggle() {
    setSending(true);
    try {
      const reply = await api.setUsbPolling(!enabled);
      if (reply.status === "error") notify(reply.message, "err");
      else poll.setValue(reply);
    } catch (err) {
      notify(String(err), "err");
    } finally {
      setSending(false);
    }
  }

  return <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
    <Switch
      label={busy ? t("正在切换 USB 轮询…", "Applying USB polling…") : enabled ? t("⚡ USB 1000Hz 超频已开启", "⚡ USB 1000Hz Active") : t("⚡ USB 1000Hz 超频", "⚡ USB 1000Hz Overclock")}
      status={status}
      checked={enabled}
      disabled={busy || !info.can_toggle || !!error || info.active_module_jspoll == null}
      onChange={() => void toggle()} />
    {(error || info.toggle_error) && <span className="df-alert">{error || info.toggle_error}</span>}
  </div>;
}
