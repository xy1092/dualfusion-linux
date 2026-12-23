import { DialogButton } from "@decky/ui";
import { api, type Axes } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";
import { Choice } from "./Choice";
import { Slider, Switch, type ProfileProps } from "./Controls";
import { CurveGraph, magnitude } from "./CurveGraph";

export function AxesFeelPanel({ profile, change, axes }: ProfileProps & { axes?: Axes }) {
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
          <h2>{left ? "Left Stick" : "Right Stick"}</h2>
          <CurveGraph kind="stick" stick={stick} input={input} />
          <Choice label="Curve preset" value={typeof curve === "object" ? "Custom" : curve}
            options={{ Linear: "Linear", Precision: "Precision", Dynamic: "S-Curve", Aggressive: "Aggressive", Custom: "Custom" }}
            onChange={preset => adjust({ [side]: { curve: preset === "Custom" ? { Custom: 1.5 } : preset } })} />
          <Slider label="Deadzone" max={50} value={Math.round(stick.deadzone * 100)}
            onChange={v => adjust({ [side]: { deadzone: v / 100 } })} />
          <Slider label="Anti-deadzone" value={Math.round(stick.anti_deadzone * 100)}
            onChange={v => adjust({ [side]: { anti_deadzone: v / 100 } })} />
          {typeof curve === "object" && <Slider label="Custom Exponent" min={0.1} max={8} step={0.1}
            suffix="" value={curve.Custom} onChange={Custom => adjust({ [side]: { curve: { Custom } } })} />}
        </section>;
      })}
    </div>
    <section className="df-deck df-gyro">
      <Switch label="Swap Sticks" checked={profile.swap_sticks}
        onChange={swap_sticks => void change(api.profilePatch({ swap_sticks }, profile.id))} />
      <Choice label="Gyro mode" value={gyro.mode}
        options={{ Off: "Off", RightStick: "Stick Gyro", Mouse: "Gyro Mouse", FlickStick: "Flick Stick" }}
        onChange={mode => void change(api.profilePatch({ gyro: { mode } }, profile.id))} />
      <Slider label="Sensitivity" min={0.1} max={10} step={0.1} suffix="×"
        value={draft?.gyro?.sensitivity ?? gyro.sensitivity} onChange={sensitivity => adjust({ gyro: { sensitivity } })} />
      <Choice label="Activation" value={gyro.activation}
        options={{ Always: "Always", HoldL2: "Hold L2", HoldR2: "Hold R2", HoldTouch: "Hold touchpad",
          HoldTouchLeft: "Hold left touchpad", HoldTouchRight: "Hold right touchpad", ToggleMute: "Toggle Mute" }}
        onChange={activation => void change(api.profilePatch({ gyro: { activation } }, profile.id))} />
      <Choice label="Gate" value={gyro.trigger_mode}
        options={{ Hold: "Hold", Suppress: "Suppress", Toggle: "Toggle", Always: "Always" }}
        onChange={trigger_mode => void change(api.profilePatch({ gyro: { trigger_mode } }, profile.id))} />
      <DialogButton onClick={() => void change(api.calibrateGyro(false), "Gyro calibrated")}>
        Calibrate gyro · hold still
      </DialogButton>
    </section>
  </>;
}
