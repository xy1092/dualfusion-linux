import { definePlugin } from "@decky/api";
import { ButtonItem, DialogButton, PanelSection, PanelSectionRow, showModal, useQuickAccessVisible } from "@decky/ui";
import { useState } from "react";
import { api, notify } from "./bridge";
import { EdgeToggle, ImpulseToggle, Isolation, Levels, Switch, UsbPolling } from "./components/Controls";
import { DeckStudio } from "./components/DeckStudio";
import { DualOrbHeader, DualOrbIcon } from "./components/DualOrbHeader";
import { ModeSelector } from "./components/ModeSelector";
import { styles } from "./styles";
import { useController } from "./useController";

function QuickAccess() {
  const visible = useQuickAccessVisible();
  const { state, snapshot, profile, appid, change, save, error, retry } = useController(visible);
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
          {error || failure?.message || "Connecting…"}
          {failure?.hint && <p><code>{failure.hint}</code></p>}
        </div>
      </PanelSectionRow>
      {failure?.code === "offline" && <PanelSectionRow>
        <ButtonItem layout="below" disabled={starting} onClick={() => void start()}>
          {starting ? "Starting…" : "Start DualFusion"}
        </ButtonItem>
      </PanelSectionRow>}
      {(failure || error) && <PanelSectionRow>
        <ButtonItem layout="below" onClick={retry}>Retry</ButtonItem>
      </PanelSectionRow>}
    </PanelSection>;
  }

  return <PanelSection>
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
          <Switch icon="audio" label="Desktop A2H" checked={snapshot.audio_to_haptics.enabled}
            onChange={enabled => void change(api.profilePatch({ audio_to_haptics: { enabled } }, profile.id))} />
          <ImpulseToggle profile={profile} change={change} />
        </div>
      </>}
      <DialogButton className="df-primary" onClick={() => showModal(<DeckStudio />, undefined,
        { bNeverPopOut: true, bHideActionIcons: true, fnOnClose: retry })}>
        Open Card Studio
      </DialogButton>
      <DialogButton disabled={!snapshot.foreground} onClick={save}>Save Foreground Profile</DialogButton>
      <small>Hold Mute for the in-game radial compass</small>
    </div>
  </PanelSection>;
}

export default definePlugin(() => ({
  name: "DualFusion",
  titleView: <span><DualOrbIcon /> DualFusion</span>,
  icon: <DualOrbIcon />,
  content: <QuickAccess />,
}));
