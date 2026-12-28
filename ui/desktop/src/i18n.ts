import { createContext, useContext } from "react";
import type { AppSettings, Mode } from "./bridge";

const LangContext = createContext(false);

export function langContext() { return LangContext; }

export function isEnglish(language?: AppSettings["language"]) {
  if (language === "en") return true;
  if (language === "zh_cn") return false;
  return !/^zh\b/i.test(navigator.language || "");
}

export function useT() {
  const english = useContext(LangContext);
  const t = (zh: string, en: string) => (english ? en : zh);
  const modeLabel = (mode: Mode) => ({
    direct: t("原生直连", "Direct"),
    virtual_ds5: t("虚拟 DS5", "Virtual DS5"),
    xbox360: "Xbox 360",
    ds4: "DualShock 4",
    keyboard: t("键鼠模式", "Keyboard & Mouse"),
  })[mode];
  return { english, t, modeLabel };
}
