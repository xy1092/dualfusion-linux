import { DropdownItem, PanelSection, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { api, type Audio, type Change, type Snapshot } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";

export function HapticsAudioPanel({ state, profileId, change }: {
  state: Snapshot; profileId: string; change: Change;
}) {
  const { draft, adjust } = useSliderPatch(profileId, change);
  const audio = { ...state.audio_to_haptics, ...draft?.audio_to_haptics };
  const adjustAudio = (audio_to_haptics: Partial<Audio>) => adjust({ audio_to_haptics });
  const volume = draft?.speaker_volume ?? state.speaker_volume ?? -1;
  const target = state.mute_target;
  const targets = [
    { data: "controller", label: "Controller mic" },
    { data: "default_system_mic", label: "System mic" },
  ];
  if (typeof target === "object") targets.push({ data: "named", label: target.named_target });

  return <PanelSection title="Haptics & audio">
    <PanelSectionRow>
      <SliderField label="Rumble" min={0} max={100} step={1} showValue valueSuffix="%"
        value={draft?.rumble_percent ?? state.rumble_percent ?? 0}
        onChange={rumble_percent => adjust({ rumble_percent })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label={volume === -1 ? "Speaker volume · Auto" : "Speaker volume"}
        description="Move below 0% for Auto" min={-1} max={100} step={1}
        showValue={volume !== -1} valueSuffix="%" value={volume}
        onChange={speaker_volume => adjust({ speaker_volume })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label="Audio to haptics" checked={audio.enabled}
        onChange={enabled => adjustAudio({ enabled })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label="Haptic gain" min={0} max={400} step={5} showValue valueSuffix="%"
        value={Math.round(audio.gain * 100)} onChange={v => adjustAudio({ gain: v / 100 })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label="Low-pass cutoff" min={80} max={300} step={5} showValue valueSuffix=" Hz"
        value={audio.lowpass_hz} onChange={lowpass_hz => adjustAudio({ lowpass_hz })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label={<span><span style={{ color: state.muted ? "#FB923C" : "#64748B" }}>● </span>
        Hardware mute</span>} checked={state.muted}
        onChange={muted => void change(api.mute(muted, target))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <DropdownItem label="Mute LED sync" layout="below" rgOptions={targets}
        selectedOption={typeof target === "object" ? "named" : target}
        onChange={({ data }) => void change(api.muteTarget(data === "named" ? target : data))} />
    </PanelSectionRow>
  </PanelSection>;
}
