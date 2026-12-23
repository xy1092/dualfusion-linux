import { api } from "../bridge";
import { Switch, type ProfileProps } from "./Controls";

export function NativeTriggerToggle({ profile, change }: ProfileProps) {
  return <Switch label="Override Native Triggers" checked={profile.override_native_triggers}
    onChange={override_native_triggers => void change(api.profilePatch({ override_native_triggers }, profile.id))} />;
}
