import { modes, type Snapshot } from "../bridge";
import { useT } from "../i18n";

export function DualOrbIcon() {
  return <svg viewBox="0 0 34 24" width="1.5em" height="1.05em" aria-label="DualFusion">
    <defs>
      <radialGradient id="df-ic-l" cx="35%" cy="30%" r="70%">
        <stop offset="0%" stopColor="#93C5FD" />
        <stop offset="55%" stopColor="#3B82F6" />
        <stop offset="100%" stopColor="#172554" />
      </radialGradient>
      <radialGradient id="df-ic-r" cx="38%" cy="32%" r="68%">
        <stop offset="0%" stopColor="#262E3E" />
        <stop offset="100%" stopColor="#0C0F16" />
      </radialGradient>
    </defs>
    <circle cx="10.5" cy="12" r="7.5" fill="url(#df-ic-l)" stroke="#ffffff55" strokeWidth="1" />
    <circle cx="22.5" cy="12" r="8.2" fill="#141720" />
    <circle cx="22.5" cy="12" r="7" fill="url(#df-ic-r)" stroke="#DDB898" strokeWidth="1.8" />
    <circle cx="22.5" cy="12" r="2.2" fill="#FFF0DC" />
  </svg>;
}

export function DualOrbHeader({ state, appid, name }: { state: Snapshot; appid?: number; name?: string }) {
  const id = `df-${state.model}-${state.effective_mode}`;
  const { t, modeLabel } = useT();
  const edge = state.model === "dualsense_edge";
  const online = state.model !== "none";
  const charge = state.battery;
  const mode = modes[state.effective_mode];
  const direct = state.effective_mode === "direct";
  const inputLight = edge ? "#E9D5FF" : "#93C5FD";
  const inputMid = edge ? "#9333EA" : "#3B82F6";
  const inputDark = edge ? "#3B0764" : "#172554";
  const output = online && !state.paused ? mode.color : "#78808E";
  const link = !online ? t("未连接", "Offline") : `${state.transport === "usb" ? "USB" : "BT 0x36"} · ${state.polling.hz} Hz`;
  const game = appid || state.foreground?.title || state.foreground?.app_id.replace(/^steam:/, "");
  const profileName = !name || name === "Global" ? t("全局默认", "Global") : name;

  return <header className="df-header">
    <svg viewBox="0 0 108 66" aria-label={t("输入与输出", "Input and output")} textAnchor="middle" fill="white">
      <defs>
        <radialGradient id={`${id}in`} cx="34%" cy="28%" r="72%">
          <stop offset="0%" stopColor={online ? inputLight : "#343A4A"} />
          <stop offset="48%" stopColor={online ? inputMid : "#202531"} />
          <stop offset="100%" stopColor={online ? inputDark : "#12151C"} />
        </radialGradient>
        <radialGradient id={`${id}out`} cx="34%" cy="28%" r="72%">
          <stop offset="0%" stopColor={direct ? "#2A3346" : "#FFFFFF"} stopOpacity={direct ? 1 : 0.45} />
          <stop offset="45%" stopColor={direct ? "#161B26" : output} />
          <stop offset="100%" stopColor={direct ? "#0A0C12" : "#0B0E18"} />
        </radialGradient>
        <linearGradient id={`${id}sheen`} x1="0%" y1="0%" x2="70%" y2="85%">
          <stop offset="0%" stopColor="#FFFFFF" stopOpacity="0.46" />
          <stop offset="55%" stopColor="#FFFFFF" stopOpacity="0.08" />
          <stop offset="100%" stopColor="#FFFFFF" stopOpacity="0" />
        </linearGradient>
        <radialGradient id={`${id}glow`} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stopColor={output} stopOpacity="0.45" />
          <stop offset="100%" stopColor={output} stopOpacity="0" />
        </radialGradient>
      </defs>

      {/* Left orb battery ring */}
      <circle cx="32" cy="33" r="28" stroke="#313644" fill="none" strokeWidth="2.6" />
      {charge && <circle cx="32" cy="33" r="28" pathLength="100" strokeDasharray={charge.percent + " 100"}
        transform="rotate(-90 32 33)" stroke={online ? inputLight : "#64748B"} strokeWidth="2.6"
        strokeLinecap="round" fill="none" />}

      {/* Left optical jewel orb */}
      <circle cx="32" cy="33" r="23.5" fill={`url(#${id}in)`} stroke={online ? "#ffffff48" : "#404759"} strokeWidth="1.1" />
      <ellipse cx="26" cy="21" rx="14" ry="7.5" fill={`url(#${id}sheen)`} />
      {online ? <g stroke="#EEF5FF" fill="none" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" opacity="0.9">
        <path d="M21 28 H37 Q40 28 41 35 Q41.5 40 37.5 39.5 L34 35 H24 L20.5 39.5 Q16.5 40 17 35 Q18 28 21 28 Z" />
        <circle cx="25" cy="32.5" r="1.5" fill="#EEF5FF" stroke="none" />
        <circle cx="33" cy="32.5" r="1.5" fill="#EEF5FF" stroke="none" />
      </g> : <text x="29" y="37" fontSize="13" fontWeight="700" fill="#7E8699">···</text>}

      {/* Front orb Z-depth bezel */}
      <circle cx="72" cy="35" r="26.5" fill="#151822" opacity="0.92" />
      <circle cx="72" cy="35" r="24" fill={`url(#${id}out)`} stroke={direct ? output + "99" : "#ffffff48"} strokeWidth="1.2" />
      <ellipse cx="66" cy="23" rx="14" ry="7.5" fill={`url(#${id}sheen)`} opacity={direct ? 0.55 : 0.9} />

      {direct ? <>
        <circle cx="72" cy="35" r="20" fill={`url(#${id}glow)`} />
        <circle cx="72" cy="35" r="19" fill="none" stroke={output} strokeWidth="2.8" />
        <circle cx="72" cy="35" r="12.5" fill="none" stroke="#ffffff22" strokeWidth="0.9" />
        <circle cx="72" cy="35" r="3.4" fill="#F0F9FF" />
      </> : <text x="72" y="42" fontSize="20" fontWeight="800" fill="#FFFFFF">{state.paused ? "Ⅱ" : mode.glyph}</text>}
    </svg>
    <div><strong>{online ? edge ? "DualSense Edge" : "DualSense" : t("等待手柄", "No controller")}</strong>
      <div className="df-charge">{charge ? `${charge.percent}%${charge.charging ? " ⚡" : ""}` : "—"} · {modeLabel(state.effective_mode)}</div>
      <div className="df-link">{link}{state.paused && t(" · 已暂停", " · Paused")}</div>
    </div>
    <div className="df-pills"><span>{appid || state.foreground?.source === "steam" ? "Steam" : t("游戏", "Game")} · {game || t("待机", "Idle")}</span>
      <span>{t("方案", "Profile")} · {profileName}</span></div>
  </header>;
}
