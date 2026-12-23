import { PanelSectionRow, ToggleField } from "@decky/ui";
import { api, type Change, type Profile } from "../bridge";

export function NativeTriggerToggle({ profile, change }: { profile: Profile; change: Change }) {
  return <PanelSectionRow>
    <ToggleField label="Override native triggers" checked={profile.override_native_triggers}
      description="In Virtual DS5 or Xbox Series mode, turn off for game control. Global effects take priority."
      onChange={override_native_triggers => void change(api.profilePatch({ override_native_triggers }, profile.id))} />
  </PanelSectionRow>;
}
