import { definePlugin } from "@decky/api";
import { ButtonItem, DialogButton, Focusable, PanelSection, PanelSectionRow, showModal, useQuickAccessVisible } from "@decky/ui";
import { useState } from "react";
import { api, notify, run, type Profile, type StoredEffect } from "./bridge";
import { Switch, UsbPolling } from "./components/Controls";
import { DeckStudio } from "./components/DeckStudio";
import { DualOrbHeader, DualOrbIcon } from "./components/DualOrbHeader";
import { ModeSelector } from "./components/ModeSelector";
import { isEnglish, langContext } from "./i18n";
import { styles } from "./styles";
import { themeStyle } from "./theme";
import { useController, useSettings } from "./useController";

const quickTriggers: { id: string; zh: string; en: string; effect: StoredEffect }[] = [
  { id: "Off", zh: "关闭", en: "Off", effect: "Off" },
  { id: "Feedback", zh: "轻阻尼", en: "Soft", effect: { Feedback: { start_pos: 2, force: 3 } } },
  { id: "Weapon", zh: "步枪墙", en: "Weapon", effect: { Weapon: { start_pos: 2, end_pos: 6, force: 5 } } },
  { id: "Bow", zh: "弓弦", en: "Bow", effect: { Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } } },
];

const quickLights: { mode: Extract<Profile["lightbar_mode"], string>; zh: string; en: string; swatch: string }[] = [
  { mode: "BatteryGradient", zh: "电量", en: "Batt", swatch: "linear-gradient(135deg,#22C55E,#F59E0B)" },
  { mode: "Blue", zh: "蓝", en: "Blue", swatch: "#3B82F6" },
  { mode: "Emerald", zh: "绿", en: "Green", swatch: "#10B981" },
  { mode: "Purple", zh: "紫", en: "Purple", swatch: "#A855F7" },
  { mode: "Red", zh: "红", en: "Red", swatch: "#EF4444" },
  { mode: "Off", zh: "关", en: "Off", swatch: "#2A303E" },
];

function triggerKind(effect: StoredEffect | undefined): string {
  if (!effect || effect === "Off") return "Off";
  return Object.keys(effect)[0] ?? "";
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

  const openDrawer = (initialTab = 0) => showModal(<DeckStudio initialTab={initialTab} />, undefined,
    { bNeverPopOut: true, bHideActionIcons: true, fnOnClose: retry });
  const activeTrigger = triggerKind(snapshot.global_triggers?.left ?? profile?.adaptive_triggers.left);
  const activeLight = typeof profile?.lightbar_mode === "string" ? profile.lightbar_mode : "";

  const LangProvider = langContext().Provider;
  return <LangProvider value={english}>
    <PanelSection>
      <style>{styles}</style>
      <div className="df df-qam" style={themeStyle(settings.data)}>
        <div className="df-qam-card">
          <DualOrbHeader state={snapshot} name={profile?.name} appid={appid} />
        </div>
        {profile && <div className="df-qam-card">
          <ModeSelector state={snapshot} change={change} />
          <div className="df-qam-block">
            <span className="df-qam-label">{t("自适应扳机", "Adaptive Triggers")}</span>
            <Focusable flow-children="row" className="df-qam-triggers">
              {quickTriggers.map(item => <DialogButton key={item.id}
                className={activeTrigger === item.id ? "df-active" : undefined}
                onClick={() => void change(api.profilePatch(
                  { adaptive_triggers: { sync: true, left: item.effect, right: item.effect } }, profile.id),
                  t(`扳机 · ${item.zh}`, `Triggers · ${item.en}`))}>
                {t(item.zh, item.en)}
              </DialogButton>)}
            </Focusable>
          </div>
          <div className="df-qam-block">
            <span className="df-qam-label">{t("灯条颜色", "Lightbar")}</span>
            <Focusable flow-children="row" className="df-qam-lights">
              {quickLights.map(item => <DialogButton key={item.mode}
                className={activeLight === item.mode ? "df-light-active" : undefined}
                onClick={() => void change(api.profilePatch({ lightbar_mode: item.mode }, profile.id))}>
                <i style={{ background: item.swatch }} />{t(item.zh, item.en)}
              </DialogButton>)}
            </Focusable>
          </div>
          <div className="df-qam-switches df-tiles">
            <Switch icon="audio" label={t("桌面触觉 A2H", "Desktop A2H")} checked={snapshot.audio_to_haptics.enabled}
              onChange={enabled => void change(api.profilePatch({ audio_to_haptics: { enabled } }, profile.id))} />
            {visible && <UsbPolling />}
            <Switch label={t("硬件静音 · 橙灯", "Hardware Mute · LED")} checked={snapshot.muted}
              onChange={muted => void change(api.mute(muted, snapshot.mute_target))} />
          </div>
        </div>}
        <div className="df-qam-card df-qam-entry">
          <DialogButton className="df-primary" onClick={() => openDrawer(0)}>
            {t("◂ 展开详细调校", "◂ Open Full Studio")}
          </DialogButton>
          <Focusable flow-children="row" className="df-drawer-jumps">
            <DialogButton onClick={() => openDrawer(1)}>{t("扳机", "Triggers")}</DialogButton>
            <DialogButton onClick={() => openDrawer(2)}>{t("音频", "Audio")}</DialogButton>
            <DialogButton onClick={() => openDrawer(3)}>{t("检测", "Test")}</DialogButton>
          </Focusable>
          <Focusable flow-children="row" className="df-grid">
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
