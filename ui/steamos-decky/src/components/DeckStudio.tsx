import { DialogButton, Focusable, GamepadButton, ModalRoot } from "@decky/ui";
import { useEffect, useRef, useState } from "react";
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

const tabs = ["Overview & Profiles", "Adaptive Triggers", "Sticks & Gyro",
  "Bindings & Paddles", "BT 4ch & Diagnostics"];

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
  const rail = useRef<HTMLElement>(null);
  function focusGroup() {
    rail.current?.querySelector<HTMLElement>(".df-active")?.focus();
  }
  // A bumper switch may unmount the focused control.
  useEffect(focusGroup, [tab]);
  const step = (delta: number) => setTab(n => (n + delta + tabs.length) % tabs.length);
  const pulse = () => void run(api.test(tab === 1 ? "triggers" : "haptics_both"));

  function panel() {
    if (error) return <DialogButton onClick={retry}>{error} · Retry</DialogButton>;
    if (!snapshot || !profile) return <p>Loading controller…</p>;
    const props = { profile, change };
    switch (tab) {
      case 0: return <div className="df-grid df-cards">
        <AppSettingsPanel {...props} state={snapshot} save={save} jump={() => setTab(1)} />
        <section>
          <h2>Output path</h2>
          <ModeSelector state={snapshot} change={change} />
          <div className="df-grid">
            <Isolation state={snapshot} change={change} />
            <UsbPolling />
          </div>
          <Levels {...props} state={snapshot} />
          <Switch label="Pause mapping" checked={snapshot.paused} onChange={v => void change(api.pause(v))} />
        </section>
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
        if (event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented) return;
        const key = event.key.toLowerCase();
        if (key === "q" || key === "e") {
          event.preventDefault();
          step(key === "q" ? -1 : 1);
        } else if (key === "escape") {
          event.preventDefault();
          closeModal?.();
        }
      }}>
      <aside>
        {snapshot && <DualOrbHeader state={snapshot} appid={appid} name={profile?.name} />}
        <nav ref={rail} onKeyDown={event => {
          if (event.key === "ArrowRight") {
            event.preventDefault();
            content.current?.querySelector<HTMLElement>("button:not(:disabled), select")?.focus();
          } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
            event.preventDefault();
            step(event.key === "ArrowUp" ? -1 : 1);
          }
        }}>
          {tabs.map((title, i) => <DialogButton key={title} className={tab === i ? "df-active" : ""}
            preferredFocus={tab === i} onClick={() => setTab(i)}><b>0{i + 1}</b> {title}</DialogButton>)}
        </nav>
        <DialogButton onClick={closeModal}>Close Studio</DialogButton>
      </aside>
      <div className="df-work">
        <div className="df-heading">
          <h1>{tabs[tab]}</h1>
          {snapshot?.effective_mode === "direct" && tab <= 3 &&
            <small>Direct · {["Isolation needs virtual output", "Hair & rapid need virtual output",
              "Stick mapping needs virtual output", "Remapping needs virtual output"][tab]}</small>}
          <div><DialogButton onClick={() => step(-1)}>L1</DialogButton> / <DialogButton onClick={() => step(1)}>R1</DialogButton></div>
        </div>
        <main ref={content} key={profile?.id} onFocus={event => { selected.current = event.target; }}
          onKeyDown={event => {
            if (event.defaultPrevented || !(event.target instanceof HTMLButtonElement)) return;
            if (event.key === "ArrowLeft") {
              event.preventDefault();
              focusGroup();
            } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
              const controls = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(
                "button:not(:disabled), select, input, [tabindex='0']"));
              const next = controls.indexOf(event.target) + (event.key === "ArrowUp" ? -1 : 1);
              event.preventDefault();
              controls[next]?.focus();
            }
          }}>{panel()}</main>
      </div>
      <footer>
        <DialogButton onClick={() => step(1)}>L1 / R1 Switch Group</DialogButton>
        <DialogButton onClick={() => {
          if (selected.current?.isConnected) selected.current.click();
          else content.current?.querySelector<HTMLElement>("button:not(:disabled)")?.focus();
        }}>A Select</DialogButton>
        <DialogButton onClick={closeModal}>B Back to QAM</DialogButton>
        <DialogButton onClick={pulse}>X Test Pulse</DialogButton>
        <DialogButton disabled={!snapshot?.foreground} onClick={save}>Y Save Profile</DialogButton>
      </footer>
    </Focusable>
  </ModalRoot>;
}
