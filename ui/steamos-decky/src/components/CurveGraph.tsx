import type { Stick, StoredEffect } from "../bridge";
import { useT } from "../i18n";

export function magnitude(x: number, y: number) {
  const normalize = (v: number) => (v - 128) / (v < 128 ? 128 : 127);
  return Math.min(1, Math.hypot(normalize(x), normalize(y)));
}

// Match StickConfig::apply, including its gradual anti-deadzone floor.
function response(radius: number, stick: Stick) {
  const { curve, deadzone, outer_deadzone, anti_deadzone } = stick;
  if (radius <= deadzone) return 0;
  const t = Math.min(1, (radius - deadzone) / (1 - outer_deadzone - deadzone));
  const shaped = typeof curve === "object" ? t ** curve.Custom
    : curve === "Precision" ? t * t
    : curve === "Dynamic" ? t * t * (3 - 2 * t)
    : curve === "Aggressive" ? Math.sqrt(t) : t;
  const boost = anti_deadzone * Math.min(1, t * 20);
  return boost + (1 - boost) * shaped;
}

function resistance(effect: StoredEffect, zone: number) {
  if (effect === "Off" || "Raw" in effect) return 0;
  if ("MultiFeedback" in effect) return effect.MultiFeedback.strengths[zone];
  if ("MultiVibration" in effect) return effect.MultiVibration.amplitudes[zone];
  if ("Feedback" in effect) return zone >= effect.Feedback.start_pos ? effect.Feedback.force : 0;
  if ("Vibration" in effect) return zone >= effect.Vibration.start_pos ? effect.Vibration.amplitude : 0;
  if ("Bow" in effect) {
    const b = effect.Bow;
    if (zone === b.end_zone) return b.snap + 1;
    return zone >= b.start_zone && zone < b.end_zone ? b.force + 1 : 0;
  }
  if ("Weapon" in effect) {
    const w = effect.Weapon;
    return zone >= w.start_pos && zone < w.end_pos ? w.force + 1 : 0;
  }
  const s = effect.SlopeFeedback;
  if (zone < s.start_pos || zone > s.end_pos) return 0;
  const fraction = (zone - s.start_pos) / (s.end_pos - s.start_pos);
  return Math.round(s.start_force + (s.end_force - s.start_force) * fraction);
}

type Graph = { input?: number } & (
  | { kind: "trigger"; effect: StoredEffect }
  | { kind: "stick"; stick: Stick }
);

export function CurveGraph(props: Graph) {
  const { t } = useT();
  const { input } = props;
  const stick = props.kind === "stick" ? props.stick : undefined;
  const path = props.kind === "trigger"
    ? "M0 140" + Array.from({ length: 10 }, (_, i) =>
      `V${140 - 17.5 * Math.min(8, resistance(props.effect, i))}H${(i + 1) * 30}`).join("")
    : Array.from({ length: 101 }, (_, i) => `${i ? "L" : "M"}${i * 3} ${140 - 140 * response(i / 100, props.stick)}`).join("");
  const reading = input === undefined ? t("无信号", "No signal") : Math.round(input * 100) + "%";
  return <div className="df-graph">
    <div><span>{stick ? t("响应曲线 · 死区 / 反死区", "Response · deadzone / anti-deadzone") : t("阻力曲线 · 行程", "Resistance · travel")}</span>
      <b>{reading}</b></div>
    <svg viewBox="-8 -8 316 156" preserveAspectRatio="xMidYMid meet" role="img" aria-label={props.kind + " · " + reading}>
      {stick && <>
        <rect width={300 * stick.deadzone} height="140" fill="#E04F7B" opacity=".24" />
        <rect y={140 * (1 - stick.anti_deadzone)} width="300" height={140 * stick.anti_deadzone}
          fill="#D9822B" opacity=".25" />
      </>}
      <path d={path + "V140H0Z"} fill="var(--gold-soft)" />
      <path d={path} fill="none" stroke="var(--gold)" strokeWidth="2.4" vectorEffect="non-scaling-stroke" strokeLinejoin="round" />
      {input !== undefined && (stick
        ? <circle cx={300 * input} cy={140 * (1 - response(input, stick))} r="5.5" fill="white" stroke="var(--gold)" strokeWidth="2.5" />
        : <path d={`M${300 * input} -4V144`} stroke="white" strokeWidth="2.2" />)}
    </svg>
  </div>;
}
