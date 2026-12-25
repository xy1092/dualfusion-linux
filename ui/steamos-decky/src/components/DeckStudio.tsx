import { DialogButton, Focusable, GamepadButton, ModalRoot } from "@decky/ui";
import { useEffect, useRef, useState } from "react";
import { api, modes, run, useLive, type Snapshot } from "../bridge";
import { isEnglish, langContext } from "../i18n";
import { styles } from "../styles";
import { useController, useSettings } from "../useController";
import { AppSettingsPanel } from "./AppSettingsPanel";
import { AxesFeelPanel } from "./AxesFeelPanel";
import { BindingsPanel } from "./BindingsPanel";
import { Isolation, Levels, Switch, UsbPolling, type ProfileProps } from "./Controls";
import { ControllerMap } from "./ControllerMap";
import { Diagnostics } from "./DiagnosticsModal";
import { DualOrbIcon } from "./DualOrbHeader";
import { HapticsAudioPanel } from "./HapticsAudioPanel";
import { ModeSelector } from "./ModeSelector";
import { TriggerPanel } from "./TriggerPanel";

const tabPairs: [string, string, string, string][] = [
  ["概览与方案", "Overview & Profiles", "概览", "Overview"],
  ["自适应扳机", "Adaptive Triggers", "扳机", "Triggers"],
  ["摇杆与体感", "Sticks & Gyro", "摇杆", "Sticks"],
  ["映射与背键", "Bindings & Paddles", "映射", "Bindings"],
  ["音频与触觉", "Audio & Haptics", "音频", "Audio"],
  ["硬件检测", "Hardware Test", "检测", "Test"],
];

function LiveCurves({ state, triggers, ...props }: ProfileProps & { state: Snapshot; triggers: boolean }) {
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 100);
  const axes = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;
  return triggers
    ? <TriggerPanel {...props} axes={axes} global={state.global_triggers} />
    : <AxesFeelPanel {...props} axes={axes} />;
}

export function DeckStudio({ closeModal, initialTab = 0 }: { closeModal?: () => void; initialTab?: number }) {
  const { snapshot, profile, change, save, retry, error } = useController();
  const settings = useSettings(snapshot?.state_revision ?? 0);
  const english = isEnglish(settings.data?.language);
  const t = (zh: string, en: string) => (english ? en : zh);
  const tabs = tabPairs.map(([zh, en]) => t(zh, en));
  const shortTabs = tabPairs.map(([, , zh, en]) => t(zh, en));
  const [tab, setTab] = useState(Math.max(0, Math.min(tabPairs.length - 1, initialTab)));
  const [pulseKind, setPulseKind] = useState<string | null>(null);
  const content = useRef<HTMLElement>(null);
  const pulseTimer = useRef<number | undefined>(undefined);
  const flash = (kind: string) => {
    setPulseKind(kind);
    window.clearTimeout(pulseTimer.current);
    pulseTimer.current = window.setTimeout(() => setPulseKind(null), 700);
  };
  useEffect(() => () => window.clearTimeout(pulseTimer.current), []);

  // Strict separation: L1/R1 switches drawers and drops focus directly into the new drawer's controls.
  useEffect(() => {
    const raf = requestAnimationFrame(() => {
      content.current?.querySelector<HTMLElement>(
        "button:not(:disabled):not([data-no-spatial]), select:not(:disabled), input:not(:disabled)")?.focus();
    });
    return () => cancelAnimationFrame(raf);
  }, [tab, profile?.id]);

  const step = (delta: number) => setTab(n => (n + delta + tabs.length) % tabs.length);
  const pulse = () => {
    const kind = tab === 1 ? "triggers" : "haptics_both";
    flash(kind);
    void run(api.test(kind));
  };

  function panel() {
    if (error) return <DialogButton onClick={retry}>{error} · {t("重试", "Retry")}</DialogButton>;
    if (!snapshot || !profile) return <p>{t("正在读取手柄状态…", "Loading controller…")}</p>;
    const props = { profile, change };
    switch (tab) {
      case 0: return <div className="df-grid df-cards">
        <AppSettingsPanel {...props} state={snapshot} save={save} jump={() => setTab(1)} />
        <section>
          <h2>{t("输出通道", "Output path")}</h2>
          <ModeSelector state={snapshot} change={change} />
          <Isolation state={snapshot} change={change} />
          <UsbPolling />
          <Levels {...props} state={snapshot} />
          <Switch label={t("暂停映射输出", "Pause mapping")} checked={snapshot.paused} onChange={v => void change(api.pause(v))} />
        </section>
      </div>;
      case 1:
      case 2: return <LiveCurves {...props} state={snapshot} triggers={tab === 1} />;
      case 3: return <BindingsPanel {...props} />;
      case 4: return <HapticsAudioPanel {...props} state={snapshot} />;
      case 5: return <>
        <ControllerMap state={snapshot} profile={profile} pulseKind={pulseKind} />
        <Diagnostics state={snapshot} onTest={flash} />
      </>;
    }
  }

  const online = snapshot && snapshot.model !== "none";
  const modeColor = snapshot ? modes[snapshot.effective_mode].color : "#78808E";
  const modeName = snapshot ? ({
    xbox360: "Xbox", direct: t("直连", "Direct"), virtual_ds5: "DS5",
    keyboard: t("键鼠", "Keys"), ds4: "DS4",
  })[snapshot.effective_mode] : "—";
  const battery = snapshot?.battery ? `${snapshot.battery.percent}%${snapshot.battery.charging ? "⚡" : ""}` : "—";
  const link = !online ? t("未连接", "Offline") : `${snapshot.transport === "usb" ? "USB" : "BT"} · ${snapshot.polling.hz} Hz`;

  const LangProvider = langContext().Provider;
  return <LangProvider value={english}>
    <ModalRoot closeModal={closeModal} onCancel={closeModal} bAllowFullSize bHideCloseIcon
      className="df-modal" modalClassName="df-modal">
      <style>{styles}</style>
      <div className="df-backdrop" onClick={event => { if (event.target === event.currentTarget) closeModal?.(); }}>
        <Focusable className="df df-studio df-drawer" onCancel={closeModal} onSecondaryButton={pulse} onOptionsButton={save}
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
          <div className="df-drawer-top" data-no-spatial="1">
            <button type="button" tabIndex={-1} data-no-spatial="1" className="df-bumper" onClick={() => step(-1)}>L1</button>
            <div className="df-channel-strip">
              {shortTabs.map((label, i) => <button type="button" key={i} tabIndex={-1} data-no-spatial="1"
                className={tab === i ? "df-ch df-active" : "df-ch"} onClick={() => setTab(i)}>
                {label}
              </button>)}
            </div>
            <button type="button" tabIndex={-1} data-no-spatial="1" className="df-bumper" onClick={() => step(1)}>R1</button>
            <div className="df-status-chip">
              <DualOrbIcon />
              <i style={{ background: modeColor }} />
              <b>{modeName}</b>
              <small>{link} · {battery}</small>
            </div>
          </div>
          {snapshot?.effective_mode === "direct" && tab <= 3 &&
            <div className="df-direct-note">{t("原生直连 · ", "Direct · ")}{[
              t("物理隐藏需切至虚拟模式", "Isolation needs virtual output"),
              t("短行程/连发需切至虚拟模式，手动扳机可直接生效", "Hair & rapid need virtual output"),
              t("摇杆曲线与体感映射需切至虚拟模式", "Stick mapping needs virtual output"),
              t("按键重映射需切至虚拟模式，灯条可直接生效", "Remapping needs virtual output"),
            ][tab]}</div>}
          <main ref={content} key={`${tab}-${profile?.id}`}>{panel()}</main>
          <footer data-no-spatial="1">
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={() => step(1)}>{t("L1/R1 抽屉", "L1/R1")}</button>
            <span className="df-hint-chip">{t("十字键/左摇杆 移框", "Move")}</span>
            <span className="df-hint-chip">{t("× 确认/调值", "× Edit")}</span>
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={closeModal}>{t("○ 返回", "○ Back")}</button>
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={pulse}>{t("□ 自检", "□ Test")}</button>
            <button type="button" tabIndex={-1} data-no-spatial="1" disabled={!snapshot?.foreground} onClick={save}>{t("△ 保存", "△ Save")}</button>
          </footer>
        </Focusable>
      </div>
    </ModalRoot>
  </LangProvider>;
}
