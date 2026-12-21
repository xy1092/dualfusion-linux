import { definePlugin } from "@decky/api";
import { ButtonItem, PanelSection, PanelSectionRow, Router, showModal, useQuickAccessVisible } from "@decky/ui";
import { useEffect, useState } from "react";
import { api, notify, run, useLive, type Change } from "./bridge";
import { DiagnosticsModal } from "./components/DiagnosticsModal";
import { DualOrbHeader, DualOrbIcon } from "./components/DualOrbHeader";
import { HapticsAudioPanel } from "./components/HapticsAudioPanel";
import { ModeSelector } from "./components/ModeSelector";
import { TriggerPanel } from "./components/TriggerPanel";

function useSteamGame(visible: boolean) {
  const [appid, setAppid] = useState<number>();
  useEffect(() => {
    if (!visible) return;
    setAppid(Router.MainRunningAppID);
    const handle = window.SteamClient?.GameSessions?.RegisterForAppLifetimeNotifications?.(event => {
      if (event.bRunning) setAppid(event.unAppID);
      else setAppid(current => current === event.unAppID ? undefined : current);
    });
    return () => handle?.unregister();
  }, [visible]);
  return appid;
}

function QuickAccess() {
  const visible = useQuickAccessVisible();
  const appid = useSteamGame(visible);
  const state = useLive(api.state, visible);
  const snapshot = state.value?.status === "state" ? state.value.data : undefined;
  const profiles = useLive(api.profiles, visible && !!snapshot, 0);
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

  if (!snapshot || state.error) {
    const failure = state.value?.status === "error" ? state.value : undefined;
    return <PanelSection title="DualFusion">
      <PanelSectionRow>
        <div style={{ overflowWrap: "anywhere", fontSize: 14 }}>
          {state.error || failure?.message || "Connecting…"}
          {failure?.hint && <p><code>{failure.hint}</code></p>}
        </div>
      </PanelSectionRow>
      {failure?.code === "offline" && <PanelSectionRow>
        <ButtonItem layout="below" disabled={starting} onClick={() => void start()}>
          {starting ? "Starting…" : "Start DualFusion"}
        </ButtonItem>
      </PanelSectionRow>}
      {(failure || state.error) && <PanelSectionRow>
        <ButtonItem layout="below" onClick={state.reload}>Retry</ButtonItem>
      </PanelSectionRow>}
    </PanelSection>;
  }

  const change: Change = async (operation, success) => {
    const ok = await run(operation, success);
    state.reload();
    return ok;
  };
  const foreground = snapshot.foreground;
  const profile = profiles.value?.status === "ok"
    ? profiles.value.profiles.find(p => p.id === snapshot.active_profile_id)?.name : undefined;
  const save = async () => {
    if (foreground && await change(api.save(foreground.title || foreground.app_id), "Game profile saved"))
      profiles.reload();
  };

  return <>
    <PanelSection>
      <PanelSectionRow><DualOrbHeader state={snapshot} /></PanelSectionRow>
      <PanelSectionRow>
        <div style={{ fontSize: 14, color: "#B7CCDF", paddingTop: 10, overflowWrap: "anywhere" }}>
          {appid ? `Steam · ${appid}` : "Steam · no running game"}<br />
          Profile · {profile ?? snapshot.active_profile_id ?? "Default"}
        </div>
      </PanelSectionRow>
      <PanelSectionRow>
        <ButtonItem layout="below" disabled={!foreground} onClick={() => void save()}
          description={foreground?.title || foreground?.app_id || "Waiting for daemon foreground detection"}>
          Save foreground profile
        </ButtonItem>
      </PanelSectionRow>
      <PanelSectionRow>
        <ButtonItem layout="below" onClick={() => showModal(<DiagnosticsModal />)}>Diagnostics & tests</ButtonItem>
      </PanelSectionRow>
      <ModeSelector state={snapshot} change={change} />
    </PanelSection>
    <HapticsAudioPanel key={snapshot.active_profile_id} state={snapshot} change={change} />
    <TriggerPanel change={change} />
  </>;
}

export default definePlugin(() => ({
  name: "DualFusion",
  titleView: <span><DualOrbIcon /> DualFusion</span>,
  icon: <DualOrbIcon />,
  content: <QuickAccess />,
}));
