import { useCallback, useEffect } from "react";
import { api, run, useLive, type Change, type Ok } from "./bridge";

export function useController(active = true) {
  const state = useLive(api.state, active, 1000);
  const snapshot = state.value?.status === "state" ? state.value.data : undefined;
  const revision = snapshot?.state_revision ?? 0;
  const readProfile = useCallback(() => api.profileGet(), [revision]);
  const profile = useLive(readProfile, active && !!snapshot, 0);
  const profileData = profile.value?.status === "ok" ? profile.value.data : undefined;
  const error = state.error || (state.value?.status === "error" ? state.value.message : "")
    || profile.error || (profile.value?.status === "error" ? profile.value.message : "");

  const reload = useCallback(() => {
    state.reload();
    profile.reload();
  }, [state, profile]);

  useEffect(() => {
    window.__DF_REFRESH__ = reload;
    return () => { delete window.__DF_REFRESH__; };
  }, [reload]);

  const change: Change = async (operation, success) => {
    const ok = await run(operation, success);
    if (ok) {
      const fresh = await api.state();
      if (fresh.status === "state") state.setValue(fresh);
      profile.reload();
    }
    return ok;
  };

  const save = async () => {
    const fg = snapshot?.foreground;
    const name = fg?.title || fg?.app_id || "Foreground";
    return change(api.save(name), `已保存方案 · ${name}`);
  };

  return { state, snapshot, profile: profileData, change, save, retry: reload, error };
}

export function useSettings(revision = 0) {
  const read = useCallback(() => api.getAppSettings(), [revision]);
  const res = useLive(read, true, 0);
  const data = res.value?.status === "ok" ? res.value.data : undefined;
  const error = res.error || (res.value?.status === "error" ? res.value.message : "");
  return { data, error, retry: res.reload, raw: res.value as Ok | undefined };
}

export function useProfiles(revision = 0) {
  const read = useCallback(() => api.profiles(), [revision]);
  const res = useLive(read, true, 0);
  const list = res.value?.status === "ok" ? res.value.profiles : [];
  return { list, reload: res.reload };
}
