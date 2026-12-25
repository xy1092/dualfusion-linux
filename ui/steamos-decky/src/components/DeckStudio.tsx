import { DialogButton, Focusable, GamepadButton, ModalRoot } from "@decky/ui";
import { useEffect, useRef, useState } from "react";
import { api, modes, run, useLive, type Mode, type Snapshot, type Transport } from "../bridge";
import { isEnglish, langContext, useT } from "../i18n";
import { styles } from "../styles";
import { useController, useSettings } from "../useController";
import { AppSettingsPanel } from "./AppSettingsPanel";
import { AxesFeelPanel } from "./AxesFeelPanel";
import { BindingsPanel } from "./BindingsPanel";
import { Isolation, Levels, Switch, UsbPolling, type ProfileProps } from "./Controls";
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
  ["蓝牙 4ch 与诊断", "BT 4ch & Diagnostics", "诊断", "Diag"],
];

// Clockwise from top (-90°): matches DualFusion's radial compass sector order.
const wheelOrder: Mode[] = ["xbox360", "direct", "virtual_ds5", "keyboard", "ds4"];

function sectorPath(index: number, rIn: number, rOut: number) {
  const step = (Math.PI * 2) / wheelOrder.length;
  const a0 = -Math.PI / 2 - step / 2 + index * step + 0.035;
  const a1 = a0 + step - 0.07;
  const pt = (r: number, a: number) => `${(110 + r * Math.cos(a)).toFixed(1)} ${(110 + r * Math.sin(a)).toFixed(1)}`;
  return `M ${pt(rOut, a0)} A ${rOut} ${rOut} 0 0 1 ${pt(rOut, a1)} L ${pt(rIn, a1)} A ${rIn} ${rIn} 0 0 0 ${pt(rIn, a0)} Z`;
}

function SideWheel({ state, aimed, onPick }: {
  state: Snapshot; aimed: Mode | null; onPick: (mode: Mode) => void;
}) {
  const { t, modeLabel } = useT();
  const focusMode = aimed ?? state.effective_mode;
  const step = (Math.PI * 2) / wheelOrder.length;
  return <div className="df-side-wheel" data-no-spatial="1">
    <div className="df-wheel-title">{t("侧边协议轮盘", "Side Protocol Wheel")}</div>
    <svg viewBox="0 0 220 220" role="group" aria-label={t("侧边协议轮盘", "Side Protocol Wheel")}>
      {wheelOrder.map((mode, i) => {
        const meta = modes[mode];
        const active = state.effective_mode === mode;
        const preview = aimed === mode;
        const angle = -Math.PI / 2 + i * step;
        const lx = 110 + 73 * Math.cos(angle);
        const ly = 110 + 73 * Math.sin(angle);
        return <g key={mode} className={"df-sector" + (active ? " active" : "") + (preview ? " aimed" : "")}
          onClick={() => onPick(mode)}>
          <path d={sectorPath(i, 42, 102)}
            fill={preview ? meta.color : active ? meta.color + "cc" : meta.color + "30"}
            stroke={preview || active ? "#FFF0DC" : meta.color + "88"}
            strokeWidth={preview ? 2.5 : active ? 2 : 1.2} />
          <text x={lx} y={ly - 4} textAnchor="middle" fontSize="14" fontWeight="800" fill="#fff">{meta.glyph}</text>
          <text x={lx} y={ly + 11} textAnchor="middle" fontSize="10.5" fontWeight="700" fill="#fff">{modeLabel(mode)}</text>
        </g>;
      })}
      <circle cx="110" cy="110" r="36" fill="#131620ee" stroke={modes[focusMode].color} strokeWidth="2.2" />
      <text x="110" y="106" textAnchor="middle" fontSize="12" fontWeight="700" fill="#DDB898">
        {aimed ? t("松开确认", "Release") : "R"}
      </text>
      <text x="110" y="122" textAnchor="middle" fontSize="11.5" fontWeight="700" fill="#F5F3F0">
        {modeLabel(focusMode)}
      </text>
    </svg>
    <small>{t("右摇杆直切协议 · 点扇区可直选", "Right stick switches protocol")}</small>
  </div>;
}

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
  const [aimedMode, setAimedMode] = useState<Mode | null>(null);
  const content = useRef<HTMLElement>(null);
  const transportRef = useRef<Transport | "auto">(snapshot?.transport ?? "auto");
  transportRef.current = snapshot?.transport ?? "auto";
  const changeRef = useRef(change);
  changeRef.current = change;

  // Strict separation: L1/R1 switches drawers and drops focus directly into the new drawer's controls.
  useEffect(() => {
    const raf = requestAnimationFrame(() => {
      content.current?.querySelector<HTMLElement>(
        "button:not(:disabled):not([data-no-spatial]), select:not(:disabled), input:not(:disabled)")?.focus();
    });
    return () => cancelAnimationFrame(raf);
  }, [tab, profile?.id]);

  // Listen for right-stick radial wheel events from gamepad host (preview & SteamOS).
  useEffect(() => {
    function onWheel(event: Event) {
      const detail = (event as CustomEvent<{ mode: Mode | null; commit?: boolean }>).detail;
      if (!detail) return;
      if (detail.commit && detail.mode) {
        setAimedMode(null);
        void changeRef.current(api.mode(detail.mode, transportRef.current));
      } else {
        setAimedMode(detail.mode);
      }
    }
    window.addEventListener("deckwheel", onWheel);
    return () => window.removeEventListener("deckwheel", onWheel);
  }, []);

  const step = (delta: number) => setTab(n => (n + delta + tabs.length) % tabs.length);
  const pulse = () => void run(api.test(tab === 1 ? "triggers" : "haptics_both"));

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
          <div className="df-grid">
            <Isolation state={snapshot} change={change} />
            <UsbPolling />
          </div>
          <Levels {...props} state={snapshot} />
          <Switch label={t("暂停映射输出", "Pause mapping")} checked={snapshot.paused} onChange={v => void change(api.pause(v))} />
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
        <div className="df-scrim-left" onClick={event => { if (event.target === event.currentTarget) closeModal?.(); }}>
          {snapshot && <SideWheel state={snapshot} aimed={aimedMode}
            onPick={mode => void change(api.mode(mode, snapshot.transport ?? "auto"))} />}
        </div>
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
                <b>0{i + 1}</b> {label}
              </button>)}
            </div>
            <button type="button" tabIndex={-1} data-no-spatial="1" className="df-bumper" onClick={() => step(1)}>R1</button>
          </div>
          <div className="df-drawer-head">
            <div className="df-drawer-title">
              <h1><b>0{tab + 1}</b> {tabs[tab]}</h1>
              {snapshot?.effective_mode === "direct" && tab <= 3 &&
                <small>{t("原生直连 · ", "Direct · ")}{[
                  t("物理隐藏需切至虚拟模式", "Isolation needs virtual output"),
                  t("短行程/连发需切至虚拟模式，手动扳机可直接生效", "Hair & rapid need virtual output"),
                  t("摇杆曲线与体感映射需切至虚拟模式", "Stick mapping needs virtual output"),
                  t("按键重映射需切至虚拟模式，灯条可直接生效", "Remapping needs virtual output"),
                ][tab]}</small>}
            </div>
            <div className="df-status-chip">
              <DualOrbIcon />
              <span>{online ? (snapshot.model === "dualsense_edge" ? "Edge" : "DualSense") : t("等待手柄", "Offline")}</span>
              <i style={{ background: modeColor }} />
              <b>{modeName}</b>
              <small>{link} · {battery}</small>
            </div>
          </div>
          <main ref={content} key={`${tab}-${profile?.id}`}>{panel()}</main>
          <footer data-no-spatial="1">
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={() => step(1)}>{t("L1/R1 切抽屉", "L1/R1 Drawer")}</button>
            <span className="df-hint-chip">{t("十字键/左摇杆 自由移框", "D-Pad/L-Stick Move")}</span>
            <span className="df-hint-chip">{t("右摇杆 侧边轮盘", "R-Stick Wheel")}</span>
            <span className="df-hint-chip">{t("× 确认/调值", "× Select/Edit")}</span>
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={closeModal}>{t("○ 退出/收起", "○ Back")}</button>
            <button type="button" tabIndex={-1} data-no-spatial="1" onClick={pulse}>{t("□ 自检", "□ Test")}</button>
            <button type="button" tabIndex={-1} data-no-spatial="1" disabled={!snapshot?.foreground} onClick={save}>{t("△ 保存", "△ Save")}</button>
          </footer>
        </Focusable>
      </div>
    </ModalRoot>
  </LangProvider>;
}
