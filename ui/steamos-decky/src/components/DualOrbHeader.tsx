import { modes, type Snapshot } from "../bridge";
import { useT } from "../i18n";

const TICKS_24 = Array.from({ length: 24 }, (_, i) => {
  const rad = ((i * 15 - 90) * Math.PI) / 180;
  const major = i % 6 === 0;
  const r0 = major ? 18.2 : 19.6;
  const r1 = 22.4;
  return {
    i,
    major,
    x1: (24 + Math.cos(rad) * r0).toFixed(2),
    y1: (24 + Math.sin(rad) * r0).toFixed(2),
    x2: (24 + Math.cos(rad) * r1).toFixed(2),
    y2: (24 + Math.sin(rad) * r1).toFixed(2),
  };
});

/** 24-Tick Machined Emblem #5 (Nothing OS 3.0 DualFusion signature mark). */
export function DualOrbIcon() {
  return <svg viewBox="0 0 24 24" width="1.15em" height="1.15em" aria-label="DualFusion" style={{ verticalAlign: "-0.18em" }}>
    <circle cx="12" cy="12" r="10" fill="none" stroke="#353A47" strokeWidth="1.2" strokeDasharray="1.3 2.6" />
    <path d="M 6.4 13.6 A 5.8 5.8 0 0 1 13.6 6.4" fill="none" stroke="#7B9BE6" strokeWidth="2.4" strokeLinecap="round" />
    <path d="M 17.6 10.4 A 5.8 5.8 0 0 1 10.4 17.6" fill="none" stroke="#ECEFF5" strokeWidth="2.4" strokeLinecap="round" />
    <circle cx="12" cy="12" r="2.1" fill="#7B9BE6" />
  </svg>;
}

export function DualOrbHeader({ state, appid, name }: { state: Snapshot; appid?: number; name?: string }) {
  const { t, modeLabel } = useT();
  const edge = state.model === "dualsense_edge";
  const online = state.model !== "none";
  const charge = state.battery;
  const mode = modes[state.effective_mode];
  const accent = online && !state.paused ? mode.color : "#798090";
  const link = !online ? t("未连接", "Offline") : `${state.transport === "usb" ? "USB" : "BT 4CH"} · ${state.polling.hz} HZ`;
  const game = appid || state.foreground?.title || state.foreground?.app_id.replace(/^steam:/, "");
  const profileName = !name || name === "Global" ? t("全局默认", "Global") : name;

  return <header className="df-header">
    <svg viewBox="0 0 48 48" className="df-emblem-svg" aria-label={t("手柄状态表盘", "Controller status dial")}>
      {TICKS_24.map(tk => <line key={tk.i} x1={tk.x1} y1={tk.y1} x2={tk.x2} y2={tk.y2}
        stroke={tk.major ? "#B8BDCA" : "#4A5060"} strokeOpacity={tk.major ? 0.55 : 0.35}
        strokeWidth={tk.major ? 1.25 : 0.85} strokeLinecap="round" />)}
      {charge && <circle cx="24" cy="24" r="15.4" pathLength="100"
        strokeDasharray={`${Math.max(4, charge.percent)} 100`}
        transform="rotate(-90 24 24)" fill="none" stroke={accent} strokeOpacity="0.34" strokeWidth="1.5" strokeLinecap="round" />}
      <path d="M 13.6 27.6 A 11 11 0 0 1 27.6 13.6" fill="none"
        stroke={online ? accent : "#4A5060"} strokeWidth="3.2" strokeLinecap="round" />
      <path d="M 34.4 20.4 A 11 11 0 0 1 20.4 34.4" fill="none"
        stroke={online ? "#ECEFF5" : "#353A47"} strokeWidth="3.2" strokeLinecap="round" />
      <circle cx="24" cy="24" r="3.4" fill={online ? accent : "#4A5060"} />
    </svg>
    <div className="df-header-meta">
      <div className="df-header-title">
        <strong>{online ? edge ? "DUALSENSE EDGE" : "DUALSENSE" : t("等待手柄", "SCANNING")}</strong>
        <span className="df-mode-tag" style={{ borderColor: accent + "66", color: accent }}>
          <i style={{ background: accent }} />{modeLabel(state.effective_mode)}
        </span>
      </div>
      <div className="df-charge">
        <span>{charge ? `${charge.percent}%${charge.charging ? " ⚡" : ""}` : "--"}</span>
        <span className="df-link">{link}{state.paused ? t(" · 暂停", " · HOLD") : ""}</span>
      </div>
    </div>
    <div className="df-pills">
      <span>{appid || state.foreground?.source === "steam" ? "STEAM" : t("游戏", "GAME")} · {game || t("待机", "Idle")}</span>
      <span>{t("方案", "PROF")} · {profileName}</span>
    </div>
  </header>;
}
