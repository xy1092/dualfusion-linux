import { ButtonItem, ConfirmModal, DropdownItem, PanelSection, PanelSectionRow, showModal, ToggleField } from "@decky/ui";
import { useCallback } from "react";
import { api, useLive, type AppSettings, type Change, type ProfileSummary } from "../bridge";
import { Choice } from "./Choice";

const anchors = { center: "Center", top_left: "Top left", top_center: "Top center", top_right: "Top right",
  bottom_left: "Bottom left", bottom_center: "Bottom center", bottom_right: "Bottom right" };

interface Props {
  visible: boolean;
  revision: number;
  profiles: ProfileSummary[];
  activeId: string | null;
  change: Change;
  reloadProfiles: () => void;
}

function confirm(title: string, message: string, action: () => void) {
  showModal(<ConfirmModal strTitle={title} strDescription={message} bDestructiveWarning
    strOKButtonText="Confirm" strCancelButtonText="Cancel" onOK={action} />);
}

export function AppSettingsPanel({ visible, revision, profiles, activeId, change, reloadProfiles }: Props) {
  const read = useCallback(() => api.getAppSettings(), [revision]);
  const settings = useLive(read, visible, 0);
  const current = profiles.find(p => p.id === activeId);
  const data = settings.value?.status === "ok" ? settings.value.data : undefined;
  const error = settings.error || (settings.value?.status === "error" && settings.value.message);

  const updateProfile: Change = async (operation, success) => {
    const ok = await change(operation, success);
    reloadProfiles();
    return ok;
  };
  // Saving bt_audio_headset also applies the live route in the daemon.
  async function save(patch?: Partial<AppSettings>) {
    await change(patch ? api.setAppSettings(patch) : api.resetAppSettings());
  }

  return <>
    <PanelSection title="Profiles">
      <PanelSectionRow>
        <DropdownItem layout="below" label="Active profile" selectedOption={activeId}
          disabled={!profiles.length} strDefaultLabel="Waiting for profiles…"
          rgOptions={profiles.map(p => ({ data: p.id, label: p.name }))}
          onChange={({ data }) => void updateProfile(api.profileSelect(data))} />
      </PanelSectionRow>
      {data && <PanelSectionRow>
        <ToggleField label="Auto-switch by game" checked={data.auto_switch}
          onChange={auto_switch => void save({ auto_switch })} />
      </PanelSectionRow>}
      {current && <PanelSectionRow>
        <ButtonItem layout="below" onClick={() => confirm("Reset profile?",
          `Restore defaults for ${current.name}, keeping its game bindings.`,
          () => void updateProfile(api.profileReset(current.id), "Profile reset"))}>
          Reset profile
        </ButtonItem>
      </PanelSectionRow>}
      {current?.is_global === false && <PanelSectionRow>
        <ButtonItem layout="below" onClick={() => confirm("Delete profile?",
          `Delete ${current.name} and its game bindings? This cannot be undone.`,
          () => void updateProfile(api.profileDelete(current.id), "Profile deleted"))}>
          Delete profile
        </ButtonItem>
      </PanelSectionRow>}
    </PanelSection>
    <PanelSection title="App settings">
      {error && <PanelSectionRow>
        <ButtonItem layout="below" description={error} onClick={settings.reload}>Retry settings</ButtonItem>
      </PanelSectionRow>}
      {data && <>
        <PanelSectionRow>
          <ToggleField label="Show HUD" checked={data.hud_enabled}
            onChange={hud_enabled => void save({ hud_enabled })} />
        </PanelSectionRow>
        <Choice label="HUD anchor" value={data.hud_anchor} options={anchors}
          onChange={hud_anchor => void save({ hud_anchor })} />
        <Choice label="Language" value={data.language}
          options={{ system: "System", zh_cn: "简体中文", en: "English" }}
          onChange={language => void save({ language })} />
        <Choice label="Radial trigger" value={data.radial_trigger}
          options={{ MuteHold: "Hold Mute", PsOptions: "PS + Options", PsCreate: "PS + Create",
            TouchOptions: "Touchpad + Options", L1R1Options: "L1 + R1 + Options", Disabled: "Disabled" }}
          onChange={radial_trigger => void save({ radial_trigger })} />
        <Choice label="Radial position" value={data.radial_anchor}
          options={anchors}
          onChange={radial_anchor => void save({ radial_anchor })} />
        <Choice label="Radial slider" value={data.slider_target}
          options={{ rumble: "Rumble", speaker_vol: "Speaker volume", a2h_gain: "Haptic gain" }}
          onChange={slider_target => void save({ slider_target })} />
        <Choice label="Bluetooth audio" value={data.bt_audio_headset ? "headset" : "speaker"}
          options={{ speaker: "Speaker", headset: "3.5 mm headset" }}
          onChange={value => void save({ bt_audio_headset: value === "headset" })} />
        <PanelSectionRow>
          <ToggleField label="Allow Bluetooth mic" checked={data.allow_bt_mic}
            onChange={allow_bt_mic => void save({ allow_bt_mic })} />
        </PanelSectionRow>
        <PanelSectionRow>
          <ButtonItem layout="below" onClick={() => confirm("Reset app settings?",
            "Restore all app defaults, including microphone access. Profiles are kept.", () => void save())}>
            Reset app settings
          </ButtonItem>
        </PanelSectionRow>
      </>}
    </PanelSection>
  </>;
}
