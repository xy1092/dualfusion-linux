#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
python3 -m json.tool plugin.json >/dev/null
python3 - <<'PY'
import json
from pathlib import Path
manifest = json.loads(Path("plugin.json").read_text())
assert (manifest["id"], manifest["kind"], manifest["provides"]) == ("dualfusion", "component", "modules/dualfusion")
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

binary = Path("../../target/debug/dualfusiond").resolve(strict=True)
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
ShellRoot {
    Panel { id: panel; open: true }
    Timer {
        interval: 100
        repeat: true
        running: true
        property int stage: 0
        property string savedId: ""
        function visit(name) {
            panel.drawer = name
            if (!panel.currentPage?.item?.visible)
                throw new Error("missing drawer " + name)
            console.log("drawer", name)
        }
        function checkTab(page) {
            // Run after a layout pass, not in the same tick that selected the tab.
            const bottom = Math.max(...Array.from(page.children).filter(c => c.visible).map(c => c.y + c.height))
            let viewport = page.parent
            while (viewport && !(viewport instanceof Flickable))
                viewport = viewport.parent
            if (!viewport || bottom <= 0 || Math.abs(bottom - page.implicitHeight) > 1
                    || Math.abs(viewport.contentHeight - bottom) > 1 || !viewport.atYBeginning)
                throw new Error("invalid tab geometry " + panel.drawer + ":" + page.tab)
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
        function checkRemap(ipc) {
            const warning = "Quick remap requested"
            function update(warnings) {
                ipc.receive(JSON.stringify({ topic: "state",
                    data: Object.assign({}, ipc.snapshot, { health_warnings: warnings }) }))
            }
            panel.hide()
            update([warning, "test warning"])
            if (!panel.open || panel.drawer !== "mapping" || panel.warningText !== "test warning")
                throw new Error("R1 did not open mapping or leaked into warnings")
            panel.hide()
            update([warning])
            if (panel.open || panel.warningText)
                throw new Error("R1 repeated while held")
            update([])
            update([warning])
            if (!panel.open || panel.drawer !== "mapping")
                throw new Error("R1 did not re-arm")
            update([])
        }
        onTriggered: {
            const ipc = panel.service
            const page = panel.currentPage?.item
            const profile = ipc.editingProfile
            if (page && (!(page.width > 0) || page.width > 386))
                throw new Error("drawer width " + panel.drawer + ": " + page.width)
            switch (stage) {
            case 0:
                if (!ipc.online || !profile || !ipc.systemHealth || !ipc.profiles.length) return
                if (ipc.lowpassLimit !== 300) throw new Error("invalid A2H ceiling")
                visit("mapping")
                ipc.mode("keyboard")
                ipc.applyDesktopPreset()
                break
            case 1:
                if (!ipc.hudSeq || !page.keyboard || profile?.keyboard_preset.left !== "Wasd") return
                visit("axes")
                ipc.patchProfile({ left_stick: { curve: { Custom: 1.5 }, deadzone: 0.2 } })
                break
            case 2:
                if (!ipc.telemetry || profile?.left_stick.curve.Custom !== 1.5) return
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
                if (!ipc.radial?.open || !ipc.logsEnabled || !ipc.opsLog.length) return
                page.tab = 1
                ipc.send("radial_action", { action: "close" })
                ipc.setAppSettings({ compact_mode: true, accent_preset: "aurora", ui_scale: "comfortable" })
                break
            case 15:
                if (!ipc.appSettings.compact_mode || ipc.radial || ipc.fontDelta !== 1) return
                checkTab(page)
                page.tab = 2
                ipc.refreshAll()
                break
            case 16:
                if (!page.health?.version) return
                page.tab = 3
                ipc.fetchDiagReport()
                break
            case 17:
                if (!ipc.diagReport || !page.entries.length || page.entries.length > 200) return
                checkLog(page)
                page.preview = true
                break
            case 18:
                panel.drawer = ""
                break
            case 19:
                if (ipc.telemetry || ipc.debugStats || ipc.logsEnabled) return
                checkRemap(ipc)
                console.log("PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + R1 remap")
                Qt.quit()
            }
            stage++
        }
    }
    Timer {
        running: true
        interval: 8000
        onTriggered: { console.error("timeout", panel.drawer, panel.service.notice); Qt.quit() }
    }
}
""")
    env = dict(os.environ, HOME=tmp, XDG_RUNTIME_DIR=tmp, XDG_CONFIG_HOME=tmp,
               XDG_CACHE_HOME=tmp, XDG_DATA_HOME=tmp, XDG_STATE_HOME=tmp,
               WAYLAND_DISPLAY=str(display), QT_QPA_PLATFORM="wayland", QML_DISABLE_DISK_CACHE="1")
    daemon = subprocess.Popen([binary, "--mock", "--socket", path / "dualfusion.sock"], cwd=tmp, env=env)
    try:
        result = subprocess.run(["qs", "--no-color", "-p", tmp], cwd=tmp, env=env, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=12)
        print(result.stdout)
        result.check_returncode()
        assert daemon.poll() is None and "PASS full Panel.qml" in result.stdout
        assert not re.search(r"ERROR:|unavailable|Invalid property|ReferenceError|TypeError|(?:WARN|ERROR) qml:", result.stdout)
    finally:
        daemon.terminate()
        daemon.wait(timeout=5)
PY
fi
