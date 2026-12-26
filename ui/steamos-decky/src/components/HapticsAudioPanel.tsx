import { DialogButton, Dropdown, Focusable } from "@decky/ui";
import { api, run, useLive, type Audio, type Snapshot } from "../bridge";
import { useT } from "../i18n";
import { useSliderPatch } from "../useSliderPatch";
import { useSettings } from "../useController";
import { Choice } from "./Choice";
import { Levels, Slider, Switch, type ProfileProps } from "./Controls";

export function HapticsAudioPanel({ state, profile, change }: ProfileProps & { state: Snapshot }) {
  const { t } = useT();
  const { data, error, retry } = useSettings(state.state_revision);
  const debug = useLive(api.debug, true, 1000);
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const audio = { ...state.audio_to_haptics, ...draft?.audio_to_haptics };
  const adjustAudio = (audio_to_haptics: Partial<Audio>) => adjust({ audio_to_haptics });
  const high = audio.highpass_hz ?? 25;
  const target = state.mute_target;
  const targets = [
    { data: "controller", label: t("手柄麦克风", "Controller mic") },
    { data: "default_system_mic", label: t("系统默认麦克风", "System mic") },
  ];
  if (typeof target === "object") targets.push({ data: "named", label: target.named_target });

  return <>
    <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid df-cards">
      <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
        <section>
          <h2>PipeWire · 4ch A2H</h2>
          <Switch label={t("桌面音频转触觉 (A2H)", "Desktop Audio-to-Haptics")} checked={audio.enabled}
            onChange={enabled => adjustAudio({ enabled })} />
          <Slider label={t("高通截止", "High-pass")} suffix=" Hz" max={audio.lowpass_hz - 1}
            value={high} onChange={highpass_hz => adjustAudio({ highpass_hz })} />
          <Slider label={t("低通截止", "Low-pass")} suffix=" Hz" min={Math.max(high + 1, 80)} max={300}
            value={audio.lowpass_hz} onChange={lowpass_hz => adjustAudio({ lowpass_hz })} />
          <Slider label={t("触觉增益", "Gain")} max={400} step={5} value={Math.round(audio.gain * 100)}
            onChange={v => adjustAudio({ gain: v / 100 })} />
          <Slider label={t("噪声门限", "Threshold")} value={Math.round(audio.threshold * 100)}
            onChange={v => adjustAudio({ threshold: v / 100 })} />
          <small>{t("实时将游戏音频低频段拆分为左右独立 HD 音圈波形，支持 USB 与蓝牙 0x32。",
            "Splits game audio low bands into stereo HD voice-coil waveforms over USB and BT 0x32.")}</small>
        </section>
      </Focusable>
      <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
        <section>
          <h2>{t("蓝牙音频与静音", "BT Audio & Mute")}</h2>
          <Levels profile={profile} state={state} change={change} />
          {error && <DialogButton onClick={retry}>{error} · {t("重试设置", "Retry settings")}</DialogButton>}
          {data && <>
            <Choice label={t("蓝牙音频路由", "Bluetooth route")} value={data.bt_audio_headset ? "headset" : "speaker"}
              options={{ speaker: t("手柄扬声器", "Speaker"), headset: t("3.5 mm 耳机", "3.5 mm headset") }}
              onChange={value => void change(api.setAppSettings({ bt_audio_headset: value === "headset" }))} />
            <Switch label={t("启用蓝牙麦克风", "Allow BT Mic")} checked={data.allow_bt_mic}
              onChange={allow_bt_mic => void change(api.setAppSettings({ allow_bt_mic }))} />
          </>}
          <Switch label={t("硬件静音", "Hardware mute")} checked={state.muted}
            onChange={muted => void change(api.mute(muted, target))} />
          <div className="df-choice"><span>{t("静音橙灯联动", "Mute LED sync")}</span>
            <Dropdown menuLabel={t("静音橙灯联动", "Mute LED sync")} rgOptions={targets}
              selectedOption={typeof target === "object" ? "named" : target}
              onChange={({ data }) => void change(api.muteTarget(data === "named" ? target : data))} />
          </div>
          <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid">
            <DialogButton onClick={() => void run(api.test("haptics_both"))}>{t("触觉测试", "Test Haptics")}</DialogButton>
            <DialogButton onClick={() => void run(api.chime())}>{t("扬声器测试音", "Test Speaker")}</DialogButton>
          </Focusable>
        </section>
      </Focusable>
    </Focusable>
    <section className="df-quickbar">
      <h2>
        {t("实时 4ch 音频链路状态", "Live 4ch Audio Pipeline")}
        <small>{state.transport === "usb" ? "USB 4ch · 48kHz" : `BT 4ch · ${bt?.opus_version ?? "Opus"}`}</small>
      </h2>
      <div className="df-stat-strip">
        <div><span>0x31 {t("状态帧", "State")}</span><b>{bt?.packets_31 ?? 0}</b></div>
        <div><span>0x32 {t("HD 触觉", "Haptics")}</span><b>{bt?.packets_32 ?? 0}</b></div>
        <div><span>0x36 {t("扬声器", "Audio")}</span><b>{bt?.packets_36 ?? 0}</b></div>
        <div><span>0xD4 {t("麦克风", "Mic")}</span><b>{bt?.mic_packets ?? 0}</b></div>
      </div>
    </section>
  </>;
}
