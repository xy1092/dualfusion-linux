import { ConfirmModal, DialogButton, Dropdown, showModal } from "@decky/ui";
import { useCallback } from "react";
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
  const read = useCallback(() => api.profiles(), [state.state_revision]);
  const list = useLive(read, true, 5000);
  const profiles = list.value?.status === "ok" ? list.value.profiles : [];
  const { data, error, retry } = useSettings(state.state_revision);
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));
  const profileLabel = (name: string) => name === "Global" ? t("全局默认", "Global") : name;

  return <section>
    <h2>{t("Steam 游戏方案", "Steam Game Profiles")}</h2>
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
    {data && <Choice label={t("界面语言", "Language")} value={data.language}
      options={{ system: t("跟随系统", "System"), zh_cn: "简体中文", en: "English" }}
      onChange={language => update({ language })} />}
    <DialogButton className="df-primary" onClick={jump}>{t("02 自适应扳机 →", "02 Adaptive Triggers →")}</DialogButton>
  </section>;
}
