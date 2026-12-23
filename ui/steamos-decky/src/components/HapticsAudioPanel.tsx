import { DialogButton, Dropdown } from "@decky/ui";
import { api, type Audio, type Snapshot } from "../bridge";
import { useSliderPatch } from "../useSliderPatch";
import { useSettings } from "../useController";
import { Choice } from "./Choice";
import { Slider, Switch, type ProfileProps } from "./Controls";

export function HapticsAudioPanel({ state, profile, change }: ProfileProps & { state: Snapshot }) {
  const { data, error, retry } = useSettings(state.state_revision);
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const audio = { ...state.audio_to_haptics, ...draft?.audio_to_haptics };
  const adjustAudio = (audio_to_haptics: Partial<Audio>) => adjust({ audio_to_haptics });
  const high = audio.highpass_hz ?? 25;
  const target = state.mute_target;
  const targets = [
    { data: "controller", label: "Controller mic" },
    { data: "default_system_mic", label: "System mic" },
  ];
  if (typeof target === "object") targets.push({ data: "named", label: target.named_target });

  return <section>
    <h2>PipeWire · 4ch</h2>
    <Switch label="Desktop Audio-to-Haptics" checked={audio.enabled} onChange={enabled => adjustAudio({ enabled })} />
    <Slider label="High-pass" suffix=" Hz" max={audio.lowpass_hz - 1}
      value={high} onChange={highpass_hz => adjustAudio({ highpass_hz })} />
    <Slider label="Low-pass" suffix=" Hz" min={Math.max(high + 1, 80)} max={300}
      value={audio.lowpass_hz} onChange={lowpass_hz => adjustAudio({ lowpass_hz })} />
    <Slider label="Gain" max={400} step={5} value={Math.round(audio.gain * 100)}
      onChange={v => adjustAudio({ gain: v / 100 })} />
    <Slider label="Threshold" value={Math.round(audio.threshold * 100)}
      onChange={v => adjustAudio({ threshold: v / 100 })} />
    {error && <DialogButton onClick={retry}>{error} · Retry settings</DialogButton>}
    {data && <>
      <Choice label="Bluetooth route" value={data.bt_audio_headset ? "headset" : "speaker"}
        options={{ speaker: "Speaker", headset: "3.5 mm headset" }}
        onChange={value => void change(api.setAppSettings({ bt_audio_headset: value === "headset" }))} />
      <Switch label="Allow BT Mic" checked={data.allow_bt_mic}
        onChange={allow_bt_mic => void change(api.setAppSettings({ allow_bt_mic }))} />
    </>}
    <Switch label="Hardware mute" checked={state.muted}
      onChange={muted => void change(api.mute(muted, target))} />
    <div className="df-choice"><span>Mute LED sync</span>
      <Dropdown menuLabel="Mute LED sync" rgOptions={targets} selectedOption={typeof target === "object" ? "named" : target}
        onChange={({ data }) => void change(api.muteTarget(data === "named" ? target : data))} />
    </div>
  </section>;
}
