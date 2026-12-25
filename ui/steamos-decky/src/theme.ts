import type { CSSProperties } from "react";
import type { AppSettings } from "./bridge";

export type AccentPreset = NonNullable<AppSettings["accent_preset"]>;
export type SurfaceStyle = NonNullable<AppSettings["surface_style"]>;
export type UiScale = NonNullable<AppSettings["ui_scale"]>;

export const ACCENTS: Record<AccentPreset, { color: string; ink: string; zh: string; en: string }> = {
  champagne: { color: "#DDB898", ink: "#16181D", zh: "香槟", en: "Gold" },
  aurora: { color: "#4CE0C6", ink: "#0B1918", zh: "极光", en: "Aurora" },
  cobalt: { color: "#4285F4", ink: "#FFFFFF", zh: "钴蓝", en: "Blue" },
  orchid: { color: "#A855F7", ink: "#FFFFFF", zh: "兰紫", en: "Orchid" },
  emerald: { color: "#22C55E", ink: "#0C1A12", zh: "翠绿", en: "Jade" },
};

export const SURFACES: Record<SurfaceStyle, { bg: string; card: string; blur: string }> = {
  solid: {
    bg: "linear-gradient(165deg, #1b202cff, #11141cff)",
    card: "#202533fc",
    blur: "0px",
  },
  frosted: {
    bg: "linear-gradient(165deg, #1b202ce8, #11141cf0)",
    card: "#1e222ed4",
    blur: "22px",
  },
  ultra: {
    bg: "linear-gradient(165deg, #151923b8, #0d1018c6)",
    card: "#1b202ca8",
    blur: "28px",
  },
};

export const SCALES: Record<UiScale, { drawer: string; qam: string }> = {
  compact: { drawer: "12.5px", qam: "12.5px" },
  standard: { drawer: "13.5px", qam: "13.5px" },
  comfortable: { drawer: "14.2px", qam: "14px" },
};

export function themeStyle(settings?: AppSettings): CSSProperties {
  const accent = ACCENTS[settings?.accent_preset ?? "champagne"] ?? ACCENTS.champagne;
  const surface = SURFACES[settings?.surface_style ?? "frosted"] ?? SURFACES.frosted;
  const scale = SCALES[settings?.ui_scale ?? "standard"] ?? SCALES.standard;
  return {
    "--gold": accent.color,
    "--gold-ink": accent.ink,
    "--gold-soft": accent.color + "1c",
    "--gold-mid": accent.color + "36",
    "--gold-border": accent.color + "78",
    "--panel-bg": surface.bg,
    "--card-bg": surface.card,
    "--panel-blur": surface.blur,
    "--drawer-font": scale.drawer,
    "--qam-font": scale.qam,
  } as CSSProperties;
}
