import { api, run, useLive, type Audio, type MuteTarget } from "../bridge";
import { useT } from "../i18n";
import { useSettings } from "../useController";
import { useSliderPatch } from "../useSliderPatch";
import { Choice, Slider, Switch, type TabProps } from "./Controls";

export function AudioTab({ state, profile, change }: TabProps) {
  const { t } = useT();
  const { data } = useSettings(state.state_revision);
  const debug = useLive(api.debug, true, 1000);
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const { draft, adjust } = useSliderPatch(profile.id, change);
  const audio = { ...state.audio_to_haptics, ...draft?.audio_to_haptics };
  const adjustAudio = (audio_to_haptics: Partial<Audio>) => adjust({ audio_to_haptics });
  const high = audio.highpass_hz ?? 25;
  const sep = Math.round((audio.stereo_separation ?? 1) * 100);
  const volume = draft?.speaker_volume ?? state.speaker_volume ?? -1;
  const target = state.mute_target;
  const targetKey = typeof target === "object" ? "named" : target;

  return <>
    <div className="df-grid">
      <section className="df-card">
        <h2>PipeWire · 4ch A2H</h2>
        <Switch label={t("桌面音频转高清触觉 (A2H)", "Desktop Audio-to-Haptics")} checked={audio.enabled}
          onChange={enabled => adjustAudio({ enabled })} />
        <Slider label={t("高通截止频率", "High-pass")} suffix=" Hz" min={0} max={Math.max(1, audio.lowpass_hz - 1)}
          value={high} onChange={highpass_hz => adjustAudio({ highpass_hz })} />
        <Slider label={t("低通截止频率", "Low-pass")} suffix=" Hz" min={Math.max(high + 1, 80)} max={300}
          value={audio.lowpass_hz} onChange={lowpass_hz => adjustAudio({ lowpass_hz })} />
        <Slider label={t("触觉增益", "Haptic Gain")} max={400} step={5} value={Math.round(audio.gain * 100)}
          onChange={v => adjustAudio({ gain: v / 100 })} />
        <Slider label={t("噪声门限", "Threshold")} value={Math.round(audio.threshold * 100)}
          onChange={v => adjustAudio({ threshold: v / 100 })} />
        <Slider label={t("左右声道分离度", "Stereo Separation")} value={sep}
          onChange={v => adjustAudio({ stereo_separation: v / 100 })} />
        <small>{t("实时将游戏音频低频段拆分为左右独立 HD 音圈波形，支持 USB 4ch 与蓝牙 0x32。",
          "Splits game audio low bands into stereo HD voice-coil waveforms over USB and BT 0x32.")}</small>
      </section>

      <section className="df-card">
        <h2>{t("震动 · 扬声器 · 蓝牙音频", "Rumble, Speaker & BT Audio")}</h2>
        <Slider label={t("基础震动强度", "Rumble Intensity")} value={draft?.rumble_percent ?? state.rumble_percent ?? 100}
          onChange={rumble_percent => adjust({ rumble_percent })} />
        <Slider label={t("手柄扬声器音量", "Controller Speaker")} min={-1} max={100} value={volume}
          format={v => v < 0 ? t("跟随系统自动", "Auto") : `${v}%`}
          onChange={speaker_volume => adjust({ speaker_volume })} />
        {data && <>
          <Choice label={t("手柄音频输出口", "Controller Audio Route")}
            value={data.bt_audio_headset ? "headset" : "speaker"}
            options={{ speaker: t("手柄扬声器", "Controller Speaker"), headset: t("3.5 mm 耳机孔", "3.5 mm Headset") }}
            onChange={v => void change(api.setAppSettings({ bt_audio_headset: v === "headset" }))} />
          <Switch label={t("启用蓝牙双向麦克风 (0xD4)", "Allow Bluetooth Mic (0xD4)")} checked={data.allow_bt_mic}
            onChange={allow_bt_mic => void change(api.setAppSettings({ allow_bt_mic }))} />
        </>}
        <Switch label={t("硬件静音 · 橙灯", "Hardware Mute · LED")} checked={state.muted}
          onChange={muted => void change(api.mute(muted, target))} />
        <Choice<string> label={t("静音橙灯联动目标", "Mute LED Sync Target")}
          value={targetKey}
          options={typeof target === "object"
            ? { controller: t("手柄麦克风", "Controller mic"), default_system_mic: t("系统默认麦克风", "System mic"), named: target.named_target }
            : { controller: t("手柄麦克风", "Controller mic"), default_system_mic: t("系统默认麦克风", "System mic") }}
          onChange={v => void change(api.muteTarget((v === "named" ? target : v) as MuteTarget))} />
        <div className="df-grid" style={{ gap: 8 }}>
          <button type="button" className="df-btn" onClick={() => void run(api.test("haptics_both"), t("已发送触觉测试", "Haptics test sent"))}>
            {t("双侧触觉测试", "Test Haptics")}
          </button>
          <button type="button" className="df-btn" onClick={() => void run(api.chime(), t("已发送扬声器测试音", "Chime sent"))}>
            {t("扬声器测试音", "Test Speaker")}
          </button>
        </div>
      </section>
    </div>

    <section className="df-card">
      <h2>
        {t("实时 4ch 音频链路状态", "Live 4ch Audio Pipeline")}
        <small>{state.transport === "usb" ? "USB 4ch · 48 kHz" : `Bluetooth 4ch · ${bt?.opus_version ?? "Opus"}`}</small>
      </h2>
      <div className="df-stat-strip">
        <div><span>0x31 {t("状态帧", "State")}</span><b>{bt?.packets_31 ?? 0}</b></div>
        <div><span>0x32 {t("HD 触觉", "Haptics")}</span><b>{bt?.packets_32 ?? 0}</b></div>
        <div><span>0x36 {t("扬声器", "Speaker")}</span><b>{bt?.packets_36 ?? 0}</b></div>
        <div><span>0xD4 {t("麦克风", "Mic")}</span><b>{bt?.mic_packets ?? 0}</b></div>
      </div>
    </section>
  </>;
}
