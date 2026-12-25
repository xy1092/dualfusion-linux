import { DialogButton } from "@decky/ui";
import { api, type Axes } from "../bridge";
import { useT } from "../i18n";
import { useSliderPatch } from "../useSliderPatch";
import { Choice } from "./Choice";
import { Slider, Switch, type ProfileProps } from "./Controls";
import { CurveGraph, magnitude } from "./CurveGraph";

export function AxesFeelPanel({ profile, change, axes }: ProfileProps & { axes?: Axes }) {
  const { t } = useT();
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const gyro = profile.gyro;
  return <>
    <div className="df-grid df-cards">
      {(["left_stick", "right_stick"] as const).map(side => {
        const left = side === "left_stick";
        const stick = { ...profile[side], ...draft?.[side] };
        const curve = stick.curve;
        const input = axes && (left ? magnitude(axes.lx, axes.ly) : magnitude(axes.rx, axes.ry));
        return <section key={side}>
          <h2>{left ? t("左摇杆", "Left Stick") : t("右摇杆", "Right Stick")}</h2>
          <CurveGraph kind="stick" stick={stick} input={input} />
          <Choice label={t("响应曲线", "Curve preset")} value={typeof curve === "object" ? "Custom" : curve}
            options={{ Linear: t("线性", "Linear"), Precision: t("精准", "Precision"), Dynamic: t("动态 S 曲线", "S-Curve"),
              Aggressive: t("激进", "Aggressive"), Custom: t("自定义", "Custom") }}
            onChange={preset => adjust({ [side]: { curve: preset === "Custom" ? { Custom: 1.5 } : preset } })} />
          <Slider label={t("内死区", "Deadzone")} max={50} value={Math.round(stick.deadzone * 100)}
            onChange={v => adjust({ [side]: { deadzone: v / 100 } })} />
          <Slider label={t("反死区补偿", "Anti-deadzone")} value={Math.round(stick.anti_deadzone * 100)}
            onChange={v => adjust({ [side]: { anti_deadzone: v / 100 } })} />
          {typeof curve === "object" && <Slider label={t("自定义指数", "Custom Exponent")} min={0.1} max={8} step={0.1}
            suffix="" value={curve.Custom} onChange={Custom => adjust({ [side]: { curve: { Custom } } })} />}
        </section>;
      })}
    </div>
    <section className="df-deck df-gyro">
      <Switch label={t("交换左右摇杆", "Swap Sticks")} checked={profile.swap_sticks}
        onChange={swap_sticks => void change(api.profilePatch({ swap_sticks }, profile.id))} />
      <Choice label={t("陀螺仪模式", "Gyro mode")} value={gyro.mode}
        options={{ Off: t("关闭", "Off"), RightStick: t("模拟右摇杆", "Stick Gyro"), Mouse: t("陀螺仪鼠标", "Gyro Mouse"), FlickStick: "Flick Stick" }}
        onChange={mode => void change(api.profilePatch({ gyro: { mode } }, profile.id))} />
      <Slider label={t("体感灵敏度", "Sensitivity")} min={0.1} max={10} step={0.1} suffix="×"
        value={draft?.gyro?.sensitivity ?? gyro.sensitivity} onChange={sensitivity => adjust({ gyro: { sensitivity } })} />
      <Choice label={t("激活方式", "Activation")} value={gyro.activation}
        options={{ Always: t("常开", "Always"), HoldL2: t("按住 L2", "Hold L2"), HoldR2: t("按住 R2", "Hold R2"),
          HoldTouch: t("触碰触控板", "Hold touchpad"), HoldTouchLeft: t("触碰左触控板", "Hold left touchpad"),
          HoldTouchRight: t("触碰右触控板", "Hold right touchpad"), ToggleMute: t("静音键切换", "Toggle Mute") }}
        onChange={activation => void change(api.profilePatch({ gyro: { activation } }, profile.id))} />
      <Choice label={t("触发门控", "Gate")} value={gyro.trigger_mode}
        options={{ Hold: t("按住启用", "Hold"), Suppress: t("按住抑制", "Suppress"), Toggle: t("切换开关", "Toggle"), Always: t("始终启用", "Always") }}
        onChange={trigger_mode => void change(api.profilePatch({ gyro: { trigger_mode } }, profile.id))} />
      <DialogButton onClick={() => void change(api.calibrateGyro(false), t("陀螺仪校准完成", "Gyro calibrated"))}>
        {t("静置校准陀螺仪", "Calibrate gyro · hold still")}
      </DialogButton>
    </section>
  </>;
}
