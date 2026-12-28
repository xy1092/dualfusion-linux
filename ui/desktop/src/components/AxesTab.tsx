import { api, useLive, type Gyro, type Profile, type Stick } from "../bridge";
import { useT } from "../i18n";
import { useSliderPatch } from "../useSliderPatch";
import { Choice, Slider, Switch, type TabProps } from "./Controls";
import { CurveGraph, magnitude } from "./CurveGraph";

type CurvePreset = "Linear" | "Precision" | "Dynamic" | "Aggressive";

export function AxesTab({ state, profile, change }: TabProps) {
  const { t } = useT();
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 85);
  const axes = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;
  const { draft, adjust } = useSliderPatch(profile.id, change);

  const stick = (side: "left_stick" | "right_stick"): Stick => ({ ...profile[side], ...draft?.[side] });
  const gyro: Gyro = { ...profile.gyro, ...draft?.gyro };
  const curveLabels: Record<CurvePreset, string> = {
    Linear: t("线性 (Linear)", "Linear"),
    Precision: t("精准瞄准 (Precision)", "Precision"),
    Dynamic: t("动态 S 曲线 (Dynamic)", "Dynamic"),
    Aggressive: t("激进加速 (Aggressive)", "Aggressive"),
  };

  return <>
    <div className="df-grid">
      {(["left_stick", "right_stick"] as const).map(side => {
        const s = stick(side);
        const isLeft = side === "left_stick";
        const val = typeof s.curve === "string" ? s.curve : undefined;
        const input = axes ? (isLeft ? magnitude(axes.lx, axes.ly) : magnitude(axes.rx, axes.ry)) : undefined;
        return <section key={side} className="df-card">
          <h2>{isLeft ? t("左摇杆", "Left Stick") : t("右摇杆", "Right Stick")}</h2>
          <CurveGraph kind="stick" stick={s} input={input} />
          <Choice label={t("响应曲线", "Curve")} options={curveLabels} value={val} fallback={t("自定义曲线", "Custom")}
            onChange={curve => adjust({ [side]: { curve } })} />
          <Slider label={t("内死区 (Deadzone)", "Deadzone")} max={45} value={Math.round(s.deadzone * 100)}
            onChange={v => adjust({ [side]: { deadzone: v / 100 } })} />
          <Slider label={t("反死区补偿 (Anti-deadzone)", "Anti-deadzone")} max={45} value={Math.round(s.anti_deadzone * 100)}
            onChange={v => adjust({ [side]: { anti_deadzone: v / 100 } })} />
          <Slider label={t("外死区 (Outer)", "Outer Deadzone")} max={35} value={Math.round(s.outer_deadzone * 100)}
            onChange={v => adjust({ [side]: { outer_deadzone: v / 100 } })} />
        </section>;
      })}
    </div>

    <div className="df-grid">
      <section className="df-card">
        <h2>
          {t("陀螺仪体感 (Gyro)", "Gyroscope")}
          <small>{t("零偏", "Bias")} {gyro.bias.map(v => v.toFixed(1)).join(", ")}</small>
        </h2>
        <Choice label={t("体感模式", "Mode")} value={gyro.mode}
          options={{
            Off: t("关闭", "Off"),
            RightStick: t("模拟右摇杆", "Right Stick"),
            Mouse: t("模拟鼠标", "Mouse"),
            FlickStick: "Flick Stick",
          }}
          onChange={mode => void change(api.profilePatch({ gyro: { mode } }, profile.id))} />
        <Choice label={t("激活方式", "Activation")} value={gyro.activation}
          options={{
            Always: t("始终启用", "Always"),
            HoldL2: t("按住 L2", "Hold L2"),
            HoldR2: t("按住 R2", "Hold R2"),
            HoldTouch: t("触碰触控板", "Touchpad"),
            HoldTouchLeft: t("左触控区", "Left Touch"),
            HoldTouchRight: t("右触控区", "Right Touch"),
            ToggleMute: t("静音键切换", "Toggle Mute"),
          }}
          onChange={activation => void change(api.profilePatch({ gyro: { activation } }, profile.id))} />
        <Choice label={t("触发逻辑", "Trigger Mode")} value={gyro.trigger_mode}
          options={{
            Hold: t("按住生效", "Hold"),
            Suppress: t("按住暂停", "Suppress"),
            Toggle: t("单按切换", "Toggle"),
            Always: t("常开", "Always"),
          }}
          onChange={trigger_mode => void change(api.profilePatch({ gyro: { trigger_mode } }, profile.id))} />
        <Slider label={t("体感灵敏度", "Sensitivity")} min={10} max={500} step={5} suffix="%"
          value={Math.round(gyro.sensitivity * 100)}
          onChange={v => adjust({ gyro: { sensitivity: v / 100 } })} />
        <div className="df-grid" style={{ gap: 8 }}>
          <button type="button" className="df-btn df-primary"
            onClick={() => void change(api.calibrateGyro(false), t("陀螺仪零偏校准完成", "Gyro calibrated"))}>
            {t("静置一键校准", "Calibrate Gyro")}
          </button>
          <button type="button" className="df-btn"
            onClick={() => void change(api.calibrateGyro(true), t("已重置陀螺仪零偏", "Gyro bias reset"))}>
            {t("重置零偏", "Reset Bias")}
          </button>
        </div>
      </section>

      <section className="df-card">
        <h2>{t("触控板与桌面操控", "Touchpad & Desktop Control")}</h2>
        <Switch label={t("左右摇杆互换", "Swap Left / Right Sticks")} checked={profile.swap_sticks}
          onChange={swap_sticks => void change(api.profilePatch({ swap_sticks }, profile.id))} />
        <Choice label={t("触控板模式", "Touchpad Mode")} value={profile.touchpad.mode}
          options={{
            Native: t("原生透传 (游戏)", "Native (Game)"),
            Mouse: t("桌面鼠标指针", "Desktop Mouse"),
            DialScroll: t("滚轮/拨盘模式", "Dial Scroll"),
          }}
          onChange={mode => void change(api.profilePatch({ touchpad: { mode: mode as Profile["touchpad"]["mode"] } }, profile.id))} />
        <Switch label={t("触控板左右分区点击 (左键/右键)", "Touchpad Split Click (Left / Right)")}
          checked={profile.touchpad.touch_split_click}
          onChange={touch_split_click => void change(api.profilePatch({ touchpad: { touch_split_click } }, profile.id))} />
        <div className="df-grid" style={{ gap: 8, marginTop: "auto" }}>
          <button type="button" className="df-btn df-primary"
            onClick={() => void change(api.desktopPreset(profile.id), t("已应用桌面键鼠预设", "Desktop preset applied"))}>
            {t("应用桌面键鼠预设", "Apply Desktop Preset")}
          </button>
          <button type="button" className="df-btn"
            onClick={() => void change(api.clearKeyboardPreset(profile.id), t("已清除键鼠预设", "Keyboard preset cleared"))}>
            {t("清除键鼠预设", "Clear Preset")}
          </button>
        </div>
      </section>
    </div>
  </>;
}
