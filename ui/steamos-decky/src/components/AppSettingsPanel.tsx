import { ConfirmModal, DialogButton, Dropdown, Focusable, showModal } from "@decky/ui";
import { useCallback, useState } from "react";
import { api, useLive, type AppSettings, type Snapshot } from "../bridge";
import { useT } from "../i18n";
import { activeSteamWindow } from "../steamWindow";
import { ACCENTS, type AccentPreset, type SurfaceStyle, type UiScale } from "../theme";
import { useSettings } from "../useController";
import { Choice } from "./Choice";
import { Switch, type ProfileProps } from "./Controls";

function confirm(title: string, message: string, okText: string, cancelText: string, action: () => void) {
  showModal(<ConfirmModal strTitle={title} strDescription={message} bDestructiveWarning
    strOKButtonText={okText} strCancelButtonText={cancelText} onOK={action} />, activeSteamWindow());
}

export function AppSettingsPanel({ state, profile, change, save, jump, initialUiView = false }: ProfileProps & {
  state: Snapshot; save: () => void; jump: () => void; initialUiView?: boolean;
}) {
  const { t } = useT();
  const read = useCallback(() => api.profiles(), [state.state_revision]);
  const list = useLive(read, true, 5000);
  const profiles = list.value?.status === "ok" ? list.value.profiles : [];
  const { data, error, retry } = useSettings(state.state_revision);
  const [uiView, setUiView] = useState(initialUiView);
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));
  const profileLabel = (name: string) => name === "Global" ? t("全局默认", "Global") : name;

  return <section>
    <h2>{uiView ? t("软件界面设置", "Interface Settings") : t("Steam 游戏方案", "Steam Game Profiles")}</h2>
    {!uiView ? <>
      {list.error || list.value?.status === "error"
        ? <DialogButton onClick={list.reload}>{t("重试加载方案", "Retry profiles")}</DialogButton>
        : <div className="df-choice"><span>{t("当前方案", "Profile")}</span>
          <Dropdown menuLabel={t("游戏方案", "Game profiles")} selectedOption={profile.id} strDefaultLabel={profileLabel(profile.name)}
            rgOptions={profiles.map(p => ({ data: p.id, label: profileLabel(p.name) }))}
            onChange={({ data }) => void change(api.profileSelect(data))} />
        </div>}
      {error && <DialogButton onClick={retry}>{error} · {t("重试设置", "Retry settings")}</DialogButton>}
      {data && <Switch label={t("按前台游戏自动切换", "Auto-switch by game")} checked={data.auto_switch}
        onChange={auto_switch => update({ auto_switch })} />}
      <small>{state.foreground?.title || state.foreground?.app_id || t("未检测到前台 Steam 游戏", "No foreground Steam game")}</small>
      <DialogButton disabled={!state.foreground} onClick={save}>{t("保存为当前游戏方案", "Save Foreground Profile")}</DialogButton>
      <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid">
        <DialogButton onClick={() => confirm(
          t("重置方案？", "Reset profile?"),
          t(`将「${profileLabel(profile.name)}」恢复为默认参数（保留游戏绑定）。`, `Restore defaults for ${profile.name}, keeping its game bindings.`),
          t("确认", "Confirm"), t("取消", "Cancel"),
          () => void change(api.profileReset(profile.id), t("方案已重置", "Profile reset")))}>{t("重置方案", "Reset profile")}</DialogButton>
        <DialogButton disabled={profile.is_global} onClick={() => confirm(
          t("删除方案？", "Delete profile?"),
          t(`删除「${profileLabel(profile.name)}」及其游戏绑定？此操作不可撤销。`, `Delete ${profile.name} and its game bindings? This cannot be undone.`),
          t("确认", "Confirm"), t("取消", "Cancel"),
          () => void change(api.profileDelete(profile.id), t("方案已删除", "Profile deleted")))}>{t("删除方案", "Delete profile")}</DialogButton>
      </Focusable>
      <DialogButton className="df-primary" onClick={jump}>{t("02 自适应扳机 →", "02 Adaptive Triggers →")}</DialogButton>
      <DialogButton className="df-ui-settings-btn" onClick={() => setUiView(true)}>{t("软件界面与外观设置 →", "Interface & Appearance →")}</DialogButton>
    </> : <>
      <DialogButton onClick={() => setUiView(false)}>{t("← 返回游戏方案", "← Back to Profiles")}</DialogButton>
      {error && <DialogButton onClick={retry}>{error} · {t("重试设置", "Retry settings")}</DialogButton>}
      {data && <>
        <div className="df-qam-block">
          <span className="df-qam-label">{t("主题强调色", "Accent color")}</span>
          <Focusable flow-children="row" navEntryPreferPosition={2} className="df-accent-row">
            {(Object.keys(ACCENTS) as AccentPreset[]).map(key => {
              const item = ACCENTS[key];
              const active = (data.accent_preset ?? "champagne") === key;
              return <DialogButton key={key} data-accent={key}
                className={active ? "df-light-active" : undefined}
                onClick={() => update({ accent_preset: key })}>
                <i style={{ background: item.color }} />{t(item.zh, item.en)}
              </DialogButton>;
            })}
          </Focusable>
        </div>
        <Choice label={t("卡片材质", "Surface")} value={data.surface_style ?? "frosted"}
          options={{ solid: t("实底", "Solid"), frosted: t("磨砂", "Frosted"), ultra: t("极透", "Clear") }}
          onChange={v => update({ surface_style: v as SurfaceStyle })} />
        <Choice label={t("界面字号", "Text size")} value={data.ui_scale ?? "standard"}
          options={{ compact: t("紧凑", "Compact"), standard: t("标准", "Standard"), comfortable: t("舒适", "Large") }}
          onChange={v => update({ ui_scale: v as UiScale })} />
        <Choice label={t("界面语言", "Language")} value={data.language}
          options={{ system: t("跟随系统", "System"), zh_cn: "简体中文", en: "English" }}
          onChange={language => update({ language })} />
        <DialogButton onClick={() => confirm(
          t("恢复默认软件设置？", "Reset app settings?"),
          t("恢复语言、主题外观、蓝牙音频等全局设置（保留所有游戏方案）。", "Restore language, theme, and global settings. Profiles are kept."),
          t("确认", "Confirm"), t("取消", "Cancel"),
          () => void change(api.resetAppSettings(), t("已恢复默认设置", "App settings reset")))}>
          {t("恢复默认软件设置", "Reset app settings")}
        </DialogButton>
      </>}
    </>}
  </section>;
}
