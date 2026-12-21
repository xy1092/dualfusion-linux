pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root

    property bool diagnostics: false
    readonly property bool online: socket.connected && snapshot !== null
    readonly property bool present: online && snapshot.model !== "none"
    property var snapshot: null
    property var radial: null
    property var telemetry: null
    property var debugStats: null
    property string notice: ""
    property int serial: 0
    property var pending: ({})
    // Only get_state carries T03's optional levels; streamed v1 snapshots omit them.
    property int rumble: -1
    property int speaker: -1
    property bool headset: false
    signal pulse()

    function notify(message: string): void {
        notice = message
        dismiss.restart()
    }

    function send(op: string, args: var): void {
        if (!socket.connected)
            return
        const request = Object.assign({ id: ++serial, op: op }, args)
        pending[request.id] = request
        socket.write(JSON.stringify(request) + "\n")
        socket.flush()
    }

    function subscribe(): void {
        const topics = ["state", "radial"]
        if (diagnostics)
            topics.push("telemetry", "bt_debug")
        send("subscribe", { topics: topics, telemetry_hz: 60 })
    }

    function mode(value: string): void {
        send("set_mode", { mode: value, transport: "auto" })
    }

    function modeFor(value: string, transport: string): void {
        send("set_mode", { mode: value, transport: transport })
    }

    function setAudioRoute(useHeadset: bool): void {
        send("audio_route", { headset: useHeadset })
    }

    function audio(changes: var): void {
        if (online)
            send("set_audio_to_haptics", Object.assign({}, snapshot.audio_to_haptics, changes))
    }

    function saveForeground(): void {
        const app = snapshot?.foreground
        if (app)
            send("profile_save_for_foreground", { name: app.title || app.app_id })
    }

    function test(kind: string): void {
        if (kind === "speaker") {
            // T03 extension, not a v1 trigger_test kind.
            send("speaker_test", { duration_ms: 600 })
        } else {
            send("trigger_test", { kind: kind, duration_ms: 600 })
        }
    }

    function receive(line: string): void {
        let msg
        try {
            msg = JSON.parse(line)
        } catch (err) {
            notify("无法解析守护进程消息")
            return
        }
        if (!msg || typeof msg !== "object")
            return
        if (msg.status) {
            const request = pending[msg.id]
            delete pending[msg.id]
            if (msg.status === "error") {
                notify(msg.code + " · " + msg.message)
                return
            }
            if (msg.status === "ok" && request) {
                switch (request.op) {
                case "set_rumble": rumble = request.percent; break
                case "set_speaker_volume": speaker = request.percent; break
                case "profile_save_for_foreground": notify("已保存 · " + request.name); break
                case "trigger_test": pulse(); break
                case "speaker_test": notify("扬声器测试已发送"); break
                case "audio_route":
                    headset = !!request.headset
                    notify(headset ? "蓝牙音频已切至 3.5mm 耳机" : "蓝牙音频已切至手柄扬声器")
                    break
                case "set_mode":
                case "set_paused":
                case "set_hide_physical":
                case "set_mic_mute":
                case "set_audio_to_haptics":
                    // Refresh on acknowledgement instead of waiting for the next state tick.
                    send("get_state", {})
                    break
                case "set_triggers": notify("扳机预设已应用"); break
                }
            }
        }
        const data = msg.data
        if (!data || typeof data !== "object")
            return
        switch (msg.topic ?? msg.status) {
        case "state":
            if (!data.polling || !data.audio_to_haptics || !data.effective_mode)
                return
            if (snapshot && snapshot.active_profile_id !== data.active_profile_id) {
                rumble = -1
                speaker = -1
                if (msg.topic === "state")
                    send("get_state", {})
            }
            rumble = data.rumble_percent ?? rumble
            speaker = data.speaker_volume ?? speaker
            snapshot = data
            break
        case "radial":
            radial = data.open === true ? data : null
            if (radial?.slider_target === "rumble")
                rumble = Math.round(data.slider_value)
            if (radial?.slider_target === "speaker_vol")
                speaker = Math.round(data.slider_value)
            break
        case "telemetry":
            if (diagnostics)
                telemetry = data
            break
        case "bt_debug":
            if (diagnostics)
                debugStats = data
            break
        }
    }

    onDiagnosticsChanged: {
        if (!diagnostics) {
            telemetry = null
            debugStats = null
        }
        subscribe()
    }

    Component.onCompleted: socket.connected = true

    Socket {
        id: socket
        path: Quickshell.env("XDG_RUNTIME_DIR") + "/dualfusion.sock"
        parser: SplitParser {
            splitMarker: "\n"
            onRead: data => root.receive(data)
        }
        onError: {
            if (!retry.running)
                retry.start()
        }
        onConnectionStateChanged: {
            if (connected) {
                retry.stop()
                retry.interval = 250
                root.subscribe()
                root.send("get_state", {})
            } else {
                root.snapshot = null
                root.rumble = -1
                root.speaker = -1
                root.radial = null
                root.telemetry = null
                root.debugStats = null
                root.pending = ({})
                retry.start()
            }
        }
    }

    Timer {
        id: retry
        interval: 250
        onTriggered: {
            interval = Math.min(8000, interval * 2)
            if (!socket.connected)
                socket.connected = true
        }
    }

    Timer {
        id: dismiss
        interval: 4000
        onTriggered: root.notice = ""
    }
}
