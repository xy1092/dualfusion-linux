import { ButtonItem, PanelSection, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { api, type Change, type Profile, type ProfilePatch } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";
import { Choice } from "./Choice";
import { NativeTriggerToggle } from "./NativeTriggerToggle";

interface Props {
  profile: Profile;
  change: Change;
}

function StickControls({ profile, change, side }: Props & { side: "left_stick" | "right_stick" }) {
  const name = side === "left_stick" ? "Left" : "Right";
  const { curve, deadzone } = profile[side];
  const { draft, adjust } = useSliderPatch(profile.id, change);

  return <>
    <Choice label={name + " stick curve"} value={typeof curve === "string" ? curve : undefined}
      fallback={typeof curve === "object" ? `Custom · ${curve.Custom.toFixed(2)}` : undefined}
      options={{ Linear: "Linear", Precision: "Precision", Dynamic: "Dynamic", Aggressive: "Aggressive" }}
      onChange={value => void change(api.profilePatch({ [side]: { curve: value } }, profile.id))} />
    <PanelSectionRow>
      <SliderField label={name + " deadzone"} min={0} max={50} step={1} showValue valueSuffix="%"
        value={Math.round((draft?.[side]?.deadzone ?? deadzone) * 100)}
        onChange={percent => adjust({ [side]: { deadzone: percent / 100 } })} />
    </PanelSectionRow>
  </>;
}

export function AxesFeelPanel({ profile, change }: Props) {
  const patch = (fields: ProfilePatch) => void change(api.profilePatch(fields, profile.id));
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const impulse = profile.xbox_impulse_triggers ?? true;
  const light = profile.lightbar_mode;
  return <>
    <PanelSection title="Sticks & rapid trigger">
      <StickControls profile={profile} change={change} side="left_stick" />
      <StickControls profile={profile} change={change} side="right_stick" />
      {(["l2_trigger", "r2_trigger"] as const).map(side => <PanelSectionRow key={side}>
        <ToggleField label={side === "l2_trigger" ? "L2 Rapid Trigger" : "R2 Rapid Trigger"}
          checked={profile[side].rapid_trigger !== null}
          onChange={enabled => patch({ [side]: { rapid_trigger: enabled ? Math.round(255 * 0.05) : null } })} />
      </PanelSectionRow>)}
      <PanelSectionRow>
        <ToggleField label="Emulate DualSense Edge (0DF2)" checked={profile.edge_persona ?? false}
          description="Expose Virtual DS5 as DualSense Edge for modded paddles & Edge bindings."
          onChange={edge_persona => patch({ edge_persona })} />
      </PanelSectionRow>
      <PanelSectionRow>
        <ToggleField label="Xbox Impulse Triggers (Series X|S)" checked={impulse}
          description="In Xbox mode, turn off for compatibility with Xbox 360-only games."
          onChange={xbox_impulse_triggers => patch({ xbox_impulse_triggers })} />
      </PanelSectionRow>
      {impulse && <PanelSectionRow>
        <SliderField label="Impulse trigger strength" min={0} max={100} step={1} showValue valueSuffix="%"
          value={draft?.xbox_impulse_strength ?? profile.xbox_impulse_strength ?? 100}
          onChange={xbox_impulse_strength => adjust({ xbox_impulse_strength })} />
      </PanelSectionRow>}
      <NativeTriggerToggle profile={profile} change={change} />
    </PanelSection>
    <PanelSection title="Gyro & feel">
      <Choice label="Gyro mode" value={profile.gyro.mode}
        options={{ Off: "Off", RightStick: "Right stick", Mouse: "Mouse", FlickStick: "Flick Stick" }}
        onChange={mode => patch({ gyro: { mode } })} />
      <Choice label="Gyro activation" value={profile.gyro.activation}
        options={{ Always: "Always", HoldL2: "Hold L2", HoldR2: "Hold R2", HoldTouch: "Hold touchpad",
          HoldTouchLeft: "Hold left touchpad", HoldTouchRight: "Hold right touchpad",
          ToggleMute: "Toggle with Mute" }}
        onChange={activation => patch({ gyro: { activation } })} />
      <Choice label="Gyro trigger mode" value={profile.gyro.trigger_mode}
        options={{ Hold: "Hold", Suppress: "Suppress while held", Toggle: "Toggle", Always: "Always" }}
        onChange={trigger_mode => patch({ gyro: { trigger_mode } })} />
      <PanelSectionRow>
        <ButtonItem layout="below" description="Hold the controller still."
          onClick={() => void change(api.calibrateGyro(false), "Gyro calibrated")}>Calibrate gyro</ButtonItem>
      </PanelSectionRow>
      <Choice label="Touchpad" value={profile.touchpad.mode}
        options={{ Native: "Native", Mouse: "Mouse", DialScroll: "Dial scroll" }}
        onChange={mode => patch({ touchpad: { mode } })} />
      <PanelSectionRow>
        <ToggleField label="Split touchpad click" checked={profile.touchpad.touch_split_click}
          onChange={touch_split_click => patch({ touchpad: { touch_split_click } })} />
      </PanelSectionRow>
      <Choice label="Guide method" value={profile.guide_method}
        options={{ Auto: "Auto", Native: "Native", Disabled: "Disabled" }}
        onChange={guide_method => patch({ guide_method })} />
      <Choice label="Lightbar" value={typeof light === "string" ? light : undefined} fallback="Custom RGB"
        options={{ Off: "Off", Blue: "Blue", Emerald: "Emerald", Purple: "Purple", Red: "Red",
          BatteryGradient: "Battery gradient" }}
        onChange={lightbar_mode => patch({ lightbar_mode })} />
      <PanelSectionRow>
        <ButtonItem layout="below" description="Replace keyboard bindings and enable touchpad mouse."
          onClick={() => void change(api.desktopPreset(profile.id), "Desktop preset applied")}>
          Desktop keyboard & mouse
        </ButtonItem>
      </PanelSectionRow>
    </PanelSection>
  </>;
}
