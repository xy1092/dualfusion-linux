import { definePlugin } from "@decky/api";
import { ButtonItem, DialogButton, Focusable, PanelSection, PanelSectionRow, showModal, useQuickAccessVisible } from "@decky/ui";
import { useState } from "react";
import { api, notify, run, type Profile, type StoredEffect } from "./bridge";
import { Switch, UsbPolling } from "./components/Controls";
import { DeckStudio } from "./components/DeckStudio";
import { DualOrbHeader, DualOrbIcon } from "./components/DualOrbHeader";
import { ModeSelector } from "./components/ModeSelector";
import { isEnglish, langContext } from "./i18n";
import { activeSteamWindow } from "./steamWindow";
import { styles } from "./styles";
import { themeStyle } from "./theme";
import { useController, useSettings } from "./useController";

const quickTriggers: { id: string; zh: string; en: string; effect: StoredEffect }[] = [
  { id: "Off", zh: "关闭", en: "Off", effect: "Off" },
  { id: "Feedback", zh: "轻阻尼", en: "Soft", effect: { Feedback: { start_pos: 2, force: 3 } } },
  { id: "Weapon", zh: "步枪墙", en: "Weapon", effect: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } } },
  { id: "Bow", zh: "弓弦", en: "Bow", effect: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } } },
];

const quickRumbles = [0, 25, 50, 75, 100] as const;

const quickLights: { id: Profile["lightbar_mode"]; zh: string; en: string; dot: string }[] = [
  { id: "BatteryGradient", zh: "电量", en: "Batt", dot: "linear-gradient(135deg,#58B98B,#CFA25E)" },
  { id: "Blue", zh: "钴蓝", en: "Blue", dot: "#7B9BE6" },
  { id: "Emerald", zh: "松石", en: "Sage", dot: "#58B98B" },
  { id: "Purple", zh: "雾紫", en: "Plum", dot: "#9B8EE0" },
  { id: "Red", zh: "玫瑰", en: "Rose", dot: "#CF748E" },
  { id: "Off", zh: "关闭", en: "Off", dot: "#2A2E39" },
];

function triggerKind(effect: StoredEffect | undefined): string {
  if (!effect || effect === "Off") return "Off";
  return Object.keys(effect)[0] ?? "";
}

function QamGlyph({ kind }: { kind: "trig" | "audio" | "test" | "ui" }) {
  const path = kind === "trig"
    ? "M4 3h8l-1.2 6.8c-.3 1.4-1.2 2.2-2.4 2.2H7.6c.7-2 1-4 .4-5.8H4z"
    : kind === "audio"
      ? "M1.5 8h2.6l1.7-4.5L8 12.5l2.2-7.2L11.8 8h2.7"
      : kind === "test"
        ? "M2 4.2h12a2.2 2.2 0 0 1 2 2.2v3.2a2.2 2.2 0 0 1-2 2.2H2a2.2 2.2 0 0 1-2-2.2V6.4A2.2 2.2 0 0 1 2 4.2z M5.2 6.4v3.2 M3.6 8h3.2"
        : "M8 2.2a5.8 5.8 0 1 0 0 11.6A5.8 5.8 0 0 0 8 2.2z M8 5v6 M5 8h6";
  return <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor"
    strokeWidth="1.65" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={path} />
  </svg>;
}

function QuickAccess() {
  const visible = useQuickAccessVisible();
  const { state, snapshot, profile, appid, change, save, error, retry } = useController(visible);
  const settings = useSettings(snapshot?.state_revision ?? 0);
  const english = isEnglish(settings.data?.language);
  const t = (zh: string, en: string) => (english ? en : zh);
  const [starting, setStarting] = useState(false);

  async function start() {
    setStarting(true);
    try {
      const reply = await api.start();
      if (reply.status === "error") notify(reply.message);
      state.reload();
    } catch (err) {
      notify(String(err));
    } finally {
      setStarting(false);
    }
  }

  if (!snapshot || error) {
    const failure = state.value?.status === "error" ? state.value : undefined;
    return <PanelSection title="DualFusion">
      <PanelSectionRow>
        <div style={{ overflowWrap: "anywhere", fontSize: 14 }}>
          {error || failure?.message || t("正在连接…", "Connecting…")}
          {failure?.hint && <p><code>{failure.hint}</code></p>}
        </div>
      </PanelSectionRow>
      {failure?.code === "offline" && <PanelSectionRow>
        <ButtonItem layout="below" disabled={starting} onClick={() => void start()}>
          {starting ? t("正在启动…", "Starting…") : t("启动 DualFusion", "Start DualFusion")}
        </ButtonItem>
      </PanelSectionRow>}
      {(failure || error) && <PanelSectionRow>
        <ButtonItem layout="below" onClick={retry}>{t("重试", "Retry")}</ButtonItem>
      </PanelSectionRow>}
    </PanelSection>;
  }

  const openDrawer = (initialTab = 0, initialUiView = false) =>
    showModal(<DeckStudio initialTab={initialTab} initialUiView={initialUiView} />, activeSteamWindow(),
      { bNeverPopOut: true, bHideActionIcons: true, fnOnClose: retry });
  const activeTrigger = triggerKind(snapshot.global_triggers?.left ?? profile?.adaptive_triggers.left);
  const rumble = Math.round(snapshot.rumble_percent ?? 100);
  const nearestRumble = quickRumbles.reduce((a, b) => (Math.abs(b - rumble) < Math.abs(a - rumble) ? b : a));
  const curLight = typeof profile?.lightbar_mode === "string" ? profile.lightbar_mode : "";

  const LangProvider = langContext().Provider;
  return <LangProvider value={english}>
    <PanelSection>
      <style>{styles}</style>
      <div className="df df-qam" style={themeStyle(settings.data)}>
        <div className="df-qam-card">
          <DualOrbHeader state={snapshot} name={profile?.name} appid={appid} />
        </div>

        {profile && <>
          <div className="df-qam-card df-qam-controls">
            <ModeSelector state={snapshot} change={change} />

            <div className="df-qam-block">
              <div className="df-qam-head">
                <span className="df-qam-label">{t("自适应扳机", "Adaptive Triggers")}</span>
                <span className="df-qam-val">{activeTrigger === "Off" ? "OFF" : activeTrigger.toUpperCase()}</span>
              </div>
              <Focusable flow-children="row" navEntryPreferPosition={2} className="df-qam-triggers">
                {quickTriggers.map(item => <DialogButton key={item.id}
                  className={activeTrigger === item.id ? "df-active" : undefined}
                  onClick={() => void change(api.profilePatch(
                    {
                      adaptive_triggers: { sync: true, left: item.effect, right: item.effect },
                      override_native_triggers: item.id !== "Off",
                    }, profile.id),
                    t(`扳机 · ${item.zh}`, `Triggers · ${item.en}`))}>
                  {t(item.zh, item.en)}
                </DialogButton>)}
              </Focusable>
            </div>

            <div className="df-qam-block">
              <div className="df-qam-head">
                <span className="df-qam-label">{t("震动强度", "Rumble Strength")}</span>
                <span className="df-qam-val">{rumble}%</span>
              </div>
              <Focusable flow-children="row" navEntryPreferPosition={2} className="df-qam-rumbles">
                {quickRumbles.map(pct => <DialogButton key={pct}
                  className={nearestRumble === pct ? "df-active" : undefined}
                  onClick={() => void change(api.profilePatch({ rumble_percent: pct }, profile.id),
                    t(`震动 · ${pct}%`, `Rumble · ${pct}%`))}>
                  {pct === 0 ? t("关", "0") : `${pct}%`}
                </DialogButton>)}
              </Focusable>
            </div>

            <div className="df-qam-switches df-tiles">
              {snapshot.effective_mode !== "direct" && <Switch icon="hide"
                label={t("隐藏物理手柄", "Hide Physical")}
                status={snapshot.hide_physical
                  ? (snapshot.isolation_degraded ? t("部分隔离", "Partial") : t("已隔离", "Isolated"))
                  : t("防双输入", "No double input")}
                checked={snapshot.hide_physical}
                onChange={enabled => void change(api.hide(enabled))} />}
              <Switch icon="audio" label={t("桌面触觉 A2H", "Desktop A2H")} checked={snapshot.audio_to_haptics.enabled}
                onChange={enabled => void change(api.profilePatch({ audio_to_haptics: { enabled } }, profile.id))} />
              {visible && <UsbPolling compact />}
              <Switch label={t("硬件静音 · 橙灯", "Hardware Mute · LED")} checked={snapshot.muted}
                onChange={muted => void change(api.mute(muted, snapshot.mute_target))} />
            </div>

            <div className="df-qam-block">
              <div className="df-qam-head">
                <span className="df-qam-label">{t("灯条光效", "Lightbar")}</span>
                <span className="df-qam-val">{curLight ? curLight.replace("BatteryGradient", "BATT").toUpperCase() : "RGB"}</span>
              </div>
              <Focusable flow-children="row" navEntryPreferPosition={2} className="df-qam-lights">
                {quickLights.map(item => <DialogButton key={String(item.id)}
                  className={curLight === item.id ? "df-light-active" : undefined}
                  onClick={() => void change(api.profilePatch({ lightbar_mode: item.id }, profile.id),
                    t(`灯条 · ${item.zh}`, `LED · ${item.en}`))}>
                  <i style={{ background: item.dot }} />{t(item.zh, item.en)}
                </DialogButton>)}
              </Focusable>
            </div>
          </div>
        </>}

        <div className="df-qam-card df-qam-entry">
          <Focusable flow-children="row" navEntryPreferPosition={2} className="df-qam-ftiles">
            <DialogButton className={activeTrigger !== "Off" ? "df-ftile df-ftile-on" : "df-ftile"} onClick={() => openDrawer(1)}>
              <span className="df-ftile-ic"><QamGlyph kind="trig" /></span>
              <span className="df-ftile-txt">{t("扳机曲线", "Triggers")}</span>
              <small>{activeTrigger === "Off" ? "OFF" : "ON"}</small>
            </DialogButton>
            <DialogButton className={snapshot.audio_to_haptics.enabled ? "df-ftile df-ftile-on" : "df-ftile"} onClick={() => openDrawer(2)}>
              <span className="df-ftile-ic"><QamGlyph kind="audio" /></span>
              <span className="df-ftile-txt">{t("音频触觉", "Haptics")}</span>
              <small>{snapshot.audio_to_haptics.enabled ? "4CH" : "OFF"}</small>
            </DialogButton>
            <DialogButton className="df-ftile" onClick={() => openDrawer(3)}>
              <span className="df-ftile-ic"><QamGlyph kind="test" /></span>
              <span className="df-ftile-txt">{t("硬件检测", "Pad Test")}</span>
              <small>{snapshot.polling.hz}H</small>
            </DialogButton>
            <DialogButton className="df-ftile" onClick={() => openDrawer(0, true)}>
              <span className="df-ftile-ic"><QamGlyph kind="ui" /></span>
              <span className="df-ftile-txt">{t("外观设置", "Theme UI")}</span>
              <small>{english ? "EN" : "ZH"}</small>
            </DialogButton>
          </Focusable>

          <DialogButton className="df-primary" onClick={() => openDrawer(0)}>
            {t("◂ 展开完整调校中心", "◂ Open Full Studio")}
          </DialogButton>
          <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid">
            <DialogButton onClick={() => void run(api.test("haptics_both"), t("已发送触觉脉冲", "Pulse sent"))}>
              {t("脉冲自检", "Test Pulse")}
            </DialogButton>
            <DialogButton disabled={!snapshot.foreground} onClick={save}>
              {t("保存方案", "Save Game")}
            </DialogButton>
          </Focusable>
        </div>
      </div>
    </PanelSection>
  </LangProvider>;
}

export default definePlugin(() => ({
  name: "DualFusion",
  titleView: <span><DualOrbIcon /> DualFusion</span>,
  icon: <DualOrbIcon />,
  content: <QuickAccess />,
}));
