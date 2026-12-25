import { api } from "../bridge";
import { useT } from "../i18n";
import { Switch, type ProfileProps } from "./Controls";

export function NativeTriggerToggle({ profile, change }: ProfileProps) {
  const { t } = useT();
  return <Switch label={t("覆盖原生扳机", "Override Native Triggers")} checked={profile.override_native_triggers}
    onChange={override_native_triggers => void change(api.profilePatch({ override_native_triggers }, profile.id))} />;
}
