import { DialogButton, Dropdown } from "@decky/ui";
import { useState } from "react";
import { api, type ProfilePatch } from "../bridge";
import { useT } from "../i18n";
import { Choice } from "./Choice";
import { EdgeToggle, Switch, type ProfileProps } from "./Controls";

// Indices are dualfusion_proto button bits; bit 19 is reserved.
const namePairs: [string, string][] = [
  ["方向上", "Up"], ["方向右", "Right"], ["方向下", "Down"], ["方向左", "Left"],
  ["□ 方块", "Square"], ["× 交叉", "Cross"], ["○ 圆圈", "Circle"], ["△ 三角", "Triangle"],
  ["L1", "L1"], ["R1", "R1"], ["L2", "L2"], ["R2", "R2"],
  ["Create", "Create"], ["Options", "Options"], ["L3", "L3"], ["R3", "R3"],
  ["PS 键", "PS"], ["触控板按下", "Touch click"], ["静音键", "Mute"], ["", ""],
  ["左 Fn", "Fn L"], ["右 Fn", "Fn R"], ["左背键", "Left Paddle"], ["右背键", "Right Paddle"],
];

export function BindingsPanel({ profile, change }: ProfileProps) {
  const { t } = useT();
  const names = namePairs.map(([zh, en]) => zh ? t(zh, en) : "");
  const buttons = names.map((label, data) => ({ label, data })).filter(b => b.label);
  const targets = [{ label: t("原生直通", "Pass through"), data: -1 }, { label: t("禁用", "Disabled"), data: 0 },
    ...buttons.map(({ label, data }) => ({ label, data: 1 << data }))];
  const [source, setSource] = useState(5);
  const { bindings } = profile.button_map;
  const patch = (fields: ProfilePatch) => void change(api.profilePatch(fields, profile.id));

  function mapping(index: number) {
    const current = bindings[index];
    return <div className="df-choice">
      <span>{names[index]}</span>
      <Dropdown menuLabel={names[index] + t(" 目标", " target")} rgOptions={targets}
        selectedOption={current.hybrid_key ? undefined : current.base ?? -1}
        strDefaultLabel={current.hybrid_key ? t("快捷键", "Shortcut") : t("自定义掩码", "Custom mask")}
        onChange={({ data }) => {
          const next = bindings.slice();
          next[index] = { ...current, base: data === -1 ? null : data, hybrid_key: null };
          patch({ button_map: { bindings: next } });
        }} />
    </div>;
  }

  const light = profile.lightbar_mode;
  return <div className="df-grid df-cards">
    <section>
      <h2>{t("按键重映射", "Button bindings")}</h2>
      <div className="df-choice"><span>{t("源按键", "Source")}</span>
        <Dropdown menuLabel={t("源按键", "Source button")} selectedOption={source} rgOptions={buttons}
          onChange={({ data }) => setSource(data)} /></div>
      {mapping(source)}
      <small>{t("修改目标仅替换基础映射，不影响长按与组合键。", "Choosing a target replaces the base shortcut, not hold or combo actions.")}</small>
      <h2>DualSense Edge · 0DF2</h2>
      <EdgeToggle profile={profile} change={change} />
      {mapping(22)}{mapping(23)}{mapping(20)}{mapping(21)}
    </section>
    <section>
      <h2>{t("触控板与灯条", "Touchpad & output")}</h2>
      <Choice label={t("触控板模式", "Touchpad mode")} value={profile.touchpad.mode}
        options={{ Native: t("原生", "Native"), Mouse: t("鼠标", "Mouse"), DialScroll: t("滚轮转盘", "Dial") }}
        onChange={mode => patch({ touchpad: { mode } })} />
      <Switch label={t("触控板左右分击", "Split touchpad click")} checked={profile.touchpad.touch_split_click}
        onChange={touch_split_click => patch({ touchpad: { touch_split_click } })} />
      <Choice label={t("Guide 键方式", "Guide method")} value={profile.guide_method}
        options={{ Auto: t("自动", "Auto"), Native: t("原生", "Native"), Disabled: t("禁用", "Disabled") }}
        onChange={guide_method => patch({ guide_method })} />
      <Choice label={t("灯条颜色", "Lightbar")} value={typeof light === "string" ? light : undefined} fallback={t("自定义 RGB", "Custom RGB")}
        options={{ Off: t("关闭", "Off"), Blue: t("钴蓝", "Blue"), Emerald: t("翠绿", "Emerald"),
          Purple: t("兰紫", "Purple"), Red: t("绯红", "Red"), BatteryGradient: t("电量渐变", "Battery gradient") }}
        onChange={lightbar_mode => patch({ lightbar_mode })} />
      <DialogButton onClick={() => void change(api.desktopPreset(profile.id), t("已应用桌面键鼠预设", "Desktop preset applied"))}>
        {t("应用桌面键鼠预设", "Apply desktop keyboard & mouse preset")}
      </DialogButton>
      <small>{t("替换键盘映射并开启触控板鼠标。", "Replaces keyboard bindings and enables touchpad mouse.")}</small>
    </section>
  </div>;
}
