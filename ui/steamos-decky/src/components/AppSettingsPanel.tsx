import { ConfirmModal, DialogButton, Dropdown, showModal } from "@decky/ui";
import { useCallback, useState } from "react";
import { api, useLive, type AppSettings, type Snapshot } from "../bridge";
import { useSettings } from "../useController";
import { Choice } from "./Choice";
import { Switch, type ProfileProps } from "./Controls";

const anchors = { center: "Center", top_left: "Top left", top_center: "Top center", top_right: "Top right",
  bottom_left: "Bottom left", bottom_center: "Bottom center", bottom_right: "Bottom right" };

function confirm(title: string, message: string, action: () => void) {
  showModal(<ConfirmModal strTitle={title} strDescription={message} bDestructiveWarning
    strOKButtonText="Confirm" strCancelButtonText="Cancel" onOK={action} />);
}

export function AppSettingsPanel({ state, profile, change, save, jump }: ProfileProps & {
  state: Snapshot; save: () => void; jump: () => void;
}) {
  const read = useCallback(() => api.profiles(), [state.state_revision]);
  const list = useLive(read, true, 5000);
  const profiles = list.value?.status === "ok" ? list.value.profiles : [];
  const { data, error, retry } = useSettings(state.state_revision);
  const [more, setMore] = useState(false);
  const update = (patch: Partial<AppSettings>) => void change(api.setAppSettings(patch));

  return <section>
    <h2>{more ? "HUD & radial" : "Game profiles"}</h2>
    {!more && <>
    {list.error || list.value?.status === "error"
      ? <DialogButton onClick={list.reload}>Retry profiles</DialogButton>
      : <div className="df-choice"><span>Switch profile</span>
        <Dropdown menuLabel="Game profiles" selectedOption={profile.id} strDefaultLabel={profile.name}
          rgOptions={profiles.map(p => ({ data: p.id, label: p.name }))}
          onChange={({ data }) => void change(api.profileSelect(data))} />
      </div>}
    {error && <DialogButton onClick={retry}>{error} · Retry settings</DialogButton>}
    {data && <Switch label="Auto-switch by game" checked={data.auto_switch}
      onChange={auto_switch => update({ auto_switch })} />}
    <small>{state.foreground?.title || state.foreground?.app_id || "No foreground game detected"}</small>
    <DialogButton disabled={!state.foreground} onClick={save}>Save Foreground Profile</DialogButton>
    <div className="df-grid">
      <DialogButton onClick={() => confirm("Reset profile?",
        `Restore defaults for ${profile.name}, keeping its game bindings.`,
        () => void change(api.profileReset(profile.id), "Profile reset"))}>Reset profile</DialogButton>
      <DialogButton disabled={profile.is_global} onClick={() => confirm("Delete profile?",
        `Delete ${profile.name} and its game bindings? This cannot be undone.`,
        () => void change(api.profileDelete(profile.id), "Profile deleted"))}>Delete profile</DialogButton>
    </div>
    <DialogButton className="df-primary" onClick={jump}>02 Adaptive Triggers →</DialogButton>
    </>}
    <DialogButton onClick={() => setMore(!more)}>{more ? "← Game profiles" : "HUD & radial settings →"}</DialogButton>
    {more && data && <>
      <Switch label="Show HUD" checked={data.hud_enabled} onChange={hud_enabled => update({ hud_enabled })} />
      <Choice label="HUD anchor" value={data.hud_anchor} options={anchors}
        onChange={hud_anchor => update({ hud_anchor })} />
      <Choice label="Language" value={data.language}
        options={{ system: "System", zh_cn: "简体中文", en: "English" }}
        onChange={language => update({ language })} />
      <Choice label="Radial trigger" value={data.radial_trigger}
        options={{ MuteHold: "Hold Mute", PsOptions: "PS + Options", PsCreate: "PS + Create",
          TouchOptions: "Touchpad + Options", L1R1Options: "L1 + R1 + Options", Disabled: "Disabled" }}
        onChange={radial_trigger => update({ radial_trigger })} />
      <Choice label="Radial position" value={data.radial_anchor}
        options={anchors}
        onChange={radial_anchor => update({ radial_anchor })} />
      <Choice label="Radial slider" value={data.slider_target}
        options={{ rumble: "Rumble", speaker_vol: "Speaker volume", a2h_gain: "Haptic gain" }}
        onChange={slider_target => update({ slider_target })} />
      <DialogButton onClick={() => confirm("Reset app settings?",
        "Restore all app defaults, including microphone access. Profiles are kept.",
        () => void change(api.resetAppSettings()))}>Reset app settings</DialogButton>
    </>}
  </section>;
}
