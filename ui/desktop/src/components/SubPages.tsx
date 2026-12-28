import { useState } from "react";
import { api, type Change, type Profile, type Snapshot } from "../bridge";
import { useT } from "../i18n";
import { AudioTab } from "./AudioTab";
import { AxesTab } from "./AxesTab";
import type { FlyoutPage } from "./PrimaryFlyout";
import { RemapTab } from "./RemapTab";
import {
  LightbarPanel,
  ProfilesPanel,
  SettingsAbout,
  SettingsAppearance,
  SettingsDebug,
  SettingsGeneral,
  SettingsSystem,
  TestMapPanel,
} from "./SettingsSections";
import { TriggersTab } from "./TriggersTab";

interface SubTab {
  id: string;
  zh: string;
  en: string;
}

const PAGE_META: Record<
  Exclude<FlyoutPage, "home">,
  { titleZh: string; titleEn: string; subZh: string; subEn: string; tabs: SubTab[] }
> = {
  controls: {
    titleZh: "按键与摇杆配置",
    titleEn: "Buttons & Sticks",
    subZh: "摇杆曲线、陀螺仪、触控板、映射与方案",
    subEn: "Sticks, gyro, touchpad, remapping & profiles",
    tabs: [
      { id: "axes", zh: "摇杆与体感", en: "Sticks & Gyro" },
      { id: "remap", zh: "按键映射", en: "Remap" },
      { id: "profiles", zh: "游戏方案", en: "Profiles" },
    ],
  },
  feel: {
    titleZh: "高级手感",
    titleEn: "Triggers & Feel",
    subZh: "自适应扳机、4ch A2H 触觉与灯条拟态",
    subEn: "Adaptive triggers, 4ch A2H & lightbar",
    tabs: [
      { id: "triggers", zh: "自适应扳机", en: "Triggers" },
      { id: "audio", zh: "音频与 A2H", en: "Audio & A2H" },
      { id: "lightbar", zh: "灯条与拟态", en: "Lightbar" },
    ],
  },
  test: {
    titleZh: "硬件测试",
    titleEn: "Hardware Test",
    subZh: "实时手柄图示、脉冲自检与 4ch 链路",
    subEn: "Live controller map, pulse test & 4ch link",
    tabs: [
      { id: "map", zh: "手柄图示", en: "Controller" },
      { id: "debug", zh: "链路与日志", en: "Link & Log" },
    ],
  },
  settings: {
    titleZh: "软件设置",
    titleEn: "Settings",
    subZh: "通用、外观、系统驱动与诊断调试",
    subEn: "General, appearance, system & diagnostics",
    tabs: [
      { id: "general", zh: "通用", en: "General" },
      { id: "appearance", zh: "外观", en: "Appearance" },
      { id: "system", zh: "系统", en: "System" },
      { id: "debug", zh: "调试", en: "Debug" },
      { id: "about", zh: "关于", en: "About" },
    ],
  },
};

export function SubPages({
  page,
  state,
  profile,
  change,
  save,
  pulseKind,
  onPulse,
  onBack,
}: {
  page: Exclude<FlyoutPage, "home">;
  state: Snapshot;
  profile: Profile;
  change: Change;
  save: () => void;
  pulseKind: string | null;
  onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
  onBack: () => void;
}) {
  const { t } = useT();
  const meta = PAGE_META[page];
  const [subTab, setSubTab] = useState(meta.tabs[0].id);
  const activeTab = meta.tabs.some(x => x.id === subTab) ? subTab : meta.tabs[0].id;

  const startDrag = (e: React.MouseEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button, input, select")) return;
    void api.windowDrag();
  };

  return (
    <div className="wf-shell wf-subshell">
      <header className="wf-subhead" onMouseDown={startDrag}>
        <button type="button" data-back-home="true" className="wf-backbtn" onClick={onBack} title={t("返回主浮窗 (Esc)", "Back (Esc)")}>
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M19 12H5M12 19l-7-7 7-7" />
          </svg>
        </button>
        <div className="wf-subhead-titles">
          <h1>{t(meta.titleZh, meta.titleEn)}</h1>
          <small>{t(meta.subZh, meta.subEn)}</small>
        </div>
        <button type="button" className="wf-iconbtn" title={t("隐藏到托盘", "Hide to tray")} onClick={() => void api.windowHide()}>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
            <path d="M18 6L6 18M6 6l12 12" />
          </svg>
        </button>
      </header>

      <nav className="wf-tabs" role="tablist">
        {meta.tabs.map(item => (
          <button
            key={item.id}
            type="button"
            role="tab"
            data-subtab={item.id}
            aria-selected={activeTab === item.id}
            className={activeTab === item.id ? "wf-tab wf-tab-on" : "wf-tab"}
            onClick={() => setSubTab(item.id)}
          >
            <span>{t(item.zh, item.en)}</span>
          </button>
        ))}
      </nav>

      <main className="wf-submain">
        {activeTab === "axes" && <AxesTab state={state} profile={profile} change={change} />}
        {activeTab === "remap" && <RemapTab state={state} profile={profile} change={change} />}
        {activeTab === "profiles" && <ProfilesPanel state={state} profile={profile} change={change} save={save} />}
        {activeTab === "triggers" && <TriggersTab state={state} profile={profile} change={change} />}
        {activeTab === "audio" && <AudioTab state={state} profile={profile} change={change} />}
        {activeTab === "lightbar" && <LightbarPanel profile={profile} change={change} />}
        {activeTab === "map" && <TestMapPanel state={state} profile={profile} pulseKind={pulseKind} onPulse={onPulse} />}
        {activeTab === "general" && <SettingsGeneral state={state} change={change} />}
        {activeTab === "appearance" && <SettingsAppearance state={state} change={change} />}
        {activeTab === "system" && <SettingsSystem state={state} change={change} />}
        {activeTab === "debug" && <SettingsDebug />}
        {activeTab === "about" && <SettingsAbout />}
      </main>
    </div>
  );
}
