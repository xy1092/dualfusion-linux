import { modes, type Snapshot } from "../bridge";

const slate = "#64748B";

export function DualOrbIcon() {
  return <svg viewBox="0 0 32 24" width="1.4em" height="1em" aria-label="DualFusion">
    <circle cx="9" cy="12" r="7" fill="#2563EB" stroke="#93C5FD" strokeWidth="2" />
    <circle cx="23" cy="12" r="7" fill="none" stroke="#38BDF8" strokeWidth="2" />
    <circle cx="23" cy="12" r="2.5" fill="#E0F2FE" />
  </svg>;
}

export function DualOrbHeader({ state }: { state: Snapshot }) {
  const edge = state.model === "dualsense_edge";
  const connected = state.model !== "none";
  const muted = state.paused || !connected;
  const protocol = modes[state.effective_mode];
  const input = muted ? slate : edge ? "#9333EA" : "#2563EB";
  const output = muted ? slate : protocol.color;
  const highlight = muted ? slate : edge ? "#C084FC" : "#60A5FA";
  const charge = state.battery;
  const split = state.paused ? 6 : 0;
  const link = state.transport === "bluetooth" ? "BT" : state.transport === "usb" ? "USB" : "—";
  return <svg viewBox="0 0 272 151" width="100%" role="img" aria-label="Controller status"
    style={{ display: "block", fontVariantNumeric: "tabular-nums" }} textAnchor="middle" fill="#F8FAFC">
    <defs>
      <linearGradient id="df-gloss" x2="0" y2="1">
        <stop stopColor="white" stopOpacity=".32" />
        <stop offset=".48" stopColor="white" stopOpacity="0" />
        <stop offset="1" stopColor="#020617" stopOpacity=".32" />
      </linearGradient>
    </defs>
    <rect width="272" height="151" rx="18" fill="#101D2F" />
    <g transform={`translate(${68 - split} ${55 - split})`}>
      <circle r="41" fill="none" stroke="#35465E" strokeWidth="4" />
      {charge && <circle r="41" pathLength="100" fill="none" stroke={highlight} strokeWidth="4"
        strokeLinecap="round" transform="rotate(-90)" strokeDasharray={`${charge.percent} 100`} />}
      <circle r="35" fill={connected ? input : "none"} stroke={highlight} />
      {connected && <circle r="35" fill="url(#df-gloss)" />}
      <text y="5" fontWeight="700" fontSize="18">{connected ? edge ? "Edge" : "DS" : "···"}</text>
      <rect x="-25" y="22" width="50" height="20" rx="10" fill="#0C1423" stroke={highlight} />
      <text y="36" fontSize="12">{charge ? charge.percent + "%" + (charge.charging ? " ⚡" : "") : "—"}</text>
    </g>
    <text x="136" y="60" fill="#A3B7CE" fontSize="17">{state.paused ? "Ⅱ" : "→"}</text>
    <g transform={`translate(${204 + split} ${55 + split})`}>
      <circle r="37" fill={state.effective_mode === "direct" || !connected ? "none" : output}
        stroke={output} strokeWidth="3" />
      {connected && (state.effective_mode === "direct"
        ? <circle r="4" fill={output} /> : <circle r="37" fill="url(#df-gloss)" />)}
      <text y="10" fontWeight="bold" fontSize="31">{protocol.glyph}</text>
    </g>
    <text x="68" y="117" fontSize="12">{!connected ? "Waiting" : edge ? "DualSense Edge" : "DualSense"}</text>
    <text x="204" y="117" fontSize="12">{protocol.label}</text>
    <rect x="64" y="124" width="144" height="21" rx="10" fill="#233A54" />
    <text x="136" y="139" fontSize="12" fill="#BAE6FD">{state.paused ? "Paused · " : ""}{link} · {state.polling.hz} Hz</text>
  </svg>;
}
