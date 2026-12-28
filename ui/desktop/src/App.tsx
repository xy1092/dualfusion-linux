import { useEffect, useRef, useState } from "react";
import { api, notify, run, subscribeToasts, type ToastItem } from "./bridge";
import { DualOrbIcon } from "./components/Controls";
import { PrimaryFlyout, type FlyoutPage } from "./components/PrimaryFlyout";
import { SubPages } from "./components/SubPages";
import { isEnglish, langContext } from "./i18n";
import { styles } from "./styles";
import { themeStyle } from "./theme";
import { useController, useProfiles, useSettings } from "./useController";

function initialPage(): FlyoutPage {
  const p = new URLSearchParams(window.location.search).get("page");
  if (p === "controls" || p === "feel" || p === "test" || p === "settings") return p;
  return "home";
}

export function App() {
  const { state, snapshot, profile, change, save, retry, error } = useController(true);
  const settings = useSettings(snapshot?.state_revision ?? 0);
  const profiles = useProfiles(snapshot?.state_revision ?? 0);
  const english = isEnglish(settings.data?.language);
  const t = (zh: string, en: string) => (english ? en : zh);

  const [page, setPage] = useState<FlyoutPage>(initialPage);
  const [pinned, setPinned] = useState(true);
  const [starting, setStarting] = useState(false);
  const [pulseKind, setPulseKind] = useState<string | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const pulseTimer = useRef<number | undefined>(undefined);

  useEffect(() => subscribeToasts(item => {
    setToasts(prev => [...prev.slice(-2), item]);
    window.setTimeout(() => setToasts(prev => prev.filter(x => x.id !== item.id)), 2400);
  }), []);
  useEffect(() => () => window.clearTimeout(pulseTimer.current), []);

  useEffect(() => {
    window.__DF_SET_PAGE__ = next => {
      if (next === "home" || next === "controls" || next === "feel" || next === "test" || next === "settings") {
        setPage(next);
      }
    };
    return () => { delete window.__DF_SET_PAGE__; };
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      if (page !== "home") setPage("home");
      else void api.windowHide();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [page]);

  const togglePin = () => {
    const next = !pinned;
    setPinned(next);
    void api.windowSetPin(next);
  };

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

  const startDrag = (e: React.MouseEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button, input, select")) return;
    void api.windowDrag();
  };

  const failure = state.value?.status === "error" ? state.value : undefined;
  const LangProvider = langContext().Provider;
  const themeVars = themeStyle(settings.data);

  return (
    <LangProvider value={english}>
      <style>{styles}</style>
      <div className="df-app wf-root" style={themeVars}>
        {!snapshot || !profile || error ? (
          <div className="wf-shell">
            <header className="wf-head" onMouseDown={startDrag}>
              <div className="wf-profile-btn" style={{ cursor: "grab" }}>
                <DualOrbIcon size={18} />
                <span className="wf-profile-name">DualFusion</span>
              </div>
              <div className="wf-head-btns">
                <button type="button" className="wf-iconbtn" onClick={() => void api.windowHide()}>
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
                    <path d="M18 6L6 18M6 6l12 12" />
                  </svg>
                </button>
              </div>
            </header>
            <section className="df-card df-offline" style={{ margin: "auto 16px" }}>
              <DualOrbIcon size={40} />
              <strong>{t("无法连接到 dualfusiond", "Cannot connect to dualfusiond")}</strong>
              <p className="df-muted">{error || failure?.message || t("正在连接…", "Connecting…")}</p>
              {failure?.hint && <code className="df-codebox">{failure.hint}</code>}
              <div style={{ display: "flex", gap: 8 }}>
                <button type="button" className="df-btn df-primary" disabled={starting} onClick={() => void startDaemon()}>
                  {starting ? t("正在启动…", "Starting…") : t("启动守护进程", "Start daemon")}
                </button>
                <button type="button" className="df-btn" onClick={retry}>{t("重试", "Retry")}</button>
              </div>
            </section>
          </div>
        ) : page === "home" ? (
          <PrimaryFlyout
            state={snapshot}
            profile={profile}
            profiles={profiles.list}
            change={change}
            pinned={pinned}
            onTogglePin={togglePin}
            onOpenPage={setPage}
            onRefresh={retry}
            onPulse={onPulse}
          />
        ) : (
          <SubPages
            page={page}
            state={snapshot}
            profile={profile}
            change={change}
            save={save}
            pulseKind={pulseKind}
            onPulse={onPulse}
            onBack={() => setPage("home")}
          />
        )}

        <div className="df-toasts" aria-live="polite">
          {toasts.map(item => (
            <div key={item.id} className={item.tone === "err" ? "df-toast df-toast-err" : "df-toast"}>
              {item.text}
            </div>
          ))}
        </div>
      </div>
    </LangProvider>
  );
}
