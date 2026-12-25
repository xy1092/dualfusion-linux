import { createContext, useContext, type Context } from "react";
import type { AppSettings, Mode } from "./bridge";

export type Lang = AppSettings["language"];

export function isEnglish(language?: Lang) {
  if (language === "en") return true;
  if (language === "zh_cn") return false;
  return typeof navigator !== "undefined" && !navigator.language.toLowerCase().startsWith("zh");
}

let ctx: Context<boolean> | undefined;
export function langContext() {
  return (ctx ??= createContext(false));
}

export function useT() {
  const english = useContext(langContext());
  const t = (zh: string, en: string) => (english ? en : zh);
  const modeLabel = (mode: Mode) => ({
    xbox360: "Xbox",
    direct: t("直连", "Direct"),
    virtual_ds5: "DS5",
    keyboard: t("键鼠", "Keys"),
    ds4: "DS4",
  })[mode];
  return { english, t, modeLabel };
}
