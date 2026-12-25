import { definePlugin } from "@decky/api";
import { ButtonItem, DialogButton, PanelSection, PanelSectionRow, showModal, useQuickAccessVisible } from "@decky/ui";
import { useState } from "react";
import { api, notify } from "./bridge";
import { EdgeToggle, ImpulseToggle, Isolation, Levels, Switch, UsbPolling } from "./components/Controls";
import { DeckStudio } from "./components/DeckStudio";
import { DualOrbHeader, DualOrbIcon } from "./components/DualOrbHeader";
import { ModeSelector } from "./components/ModeSelector";
import { isEnglish, langContext } from "./i18n";
import { styles } from "./styles";
import { useController, useSettings } from "./useController";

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

  const LangProvider = langContext().Provider;
  return <LangProvider value={english}>
    <PanelSection>
      <style>{styles}</style>
      <div className="df df-qam">
        <DualOrbHeader state={snapshot} name={profile?.name} appid={appid} />
        <ModeSelector state={snapshot} change={change} />
        {profile && <>
          <Levels key={profile.id} profile={profile} state={snapshot} change={change} />
          <div className="df-grid df-tiles">
            <Isolation state={snapshot} change={change} />
            {visible && <UsbPolling />}
            <EdgeToggle profile={profile} change={change} />
            <Switch icon="audio" label={t("桌面触觉 A2H", "Desktop A2H")} checked={snapshot.audio_to_haptics.enabled}
              onChange={enabled => void change(api.profilePatch({ audio_to_haptics: { enabled } }, profile.id))} />
            <ImpulseToggle profile={profile} change={change} />
          </div>
        </>}
        <DialogButton className="df-primary" onClick={() => openDrawer(0)}>
          {t("◂ 展开调校抽屉", "◂ Open Tuning Drawer")}
        </DialogButton>
        <div className="df-drawer-jumps">
          <DialogButton onClick={() => openDrawer(1)}>{t("扳机", "Triggers")}</DialogButton>
          <DialogButton onClick={() => openDrawer(2)}>{t("摇杆", "Sticks")}</DialogButton>
          <DialogButton onClick={() => openDrawer(3)}>{t("映射", "Bindings")}</DialogButton>
          <DialogButton onClick={() => openDrawer(4)}>{t("诊断", "Diag")}</DialogButton>
        </div>
        <DialogButton disabled={!snapshot.foreground} onClick={save}>{t("保存为当前游戏方案", "Save Foreground Profile")}</DialogButton>
        <small>{t("长按手柄静音键打开游戏内罗盘", "Hold Mute for the in-game radial compass")}</small>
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
