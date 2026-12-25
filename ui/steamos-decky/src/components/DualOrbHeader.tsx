import { modes, type Snapshot } from "../bridge";

export function DualOrbIcon() {
  return <svg viewBox="0 0 32 24" width="1.4em" height="1em" aria-label="DualFusion">
    <circle cx="9" cy="12" r="7" fill="#5B6EF5" stroke="#A9B3FF" strokeWidth="2" />
    <circle cx="23" cy="12" r="7" fill="none" stroke="#DDB898" strokeWidth="2" />
    <circle cx="23" cy="12" r="2.5" fill="#DDB898" />
  </svg>;
}

export function DualOrbHeader({ state, appid, name }: { state: Snapshot; appid?: number; name?: string }) {
  const edge = state.model === "dualsense_edge";
  const online = state.model !== "none";
  const charge = state.battery;
  const mode = modes[state.effective_mode];
  const input = edge ? "#9333EA" : "#2563EB";
  const output = online && !state.paused ? mode.color : "#78808E";
  const link = !online ? "Offline" : `${state.transport === "usb" ? "USB" : "BT 0x36"} · ${state.polling.hz} Hz`;
  const game = appid || state.foreground?.title || state.foreground?.app_id.replace(/^steam:/, "");
  return <header className="df-header">
    <svg viewBox="0 0 94 58" aria-label="Input and output" textAnchor="middle" fill="white">
      <circle cx="27" cy="29" r="25" stroke="#454957" fill="none" strokeWidth="3" />
      {charge && <circle cx="27" cy="29" r="25" pathLength="100" strokeDasharray={charge.percent + " 100"}
        transform="rotate(-90 27 29)" stroke="#DDB898" strokeWidth="3" fill="none" />}
      <circle cx="27" cy="29" r="21" fill={online ? input : "none"} />
      <circle cx="69" cy="29" r="22" fill={online && state.effective_mode !== "direct" ? output : "#1c202a"}
        stroke={output} strokeWidth="2" />
      <path d="M10 24q17-27 34 0 M52 24q17-27 34 0" fill="white" opacity=".2" />
      <text x="27" y="34" fontSize="13" fontWeight="bold">{online ? edge ? "Edge" : "DS" : "···"}</text>
      <text x="69" y="36" fontSize="21" fontWeight="bold">{state.paused ? "Ⅱ" : mode.glyph}</text>
    </svg>
    <div><strong>{online ? edge ? "DualSense Edge" : "DualSense" : "No controller"}</strong>
      <div className="df-charge">{charge ? `${charge.percent}%${charge.charging ? " ⚡" : ""}` : "—"} · {mode.label}</div>
      <div className="df-link">{link}{state.paused && " · Paused"}</div>
    </div>
    <div className="df-pills"><span>{appid || state.foreground?.source === "steam" ? "Steam" : "Game"} · {game || "Idle"}</span>
      <span>Profile · {name ?? state.active_profile_id ?? "Default"}</span></div>
  </header>;
}
