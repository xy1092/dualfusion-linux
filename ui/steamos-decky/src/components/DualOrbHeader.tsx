import { modes, type Snapshot } from "../bridge";
import { useT } from "../i18n";

export function DualOrbIcon() {
  return <svg viewBox="0 0 34 24" width="1.5em" height="1.05em" aria-label="DualFusion">
    <defs>
      <linearGradient id="df-ic-l" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stopColor="#4B7BF0" />
        <stop offset="100%" stopColor="#2B52B8" />
      </linearGradient>
      <linearGradient id="df-ic-r" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stopColor="#272C35" />
        <stop offset="100%" stopColor="#1B1F26" />
      </linearGradient>
    </defs>
    <circle cx="10.5" cy="12" r="7.5" fill="url(#df-ic-l)" stroke="#ffffff26" strokeWidth="0.9" />
    <circle cx="22.5" cy="12" r="8.2" fill="#141720" />
    <circle cx="22.5" cy="12" r="6.8" fill="url(#df-ic-r)" stroke="#DDB898" strokeWidth="1.9" />
    <circle cx="22.5" cy="12" r="2.1" fill="#DDB898" />
  </svg>;
}

export function DualOrbHeader({ state, appid, name }: { state: Snapshot; appid?: number; name?: string }) {
  const id = `df-m-${state.model}-${state.effective_mode}`;
  const { t, modeLabel } = useT();
  const edge = state.model === "dualsense_edge";
  const online = state.model !== "none";
  const charge = state.battery;
  const mode = modes[state.effective_mode];
  const direct = state.effective_mode === "direct";
  const inTop = edge ? "#9A5CE0" : "#4B7BF0";
  const inBot = edge ? "#6E32B5" : "#2B52B8";
  const output = online && !state.paused ? mode.color : "#78808E";
  const link = !online ? t("未连接", "Offline") : `${state.transport === "usb" ? "USB" : "BT 0x36"} · ${state.polling.hz} Hz`;
  const game = appid || state.foreground?.title || state.foreground?.app_id.replace(/^steam:/, "");
  const profileName = !name || name === "Global" ? t("全局默认", "Global") : name;

  return <header className="df-header">
    <svg viewBox="0 0 104 64" aria-label={t("输入与输出", "Input and output")} textAnchor="middle" fill="white">
      <defs>
        <linearGradient id={`${id}in`} x1="12%" y1="10%" x2="88%" y2="90%">
          <stop offset="0%" stopColor={online ? inTop : "#292D36"} />
          <stop offset="100%" stopColor={online ? inBot : "#1C2027"} />
        </linearGradient>
        <linearGradient id={`${id}core`} x1="12%" y1="10%" x2="88%" y2="90%">
          <stop offset="0%" stopColor="#272C35" />
          <stop offset="100%" stopColor="#1B1F26" />
        </linearGradient>
        <linearGradient id={`${id}rim`} x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#FFFFFF" stopOpacity="0.24" />
          <stop offset="55%" stopColor="#FFFFFF" stopOpacity="0.05" />
          <stop offset="100%" stopColor="#000000" stopOpacity="0.22" />
        </linearGradient>
      </defs>

      {/* Matte battery ring */}
      <circle cx="31" cy="31" r="27" stroke="#323642" fill="none" strokeWidth="2.6" />
      {charge && <circle cx="31" cy="31" r="27" pathLength="100" strokeDasharray={charge.percent + " 100"}
        transform="rotate(-90 31 31)" stroke={online ? (edge ? "#B884F5" : "#6B9BF5") : "#64748B"}
        strokeWidth="2.6" strokeLinecap="round" fill="none" />}

      {/* Left matte-lacquer sphere */}
      <circle cx="31" cy="31" r="22.5" fill={`url(#${id}in)`} stroke={online ? `url(#${id}rim)` : "#3E4350"} strokeWidth="1.2" />
      {(!online || edge) && <text x="27" y="36" fontSize="13" fontWeight="700" fill={online ? "#F1F5F9" : "#7A8294"}>
        {!online ? "···" : "E"}
      </text>}

      {/* Crisp cutout bezel + Right matte-lacquer output orb */}
      <circle cx="69" cy="35" r="25.5" fill="#181A22" />
      {direct ? <>
        <circle cx="69" cy="35" r="22.5" fill={`url(#${id}core)`} />
        <circle cx="69" cy="35" r="20" fill="none" stroke={output} strokeWidth="3.8" />
        <circle cx="69" cy="35" r="3.4" fill={output} />
      </> : <>
        <circle cx="69" cy="35" r="22.5" fill={output} stroke={`url(#${id}rim)`} strokeWidth="1.2" />
        <circle cx="69" cy="35" r="22.5" fill={`url(#${id}rim)`} opacity="0.22" />
        <text x="69" y="42" fontSize="20" fontWeight="800" fill="#F8FAFC">{state.paused ? "Ⅱ" : mode.glyph}</text>
      </>}
    </svg>
    <div><strong>{online ? edge ? "DualSense Edge" : "DualSense" : t("等待手柄", "No controller")}</strong>
      <div className="df-charge">{charge ? `${charge.percent}%${charge.charging ? " ⚡" : ""}` : "—"} · {modeLabel(state.effective_mode)}</div>
      <div className="df-link">{link}{state.paused && t(" · 已暂停", " · Paused")}</div>
    </div>
    <div className="df-pills"><span>{appid || state.foreground?.source === "steam" ? "Steam" : t("游戏", "Game")} · {game || t("待机", "Idle")}</span>
      <span>{t("方案", "Profile")} · {profileName}</span></div>
  </header>;
}
