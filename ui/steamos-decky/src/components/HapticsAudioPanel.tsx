import { DropdownItem, PanelSection, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { useEffect, useRef, useState } from "react";
import { api, type Audio, type Change, type Snapshot } from "../bridge";

interface Levels {
  rumble?: number;
  volume?: number;
  audio?: Partial<Audio>;
}

export function HapticsAudioPanel({ state, change }: { state: Snapshot; change: Change }) {
  // Coalesce repeats from the D-pad. All DSP fields travel in one flat v1 request.
  const [draft, setDraft] = useState<Levels>();
  const latest = useRef({ state, change });
  latest.current = { state, change };
  useEffect(() => {
    if (!draft) return;
    const timer = setTimeout(async () => {
      const { state, change } = latest.current;
      const jobs: Promise<boolean>[] = [];
      if (draft.rumble !== undefined) jobs.push(change(api.rumble(draft.rumble)));
      if (draft.volume !== undefined) jobs.push(change(api.volume(draft.volume)));
      if (draft.audio) {
        const a = { ...state.audio_to_haptics, ...draft.audio };
        jobs.push(change(api.audio(a.enabled, a.gain, a.lowpass_hz, a.threshold,
          a.highpass_hz, a.stereo_separation)));
      }
      await Promise.all(jobs);
      setDraft(current => current === draft ? undefined : current);
    }, 160);
    return () => clearTimeout(timer);
  }, [draft]);

  const audio = { ...state.audio_to_haptics, ...draft?.audio };
  const adjust = (patch: Partial<Audio>) =>
    setDraft(d => ({ ...d, audio: { ...d?.audio, ...patch } }));
  const volume = draft?.volume ?? state.speaker_volume ?? -1;
  const target = state.mute_target;
  const targets = [
    { data: "controller", label: "Controller mic" },
    { data: "default_system_mic", label: "System mic" },
  ];
  if (typeof target === "object") targets.push({ data: "named", label: target.named_target });

  return <PanelSection title="Haptics & audio">
    <PanelSectionRow>
      <SliderField label="Rumble" min={0} max={100} step={1} showValue valueSuffix="%"
        value={draft?.rumble ?? state.rumble_percent ?? 0}
        onChange={rumble => setDraft(d => ({ ...d, rumble }))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label="Speaker volume" description={volume < 0 ? "Automatic · move to set manually"
        : "BT 4ch · front audio, rear HD haptics"}
        min={0} max={100} step={1} showValue={volume >= 0} valueSuffix="%" value={Math.max(volume, 0)}
        onChange={volume => setDraft(d => ({ ...d, volume }))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label="Audio to haptics" checked={audio.enabled}
        onChange={enabled => adjust({ enabled })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label="Haptic gain" min={0} max={400} step={5} showValue valueSuffix="%"
        value={Math.round(audio.gain * 100)} onChange={v => adjust({ gain: v / 100 })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <SliderField label="Low-pass cutoff" min={80} max={300} step={5} showValue valueSuffix=" Hz"
        value={audio.lowpass_hz} onChange={lowpass_hz => adjust({ lowpass_hz })} />
    </PanelSectionRow>
    <PanelSectionRow>
      <ToggleField label={<span><span style={{ color: state.muted ? "#FB923C" : "#64748B" }}>● </span>
        Hardware mute</span>} checked={state.muted}
        onChange={muted => void change(api.mute(muted, target))} />
    </PanelSectionRow>
    <PanelSectionRow>
      <DropdownItem label="Mute LED sync" layout="below" rgOptions={targets}
        selectedOption={typeof target === "object" ? "named" : target}
        onChange={({ data }) => void change(api.mute(state.muted, data === "named" ? target : data))} />
    </PanelSectionRow>
  </PanelSection>;
}
