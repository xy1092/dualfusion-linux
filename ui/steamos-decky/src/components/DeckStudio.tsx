import { ConfirmModal, DialogButton, Focusable, GamepadButton, ModalRoot, showModal } from "@decky/ui";
import { useEffect, useRef, useState } from "react";
import { api, modes, run, useLive, type Profile, type Snapshot } from "../bridge";
import { isEnglish, langContext } from "../i18n";
import { activeSteamWindow } from "../steamWindow";
import { styles } from "../styles";
import { themeStyle } from "../theme";
import { useController, useSettings } from "../useController";
import { AppSettingsPanel } from "./AppSettingsPanel";
import { Choice } from "./Choice";
import { EdgeToggle, Isolation, Levels, Switch, UsbPolling, type ProfileProps } from "./Controls";
import { ControllerMap } from "./ControllerMap";
import { Diagnostics } from "./DiagnosticsModal";
import { DualOrbIcon } from "./DualOrbHeader";
import { HapticsAudioPanel } from "./HapticsAudioPanel";
import { ModeSelector } from "./ModeSelector";
import { TriggerPanel } from "./TriggerPanel";

const tabPairs: [string, string, string, string][] = [
  ["概览与方案", "Overview & Profiles", "概览", "Overview"],
  ["自适应扳机", "Adaptive Triggers", "扳机", "Triggers"],
  ["音频与触觉", "Audio & Haptics", "音频", "Audio"],
  ["硬件检测", "Hardware Test", "检测", "Test"],
];

function LiveTriggers({ state, ...props }: ProfileProps & { state: Snapshot }) {
  const online = state.model !== "none";
  const sample = useLive(api.axes, online, 100);
  const axes = online && !sample.error && sample.value?.status === "ok" ? sample.value.data : undefined;
  return <TriggerPanel {...props} axes={axes} global={state.global_triggers} />;
}

export function DeckStudio({ closeModal, initialTab = 0, initialUiView = false }: { closeModal?: () => void; initialTab?: number; initialUiView?: boolean }) {
  const { snapshot, profile, change, save, retry, error } = useController();
  const settings = useSettings(snapshot?.state_revision ?? 0);
  const english = isEnglish(settings.data?.language);
  const t = (zh: string, en: string) => (english ? en : zh);
  const shortTabs = tabPairs.map(([, , zh, en]) => t(zh, en));
  const [tab, setTab] = useState(Math.max(0, Math.min(tabPairs.length - 1, initialTab)));
  const [compatOpen, setCompatOpen] = useState(false);
  const [testLock, setTestLock] = useState(false);
  const [pulseKind, setPulseKind] = useState<string | null>(null);
  const content = useRef<HTMLElement>(null);
  const pulseTimer = useRef<number | undefined>(undefined);
  const flash = (kind: string) => {
    setPulseKind(kind);
    window.clearTimeout(pulseTimer.current);
    pulseTimer.current = window.setTimeout(() => setPulseKind(null), 700);
  };
  useEffect(() => () => window.clearTimeout(pulseTimer.current), []);
  useEffect(() => { if (tab !== 3 && testLock) setTestLock(false); }, [tab, testLock]);

  // Strict separation: L1/R1 switches drawers and drops focus directly into the new drawer's controls.
  useEffect(() => {
    if (testLock) return;
    const raf = requestAnimationFrame(() => {
      content.current?.querySelector<HTMLElement>(
        "button:not(:disabled):not([data-no-spatial]), select:not(:disabled), input:not(:disabled)")?.focus();
    });
    return () => cancelAnimationFrame(raf);
  }, [tab, profile?.id, testLock]);

  const swallow = (event?: { stopPropagation?: () => void; preventDefault?: () => void }) => {
    event?.stopPropagation?.();
    event?.preventDefault?.();
  };
  const step = (delta: number) => {
    if (testLock) return;
    setTab(n => (n + delta + shortTabs.length) % shortTabs.length);
  };
  const pulse = () => {
    const kind = tab === 1 ? "triggers" : "haptics_both";
    flash(kind);
    void run(api.test(kind));
  };

  function panel() {
    if (error) return <DialogButton onClick={retry}>{error} · {t("重试", "Retry")}</DialogButton>;
    if (!snapshot || !profile) return <p>{t("正在读取手柄状态…", "Loading controller…")}</p>;
    const props = { profile, change };
    const light = profile.lightbar_mode;
    switch (tab) {
      case 0: return <>
        <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid df-cards">
          <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
            <AppSettingsPanel {...props} state={snapshot} save={save} jump={() => setTab(1)} initialUiView={initialUiView} />
          </Focusable>
          <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
            <section>
              <h2>{t("硬件输出与灯条", "Hardware & Lightbar")}</h2>
              <ModeSelector state={snapshot} change={change} />
              <Choice label={t("灯条颜色", "Lightbar")} value={typeof light === "string" ? light : undefined} fallback={t("自定义 RGB", "Custom RGB")}
                options={{
                  BatteryGradient: t("跟随电量", "Battery"), Blue: t("蓝", "Blue"), Emerald: t("绿", "Emerald"),
                  Purple: t("紫", "Purple"), Red: t("红", "Red"), Off: t("关闭", "Off"),
                }}
                onChange={lightbar_mode => void change(api.profilePatch({ lightbar_mode: lightbar_mode as Profile["lightbar_mode"] }, profile.id))} />
              <UsbPolling />
              <Levels {...props} state={snapshot} />
              <Switch label={t("硬件静音 · 橙灯联动", "Hardware Mute · LED")} checked={snapshot.muted}
                onChange={muted => void change(api.mute(muted, snapshot.mute_target))} />
              <DialogButton onClick={() => setCompatOpen(v => !v)}>
                {compatOpen ? t("▾ 收起兼容与进阶", "▾ Hide Advanced") : t("▸ 兼容与进阶（极少用到）", "▸ Advanced & Compat")}
              </DialogButton>
              {compatOpen && <>
                <Isolation state={snapshot} change={change} />
                <EdgeToggle {...props} />
                <Switch label={t("暂停映射输出", "Pause mapping")} checked={snapshot.paused} onChange={v => void change(api.pause(v))} />
                <DialogButton onClick={() => showModal(<ConfirmModal
                  strTitle={t("恢复默认应用设置？", "Reset app settings?")}
                  strDescription={t("恢复全部全局应用设置（保留已有游戏方案）。", "Restore all app defaults. Profiles are kept.")}
                  bDestructiveWarning strOKButtonText={t("确认", "Confirm")} strCancelButtonText={t("取消", "Cancel")}
                  onOK={() => void change(api.resetAppSettings())} />, activeSteamWindow())}>
                  {t("恢复默认应用设置", "Reset app settings")}
                </DialogButton>
              </>}
            </section>
          </Focusable>
        </Focusable>
        <section className="df-quickbar">
          <h2>
            {t("快捷硬件脉冲自检", "Quick Hardware Self-Test")}
            <small>{snapshot.transport === "usb" ? "USB" : snapshot.transport === "bluetooth" ? "BT 4ch" : t("未连接", "Offline")} · {snapshot.polling.hz} Hz · p50 {snapshot.polling.p50_us} μs</small>
          </h2>
          <Focusable flow-children="row" navEntryPreferPosition={2} className="df-test-row">
            <DialogButton onClick={() => { flash("haptics_both"); void run(api.test("haptics_both")); }}>{t("双侧触觉脉冲", "Test Haptics")}</DialogButton>
            <DialogButton onClick={() => { flash("triggers"); void run(api.test("triggers")); }}>{t("扳机阻力脉冲", "Test Triggers")}</DialogButton>
            <DialogButton onClick={() => { flash("speaker"); void run(api.chime()); }}>{t("扬声器测试音", "Test Speaker")}</DialogButton>
          </Focusable>
        </section>
      </>;
      case 1: return <LiveTriggers {...props} state={snapshot} />;
      case 2: return <HapticsAudioPanel {...props} state={snapshot} />;
      case 3: return <>
        <ControllerMap state={snapshot} profile={profile} pulseKind={pulseKind}
          locked={testLock} onToggleLock={setTestLock} />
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
    <ModalRoot closeModal={closeModal} onCancel={testLock ? () => {} : closeModal} bAllowFullSize bHideCloseIcon
      className="df-modal" modalClassName="df-modal">
      <style>{styles}</style>
      <div className="df-backdrop" onClick={event => { if (event.target === event.currentTarget && !testLock) closeModal?.(); }}>
        <Focusable className="df df-studio df-drawer" style={themeStyle(settings.data)} data-test-lock={testLock ? "true" : undefined}
          onCancel={testLock ? () => {} : closeModal}
          onCancelButton={testLock ? swallow : undefined}
          onOKButton={testLock ? swallow : undefined}
          onMenuButton={testLock ? swallow : undefined}
          onGamepadDirection={testLock ? swallow : undefined}
          onSecondaryButton={testLock ? swallow : pulse}
          onOptionsButton={testLock ? swallow : save}
          onButtonDown={event => {
            if (testLock) {
              swallow(event);
              return;
            }
            const { button } = event.detail;
            if (button === GamepadButton.BUMPER_LEFT || button === GamepadButton.BUMPER_RIGHT) {
              event.stopPropagation();
              step(button === GamepadButton.BUMPER_LEFT ? -1 : 1);
            }
          }}
          onKeyDown={event => {
            if (event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented) return;
            const key = event.key.toLowerCase();
            if (key === "escape") {
              event.preventDefault();
              if (testLock) setTestLock(false);
              else closeModal?.();
              return;
            }
            if (testLock) return;
            if (key === "q" || key === "e") {
              event.preventDefault();
              step(key === "q" ? -1 : 1);
            }
          }}>
          <div className="df-drawer-top" data-no-spatial="1">
            <button type="button" tabIndex={-1} data-no-spatial="1" disabled={testLock} className="df-bumper" onClick={() => step(-1)}>L1</button>
            <div className="df-channel-strip">
              {shortTabs.map((label, i) => <button type="button" key={i} tabIndex={-1} data-no-spatial="1"
                disabled={testLock && i !== tab}
                className={tab === i ? "df-ch df-active" : "df-ch"} onClick={() => { setTestLock(false); setTab(i); }}>
                {label}
              </button>)}
            </div>
            <button type="button" tabIndex={-1} data-no-spatial="1" disabled={testLock} className="df-bumper" onClick={() => step(1)}>R1</button>
            <div className="df-status-chip">
              <DualOrbIcon />
              <i style={{ background: modeColor }} />
              <b>{modeName}</b>
              <small>{link} · {battery}</small>
            </div>
          </div>
          {snapshot?.effective_mode === "direct" && tab === 1 &&
            <div className="df-direct-note">
              {t("原生直连 · 自适应扳机可直接生效；短行程 / 连发 RT 需切至虚拟 DS5", "Direct · Adaptive triggers work directly; Hair/Rapid triggers need Virtual DS5")}
            </div>}
          <main ref={content} key={`${tab}-${profile?.id}`}>{panel()}</main>
          <footer data-no-spatial="1">
            {testLock
              ? <>
                <span className="df-lock-hint">{t("🔒 检测锁定中 · 任意按键/摇杆只测硬件不触发界面 · 长按 ○ 1.2 秒或按 Esc 退出",
                  "🔒 Input Test Locked · Press any button freely · Hold ○ 1.2s or Esc to exit")}</span>
                <button type="button" tabIndex={-1} data-no-spatial="1" onClick={() => setTestLock(false)}>{t("退出检测", "Unlock")}</button>
              </>
              : <>
                <button type="button" tabIndex={-1} data-no-spatial="1" onClick={() => step(1)}>{t("L1/R1 抽屉", "L1/R1")}</button>
                <span className="df-hint-chip">{t("十字键/左摇杆 移框", "Move")}</span>
                <span className="df-hint-chip">{t("× 确认/调值", "× Edit")}</span>
                <button type="button" tabIndex={-1} data-no-spatial="1" onClick={closeModal}>{t("○ 返回", "○ Back")}</button>
                <button type="button" tabIndex={-1} data-no-spatial="1" onClick={pulse}>{t("□ 自检", "□ Test")}</button>
                <button type="button" tabIndex={-1} data-no-spatial="1" disabled={!snapshot?.foreground} onClick={save}>{t("△ 保存", "△ Save")}</button>
              </>}
          </footer>
        </Focusable>
      </div>
    </ModalRoot>
  </LangProvider>;
}
