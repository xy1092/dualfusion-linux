interface SteamWindowInstance {
  BrowserWindow?: Window;
  IsOverlayWindow?: () => boolean;
  IsFocused?: () => boolean;
}

interface SteamUIStoreLike {
  GetFocusedWindowInstance?: () => SteamWindowInstance | undefined;
  ActiveWindowInstance?: SteamWindowInstance;
  WindowStore?: { SteamUIWindows?: SteamWindowInstance[] };
}

/**
 * Resolve the currently active Steam UI window (in-game Overlay when a game is focused,
 * or Big Picture SP otherwise) so modals open directly over the running game instead of
 * pulling focus back to the main Steam window.
 */
export function activeSteamWindow(): Window | undefined {
  const store = (window as unknown as { SteamUIStore?: SteamUIStoreLike }).SteamUIStore;
  if (!store) return undefined;
  try {
    const focused = store.GetFocusedWindowInstance?.();
    if (focused?.BrowserWindow) return focused.BrowserWindow;
  } catch {
    // Fall through to store properties if GetFocusedWindowInstance is unavailable.
  }
  const focusedOverlay = store.WindowStore?.SteamUIWindows?.find(
    w => w.IsOverlayWindow?.() && w.IsFocused?.() && w.BrowserWindow,
  );
  if (focusedOverlay?.BrowserWindow) return focusedOverlay.BrowserWindow;
  if (store.ActiveWindowInstance?.BrowserWindow) return store.ActiveWindowInstance.BrowserWindow;
  const anyOverlay = store.WindowStore?.SteamUIWindows?.find(w => w.IsOverlayWindow?.() && w.BrowserWindow);
  return anyOverlay?.BrowserWindow;
}
