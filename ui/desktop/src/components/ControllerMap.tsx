import { api, useLive, type Axes, type Profile, type Snapshot } from "../bridge";
import { useT } from "../i18n";

const norm = (v: number) => Math.max(-1, Math.min(1, (v - 128) / 127));

const keyLabels: [number, string][] = [
  [0, "↑"], [1, "→"], [2, "↓"], [3, "←"],
  [4, "□"], [5, "×"], [6, "○"], [7, "△"],
  [8, "L1"], [9, "R1"], [10, "L2"], [11, "R2"],
  [12, "Create"], [13, "Options"], [14, "L3"], [15, "R3"],
  [16, "PS"], [17, "Touch"], [18, "Mute"],
  [20, "FnL"], [21, "FnR"], [22, "PL"], [23, "PR"],
];

function lightbarColor(mode: Profile["lightbar_mode"], battery?: number): string {
  if (mode === "Off") return "#2A303E";
  if (mode === "Blue") return "#3B82F6";
  if (mode === "Emerald") return "#10B981";
  if (mode === "Purple") return "#A855F7";
  if (mode === "Red") return "#EF4444";
  if (mode === "BatteryGradient") {
    const p = battery ?? 80;
    return p > 55 ? "#22C55E" : p > 25 ? "#F59E0B" : "#EF4444";
  }
  const [r, g, b] = mode.CustomRgb;
  return `rgb(${r}, ${g}, ${b})`;
}

export function ControllerMap({ state, profile, pulseKind }: {
  state: Snapshot; profile: Profile; pulseKind: string | null;
}) {
  const { t } = useT();
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 65);
  const a: Axes | undefined = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;

  const bits = a?.buttons ?? 0;
  const down = (bit: number) => (bits & (1 << bit)) !== 0;
  const lx = a ? norm(a.lx) : 0;
  const ly = a ? norm(a.ly) : 0;
  const rx = a ? norm(a.rx) : 0;
  const ry = a ? norm(a.ry) : 0;
  const l2 = a ? a.l2 / 255 : 0;
  const r2 = a ? a.r2 / 255 : 0;
  const touches = (a?.touch ?? []).filter(pt => pt.active);
  const edge = state.model === "dualsense_edge" || state.edge_persona;
  const pressedKeys = keyLabels.filter(([bit]) => down(bit)).map(([, label]) => label);
  const barColor = lightbarColor(profile.lightbar_mode, state.battery?.percent);
  const fillBtn = (bit: number, color = "#DDB898") => down(bit) ? color : "#252A36";
  const strokeBtn = (bit: number, idle = "#4A5162") => down(bit) ? "#FFF0DC" : idle;

  return <section className="df-card">
    <h2>
      {t("手柄实时检测图", "Live Controller Map")}
      <small>{pressedKeys.length ? pressedKeys.join(" · ") : online ? t("实时遥测中 · 直接按手柄测试", "Live telemetry · press any button") : t("未连接", "Offline")}</small>
    </h2>
    <div className="df-padmap-body">
      <svg viewBox="0 0 360 156" role="img" aria-label={t("DualSense 实时按键与摇杆检测图", "DualSense live controller map")}>
        <rect x="64" y="4" width="44" height="10" rx="4" fill="#141822" stroke={pulseKind === "triggers" || l2 > 0.02 ? "#DDB898" : "#394050"} strokeWidth="1.2" />
        <rect x="65" y="5" width={Math.max(pulseKind === "triggers" ? 42 : 0, 42 * l2)} height="8" rx="3" fill={pulseKind === "triggers" ? "#FFF0DC" : "#DDB898"} />
        <text x="58" y="12" fontSize="8.5" fill="#9BA3B4" textAnchor="end">L2 {Math.round(l2 * 100)}%</text>

        <rect x="252" y="4" width="44" height="10" rx="4" fill="#141822" stroke={pulseKind === "triggers" || r2 > 0.02 ? "#DDB898" : "#394050"} strokeWidth="1.2" />
        <rect x={253 + 42 * (1 - Math.max(pulseKind === "triggers" ? 1 : 0, r2))} y="5" width={Math.max(pulseKind === "triggers" ? 42 : 0, 42 * r2)} height="8" rx="3" fill={pulseKind === "triggers" ? "#FFF0DC" : "#DDB898"} />
        <text x="302" y="12" fontSize="8.5" fill="#9BA3B4">R2 {Math.round(r2 * 100)}%</text>

        <rect x="62" y="17" width="48" height="9" rx="4" fill={fillBtn(8)} stroke={strokeBtn(8)} strokeWidth="1.1" />
        <text x="86" y="24" fontSize="7" fill={down(8) ? "#141720" : "#9BA3B4"} textAnchor="middle">L1</text>
        <rect x="250" y="17" width="48" height="9" rx="4" fill={fillBtn(9)} stroke={strokeBtn(9)} strokeWidth="1.1" />
        <text x="274" y="24" fontSize="7" fill={down(9) ? "#141720" : "#9BA3B4"} textAnchor="middle">R1</text>

        <path d="M 76 28 H 284 Q 312 28 322 68 L 332 126 Q 334 148 310 148 Q 292 148 278 122 L 260 106 H 100 L 82 122 Q 68 148 50 148 Q 26 148 28 126 L 38 68 Q 48 28 76 28 Z"
          fill="#191D28" stroke={pulseKind === "haptics_both" ? "#DDB898" : "#444C5E"} strokeWidth={pulseKind === "haptics_both" ? 2.2 : 1.4} />
        <path d="M 102 104 Q 130 82 180 82 Q 230 82 258 104 L 250 109 H 110 Z" fill="#12151E" opacity="0.72" />

        {pulseKind === "haptics_both" && <>
          <ellipse cx="56" cy="116" rx="18" ry="25" fill="#DDB898" opacity="0.3" />
          <ellipse cx="304" cy="116" rx="18" ry="25" fill="#DDB898" opacity="0.3" />
        </>}

        <path d="M 128 30 H 232 L 226 72 Q 225 76 220 76 H 140 Q 135 76 134 72 Z"
          fill={down(17) ? "#3B82F644" : "#12151E"} stroke={down(17) ? "#60A5FA" : "#3E4658"} strokeWidth="1.3" />
        <line x1="127" y1="33" x2="132" y2="71" stroke={barColor} strokeWidth="2.4" strokeLinecap="round" />
        <line x1="233" y1="33" x2="228" y2="71" stroke={barColor} strokeWidth="2.4" strokeLinecap="round" />
        {(a?.touch ?? []).map((pt, i) => pt.active && <circle key={i}
          cx={134 + (pt.x / 1919) * 92} cy={34 + (pt.y / 1079) * 38}
          r="4.5" fill={i === 0 ? "#60A5FA" : "#C084FC"} stroke="#fff" strokeWidth="1.2" />)}

        <rect x="112" y="37" width="6" height="12" rx="3" fill={fillBtn(12)} stroke={strokeBtn(12)} strokeWidth="1" />
        <rect x="242" y="37" width="6" height="12" rx="3" fill={fillBtn(13)} stroke={strokeBtn(13)} strokeWidth="1" />

        <rect x="78" y="45" width="12" height="14" rx="3" fill={fillBtn(0)} stroke={strokeBtn(0)} strokeWidth="1" />
        <rect x="78" y="69" width="12" height="14" rx="3" fill={fillBtn(2)} stroke={strokeBtn(2)} strokeWidth="1" />
        <rect x="64" y="57" width="14" height="12" rx="3" fill={fillBtn(3)} stroke={strokeBtn(3)} strokeWidth="1" />
        <rect x="90" y="57" width="14" height="12" rx="3" fill={fillBtn(1)} stroke={strokeBtn(1)} strokeWidth="1" />
        <circle cx="84" cy="63" r="3" fill="#151822" />

        <circle cx="276" cy="49" r="8.5" fill={fillBtn(7, "#22C55E")} stroke={strokeBtn(7, "#22C55E88")} strokeWidth="1.1" />
        <text x="276" y="52.5" fontSize="9.5" textAnchor="middle" fill="#fff">△</text>
        <circle cx="294" cy="64" r="8.5" fill={fillBtn(6, "#EF4444")} stroke={strokeBtn(6, "#EF444488")} strokeWidth="1.1" />
        <text x="294" y="67.5" fontSize="9.5" textAnchor="middle" fill="#fff">○</text>
        <circle cx="276" cy="79" r="8.5" fill={fillBtn(5, "#3B82F6")} stroke={strokeBtn(5, "#3B82F688")} strokeWidth="1.1" />
        <text x="276" y="82.5" fontSize="9.5" textAnchor="middle" fill="#fff">×</text>
        <circle cx="258" cy="64" r="8.5" fill={fillBtn(4, "#A855F7")} stroke={strokeBtn(4, "#A855F788")} strokeWidth="1.1" />
        <text x="258" y="67.5" fontSize="9.5" textAnchor="middle" fill="#fff">□</text>

        <circle cx="132" cy="92" r="19" fill="#11141C" stroke={down(14) ? "#DDB898" : "#394050"} strokeWidth="1.3" />
        <circle cx={132 + lx * 10} cy={92 + ly * 10} r="10"
          fill={down(14) ? "#DDB898" : "#2B3140"} stroke={Math.hypot(lx, ly) > 0.08 ? "#60A5FA" : "#5A6377"} strokeWidth="1.5" />

        <circle cx="228" cy="92" r="19" fill="#11141C" stroke={down(15) ? "#DDB898" : "#394050"} strokeWidth="1.3" />
        <circle cx={228 + rx * 10} cy={92 + ry * 10} r="10"
          fill={down(15) ? "#DDB898" : "#2B3140"} stroke={Math.hypot(rx, ry) > 0.08 ? "#C084FC" : "#5A6377"} strokeWidth="1.5" />

        <circle cx="180" cy="87" r="7" fill={fillBtn(16, "#60A5FA")} stroke={strokeBtn(16)} strokeWidth="1.1" />
        <text x="180" y="90" fontSize="6.5" fontWeight="700" textAnchor="middle" fill="#fff">PS</text>
        {pulseKind === "speaker" && <>
          <circle cx="180" cy="97" r="9" fill="none" stroke="#DDB898" strokeWidth="1.5" opacity="0.9" />
          <circle cx="180" cy="97" r="14" fill="none" stroke="#DDB898" strokeWidth="1" opacity="0.45" />
        </>}
        <rect x="171" y="98" width="18" height="4" rx="2" fill={state.muted || down(18) ? "#F97316" : "#384052"} />

        {edge && <>
          <rect x="122" y="116" width="20" height="7" rx="3" fill={fillBtn(20, "#A855F7")} stroke={strokeBtn(20)} strokeWidth="1" />
          <rect x="218" y="116" width="20" height="7" rx="3" fill={fillBtn(21, "#A855F7")} stroke={strokeBtn(21)} strokeWidth="1" />
          <rect x="92" y="129" width="24" height="9" rx="4" fill={fillBtn(22, "#A855F7")} stroke={strokeBtn(22)} strokeWidth="1" />
          <rect x="244" y="129" width="24" height="9" rx="4" fill={fillBtn(23, "#A855F7")} stroke={strokeBtn(23)} strokeWidth="1" />
        </>}
      </svg>
      <div className="df-readout">
        <div><b>L</b><span>{a ? `${a.lx}, ${a.ly}` : "128, 128"}</span></div>
        <div><b>R</b><span>{a ? `${a.rx}, ${a.ry}` : "128, 128"}</span></div>
        <div><b>L2 / R2</b><span>{Math.round(l2 * 100)}% / {Math.round(r2 * 100)}%</span></div>
        <div><b>{t("触控板", "Touch")}</b><span>{touches.length ? `${touches.length}F · ${touches[0].x},${touches[0].y}` : "—"}</span></div>
        <div><b>{t("陀螺仪", "Gyro")}</b><span>{a?.gyro ? a.gyro.join(" ") : "—"}</span></div>
      </div>
    </div>
  </section>;
}
