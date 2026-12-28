import { useEffect, useState } from "react";
import { api, useLive, type Effect, type Profile, type Scope, type StoredEffect } from "../bridge";
import { useT } from "../i18n";
import { Choice, Slider, Switch, type TabProps } from "./Controls";
import { CurveGraph } from "./CurveGraph";

function section(start: number, end: number, force: number): StoredEffect {
  return { MultiFeedback: { strengths: Array.from({ length: 10 }, (_, i) => i >= start && i <= end ? force : 0) } };
}

const presets: Record<string, StoredEffect> = {
  Off: "Off",
  Feedback: { Feedback: { start_pos: 2, force: 2 } },
  Section: section(2, 6, 5),
  Weapon: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } },
  Bow: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } },
  Vibration: { Vibration: { start_pos: 2, amplitude: 5, frequency_hz: 24 } },
  SlopeFeedback: { SlopeFeedback: { start_pos: 1, end_pos: 8, start_force: 2, end_force: 8 } },
};

function globalEffect(stored: StoredEffect): Effect {
  if (stored === "Off") return { mode: "off" };
  if ("Feedback" in stored) return { mode: "feedback", position: stored.Feedback.start_pos, strength: stored.Feedback.force };
  if ("Weapon" in stored) return { mode: "weapon", position: stored.Weapon.start_pos, end_position: stored.Weapon.end_pos, strength: stored.Weapon.force };
  if ("Bow" in stored) {
    const { start_zone, end_zone, force, snap } = stored.Bow;
    if (start_zone >= end_zone || end_zone > 8) return { mode: "off" };
    const mask = (1 << start_zone) | (1 << end_zone);
    const strength = Math.min(force, 7) | (Math.min(snap, 7) << 3);
    return { mode: "raw", bytes: [0x22, mask & 255, mask >> 8, strength, 0, 0, 0, 0, 0, 0, 0] };
  }
  if ("Vibration" in stored) return { mode: "vibration", position: stored.Vibration.start_pos, amplitude: stored.Vibration.amplitude, frequency_hz: stored.Vibration.frequency_hz };
  if ("SlopeFeedback" in stored) {
    const s = stored.SlopeFeedback;
    return { mode: "slope_feedback", position: s.start_pos, end_position: s.end_pos, strength: s.start_force, end_strength: s.end_force };
  }
  if ("MultiFeedback" in stored) return { mode: "multi_feedback", ...stored.MultiFeedback };
  if ("MultiVibration" in stored) return { mode: "multi_vibration", ...stored.MultiVibration };
  return { mode: "raw", bytes: stored.Raw };
}

function editable(effect: StoredEffect): StoredEffect {
  if (effect === "Off" || !("Raw" in effect)) return effect;
  const [mode, lo, hi, strength, ...rest] = effect.Raw;
  if (mode !== 0x22 || hi > 1 || strength > 63 || rest.some(Boolean)) return effect;
  const mask = lo | (hi << 8);
  const zones = [];
  for (let i = 0; i <= 8; i++) if (mask & (1 << i)) zones.push(i);
  if (zones.length !== 2) return effect;
  return { Bow: { start_zone: zones[0], end_zone: zones[1], force: strength & 7, snap: strength >> 3 } };
}

function asSection(effect: StoredEffect) {
  if (effect === "Off" || !("MultiFeedback" in effect)) return;
  const zones = effect.MultiFeedback.strengths;
  const start = zones.findIndex(Boolean);
  const force = zones[start];
  const end = zones.lastIndexOf(force);
  if (start >= 0 && start < end && zones.every((v, i) => v === (i >= start && i <= end ? force : 0)))
    return { start, end, force };
}

function EffectParams({ effect, update }: { effect: StoredEffect; update: (e: StoredEffect) => void }) {
  const { t } = useT();
  if (effect === "Off") return null;
  const slider = (label: string, value: number, min: number, max: number, onChange: (v: number) => void) =>
    <Slider label={label} min={min} max={max} value={value} suffix="" onChange={onChange} />;
  const span = (start: number, end: number, min: number, max: number, set: (a: number, b: number) => void) => <>
    {slider(t("起始区间", "Start zone"), start, min, max - 1, v => set(v, Math.max(end, v + 1)))}
    {slider(t("结束区间", "End zone"), end, start + 1, max, v => set(start, v))}
  </>;
  const band = asSection(effect);
  if (band) return <>
    {span(band.start, band.end, 0, 9, (a, b) => update(section(a, b, band.force)))}
    {slider(t("阻力力度", "Force"), band.force, 1, 8, v => update(section(band.start, band.end, v)))}
  </>;
  if ("Bow" in effect) {
    const b = effect.Bow;
    return <>
      {span(b.start_zone, b.end_zone, 0, 8, (start_zone, end_zone) => update({ Bow: { ...b, start_zone, end_zone } }))}
      {slider(t("拉弓力度", "Force"), b.force, 0, 7, force => update({ Bow: { ...b, force } }))}
      {slider(t("回弹力度", "Snap"), b.snap, 0, 7, snap => update({ Bow: { ...b, snap } }))}
    </>;
  }
  if ("Weapon" in effect) {
    const w = effect.Weapon;
    return <>
      {span(w.start_pos, w.end_pos, 2, 8, (start_pos, end_pos) => update({ Weapon: { ...w, start_pos, end_pos } }))}
      {slider(t("扳机力度", "Force"), w.force, 0, 7, force => update({ Weapon: { ...w, force } }))}
    </>;
  }
  if ("Feedback" in effect) {
    const f = effect.Feedback;
    return <>
      {slider(t("起始区间", "Start zone"), f.start_pos, 0, 9, start_pos => update({ Feedback: { ...f, start_pos } }))}
      {slider(t("阻力力度", "Force"), f.force, 1, 8, force => update({ Feedback: { ...f, force } }))}
    </>;
  }
  if ("SlopeFeedback" in effect) {
    const s = effect.SlopeFeedback;
    return <>
      {span(s.start_pos, s.end_pos, 0, 9, (start_pos, end_pos) => update({ SlopeFeedback: { ...s, start_pos, end_pos } }))}
      {slider(t("起始力度", "Start force"), s.start_force, 1, 8, start_force => update({ SlopeFeedback: { ...s, start_force } }))}
      {slider(t("末端力度", "End force"), s.end_force, 1, 8, end_force => update({ SlopeFeedback: { ...s, end_force } }))}
    </>;
  }
  if ("Vibration" in effect) {
    const v = effect.Vibration;
    return <>
      {slider(t("起始区间", "Start zone"), v.start_pos, 0, 9, start_pos => update({ Vibration: { ...v, start_pos } }))}
      {slider(t("振幅", "Amplitude"), v.amplitude, 1, 8, amplitude => update({ Vibration: { ...v, amplitude } }))}
      {slider(t("频率 (Hz)", "Frequency (Hz)"), v.frequency_hz, 1, 40, frequency_hz => update({ Vibration: { ...v, frequency_hz } }))}
    </>;
  }
  return null;
}

type Triggers = Profile["adaptive_triggers"];
const shortTravel = Math.round(255 * 0.05);

export function TriggersTab({ state, profile, change }: TabProps) {
  const { t } = useT();
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 85);
  const axes = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;

  const effectLabels = {
    Off: t("关闭", "Off"),
    Feedback: t("持续阻力", "Continuous"),
    Section: t("分段阻力", "Section"),
    Weapon: t("枪械扳机", "Weapon"),
    Bow: t("拉弓回弹", "Bow"),
    Vibration: t("震动扳机", "Vibration"),
    SlopeFeedback: t("渐进斜坡", "Slope Feedback"),
  };

  const [scope, setScope] = useState<Scope>(state.global_triggers ? "global" : "profile");
  const [draft, setDraft] = useState<Triggers>();
  const saved = scope === "global" && state.global_triggers ? state.global_triggers : profile.adaptive_triggers;
  const keyStr = JSON.stringify(saved);
  useEffect(() => setDraft(undefined), [scope, keyStr]);
  const current = draft ?? saved;
  const { sync, left, right } = current;

  async function apply() {
    const triggers = { sync, left, right: sync ? left : right };
    const hasEffect = left !== "Off" || triggers.right !== "Off";
    const request = scope === "global"
      ? api.triggers("global", sync, globalEffect(left), globalEffect(triggers.right))
      : api.profilePatch(
          hasEffect !== profile.override_native_triggers
            ? { adaptive_triggers: triggers, override_native_triggers: hasEffect }
            : { adaptive_triggers: triggers },
          profile.id);
    if (await change(request, t("扳机效果已应用", "Triggers applied"))) setDraft(undefined);
  }

  return <>
    <div className="df-grid">
      {(["left", "right"] as const).map(side => {
        const l2 = side === "left";
        const key = l2 ? "l2_trigger" : "r2_trigger";
        const effect = editable(sync ? left : current[side]);
        const name = effect === "Off" ? "Off" : asSection(effect) ? "Section"
          : (Object.keys(effectLabels).find(k => k in effect) as keyof typeof effectLabels | undefined);
        const update = (value: StoredEffect) => setDraft(sync
          ? { sync, left: value, right: value } : { ...current, [side]: value });
        const toggle = (field: "hair_trigger" | "rapid_trigger", enabled: boolean) =>
          void change(api.profilePatch({ [key]: { [field]: enabled ? shortTravel : null } }, profile.id));
        return <section key={side} className="df-card">
          <h2>{l2 ? "L2" : "R2"} <small>{sync ? t("左右同步", "Synced") : t("独立设置", "Independent")}</small></h2>
          <CurveGraph kind="trigger" effect={effect} input={axes && (l2 ? axes.l2 : axes.r2) / 255} />
          <Choice label={t("阻力效果", "Effect")} options={effectLabels} value={name} fallback={t("自定义效果", "Custom")}
            onChange={v => update(presets[v])} />
          <EffectParams effect={effect} update={update} />
          <div className="df-grid" style={{ gap: 8 }}>
            <Switch label={t("短行程", "Hair Trigger")} checked={profile[key].hair_trigger != null}
              onChange={v => toggle("hair_trigger", v)} />
            <Switch label={t("连发 RT", "Rapid Trigger")} checked={profile[key].rapid_trigger != null}
              onChange={v => toggle("rapid_trigger", v)} />
          </div>
        </section>;
      })}
    </div>

    <section className="df-card">
      <h2>{t("应用与兼容选项", "Apply & Compatibility")}</h2>
      <div className="df-grid" style={{ gap: 10 }}>
        <Switch label={t("L2 / R2 同步", "Sync L2 / R2")} checked={sync} onChange={s => setDraft({ ...current, sync: s })} />
        <Switch label={t("覆盖原生扳机", "Override Native Triggers")} checked={profile.override_native_triggers}
          onChange={override_native_triggers => void change(api.profilePatch({ override_native_triggers }, profile.id))} />
        <Switch label={t("Xbox 脉冲扳机转换", "Xbox Impulse Triggers")} checked={profile.xbox_impulse_triggers ?? true}
          onChange={xbox_impulse_triggers => void change(api.profilePatch({ xbox_impulse_triggers }, profile.id))} />
        <Slider label={t("Xbox 脉冲强度", "Xbox Impulse Strength")}
          value={profile.xbox_impulse_strength ?? 100}
          onChange={xbox_impulse_strength => void change(api.profilePatch({ xbox_impulse_strength }, profile.id))} />
      </div>
      <div className="df-grid-3">
        <Choice label={t("生效范围", "Scope")}
          options={{ profile: t("当前方案", "Profile"), global: t("全局覆盖", "Global") }}
          value={scope} onChange={setScope} />
        <button type="button" className="df-btn df-primary" onClick={() => void apply()}>
          {t("应用扳机效果", "Apply Effects")}{draft ? " *" : ""}
        </button>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
          <button type="button" className="df-btn" disabled={!state.global_triggers} onClick={async () => {
            if (await change(api.clearGlobalTriggers(), t("已清除全局覆盖", "Global override cleared"))) setScope("profile");
          }}>{t("清除全局", "Clear Global")}</button>
          <button type="button" className="df-btn" onClick={() => void change(api.test("triggers"))}>
            {t("测试脉冲", "Test Pulse")}
          </button>
        </div>
      </div>
    </section>
  </>;
}
