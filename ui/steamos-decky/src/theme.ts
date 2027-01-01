import type { CSSProperties } from "react";
import type { AppSettings } from "./bridge";

export type AccentPreset = NonNullable<AppSettings["accent_preset"]>;
export type SurfaceStyle = NonNullable<AppSettings["surface_style"]>;
export type UiScale = NonNullable<AppSettings["ui_scale"]>;

export const ACCENTS: Record<AccentPreset, { color: string; ink: string; zh: string; en: string }> = {
  champagne: { color: "#D4D8E2", ink: "#12141A", zh: "雾白", en: "Paper" },
  aurora: { color: "#59B2C4", ink: "#0C1418", zh: "冰川", en: "Teal" },
  cobalt: { color: "#7B9BE6", ink: "#0F1320", zh: "钴蓝", en: "Cobalt" },
  orchid: { color: "#9B8EE0", ink: "#131120", zh: "雾紫", en: "Orchid" },
  emerald: { color: "#58B98B", ink: "#0C1812", zh: "松石", en: "Sage" },
};

export const SURFACES: Record<SurfaceStyle, { bg: string; card: string; blur: string }> = {
  solid: {
    bg: "#15171D",
    card: "#1E2129",
    blur: "0px",
  },
  frosted: {
    bg: "rgba(21, 23, 29, 0.94)",
    card: "rgba(30, 33, 41, 0.92)",
    blur: "20px",
  },
  ultra: {
    bg: "rgba(18, 20, 26, 0.84)",
    card: "rgba(30, 33, 41, 0.78)",
    blur: "26px",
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
