import { useEffect, useRef, useState } from "react";
import { api, modes, notify, run, subscribeToasts, type ToastItem } from "./bridge";
import { AudioTab } from "./components/AudioTab";
import { AxesTab } from "./components/AxesTab";
import { DualOrbIcon } from "./components/Controls";
import { DiagnosticsTab } from "./components/DiagnosticsTab";
import { OverviewTab } from "./components/OverviewTab";
import { RemapTab } from "./components/RemapTab";
import { TriggersTab } from "./components/TriggersTab";
import { isEnglish, langContext } from "./i18n";
import { styles } from "./styles";
import { themeStyle } from "./theme";
import { useController, useSettings } from "./useController";

const NAV_ITEMS = [
  { id: "overview", zh: "概览与方案", en: "Overview", icon: "M3 12l9-9 9 9M5 10v10h14V10" },
  { id: "triggers", zh: "自适应扳机", en: "Triggers", icon: "M5 6h14l-2 12H7L5 6zm4 4v4m6-4v4" },
  { id: "audio", zh: "音频与触觉", en: "Audio & A2H", icon: "M3 10v4m4-8v12m5-16v20m5-16v12m4-8v4" },
  { id: "axes", zh: "摇杆与体感", en: "Axes & Gyro", icon: "M12 3v18M3 12h18M12 12m-5 0a5 5 0 1 0 10 0a5 5 0 1 0-10 0" },
  { id: "remap", zh: "按键映射", en: "Remapping", icon: "M4 7h6v6H4zm10 0h6v6h-6zM9 17h6" },
  { id: "diag", zh: "检测与设置", en: "Test & Settings", icon: "M4 12h4l2-6 4 12 2-6h4" },
] as const;

type TabId = (typeof NAV_ITEMS)[number]["id"];

export function App() {
  const { state, snapshot, profile, change, save, retry, error } = useController(true);
  const settings = useSettings(snapshot?.state_revision ?? 0);
  const english = isEnglish(settings.data?.language);
  const t = (zh: string, en: string) => (english ? en : zh);

  const [tab, setTab] = useState<TabId>("overview");
  const [starting, setStarting] = useState(false);
  const [pulseKind, setPulseKind] = useState<string | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const pulseTimer = useRef<number | undefined>(undefined);

  useEffect(() => subscribeToasts(item => {
    setToasts(prev => [...prev.slice(-3), item]);
    window.setTimeout(() => setToasts(prev => prev.filter(x => x.id !== item.id)), 2600);
  }), []);
  useEffect(() => () => window.clearTimeout(pulseTimer.current), []);

  const onPulse = (kind: "haptics_both" | "triggers" | "speaker") => {
    setPulseKind(kind);
    window.clearTimeout(pulseTimer.current);
    pulseTimer.current = window.setTimeout(() => setPulseKind(null), 700);
    if (kind === "speaker") void run(api.chime(), t("已发送扬声器测试音", "Speaker chime sent"));
    else void run(api.test(kind), kind === "triggers" ? t("已发送扳机脉冲", "Trigger pulse sent") : t("已发送触觉脉冲", "Haptics pulse sent"));
  };

  async function startDaemon() {
    setStarting(true);
    try {
      const reply = await api.start();
      if (reply.status === "error") notify(reply.message, "err");
      retry();
    } finally {
      setStarting(false);
    }
  }

  const online = !!snapshot && snapshot.model !== "none";
  const modeColor = snapshot ? modes[snapshot.effective_mode].color : "#78808E";
  const failure = state.value?.status === "error" ? state.value : undefined;
  const activeNav = NAV_ITEMS.find(n => n.id === tab) ?? NAV_ITEMS[0];
  const LangProvider = langContext().Provider;

  return <LangProvider value={english}>
    <style>{styles}</style>
    <div className="df-app" style={themeStyle(settings.data)}>
      <aside className="df-rail">
        <div className="df-brand">
          <DualOrbIcon size={28} />
          <div>
            <div className="df-brand-title">DualFusion</div>
            <div className="df-brand-sub">{t("Linux 桌面控制中心", "Linux Desktop Studio")}</div>
          </div>
        </div>
        <nav className="df-nav" aria-label={t("导航", "Navigation")}>
          {NAV_ITEMS.map(item => <button type="button" key={item.id} data-tab={item.id}
            className={tab === item.id ? "df-nav-active" : undefined}
            onClick={() => setTab(item.id)}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
              <path d={item.icon} />
            </svg>
            <span>{t(item.zh, item.en)}</span>
          </button>)}
        </nav>
        <div className="df-rail-footer">
          <div className="df-rail-status">
            <div className="df-rail-status-top">
              <span className="df-dot" style={{ background: online ? modeColor : "#64748b" }} />
              <span>{online ? (snapshot.model === "dualsense_edge" ? "DualSense Edge" : "DualSense") : t("未连接手柄", "Offline")}</span>
            </div>
            <small>
              {online
                ? `${snapshot.transport === "usb" ? "USB" : "BT"} · ${snapshot.polling.hz} Hz · ${snapshot.battery?.percent ?? "—"}%`
                : snapshot ? t("守护进程在线 · 等待插线/蓝牙", "Daemon online · waiting") : t("守护进程未连接", "Daemon offline")}
            </small>
          </div>
        </div>
      </aside>

      <div className="df-workspace">
        <header className="df-topbar">
          <h1>{t(activeNav.zh, activeNav.en)}</h1>
          <div className="df-topbar-right">
            {snapshot && <>
              <span className="df-chip">
                <span className="df-dot" style={{ background: modeColor }} />
                {modes[snapshot.effective_mode].label}
              </span>
              {online && <span className="df-chip">{snapshot.transport === "usb" ? "USB" : "BT"} · {snapshot.polling.hz} Hz</span>}
              {snapshot.battery && <span className="df-chip">{snapshot.battery.percent}%{snapshot.battery.charging ? " ⚡" : ""}</span>}
            </>}
            <button type="button" className="df-btn" onClick={retry}>{t("刷新", "Refresh")}</button>
          </div>
        </header>

        <main className="df-main">
          {!snapshot || !profile || error ? (
            <section className="df-card df-offline">
              <DualOrbIcon size={44} />
              <strong>{t("无法连接到 DualFusion 守护进程", "Cannot connect to dualfusiond")}</strong>
              <p className="df-muted">{error || failure?.message || t("正在连接…", "Connecting…")}</p>
              {failure?.hint && <code className="df-codebox">{failure.hint}</code>}
              <div style={{ display: "flex", gap: 10 }}>
                <button type="button" className="df-btn df-primary" disabled={starting} onClick={() => void startDaemon()}>
                  {starting ? t("正在启动…", "Starting…") : t("启动 dualfusiond", "Start dualfusiond")}
                </button>
                <button type="button" className="df-btn" onClick={retry}>{t("重试", "Retry")}</button>
              </div>
            </section>
          ) : (
            <>
              {tab === "overview" && <OverviewTab state={snapshot} profile={profile} change={change} save={save} onPulse={onPulse} />}
              {tab === "triggers" && <TriggersTab state={snapshot} profile={profile} change={change} />}
              {tab === "audio" && <AudioTab state={snapshot} profile={profile} change={change} />}
              {tab === "axes" && <AxesTab state={snapshot} profile={profile} change={change} />}
              {tab === "remap" && <RemapTab state={snapshot} profile={profile} change={change} />}
              {tab === "diag" && <DiagnosticsTab state={snapshot} profile={profile} change={change} pulseKind={pulseKind} onPulse={onPulse} />}
            </>
          )}
        </main>
      </div>

      <div className="df-toasts" aria-live="polite">
        {toasts.map(item => (
          <div key={item.id} className={item.tone === "err" ? "df-toast df-toast-err" : "df-toast"}>{item.text}</div>
        ))}
      </div>
    </div>
  </LangProvider>;
}
