#!/usr/bin/env python3
"""Static v1 checks; --mock [PATH] also exercises the real QML Socket against dualfusiond."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
IPC = (ROOT.parents[1] / "crates/dualfusion-ipc/src/lib.rs").read_text()


def variants(enum):
    body = IPC.split(f"pub enum {enum} {{", 1)[1].split("\n}", 1)[0]
    return {re.sub(r"(?<!^)([A-Z])", r"_\1", v).lower()
            for v in re.findall(r"^    ([A-Z]\w*)", body, re.M)}


def static_check():
    service = (ROOT / "DualFusionService.qml").read_text()
    qml = "\n".join(p.read_text() for directory in (ROOT, ROOT / "components")
                    for p in directory.glob("*.qml"))
    modes = (ROOT / "components/Modes.js").read_text()
    assert set(re.findall(r'key: "(\w+)"', modes)) == variants("OutputMode")
    operations = set(re.findall(r'\bsend\("(\w+)"', qml))
    daemon = (ROOT.parents[1] / "crates/dualfusion-daemon/src/control.rs").read_text()
    assert "SpeakerTest" in daemon and 'send("speaker_test", { duration_ms: 600 })' in service
    assert "AudioRoute" in daemon and 'send("audio_route", { headset: useHeadset })' in service
    operations.discard("speaker_test")
    operations.discard("audio_route")
    assert operations <= variants("IpcRequest"), operations - variants("IpcRequest")
    assert {"get_state", "subscribe", "set_mode", "set_paused", "set_hide_physical",
            "set_mic_mute", "set_rumble", "set_audio_to_haptics", "set_speaker_volume",
            "set_triggers", "trigger_test", "profile_save_for_foreground"} <= operations
    for topic in ("state", "radial", "telemetry", "bt_debug"):
        assert topic in variants("Topic") and f'case "{topic}":' in service
    for kind in ("haptics_left", "haptics_right", "haptics_both", "triggers"):
        assert kind in variants("TestKind") and f'"{kind}"' in qml
    assert 'Quickshell.env("XDG_RUNTIME_DIR") + "/dualfusion.sock"' in service
    assert 'JSON.stringify(request) + "\\n"' in service and "SplitParser" in service
    print(f"PASS v1: {len(operations)} operations + speaker_test, modes, topics, test kinds, NDJSON framing", flush=True)


# Test-only observer. The plugin itself never polls for state.
HARNESS = """
import QtQuick
import Quickshell
ShellRoot {
    DualFusionService { id: ipc }
    DualFusionService { id: peer }
    Timer {
        interval: 20
        running: true
        repeat: true
        property int stage: 0
        onTriggered: {
            if (stage === 0 && ipc.present && ipc.snapshot.polling.hz > 0) {
                console.log("state", ipc.snapshot.model, ipc.snapshot.polling.hz)
                ipc.diagnostics = true
                ipc.mode("xbox360")
                ipc.audio({gain: 1.35, enabled: true})
                ipc.send("set_rumble", {percent: 73})
                ipc.send("set_speaker_volume", {percent: 42})
                ipc.send("set_mic_mute", {muted: true, target: "controller"})
                ipc.test("speaker")
                ipc.test("haptics_both")
                stage++
            } else if (stage === 1 && ipc.snapshot?.effective_mode === "xbox360"
                       && ipc.snapshot.muted && ipc.snapshot.audio_to_haptics.enabled
                       && Math.abs(ipc.snapshot.audio_to_haptics.gain - 1.35) < 0.01
                       && ipc.rumble === 73 && ipc.speaker === 42 && ipc.notice === "扬声器测试已发送"
                       && ipc.telemetry?.touch?.length === 2 && ipc.debugStats?.packets_31 !== undefined) {
                console.log("mode + mute + audio + rumble + speaker; telemetry + bt_debug", ipc.telemetry.lx, ipc.debugStats.packets_31)
                ipc.send("radial_action", {action: "open"})
                stage++
            } else if (stage === 2 && ipc.radial?.open && ipc.radial.anchor) {
                console.log("radial open", ipc.radial.anchor)
                ipc.send("radial_action", {action: "close"})
                stage++
            } else if (stage === 3 && ipc.online && ipc.radial === null) {
                ipc.diagnostics = false
                if (ipc.telemetry === null && ipc.debugStats === null) {
                    console.log("PASS radial close + diagnostics teardown")
                    ipc.setMuteTarget("default_system_mic")
                    ipc.setUsbPolling(true)
                    stage++
                }
            } else if (stage === 4 && !ipc.pollingBusy && ipc.pollInfo.active_module_jspoll === 1
                       && ipc.snapshot.mute_target === "default_system_mic" && !ipc.snapshot.muted) {
                ipc.setUsbPolling(false)
                stage++
            } else if (stage === 5 && !ipc.pollingBusy && ipc.pollInfo.active_module_jspoll === 0
                       && peer.online) {
                peer.patchProfile({name: "Edited externally", speaker_volume: -1, edge_persona: true,
                                   xbox_impulse_triggers: false, xbox_impulse_strength: 37}, "global")
                peer.setAppSettings({language: "en", slider_target: "speaker_vol"})
                stage++
            } else if (stage === 6 && ipc.editingProfile?.name === "Edited externally"
                       && ipc.snapshot.edge_persona && ipc.snapshot.isolation_degraded === false
                       && ipc.editingProfile.xbox_impulse_triggers === false && ipc.editingProfile.xbox_impulse_strength === 37
                       && ipc.speaker === -1 && ipc.t("中", "EN") === "EN") {
                ipc.send("radial_action", {action: "open"})
                stage++
            } else if (stage === 7 && ipc.mirroredSpeaker >= 0) {
                if (ipc.speaker !== -1) throw new Error("radial overwrote follow volume")
                console.log("PASS mic rebind + mock USB on/off + external edits + language + follow volume")
                // Mock toggles finish synchronously. Simulate pending and let the real retry clear it.
                ipc.updatePoll(Object.assign({}, ipc.pollInfo, {pending: true}))
                stage++
            } else if (stage === 8 && !ipc.pollingBusy) {
                ipc.updatePoll(Object.assign({}, ipc.pollInfo, {toggle_error: "test failure"}))
                if (ipc.notice !== "test failure") throw new Error("missing toggle error")
                console.log("PASS pending retry + failure notice")
                Qt.quit()
            }
        }
    }
    Timer {
        interval: 6000
        running: true
        onTriggered: {
            console.error("timed out", ipc.notice, JSON.stringify(ipc.snapshot))
            Qt.quit()
        }
    }
}
"""


def mock_check(binary):
    with tempfile.TemporaryDirectory(prefix=".check-", dir=ROOT) as tmp:
        path = Path(tmp)
        shutil.copy(ROOT / "DualFusionService.qml", path)
        (path / "shell.qml").write_text(HARNESS)
        env = dict(os.environ, HOME=tmp, XDG_RUNTIME_DIR=tmp, XDG_CONFIG_HOME=tmp,
                   XDG_STATE_HOME=tmp, XDG_CACHE_HOME=tmp, XDG_DATA_HOME=tmp,
                   QT_QPA_PLATFORM="offscreen", QT_QPA_PLATFORMTHEME="generic", QML_DISABLE_DISK_CACHE="1")
        env.pop("WAYLAND_DISPLAY", None)
        daemon = subprocess.Popen([binary, "--mock", "--socket", path / "dualfusion.sock"],
                                  cwd=tmp, env=env)
        try:
            result = subprocess.run(["qs", "--no-color", "-p", tmp], env=env, cwd=tmp,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    text=True, timeout=10)
            print(result.stdout)
            result.check_returncode()
            assert daemon.poll() is None and "PASS radial close" in result.stdout
            assert "PASS mic rebind" in result.stdout and "PASS pending retry" in result.stdout
            assert not re.search(r"\b(?:WARN|ERROR)[: ]", result.stdout)
        finally:
            daemon.terminate()
            daemon.wait(timeout=5)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mock", type=Path, nargs="?", const=ROOT.parents[1] / "target/debug/dualfusiond",
                        metavar="PATH", help="path to dualfusiond (default: target/debug/dualfusiond)")
    args = parser.parse_args()
    static_check()
    if args.mock:
        mock_check(args.mock.resolve(strict=True))
