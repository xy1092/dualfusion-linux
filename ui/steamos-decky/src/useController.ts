import { Router } from "@decky/ui";
import { useCallback, useEffect, useState } from "react";
import { api, run, useLive, type Change } from "./bridge";
import { isEnglish } from "./i18n";

function useSteamGame(visible: boolean) {
  const [appid, setAppid] = useState<number>();
  useEffect(() => {
    if (!visible) return;
    setAppid(Router.MainRunningAppID);
    const handle = window.SteamClient?.GameSessions?.RegisterForAppLifetimeNotifications?.(event => {
      if (event.bRunning) setAppid(event.unAppID);
      else setAppid(current => current === event.unAppID ? undefined : current);
    });
    return () => handle?.unregister();
  }, [visible]);
  return appid;
}

export function useSettings(revision: number) {
  const read = useCallback(() => api.getAppSettings(), [revision]);
  const settings = useLive(read, true, 0);
  const data = settings.value?.status === "ok" ? settings.value.data : undefined;
  const error = settings.error || (settings.value?.status === "error" && settings.value.message);
  return { data, error, retry: settings.reload };
}

// A modal outlives the QAM visibility that launched it.
export function useController(visible = true) {
  const appid = useSteamGame(visible);
  const state = useLive(api.state, visible);
  const snapshot = state.value?.status === "state" ? state.value.data : undefined;
  const id = snapshot?.active_profile_id;
  const read = useCallback(() => api.profileGet(id ?? undefined), [id, snapshot?.state_revision]);
  const active = useLive(read, visible && !!id, 0);
  const profile = active.value?.status === "ok" && active.value.data.id === id ? active.value.data : undefined;
  const error = state.error || (state.value?.status === "error" && state.value.message)
    || active.error || (active.value?.status === "error" && active.value.message);

  const change: Change = async (operation, success) => {
    const ok = await run(operation, success);
    state.reload();
    return ok;
  };
  const foreground = snapshot?.foreground;
  const save = () => {
    if (foreground) void change(api.save(foreground.title || foreground.app_id),
      isEnglish() ? "Game profile saved" : "游戏方案已保存");
  };
  return { state, snapshot, profile, appid, change, save, error,
    retry: () => { state.reload(); active.reload(); } };
}
