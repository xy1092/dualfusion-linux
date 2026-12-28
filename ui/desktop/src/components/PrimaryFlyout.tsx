import { useEffect, useRef, useState } from "react";
import {
  api,
  notify,
  useLive,
  type Change,
  type Mode,
  type Profile,
  type ProfileSummary,
  type Snapshot,
} from "../bridge";
import { useT } from "../i18n";

export type FlyoutPage = "home" | "controls" | "feel" | "test" | "settings";

// Exact AkiR1n/DualFusion Win11 protocol palette & arc ordering.
export const WIN_MODES: Record<
  Mode,
  { zh: string; shortZh: string; en: string; shortEn: string; color: string; glyph: string }
> = {
  xbox360: { zh: "Xbox 360", shortZh: "Xbox", en: "Xbox 360", shortEn: "Xbox", color: "#22C55E", glyph: "A" },
  direct: { zh: "原生直连", shortZh: "直连", en: "Native Direct", shortEn: "Direct", color: "#2DD4BF", glyph: "◎" },
  virtual_ds5: { zh: "虚拟 DS5", shortZh: "DS5", en: "Virtual DS5", shortEn: "DS5", color: "#5865F2", glyph: "△" },
  keyboard: { zh: "键鼠模式", shortZh: "键盘", en: "Keyboard", shortEn: "Keys", color: "#D97706", glyph: "K" },
  ds4: { zh: "DualShock 4", shortZh: "DS4", en: "DualShock 4", shortEn: "DS4", color: "#D6456B", glyph: "○" },
};

const ARC_ORDER: Array<{ key: Mode; indent: number }> = [
  { key: "xbox360", indent: 0 },
  { key: "direct", indent: 12 },
  { key: "virtual_ds5", indent: 18 },
  { key: "keyboard", indent: 12 },
  { key: "ds4", indent: 2 },
];

export function PrimaryFlyout({
  state,
  profile,
  profiles,
  change,
  pinned,
  onTogglePin,
  onOpenPage,
  onRefresh,
  onPulse,
}: {
  state: Snapshot;
  profile: Profile;
  profiles: ProfileSummary[];
  change: Change;
  pinned: boolean;
  onTogglePin: () => void;
  onOpenPage: (page: FlyoutPage) => void;
  onRefresh: () => void;
  onPulse: (kind: "haptics_both" | "triggers" | "speaker") => void;
}) {
  const { t } = useT();
  const online = state.model !== "none";
  const edge = state.model === "dualsense_edge";

  // Instant 0ms optimistic UI overrides with latest-wins sequence guard (zero snap-back on rapid wheel scroll!).
  const [optMode, setOptMode] = useState<Mode | null>(null);
  const [optHide, setOptHide] = useState<boolean | null>(null);
  const [optPaused, setOptPaused] = useState<boolean | null>(null);
  const [optMuted, setOptMuted] = useState<boolean | null>(null);
  const [optA2h, setOptA2h] = useState<boolean | null>(null);
  const [optTouchMouse, setOptTouchMouse] = useState<boolean | null>(null);
  const wheelLock = useRef(-1000);
  const modeSeq = useRef(0);
  const modeArmed = useRef(false);
  const modeCommitTimer = useRef<number | undefined>(undefined);
  const modeExpireTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    if (optMode !== null && modeArmed.current && state.effective_mode === optMode) {
      window.clearTimeout(modeExpireTimer.current);
      modeArmed.current = false;
      setOptMode(null);
    }
  }, [state.effective_mode, state.state_revision, optMode]);
  useEffect(() => {
    if (optHide !== null && state.hide_physical === optHide) setOptHide(null);
  }, [state.hide_physical, optHide]);
  useEffect(() => {
    if (optPaused !== null && state.paused === optPaused) setOptPaused(null);
  }, [state.paused, optPaused]);
  useEffect(() => {
    if (optMuted !== null && state.muted === optMuted) setOptMuted(null);
  }, [state.muted, optMuted]);
  useEffect(() => {
    if (optA2h !== null && state.audio_to_haptics.enabled === optA2h) setOptA2h(null);
  }, [state.audio_to_haptics.enabled, optA2h]);
  useEffect(() => {
    if (optTouchMouse !== null && (profile.touchpad.mode === "Mouse") === optTouchMouse) setOptTouchMouse(null);
  }, [profile.touchpad.mode, optTouchMouse]);
  useEffect(() => () => {
    window.clearTimeout(modeCommitTimer.current);
    window.clearTimeout(modeExpireTimer.current);
  }, []);

  const effectiveMode = optMode ?? state.effective_mode;
  const hidePhysical = optHide ?? state.hide_physical;
  const paused = optPaused ?? state.paused;
  const muted = optMuted ?? state.muted;
  const a2hEnabled = optA2h ?? state.audio_to_haptics.enabled;
  const touchMouse = optTouchMouse ?? (profile.touchpad.mode === "Mouse");

  const isDirect = effectiveMode === "direct";
  const activeMode = WIN_MODES[effectiveMode];
  const inputColor = edge ? "#9333EA" : "#4B8BF5";
  const outputColor = online && !paused ? activeMode.color : "#6B7280";
  const charge = state.battery;
  const profileLabel = profile.name === "Global" ? t("全局默认", "Global") : profile.name;

  // Profile dropdown popover
  const [profileMenuOpen, setProfileMenuOpen] = useState(false);

  // USB 1000Hz polling status
  const [ocBusy, setOcBusy] = useState(false);
  const poll = useLive(api.pollInfo, !ocBusy, 1600);
  const pollInfo = poll.value?.status === "ok" ? poll.value.data : undefined;
  const ocEnabled = pollInfo?.active_module_jspoll === 1;
  const ocCanToggle = !!(pollInfo?.can_toggle || pollInfo?.simulated);
  const hz = state.polling.hz || pollInfo?.measured_hz || 0;

  // Smooth sliders
  const [rumbleVal, setRumbleVal] = useState(state.rumble_percent ?? 80);
  const [speakerVal, setSpeakerVal] = useState(state.speaker_volume ?? -1);
  const prevSpeaker = useRef(80);
  const rumbleTimer = useRef<number | undefined>(undefined);
  const speakerTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    if (typeof state.rumble_percent === "number") setRumbleVal(state.rumble_percent);
  }, [state.rumble_percent]);
  useEffect(() => {
    if (typeof state.speaker_volume === "number") setSpeakerVal(state.speaker_volume);
  }, [state.speaker_volume]);
  useEffect(() => () => {
    window.clearTimeout(rumbleTimer.current);
    window.clearTimeout(speakerTimer.current);
  }, []);

  const onRumbleInput = (v: number) => {
    setRumbleVal(v);
    window.clearTimeout(rumbleTimer.current);
    rumbleTimer.current = window.setTimeout(() => void change(api.rumble(v)), 70);
  };

  const onSpeakerInput = (v: number) => {
    setSpeakerVal(v);
    window.clearTimeout(speakerTimer.current);
    speakerTimer.current = window.setTimeout(() => void change(api.volume(v)), 70);
  };

  const toggleSpeakerAuto = () => {
    if (speakerVal >= 0) {
      prevSpeaker.current = speakerVal;
      setSpeakerVal(-1);
      void change(api.profilePatch({ speaker_volume: -1 }, profile.id));
    } else {
      const next = prevSpeaker.current || 80;
      onSpeakerInput(next);
    }
  };

  function commitMode(next: Mode, debounceMs = 0) {
    if (!online || next === effectiveMode) return;
    const seq = ++modeSeq.current;
    modeArmed.current = false;
    setOptMode(next);
    const shouldHide = next !== "direct" && !hidePhysical;
    if (shouldHide) setOptHide(true);
    window.clearTimeout(modeCommitTimer.current);
    window.clearTimeout(modeExpireTimer.current);
    modeExpireTimer.current = window.setTimeout(() => {
      if (seq === modeSeq.current) {
        modeArmed.current = false;
        setOptMode(null);
        setOptHide(null);
      }
    }, 3000);
    const send = async () => {
      if (seq !== modeSeq.current) return;
      const results = await Promise.all([
        change(api.mode(next, "auto")),
        ...(shouldHide ? [change(api.hide(true))] : []),
      ]);
      if (seq !== modeSeq.current) return;
      if (!results[0]) {
        window.clearTimeout(modeExpireTimer.current);
        modeArmed.current = false;
        setOptMode(null);
        setOptHide(null);
        return;
      }
      // Arm convergence check AFTER daemon acknowledges set_mode; keep holding optMode
      // while real uhid/uinput/acl-helper finishes swapping devices (~100-250ms) so UI NEVER bounces back.
      modeArmed.current = true;
      window.setTimeout(() => {
        if (seq === modeSeq.current) onRefresh();
      }, 220);
    };
    if (debounceMs > 0) {
      modeCommitTimer.current = window.setTimeout(() => void send(), debounceMs);
    } else {
      void send();
    }
  }

  const selectMode = (next: Mode) => commitMode(next, 0);

  const stepMode = (delta: number, debounceMs = 0) => {
    if (!online) return;
    const order = ARC_ORDER.map(x => x.key);
    const idx = order.indexOf(effectiveMode);
    const next = order[(idx + delta + order.length) % order.length];
    commitMode(next, debounceMs);
  };

  const onHeroWheel = (e: React.WheelEvent<HTMLElement>) => {
    if (!online || e.deltaY === 0) return;
    const now = performance.now();
    if (now - wheelLock.current < 110) return;
    wheelLock.current = now;
    stepMode(e.deltaY > 0 ? 1 : -1, 60);
  };

  const onRumbleWheel = (e: React.WheelEvent<HTMLElement>) => {
    if (!online || e.deltaY === 0) return;
    const next = Math.max(0, Math.min(100, rumbleVal + (e.deltaY < 0 ? 5 : -5)));
    if (next !== rumbleVal) onRumbleInput(next);
  };

  const onSpeakerWheel = (e: React.WheelEvent<HTMLElement>) => {
    if (!online || e.deltaY === 0) return;
    const base = speakerVal < 0 ? 50 : speakerVal;
    const next = Math.max(0, Math.min(100, base + (e.deltaY < 0 ? 5 : -5)));
    if (next !== speakerVal) onSpeakerInput(next);
  };

  async function toggleOc() {
    if (!ocCanToggle) {
      onOpenPage("settings");
      return;
    }
    setOcBusy(true);
    try {
      const reply = await api.setUsbPolling(!ocEnabled);
      if (reply.status === "error") notify(reply.message, "err");
      else {
        poll.setValue(reply);
        notify(
          !ocEnabled ? t("已开启 USB 1000Hz 超频", "USB 1000Hz OC enabled") : t("已恢复默认回报率", "Default polling restored"),
        );
      }
    } finally {
      setOcBusy(false);
    }
  }

  const startDrag = (e: React.MouseEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button, input, select")) return;
    void api.windowDrag();
  };

  const hideText = !hidePhysical
    ? t("隐藏实体手柄", "Hide Physical")
    : isDirect
      ? t("隐藏待命", "Hide Standby")
      : state.isolation_degraded
        ? t("部分隐藏实体手柄", "Partially Hidden")
        : t("已隐藏实体手柄", "Physical Hidden");

  const statusText = !online
    ? t("等待连接手柄", "Waiting for controller")
    : paused
      ? t("已暂停输出", "Output paused")
      : state.health_warnings.length > 0
        ? state.health_warnings[0]
        : t("已同步", "Synced");

  return (
    <div
      className="wf-shell"
      style={{
        ["--mode-color" as string]: outputColor,
      }}
    >
      {/* Subtle radial glow tinted by active mode */}
      <div className="wf-bloom" />

      {/* Header (36px, frameless drag bar) */}
      <header className="wf-head" onMouseDown={startDrag}>
        <div className="wf-profile-wrap">
          <button
            type="button"
            className="wf-profile-btn"
            onClick={() => setProfileMenuOpen(o => !o)}
            title={t("切换游戏方案", "Switch profile")}
          >
            {isDirect ? (
              <span className="wf-swatch-ring" style={{ borderColor: outputColor }}>
                <span style={{ background: outputColor }} />
              </span>
            ) : (
              <span className="wf-swatch-dot" style={{ background: outputColor }} />
            )}
            <span className="wf-profile-name">{profileLabel}</span>
            <span className="wf-profile-auto">{t("自动", "Auto")} ▾</span>
          </button>

          {profileMenuOpen && (
            <div className="wf-dropdown">
              {profiles.map(p => (
                <button
                  key={p.id}
                  type="button"
                  className={p.id === profile.id ? "wf-drop-item wf-drop-active" : "wf-drop-item"}
                  onClick={() => {
                    setProfileMenuOpen(false);
                    void change(api.profileSelect(p.id), t("已切换方案", "Profile switched"));
                  }}
                >
                  <span>{p.name === "Global" ? t("全局默认", "Global") : p.name}</span>
                  {p.id === profile.id && <span>✓</span>}
                </button>
              ))}
              <div className="wf-drop-sep" />
              <button
                type="button"
                className="wf-drop-item"
                onClick={() => {
                  setProfileMenuOpen(false);
                  onOpenPage("controls");
                }}
              >
                {t("管理与导入方案…", "Manage profiles…")}
              </button>
            </div>
          )}
        </div>

        <div className="wf-head-btns">
          <button
            type="button"
            className={pinned ? "wf-iconbtn wf-iconbtn-on" : "wf-iconbtn"}
            title={pinned ? t("取消置顶", "Unpin") : t("置顶浮窗", "Pin on top")}
            onClick={onTogglePin}
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <path d="M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16h14v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z" />
            </svg>
          </button>
          <button
            type="button"
            disabled={!online}
            className={paused ? "wf-iconbtn wf-iconbtn-on" : "wf-iconbtn"}
            title={paused ? t("恢复输出", "Resume") : t("暂停输出", "Pause")}
            onClick={() => {
              const next = !paused;
              setOptPaused(next);
              void change(api.pause(next));
            }}
          >
            {paused ? (
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <polygon points="7 5 19 12 7 19 7 5" />
              </svg>
            ) : (
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
                <rect x="6" y="5" width="4" height="14" rx="1" />
                <rect x="14" y="5" width="4" height="14" rx="1" />
              </svg>
            )}
          </button>
          <button
            type="button"
            className="wf-iconbtn"
            title={t("隐藏到托盘 (Esc)", "Hide to tray (Esc)")}
            onClick={() => void api.windowHide()}
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
              <path d="M18 6L6 18M6 6l12 12" />
            </svg>
          </button>
        </div>
      </header>

      {/* Hero: Living Overlapping Dual-Orb + Curved Protocol Rail (click or scroll wheel to switch modes!) */}
      <section className="wf-hero" onWheel={onHeroWheel}>
        <div
          className="wf-orb-stage"
          data-orb-cycle="true"
          onClick={() => stepMode(1)}
          title={t("点击或滚动滚轮切换输出模式", "Click or scroll wheel to switch output mode")}
        >
          <svg viewBox="0 0 168 148" width="166" height="146" aria-label="DualFusion Orb">
            {/* Outer battery track arc (290deg sweep leaving bottom gap for percentage) */}
            <circle
              cx="66"
              cy="64"
              r="46"
              fill="none"
              stroke="#ffffff1a"
              strokeWidth="4.2"
              strokeLinecap="round"
              pathLength="100"
              strokeDasharray="78 100"
              transform="rotate(130 66 64)"
            />
            {charge && (
              <circle
                cx="66"
                cy="64"
                r="46"
                fill="none"
                stroke={charge.percent <= 20 ? "#F59E0B" : inputColor}
                strokeWidth="4.2"
                strokeLinecap="round"
                pathLength="100"
                strokeDasharray={`${Math.max(4, (charge.percent / 100) * 78)} 100`}
                transform="rotate(130 66 64)"
              />
            )}
            {/* Back-left DualSense orb (clean Win11 matte sphere) */}
            <circle cx="66" cy="64" r="37.5" fill={online ? inputColor : "#36383E"} />

            {/* Battery percentage label in the bottom opening */}
            <text
              x="54"
              y="122"
              textAnchor="middle"
              fill={charge && charge.percent <= 20 ? "#FBBF24" : "#6FA8FF"}
              fontSize="12"
              fontWeight="650"
            >
              {charge ? `${charge.percent}%` : online ? "—" : ""}
            </text>

            {/* Dark cutout halo behind front-right orb */}
            <circle cx="107" cy="91" r="41" fill="#202022" />

            {/* Front-right protocol output orb */}
            {isDirect ? (
              <>
                <circle cx="107" cy="91" r="34" fill="#252C2E" stroke={outputColor} strokeWidth="6" />
                <circle cx="107" cy="91" r="5.5" fill={outputColor} />
              </>
            ) : (
              <>
                <circle cx="107" cy="91" r="36.5" fill={outputColor} />
                <text
                  x="107"
                  y="102"
                  textAnchor="middle"
                  fill="#FFFFFF"
                  fontSize="31"
                  fontWeight="700"
                  fontFamily="system-ui, -apple-system, sans-serif"
                >
                  {paused ? "Ⅱ" : activeMode.glyph}
                </text>
              </>
            )}
          </svg>
        </div>

        {/* Right-side curved vertical protocol rail (exact AkiR1n/DualFusion arc) */}
        <div className="wf-rail" role="radiogroup" aria-label={t("输出模式", "Output mode")}>
          {ARC_ORDER.map(({ key, indent }) => {
            const m = WIN_MODES[key];
            const active = effectiveMode === key;
            return (
              <button
                key={key}
                type="button"
                data-mode={key}
                disabled={!online}
                className={active ? "wf-rail-btn wf-rail-active" : "wf-rail-btn"}
                style={{
                  marginLeft: indent,
                  ...(active
                    ? { background: `${m.color}26`, color: m.color }
                    : undefined),
                }}
                onClick={() => void selectMode(key)}
              >
                {key === "direct" ? (
                  <span
                    className="wf-rail-ring"
                    style={{
                      borderColor: m.color,
                      boxShadow: active ? `0 0 0 2px ${m.color}44` : undefined,
                    }}
                  >
                    <span style={{ background: m.color }} />
                  </span>
                ) : (
                  <span
                    className="wf-rail-dot"
                    style={{
                      background: m.color,
                      boxShadow: active ? `0 0 0 2.5px ${m.color}44` : undefined,
                    }}
                  />
                )}
                <span>{t(m.shortZh, m.shortEn)}</span>
              </button>
            );
          })}
        </div>
      </section>

      {/* Mode Readout: DualSense → Xbox 360 / 原生直连 */}
      <div className="wf-readout">
        <strong>{online ? (edge ? "DualSense Edge" : "DualSense") : t("未连接手柄", "No Controller")}</strong>
        <span className="wf-arrow">→</span>
        <strong style={{ color: outputColor }}>{t(activeMode.zh, activeMode.en)}</strong>
      </div>

      {/* Telemetry Strip: USB · Hz ⚡ + Hide Physical Shield Pill (always visible) */}
      <div className="wf-telemetry">
        <div className="wf-tele-left">
          <span className="wf-tele-dot" style={{ background: online ? inputColor : "#52525B" }} />
          <span>
            {online
              ? `${state.transport === "usb" ? "USB" : "BT"} · ${hz || "—"} Hz`
              : t("等待 USB / 蓝牙", "Waiting USB / BT")}
          </span>
          <button
            type="button"
            disabled={!online || ocBusy}
            className={ocCanToggle && ocEnabled ? "wf-bolt wf-bolt-on" : "wf-bolt"}
            title={
              ocCanToggle
                ? ocEnabled
                  ? t("1000Hz USB 超频已开启（点击关闭）", "1000Hz USB OC active (click to disable)")
                  : t("点击一键开启 USB 1000Hz 超频", "Click to enable USB 1000Hz OC")
                : t("查看轮询率与超频模块状态", "Inspect polling & OC module")
            }
            onClick={() => void toggleOc()}
          >
            <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
            </svg>
          </button>
        </div>

        <button
          type="button"
          disabled={!online}
          className={hidePhysical ? "wf-shield wf-shield-on" : "wf-shield"}
          title={t("隐藏物理手柄以防游戏收到双输入", "Hide physical controller to prevent double input")}
          onClick={() => {
            const next = !hidePhysical;
            setOptHide(next);
            void change(api.hide(next));
          }}
        >
          <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
          </svg>
          <span>{hideText}</span>
        </button>
      </div>

      <div className="wf-divider" />

      {/* Unified Controls Area: ALL essential controls always available in Direct & Virtual modes */}
      <section className="wf-controls">
        <div className="wf-slider-row" onWheel={onRumbleWheel}>
          <span className="wf-row-label">{t("震动", "Rumble")}</span>
          <input
            type="range"
            className="wf-range"
            min={0}
            max={100}
            step={5}
            disabled={!online}
            value={rumbleVal}
            aria-label={t("震动", "Rumble")}
            onChange={e => onRumbleInput(e.target.valueAsNumber)}
          />
          <span className="wf-row-val">{rumbleVal}%</span>
          <button type="button" disabled={!online} className="wf-iconbtn" title={t("测试触觉震动", "Test rumble")} onClick={() => onPulse("haptics_both")}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <rect x="7" y="4" width="10" height="16" rx="2" />
              <path d="M3 8v8M21 8v8" />
            </svg>
          </button>
        </div>

        <div className="wf-slider-row" onWheel={onSpeakerWheel}>
          <span className="wf-row-label">{t("音量", "Volume")}</span>
          <input
            type="range"
            className="wf-range"
            min={0}
            max={100}
            step={5}
            disabled={!online}
            value={speakerVal < 0 ? 50 : speakerVal}
            aria-label={t("音量", "Volume")}
            onChange={e => onSpeakerInput(e.target.valueAsNumber)}
          />
          <button
            type="button"
            disabled={!online}
            className="wf-val-btn"
            title={t("点击切换跟随系统音量", "Toggle system volume follow")}
            onClick={toggleSpeakerAuto}
          >
            {speakerVal < 0 ? t("跟随", "Auto") : `${speakerVal}%`}
          </button>
          <button
            type="button"
            disabled={!online}
            className={muted ? "wf-iconbtn wf-iconbtn-warn" : "wf-iconbtn"}
            title={muted ? t("取消麦克风静音", "Unmute mic") : t("静音麦克风", "Mute mic")}
            onClick={() => {
              const next = !muted;
              setOptMuted(next);
              void change(api.mute(next, state.mute_target));
            }}
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <rect x="9" y="3" width="6" height="11" rx="3" />
              <path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8" />
              {muted && <path d="M4 4l16 16" />}
            </svg>
          </button>
          <button type="button" disabled={!online} className="wf-iconbtn" title={t("扬声器测试音", "Speaker chime")} onClick={() => onPulse("speaker")}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" />
              <path d="M15.5 8.5a5 5 0 0 1 0 7" />
            </svg>
          </button>
        </div>

        <div className="wf-toggle-grid">
          <div className="wf-toggle-chip">
            <span>{t("触控板鼠标", "Touch Mouse")}</span>
            <button
              type="button"
              role="switch"
              aria-checked={touchMouse}
              disabled={!online}
              className={touchMouse ? "wf-switch wf-switch-on" : "wf-switch"}
              onClick={() => {
                const next = !touchMouse;
                setOptTouchMouse(next);
                void change(
                  api.profilePatch(
                    { touchpad: { mode: next ? "Mouse" : "Native" } },
                    profile.id,
                  ),
                );
              }}
            />
          </div>
          <div className="wf-toggle-chip">
            <span>{t("A2H 触觉", "A2H Haptics")}</span>
            <button
              type="button"
              role="switch"
              aria-checked={a2hEnabled}
              disabled={!online}
              className={a2hEnabled ? "wf-switch wf-switch-on" : "wf-switch"}
              onClick={() => {
                const next = !a2hEnabled;
                setOptA2h(next);
                void change(
                  api.audio(
                    next,
                    state.audio_to_haptics.gain,
                    state.audio_to_haptics.lowpass_hz,
                    state.audio_to_haptics.threshold,
                    state.audio_to_haptics.highpass_hz,
                    state.audio_to_haptics.stereo_separation,
                  ),
                );
              }}
            />
          </div>
        </div>
      </section>

      {/* Two Action Entry Pills (always consistent across Direct & Virtual modes) */}
      <div className="wf-entries">
        <button type="button" data-open-page="controls" className="wf-entry" onClick={() => onOpenPage("controls")}>
          <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            <rect x="2" y="6" width="20" height="12" rx="2" />
            <path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8" />
          </svg>
          <span>{t("按键与摇杆配置", "Buttons & Sticks")}</span>
          <span className="wf-chev">›</span>
        </button>

        <button type="button" data-open-page="feel" className="wf-entry" onClick={() => onOpenPage("feel")}>
          <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            <path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M2 14h4M10 8h4M18 16h4" />
          </svg>
          <span>{t("高级手感", "Triggers & Feel")}</span>
          <span className="wf-chev">›</span>
        </button>
      </div>

      <div className="wf-divider" />

      {/* Consolidated Footer Bar */}
      <footer className="wf-foot">
        <div className="wf-sync">
          <span className={online ? "wf-sync-ok" : "wf-sync-muted"}>{online ? "✓" : "•"}</span>
          <span>{statusText}</span>
        </div>
        <div className="wf-foot-btns">
          <button type="button" data-open-page="test" className="wf-iconbtn" title={t("硬件测试与实时图示", "Hardware test")} onClick={() => onOpenPage("test")}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
              <circle cx="12" cy="12" r="8" strokeDasharray="4 3" />
              <circle cx="12" cy="12" r="2.5" />
            </svg>
          </button>
          <button type="button" className="wf-iconbtn" title={t("刷新状态", "Refresh")} onClick={onRefresh}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <path d="M21 12a9 9 0 1 1-2.64-6.36L21 8M21 3v5h-5" />
            </svg>
          </button>
          <button type="button" data-open-page="settings" className="wf-iconbtn" title={t("软件设置", "Settings")} onClick={() => onOpenPage("settings")}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
            </svg>
          </button>
          <button type="button" className="wf-iconbtn" title={t("退出 DualFusion", "Quit DualFusion")} onClick={() => void api.windowQuit()}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <path d="M18.36 6.64a9 9 0 1 1-12.73 0M12 2v10" />
            </svg>
          </button>
        </div>
      </footer>
    </div>
  );
}
