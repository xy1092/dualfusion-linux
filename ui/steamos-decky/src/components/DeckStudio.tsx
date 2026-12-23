import { DialogButton, Focusable, GamepadButton, ModalRoot } from "@decky/ui";
import { useRef, useState } from "react";
import { api, run, useLive, type Snapshot } from "../bridge";
import { styles } from "../styles";
import { useController } from "../useController";
import { AppSettingsPanel } from "./AppSettingsPanel";
import { AxesFeelPanel } from "./AxesFeelPanel";
import { BindingsPanel } from "./BindingsPanel";
import { Isolation, Levels, Switch, UsbPolling, type ProfileProps } from "./Controls";
import { Diagnostics } from "./DiagnosticsModal";
import { DualOrbHeader } from "./DualOrbHeader";
import { HapticsAudioPanel } from "./HapticsAudioPanel";
import { ModeSelector } from "./ModeSelector";
import { TriggerPanel } from "./TriggerPanel";

const tabs = ["01 Overview & Profiles", "02 Adaptive Triggers", "03 Sticks & Gyro",
  "04 Bindings & Paddles", "05 BT 4ch & Diagnostics"];

function LiveCurves({ state, triggers, ...props }: ProfileProps & { state: Snapshot; triggers: boolean }) {
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 100);
  const axes = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;
  return triggers
    ? <TriggerPanel {...props} axes={axes} global={state.global_triggers} />
    : <AxesFeelPanel {...props} axes={axes} />;
}

export function DeckStudio({ closeModal }: { closeModal?: () => void }) {
  const { snapshot, profile, appid, change, save, retry, error } = useController();
  const [tab, setTab] = useState(0);
  const content = useRef<HTMLElement>(null);
  const selected = useRef<HTMLElement>(null);
  const step = (delta: number) => setTab(n => (n + delta + tabs.length) % tabs.length);
  const pulse = () => void run(api.test(tab === 1 ? "triggers" : "haptics_both"));

  function panel() {
    if (error) return <DialogButton onClick={retry}>{error} · Retry</DialogButton>;
    if (!snapshot || !profile) return <p>Loading controller…</p>;
    const props = { profile, change };
    switch (tab) {
      case 0: return <div className="df-grid df-cards">
        <section>
          <DualOrbHeader state={snapshot} appid={appid} name={profile.name} />
          <ModeSelector state={snapshot} change={change} />
          <div className="df-grid">
            <Isolation state={snapshot} change={change} />
            <UsbPolling />
          </div>
          <Levels {...props} state={snapshot} />
          <Switch label="Pause mapping" checked={snapshot.paused} onChange={v => void change(api.pause(v))} />
        </section>
        <AppSettingsPanel {...props} state={snapshot} save={save} jump={() => setTab(1)} />
      </div>;
      case 1:
      case 2: return <LiveCurves {...props} state={snapshot} triggers={tab === 1} />;
      case 3: return <BindingsPanel {...props} />;
      case 4: return <div className="df-grid df-cards">
        <HapticsAudioPanel {...props} state={snapshot} />
        <Diagnostics state={snapshot} change={change} />
      </div>;
    }
  }

  return <ModalRoot closeModal={closeModal} onCancel={closeModal} bAllowFullSize bHideCloseIcon
    className="df-modal" modalClassName="df-modal">
    <style>{styles}</style>
    <Focusable className="df df-studio" onCancel={closeModal} onSecondaryButton={pulse} onOptionsButton={save}
      onButtonDown={event => {
        const { button } = event.detail;
        if (button === GamepadButton.BUMPER_LEFT || button === GamepadButton.BUMPER_RIGHT) {
          event.stopPropagation();
          step(button === GamepadButton.BUMPER_LEFT ? -1 : 1);
        }
      }}
      onKeyDown={event => {
        const key = event.key.toLowerCase();
        if (key === "q" || key === "e") {
          event.preventDefault();
          step(key === "q" ? -1 : 1);
        }
      }}>
      <nav onKeyDown={event => {
        if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
        event.preventDefault();
        step(event.key === "ArrowLeft" ? -1 : 1);
      }}>
        <DialogButton onClick={() => step(-1)}>L1</DialogButton>
        {tabs.map((title, i) => <DialogButton key={title} className={tab === i ? "df-active" : ""}
          preferredFocus={tab === i} onClick={() => setTab(i)}>{title}</DialogButton>)}
        <DialogButton onClick={() => step(1)}>R1</DialogButton>
        <DialogButton onClick={closeModal}>Close</DialogButton>
      </nav>
      <main ref={content} key={profile?.id} onFocus={event => { selected.current = event.target; }}>{panel()}</main>
      <footer>
        <DialogButton onClick={() => step(1)}>L1 / R1 Switch Tab</DialogButton>
        <DialogButton onClick={() => {
          if (selected.current?.isConnected) selected.current.click();
          else content.current?.querySelector<HTMLElement>("button:not(:disabled)")?.focus();
        }}>A Select</DialogButton>
        <DialogButton onClick={closeModal}>B Close Studio</DialogButton>
        <DialogButton onClick={pulse}>X Test Pulse</DialogButton>
        <DialogButton disabled={!snapshot?.foreground} onClick={save}>Y Save Profile</DialogButton>
      </footer>
    </Focusable>
  </ModalRoot>;
}
