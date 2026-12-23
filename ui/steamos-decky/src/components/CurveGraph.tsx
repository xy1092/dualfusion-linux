import type { Stick, StoredEffect } from "../bridge";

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
  const { input } = props;
  const stick = props.kind === "stick" ? props.stick : undefined;
  const path = props.kind === "trigger"
    ? "M0 120" + Array.from({ length: 10 }, (_, i) =>
      `V${120 - 15 * Math.min(8, resistance(props.effect, i))}H${(i + 1) * 48}`).join("")
    : Array.from({ length: 121 }, (_, i) => `${i ? "L" : "M"}${i * 4} ${120 - 120 * response(i / 120, props.stick)}`).join("");
  const color = stick ? "#2DD4BF" : "#A4AEFF";
  const reading = input === undefined ? "No signal" : Math.round(input * 100) + "%";
  return <div className="df-graph">
    <div><span>{stick ? "Response · deadzone / anti-deadzone" : "Resistance · travel"}</span>
      <b>{reading}</b></div>
    <svg viewBox="-8 -8 496 136" width="100%" role="img" aria-label={props.kind + " · " + reading}>
      <path d="M0 0H480V120H0Z M0 30H480 M0 60H480 M0 90H480 M120 0V120 M240 0V120 M360 0V120"
        fill="none" stroke="#373D49" />
      {stick && <>
        <rect width={480 * stick.deadzone} height="120" fill="#E04F7B" opacity=".24" />
        <rect y={120 * (1 - stick.anti_deadzone)} width="480" height={120 * stick.anti_deadzone}
          fill="#D9822B" opacity=".25" />
      </>}
      <path d={path + "V120H0Z"} fill={color} opacity=".16" />
      <path d={path} fill="none" stroke={color} strokeWidth="3" strokeLinejoin="round" />
      {input !== undefined && (stick
        ? <circle cx={480 * input} cy={120 * (1 - response(input, stick))} r="6" fill="#DDB898" stroke="#15171E" />
        : <path d={`M${480 * input} -4V124`} stroke="#DDB898" strokeWidth="4" />)}
    </svg>
  </div>;
}
