import { ConfirmModal, DialogButton, Dropdown, showModal } from "@decky/ui";
import { useCallback, useState } from "react";
import { api, useLive, type AppSettings, type Snapshot } from "../bridge";
import { useT } from "../i18n";
import { useSettings } from "../useController";
import { Choice } from "./Choice";
import { Switch, type ProfileProps } from "./Controls";

function confirm(title: string, message: string, okText: string, cancelText: string, action: () => void) {
  showModal(<ConfirmModal strTitle={title} strDescription={message} bDestructiveWarning
    strOKButtonText={okText} strCancelButtonText={cancelText} onOK={action} />);
}

export function AppSettingsPanel({ state, profile, change, save, jump }: ProfileProps & {
  state: Snapshot; save: () => void; jump: () => void;
}) {
  const { t } = useT();
  const anchors = {
    center: t("正中", "Center"), top_left: t("左上", "Top left"), top_center: t("顶部居中", "Top center"),
    top_right: t("右上", "Top right"), bottom_left: t("左下", "Bottom left"),
    bottom_center: t("底部居中", "Bottom center"), bottom_right: t("右下", "Bottom right"),
  };
  const read = useCallback(() => api.profiles(), [state.state_revision]);
  const list = useLive(read, true, 5000);
  const profiles = list.value?.status === "ok" ? list.value.profiles : [];
  const { data, error, retry } = useSettings(state.state_revision);
  const [more, setMore] = useState(false);
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));
  const profileLabel = (name: string) => name === "Global" ? t("全局默认", "Global") : name;

  return <section>
    <h2>{more ? t("HUD 与轮盘设置", "HUD & radial") : t("游戏方案", "Game profiles")}</h2>
    {!more && <>
    {list.error || list.value?.status === "error"
      ? <DialogButton onClick={list.reload}>{t("重试加载方案", "Retry profiles")}</DialogButton>
      : <div className="df-choice"><span>{t("当前方案", "Switch profile")}</span>
        <Dropdown menuLabel={t("游戏方案", "Game profiles")} selectedOption={profile.id} strDefaultLabel={profileLabel(profile.name)}
          rgOptions={profiles.map(p => ({ data: p.id, label: profileLabel(p.name) }))}
          onChange={({ data }) => void change(api.profileSelect(data))} />
      </div>}
    {error && <DialogButton onClick={retry}>{error} · {t("重试设置", "Retry settings")}</DialogButton>}
    {data && <Switch label={t("按前台游戏自动切换", "Auto-switch by game")} checked={data.auto_switch}
      onChange={auto_switch => update({ auto_switch })} />}
    <small>{state.foreground?.title || state.foreground?.app_id || t("未检测到前台游戏", "No foreground game detected")}</small>
    <DialogButton disabled={!state.foreground} onClick={save}>{t("保存为当前游戏方案", "Save Foreground Profile")}</DialogButton>
    <div className="df-grid">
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
    </div>
    <DialogButton className="df-primary" onClick={jump}>{t("02 自适应扳机 →", "02 Adaptive Triggers →")}</DialogButton>
    </>}
    <DialogButton onClick={() => setMore(!more)}>{more ? t("← 返回游戏方案", "← Game profiles") : t("HUD 与轮盘设置 →", "HUD & radial settings →")}</DialogButton>
    {more && data && <>
      <Switch label={t("显示悬浮 HUD", "Show HUD")} checked={data.hud_enabled} onChange={hud_enabled => update({ hud_enabled })} />
      <Choice label={t("HUD 位置", "HUD anchor")} value={data.hud_anchor} options={anchors}
        onChange={hud_anchor => update({ hud_anchor })} />
      <Choice label={t("界面语言", "Language")} value={data.language}
        options={{ system: t("跟随系统", "System"), zh_cn: "简体中文", en: "English" }}
        onChange={language => update({ language })} />
      <Choice label={t("轮盘唤起键", "Radial trigger")} value={data.radial_trigger}
        options={{ MuteHold: t("长按静音键", "Hold Mute"), PsOptions: "PS + Options", PsCreate: "PS + Create",
          TouchOptions: t("触控板 + Options", "Touchpad + Options"), L1R1Options: "L1 + R1 + Options", Disabled: t("禁用", "Disabled") }}
        onChange={radial_trigger => update({ radial_trigger })} />
      <Choice label={t("轮盘位置", "Radial position")} value={data.radial_anchor}
        options={anchors}
        onChange={radial_anchor => update({ radial_anchor })} />
      <Choice label={t("轮盘左侧滑条", "Radial slider")} value={data.slider_target}
        options={{ rumble: t("震动强度", "Rumble"), speaker_vol: t("扬声器音量", "Speaker volume"), a2h_gain: t("触觉增益", "Haptic gain") }}
        onChange={slider_target => update({ slider_target })} />
      <DialogButton onClick={() => confirm(
        t("恢复默认应用设置？", "Reset app settings?"),
        t("恢复全部全局应用设置（保留已有游戏方案）。", "Restore all app defaults, including microphone access. Profiles are kept."),
        t("确认", "Confirm"), t("取消", "Cancel"),
        () => void change(api.resetAppSettings()))}>{t("恢复默认应用设置", "Reset app settings")}</DialogButton>
    </>}
  </section>;
}
