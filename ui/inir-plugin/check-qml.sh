#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
python3 -m json.tool plugin.json >/dev/null
python3 - <<'PY'
import json
from pathlib import Path
manifest = json.loads(Path("plugin.json").read_text())
assert (manifest["id"], manifest["kind"], manifest["provides"]) == ("dualflux", "component", "modules/dualflux")
assert manifest["parts"] == {"panel": "Panel.qml"} and Path("Panel.qml").is_file()
assert manifest["permissions"] == ["process"]
for name in ("RadialOverlay.qml", "StatusHud.qml"):
    overlay = (Path("components") / name).read_text()
    for rule in ("WlrLayershell.layer: WlrLayer.Overlay", "WlrLayershell.keyboardFocus: WlrKeyboardFocus.None",
                 "exclusionMode: ExclusionMode.Ignore", "mask: Region {}"):
        assert rule in overlay, (name, rule)
# Qt6 QML rejects float literals on integer properties (e.g. font.pixelSize, border.width) at load time.
import re
for qml in sorted(Path(".").rglob("*.qml")):
    if ".check-" in str(qml):
        continue
    text = qml.read_text()
    for m in re.finditer(r"\b(font\.pixelSize|border\.width)\s*:\s*([^\n;}]+)", text):
        rhs = m.group(2)
        assert not re.search(r"\b\d+\.\d+\b", rhs), f"{qml}: float literal on int property {m.group(1)}: {rhs.strip()}"
print("PASS manifest + passive overlay contract + int property guard")
PY

# On Nix the Qt tools and their import directories may not be on PATH.
lint=$(command -v qmllint || true)
if [[ -z $lint ]]; then
    candidates=(/nix/store/*-qtdeclarative-6.*/bin/qmllint)
    lint=$(printf '%s\n' "${candidates[@]}" | sort -t- -k3V | tail -1)
fi
[[ -x $lint ]] || { echo "Qt 6 declarative tools required" >&2; exit 1; }
bin=$(dirname "$lint")
imports=()
if [[ -d $bin/../lib/qt-6/qml ]]; then imports+=(-I "$bin/../lib/qt-6/qml"); fi
if command -v qs >/dev/null; then
    qsdir=$(dirname "$(readlink -f "$(command -v qs)")")/../lib/qt-6/qml
    if [[ -d $qsdir ]]; then imports+=(-I "$qsdir"); fi
fi

# The host provides the qs module at runtime. Model only its screen singleton for lint.
stub=$(mktemp -d)
trap 'rm -f "$stub/qs/GlobalStates.qml" "$stub/qs/qmldir"; rmdir "$stub/qs" "$stub"' EXIT
mkdir "$stub/qs"
printf 'module qs\nsingleton GlobalStates 1.0 GlobalStates.qml\n' > "$stub/qs/qmldir"
printf 'pragma Singleton\nimport QtQuick\nQtObject { property var focusedScreen }\n' > "$stub/qs/GlobalStates.qml"
imports+=(-I "$stub")

# qmlformat parses independently, without requiring iNiR's qs import.
mapfile -t files < <(find . -name '.check-*' -prune -o -type f -name '*.qml' -print | sort)
for file in "${files[@]}"; do "$bin/qmlformat" "$file" >/dev/null; done
"$lint" --ignore-settings --max-warnings 0 "${imports[@]}" "${files[@]}"
printf 'PASS Qt syntax: %s QML files\n' "${#files[@]}"

# Optional: exercise the runtime-selected PanelWindow backend on a real Wayland
# compositor. Only the host singleton is stubbed; all six drawers are loaded.
if [[ ${1:-} == --full-load ]]; then
    python3 - <<'PY'
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

binary = Path("../../target/debug/dualfluxd").resolve(strict=True)
display = Path(os.environ["XDG_RUNTIME_DIR"]) / os.environ["WAYLAND_DISPLAY"]
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)
    for source in Path(".").glob("*.qml"):
        shutil.copy(source, path)
    shutil.copytree("components", path / "components")
    (path / "GlobalStates.qml").write_text("""pragma Singleton
import Quickshell
Singleton { readonly property var focusedScreen: Quickshell.screens[0] }
""")
    (path / "shell.qml").write_text("""
import QtQuick
import Quickshell
import "components"
ShellRoot {
    Panel { id: panel; open: true }
    Timer {
        id: runner
        interval: 100
        repeat: true
        running: true
        property int stage: 0
        property string savedId: ""
        property var surface
        function settled(state, w, h) {
            return panel.pillState === state && surface.width === w && surface.height === h
        }
        function visit(name) {
            panel.drawer = name
            if (!panel.currentPage?.item?.visible)
                throw new Error("missing drawer " + name)
            console.log("drawer", name)
        }
        function viewportFor(page) {
            let viewport = page.parent
            while (viewport && !(viewport instanceof Flickable))
                viewport = viewport.parent
            return viewport
        }
        function checkTab(page) {
            // Run after a layout pass, not in the same tick that selected the tab.
            const bottom = Math.max(...Array.from(page.children).filter(c => c.visible).map(c => c.y + c.height))
            const viewport = viewportFor(page)
            if (!viewport || bottom <= 0 || Math.abs(bottom - page.implicitHeight) > 1
                    || Math.abs(viewport.contentHeight - bottom) > 1 || !viewport.atYBeginning)
                throw new Error("invalid tab geometry " + panel.drawer + ":" + page.tab)
        }
        function checkHint(page, direct) {
            checkTab(page)
            const hint = Array.from(page.children).find(c => c instanceof DirectHint)
            if (hint.visible !== direct)
                throw new Error("wrong hint visibility: " + panel.drawer)
            if (!direct) return
            const label = Array.from(hint.children).find(c => c instanceof Text)
            const action = Array.from(hint.children).find(c => c instanceof Pill)
            if (hint.width !== page.width || !label.text || label.truncated || label.lineCount !== 1
                    || !action.enabled || action.contentItem.truncated
                    || action.text !== panel.service.t("切至虚拟 DS5", "Switch to DS5"))
                throw new Error("invalid hint layout: " + panel.drawer)
            return action
        }
        function findPeek() {
            const view = Array.from(surface.children).find(c => c.name === "peek")
            return Array.from(view.children).find(c => c instanceof KeystonePeek)
        }
        function checkUsb(active) {
            const peek = findPeek()
            const chip = Array.from(peek.children).map(row =>
                Array.from(row.children).find(c => c.overclocked !== undefined)).find(Boolean)
            const ipc = panel.service
            const saved = ipc.pollInfo
            // Loading the module doesn't imply the overclock is enabled.
            ipc.pollInfo = { measured_hz: 1000, oc_module_loaded: true, can_toggle: true,
                             active_module_jspoll: active ? 1 : 0 }
            if (!chip.visible || chip.active !== active || !chip.text.includes("1000")
                    || chip.contentItem.truncated || chip.contentItem.implicitWidth > chip.availableWidth)
                throw new Error("invalid polling chip: " + chip.text)
            console.log("PASS USB", chip.text, "fits", chip.availableWidth, "px")
            ipc.pollInfo = saved
        }
        function checkLog(page) {
            const raw = "RawFrame { lx: 128, ly: 128, rx: 42, ry: 1, l2: 0, r2: 9, sequence: 1, buttons: 32 }"
            const pad = "MappedOutput { gamepad: Some(Ds4(Ds4Output { frame: " + raw + " })) }"
            const key = "MappedOutput { gamepad: None, keyboard: KeyboardMouseDelta { keys: [144115188075855874] } }"
            const first = { raw_input: raw, mapped_output: pad, timestamp_us: 1000 }
            const second = { raw_input: raw.replace("sequence: 1", "sequence: 2"),
                             mapped_output: pad.replace("sequence: 1", "sequence: 2"), timestamp_us: 2000 }
            const control = { raw_input: "control", mapped_output: "profile saved", timestamp_us: 3000 }
            const rows = page.groupedLog([first, second, control, control, first])
            if (rows.length !== 3 || rows[0].count !== 2 || rows[0].event.timestamp_us !== 2000
                    || rows[1].count !== 2 || rows[2].count !== 1 || first.timestamp_us !== 1000
                    || !page.inputLabel(raw).includes("btn=0x20")
                    || page.outputLabel(raw, pad) !== "DualShock 4 · btn=0x20"
                    || page.outputLabel(raw, key) !== "键鼠输出 · Esc+Space"
                    || page.controlLabel("profile saved") !== "保存配置方案"
                    || page.controlLabel("unknown") !== "unknown")
                throw new Error("operation log grouping or label mismatch")
        }
        function checkRemap(ipc, seq) {
            if (ipc.snapshot.quick_remap_seq < seq)
                return false
            if (!panel.open || panel.drawer !== "mapping" || panel.warningText.includes("Quick remap"))
                throw new Error("R1 did not open mapping or leaked into warnings")
            ipc.control("mock_button", { button: "r1", down: false })
            panel.hide()
            return true
        }
        onTriggered: {
            const ipc = panel.service
            const page = panel.currentPage?.item
            const profile = ipc.editingProfile
            if (page) {
                // Past the old flyout width, fill the workspace minus the scrollbar gutter.
                const viewport = viewportFor(page)
                if (!viewport || page.width <= 422 || page.width !== viewport.width - 10)
                    throw new Error("drawer width " + panel.drawer + ": " + page.width)
            }
            switch (stage) {
            case 0:
                if (!ipc.online || !profile || !ipc.systemHealth || !ipc.profiles.length) return
                if (ipc.lowpassLimit !== 300) throw new Error("invalid A2H ceiling")
                visit("mapping")
                surface = panel.currentPage.item
                while (surface && surface.objectName !== "keystone")
                    surface = surface.parent
                if (!surface || panel.pillEdge !== "top-right" || !panel.hoverPeekEnabled)
                    throw new Error("missing pill or invalid defaults")
                ipc.mode("keyboard")
                ipc.applyDesktopPreset()
                break
            case 1:
                if (!ipc.hudSeq || !page.keyboard || profile?.keyboard_preset.left !== "Wasd") return
                checkHint(page, false)
                visit("axes")
                panel.currentPage.item.patchStick({ curve: { Custom: 1.5 }, deadzone: 0.2, anti_deadzone: 0.4 })
                break
            case 2:
                if (!ipc.telemetry || profile?.left_stick.curve.Custom !== 1.5) return
                checkHint(page, false)
                if (Math.abs(page.response(0.22) - (0.2 + 0.8 * Math.pow(0.025, 1.5))) > 0.0001)
                    throw new Error("anti-deadzone ramp")
                visit("feel")
                panel.currentPage.item.patch("lightbar_mode", { CustomRgb: [20, 40, 60] })
                break
            case 3:
                if (page.rgb?.[2] !== 60 || ipc.telemetry) return
                page.tab = 1
                page.patch("touchpad", { mode: "DialScroll", dial_region: "Right" })
                break
            case 4:
                if (page.touch?.dial_region !== "Right") return
                if (page.tab !== 2) {
                    page.tab = 2
                    return
                }
                checkTab(page)
                page.patch("gyro", { mode: "FlickStick", activation: "HoldL2" })
                break
            case 5:
                if (page.gyro?.mode !== "FlickStick") return
                page.tab = 3
                page.applyEffect(page.presets[4], false)
                break
            case 6:
                if (!page.slope || page.synced) return
                checkTab(page)
                page.editRight = true
                page.applyEffect(page.presets[3], false)
                break
            case 7:
                if (!page.vibration || page.leftEffect.mode !== "slope_feedback") return
                visit("profiles")
                ipc.saveForeground()
                break
            case 8:
                if (ipc.profiles.length < 2) return
                savedId = ipc.profiles.find(p => !p.is_global).id
                ipc.selectProfile(savedId)
                break
            case 9:
                if (profile?.id !== savedId || ipc.snapshot.active_profile_id !== savedId) return
                ipc.patchProfile({ steam_app_ids: [123], process_names: ["mock-game"] }, savedId)
                break
            case 10:
                if (profile?.steam_app_ids[0] !== 123) return
                page.removeBinding("steam_app_ids", 123)
                break
            case 11:
                if (profile?.steam_app_ids.length !== 0) return
                ipc.deleteProfile(savedId)
                break
            case 12:
                if (!profile?.is_global || ipc.profiles.length !== 1) return
                visit("diagnostics")
                break
            case 13:
                if (!ipc.telemetry || ipc.debugStats?.haptic_peak_pct === undefined
                        || Math.round(page.leftDeadzone) !== 20) return
                page.mirrorTouch = true
                page.showAccel = false
                visit("settings")
                ipc.send("radial_action", { action: "open" })
                break
            case 14:
                if (!ipc.radial?.open || ipc.logsEnabled) return
                page.tab = 1
                ipc.send("radial_action", { action: "close" })
                ipc.setAppSettings({ compact_mode: true, accent_preset: "aurora", ui_scale: "comfortable" })
                break
            case 15:
                if (!ipc.appSettings.compact_mode || ipc.radial || ipc.fontDelta !== 1) return
                checkTab(page)
                if (!settled("hub", 920, 616)) throw new Error("hub size")
                console.log("hub", surface.width, surface.height, "drawer", page.width)
                page.pillSettings.hoverPeekEnabled = false
                page.pillSettings.pillEdge = "left"
                page.tab = 2
                ipc.refreshAll()
                break
            case 16:
                if (!page.health?.version) return
                page.tab = 3
                ipc.fetchDiagReport()
                break
            case 17:
                if (!ipc.logsEnabled || !ipc.opsLog.length || !ipc.diagReport || !page.entries.length || page.entries.length > 200) return
                checkLog(page)
                page.preview = true
                break
            case 18:
                panel.drawer = ""
                break
            case 19:
                if (ipc.telemetry || ipc.debugStats || ipc.logsEnabled) return
                panel.hide()
                ipc.control("mock_radial", { open: true })
                break
            case 20:
                if (!ipc.radial?.open) return
                ipc.control("mock_button", { button: "r1", down: true })
                break
            case 21:
                if (!checkRemap(ipc, 1)) return
                break
            case 22:
                if (panel.open) throw new Error("R1 repeated without a new press")
                ipc.control("mock_button", { button: "r1", down: true })
                break
            case 23:
                if (!checkRemap(ipc, 2)) return
                ipc.send("radial_action", { action: "close" })
                panel.show()
                visit("mapping")
                page.keyboard = false
                page.activeLayer = "combo"
                page.updateButton(24, { [page.hybridField]: { Key: { key: 15, modifiers: 4 } } })
                page.addChord(8, 9, { Key: { Mouse: "Left" } })
                ipc.patchProfile({ guide_method: "Disabled", touchpad: { touch_split_click: true } }, profile.id)
                break
            case 24:
                if (!page.showBit(24) || profile.guide_method !== "Disabled" || !page.chords.length
                        || page.pad.bindings[24].combo_hybrid?.Key.modifiers !== 4) return
                if (page.chords[0].target_key.Mouse !== "Left") throw new Error("chord target")
                page.removeChord(0)
                visit("feel")
                panel.currentPage.item.bindSwipe(2, { Key: { Key: { key: 57, modifiers: 0 } } })
                break
            case 25:
                if (profile.chords.length || page.touch.swipe_targets[2].Key?.Key.key !== 57) return
                page.patch("gyro", { trigger_mode: "Suppress", activation: "HoldTouchLeft" })
                page.patch("adaptive_triggers", { sync: false,
                    left: { MultiFeedback: { strengths: [1,2,3,4,5,6,7,8,7,6] } } })
                break
            case 26:
                if (page.leftEffect.mode !== "multi_feedback" || page.gyro.trigger_mode !== "Suppress") return
                page.editRight = true
                page.applyEffect(page.presets[5], false)
                break
            case 27:
                if (!page.pair.right.Bow || page.leftEffect.strengths[3] !== 4) return
                page.applyEffect(page.presets[1], false)
                break
            case 28:
                if (page.rightEffect.mode !== "feedback" || page.leftEffect.strengths[3] !== 4) return
                page.scope = "global"
                page.applyEffect(page.presets[5], true)
                break
            case 29:
                if (!ipc.globalTriggers) return
                const bytes = [0x22,68,0,46,0,0,0,0,0,0,0]
                const multi = { amplitudes: [1,2,3,4,5,6,7,8,7,6], frequency_hz: 20 }
                if (JSON.stringify(page.leftEffect.bytes) !== JSON.stringify(bytes)
                        || page.asWire({ MultiVibration: multi }).amplitudes[4] !== 5)
                    throw new Error("raw Bow or multi-vibration conversion")
                ipc.control("clear_global_triggers")
                break
            case 30:
                if (ipc.globalTriggers) return
                console.log("PASS hybrid + chord + split + swipe + gyro + Bow + opposite trigger + clear override")
                panel.hide()
                break
            case 31:
                if (!panel.tucked || !panel.surfaceVisible || !settled("rest", 14, 72)) return
                panel.pillVisibility = "hidden"
                break
            case 32:
                if (panel.surfaceVisible) return
                panel.pillVisibility = "always"
                break
            case 33:
                if (!panel.surfaceVisible || panel.tucked || !settled("rest", 58, 96)) return
                panel.pillPinned = true
                panel.peeking = true
                break
            case 34:
                if (!settled("peek", 276, 484)) return
                checkUsb(true)
                panel.pillPinned = false
                break
            case 35:
                if (!settled("rest", 58, 96)) return
                panel.toast("mode")
                break
            case 36:
                if (!settled("toast", 96, 188)) return
                panel.hide()
                panel.pillEdge = "bottom"
                break
            case 37:
                if (!settled("rest", 108, 48)) return
                panel.pillPinned = true
                panel.peeking = true
                break
            case 38:
                if (!settled("peek", 476, 304)) return
                checkUsb(false)
                panel.hide()
                panel.pillPinned = false
                ipc.control("mock_radial", { open: true })
                break
            case 39:
                if (!panel.compassLink || !settled("rest", 108, 48)) return
                ipc.control("mock_stick", { stick: "right", x: 128, y: 0 })
                break
            case 40:
                if (ipc.radial?.highlighted_sector !== "xbox360") return
                ipc.control("mock_stick", { stick: "right", x: 128, y: 128 })
                break
            case 41:
                if (panel.compassLink || !settled("toast", 320, 56)) return
                if (!panel.toastText.startsWith("Xbox 360 · ") || !panel.toastText.endsWith(" Hz"))
                    throw new Error("compass confirmation " + panel.toastText)
                break
            case 42:
                if (!settled("rest", 108, 48)) return
                ipc.send("set_mic_mute", { muted: true, target: "controller" })
                break
            case 43:
                if (!settled("toast", 320, 56) || panel.toastKind !== "mic") return
                panel.hide()
                ipc.saveForeground()
                break
            case 44:
                if (ipc.profiles.length < 2) return
                ipc.selectProfile(ipc.profiles.find(p => !p.is_global).id)
                break
            case 45:
                if (panel.toastKind !== "profile" || !settled("toast", 320, 56)) return
                console.log("PASS Keystone hub + tucked edge-lip + hidden + side and horizontal peeks/toasts + pin + compass commit + toast expiry + mic + profile")
                panel.show()
                visit("mapping")
                ipc.mode("direct")
                break
            case 46:
                if (ipc.snapshot.effective_mode !== "direct") return
                checkHint(page, true)
                visit("axes")
                break
            case 47:
                checkHint(page, true)
                visit("feel")
                break
            case 48:
                checkHint(page, true)
                page.tab = 1
                ipc.setAppSettings({ language: "en" })
                break
            case 49:
                if (!ipc.english) return
                checkHint(page, true).click()
                break
            case 50:
                if (ipc.snapshot.effective_mode !== "virtual_ds5") return
                checkHint(page, false)
                ipc.notice = ""
                findPeek().activateKeycap({ id: "led", navOnly: false })
                break
            case 51:
                if (ipc.notice) throw new Error("led off failed: " + ipc.notice)
                if (findPeek().ledOn || profile?.lightbar_mode !== "Off") return
                findPeek().activateKeycap({ id: "led", navOnly: false })
                break
            case 52:
                if (ipc.notice) throw new Error("led on failed: " + ipc.notice)
                if (!findPeek().ledOn || profile?.lightbar_mode === "Off") return
                findPeek().activateKeycap({ id: "touch", navOnly: false })
                break
            case 53:
                if (ipc.notice) throw new Error("touch off failed: " + ipc.notice)
                if (findPeek().touchOn || profile?.touchpad?.mode !== "Native") return
                findPeek().activateKeycap({ id: "touch", navOnly: false })
                break
            case 54:
                if (ipc.notice) throw new Error("touch on failed: " + ipc.notice)
                if (!findPeek().touchOn || profile?.touchpad?.mode === "Native") return
                findPeek().activateKeycap({ id: "gyro", navOnly: false })
                break
            case 55:
                if (ipc.notice) throw new Error("gyro off failed: " + ipc.notice)
                if (findPeek().gyroOn || profile?.gyro?.mode !== "Off") return
                findPeek().activateKeycap({ id: "gyro", navOnly: false })
                break
            case 56:
                if (ipc.notice) throw new Error("gyro on failed: " + ipc.notice)
                if (!findPeek().gyroOn || profile?.gyro?.mode === "Off") return
                findPeek().activateKeycap({ id: "trig", navOnly: false })
                break
            case 57:
                if (ipc.notice) throw new Error("trig off failed: " + ipc.notice)
                if (findPeek().triggersOn) return
                findPeek().activateKeycap({ id: "trig", navOnly: false })
                break
            case 58:
                if (ipc.notice) throw new Error("trig on failed: " + ipc.notice)
                if (!findPeek().triggersOn) return
                console.log("PASS Direct hints + tab geometry + Switch to DS5 + KeystonePeek keycap round-trips (led/touch/gyro/trig)")
                console.log("PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + repeated R1 remap")
                Qt.quit()
            }
            stage++
        }
    }
    Timer {
        running: true
        interval: 16000
        onTriggered: { console.error("timeout", runner.stage, panel.drawer, panel.service.notice); Qt.quit() }
    }
}
""")
    env = dict(os.environ, HOME=tmp, XDG_RUNTIME_DIR=tmp, XDG_CONFIG_HOME=tmp,
               XDG_CACHE_HOME=tmp, XDG_DATA_HOME=tmp, XDG_STATE_HOME=tmp,
               WAYLAND_DISPLAY=str(display), QT_QPA_PLATFORM="wayland",
               QT_QPA_PLATFORMTHEME="generic", QML_DISABLE_DISK_CACHE="1")
    daemon = subprocess.Popen([binary, "--mock", "--socket", path / "dualflux.sock"], cwd=tmp, env=env)
    try:
        result = subprocess.run(["qs", "--no-color", "-p", tmp], cwd=tmp, env=env, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=21)
        print(result.stdout)
        result.check_returncode()
        assert daemon.poll() is None and "PASS full Panel.qml" in result.stdout
        prefs = (path / "dualflux-pill.ini").read_text()
        assert "pillEdge=bottom" in prefs and "hoverPeekEnabled=false" in prefs
        print("PASS local pill settings")
        assert not re.search(r"ERROR:|unavailable|Invalid property|ReferenceError|TypeError|\b(?:WARN|ERROR)[: ]", result.stdout)
    except subprocess.TimeoutExpired as error:
        print((error.stdout or b"").decode(errors="replace"))
        raise
    finally:
        daemon.terminate()
        daemon.wait(timeout=5)
PY
fi
