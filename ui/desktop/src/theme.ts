import type { CSSProperties } from "react";
import type { AppSettings } from "./bridge";

export type AccentPreset = NonNullable<AppSettings["accent_preset"]>;
export type SurfaceStyle = NonNullable<AppSettings["surface_style"]>;
export type UiScale = NonNullable<AppSettings["ui_scale"]>;

export const ACCENTS: Record<AccentPreset, { color: string; ink: string; zh: string; en: string }> = {
  champagne: { color: "#DDB898", ink: "#16181D", zh: "香槟金", en: "Champagne" },
  aurora: { color: "#4CE0C6", ink: "#0B1918", zh: "极光青", en: "Aurora" },
  cobalt: { color: "#4285F4", ink: "#FFFFFF", zh: "钴蓝", en: "Cobalt" },
  orchid: { color: "#A855F7", ink: "#FFFFFF", zh: "兰紫", en: "Orchid" },
  emerald: { color: "#22C55E", ink: "#0C1A12", zh: "翠绿", en: "Emerald" },
};

export const SURFACES: Record<SurfaceStyle, { bg: string; rail: string; card: string }> = {
  solid: {
    bg: "#12151e",
    rail: "#0e1118",
    card: "#191e2a",
  },
  frosted: {
    bg: "linear-gradient(155deg, #161b26, #0f121a)",
    rail: "#10141ef2",
    card: "#1b202cd6",
  },
  ultra: {
    bg: "linear-gradient(155deg, #121622, #0b0e15)",
    rail: "#0d1018e0",
    card: "#171c28b0",
  },
};

export const SCALES: Record<UiScale, string> = {
  compact: "12.5px",
  standard: "13.5px",
  comfortable: "14.5px",
};

export function themeStyle(settings?: AppSettings): CSSProperties {
  const accent = ACCENTS[settings?.accent_preset ?? "champagne"] ?? ACCENTS.champagne;
  const surface = SURFACES[settings?.surface_style ?? "frosted"] ?? SURFACES.frosted;
  const font = SCALES[settings?.ui_scale ?? "standard"] ?? SCALES.standard;
  return {
    "--gold": accent.color,
    "--gold-ink": accent.ink,
    "--gold-soft": accent.color + "1c",
    "--gold-mid": accent.color + "36",
    "--gold-border": accent.color + "78",
    "--app-bg": surface.bg,
    "--rail-bg": surface.rail,
    "--card-bg": surface.card,
    "--base-font": font,
  } as CSSProperties;
}
