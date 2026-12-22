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
    property var appSettings: ({
        auto_switch: true, hud_enabled: true, hud_anchor: "bottom_center",
        radial_anchor: "center", radial_trigger: "MuteHold", slider_target: "rumble",
        allow_bt_mic: true, bt_audio_headset: false, compact_mode: false,
        surface_style: "solid", accent_preset: "champagne", ui_scale: "standard", language: "zh_cn"
    })
    property var profiles: []
    property var editingProfile: null
    property var pollInfo: null
    property var systemHealth: null
    property var opsLog: []
    property var logBatch: []
    // The daemon doesn't include global trigger overrides in profile_get.
    property var globalTriggers: null
    property int lowpassLimit: 400
    property int copyRequest: -1
    property string diagReport: ""
    property bool logsEnabled: false
    property bool axesActive: false
    property string hudTitle: ""
    property string hudDetail: ""
    property color hudAccent: "#DDB898"
    property int hudSeq: 0
    readonly property color accentColor: ({
        champagne: "#DDB898", aurora: "#4CE0C6", cobalt: "#4285F4",
        orchid: "#A855F7", emerald: "#22C55E"
    })[appSettings.accent_preset] ?? "#DDB898"
    readonly property color surfaceColor: ({
        solid: "#F51E2025", frosted: "#DC1E2025", ultra: "#B81E2025"
    })[appSettings.surface_style] ?? "#F51E2025"
    readonly property int fontDelta: appSettings.ui_scale === "comfortable" ? 1
                                     : appSettings.ui_scale === "compact" ? -1 : 0
    signal diagReportReady(string report)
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
        if (diagnostics || axesActive)
            topics.push("telemetry")
        if (diagnostics)
            topics.push("bt_debug")
        if (logsEnabled)
            topics.push("ops_log")
        send("subscribe", { topics: topics, telemetry_hz: 60 })
    }

    // T11 daemon control extensions are separate from the frozen v1 request enum.
    function control(op: string, payload: var): void {
        send(op, payload ?? {})
    }

    function refreshAll(): void {
        control("get_app_settings")
        control("profile_list")
        control("profile_get")
        control("poll_info")
        control("get_system_health")
        if (logsEnabled)
            refreshOpsLog()
    }

    function setAppSettings(patch: var): void { control("set_app_settings", { patch: patch }) }
    function resetAppSettings(): void { control("reset_app_settings") }
    function patchProfile(patch: var, profileId: var): void {
        control("profile_patch", profileId ? { profile_id: profileId, patch: patch } : { patch: patch })
    }
    function selectProfile(profileId: string): void { control("profile_select", { profile_id: profileId }) }
    function deleteProfile(profileId: string): void { control("profile_delete", { profile_id: profileId }) }
    function applyDesktopPreset(): void { control("profile_apply_desktop_preset") }
    function clearKeyboardPreset(): void { control("profile_clear_keyboard_preset") }
    function resetProfile(): void { control("profile_reset") }
    function calibrateGyro(reset: bool): void { control("calibrate_gyro", { reset: !!reset }) }
    function refreshOpsLog(): void { control("get_ops_log", { limit: 120 }) }
    function clearOpsLog(): void { control("clear_ops_log") }
    function fetchDiagReport(): void { control("get_diagnostics_report") }

    function copyDiagReport(): void {
        if (!online || clipboard.running)
            return
        fetchDiagReport()
        copyRequest = serial
    }

    // Keep report data out of the command line and confirm the process exit.
    Process {
        id: clipboard
        command: ["sh", "-c", "exec wl-copy"]
        onStarted: {
            write(root.diagReport)
            stdinEnabled = false
        }
        onExited: code => root.notify(code === 0 ? "诊断报告已复制到剪贴板" : "复制失败，请检查 wl-copy")
    }

    function announce(next: var): void {
        const changes = []
        if (snapshot.effective_mode !== next.effective_mode) {
            const names = { direct: "原生直连", keyboard: "键盘鼠标", xbox360: "Xbox 360",
                            ds4: "DualShock 4", virtual_ds5: "虚拟 DS5" }
            changes.push(names[next.effective_mode] ?? next.effective_mode)
        }
        if (snapshot.paused !== next.paused)
            changes.push(next.paused ? "输出已暂停" : "输出已恢复")
        if (snapshot.muted !== next.muted)
            changes.push(next.muted ? "麦克风已静音" : "麦克风已开启")
        if (snapshot.active_profile_id !== next.active_profile_id)
            changes.push("方案已切换")
        if (!changes.length)
            return
        hudTitle = changes.join(" · ")
        hudDetail = next.active_profile_id === "global" ? "全局默认" : next.active_profile_id
        hudAccent = accentColor
        ++hudSeq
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
                // Older daemons validate A2H low-pass against a 300 Hz ceiling.
                if (request?.op === "set_audio_to_haptics" && request.lowpass_hz > 300
                        && msg.message === "invalid audio parameters") {
                    lowpassLimit = 300
                    notify("守护进程仅支持最高 300 Hz，已保留原低通频率")
                    return
                }
                notify(msg.code + " · " + msg.message)
                return
            }
            if (msg.status === "ok" && request) {
                switch (request.op) {
                case "set_rumble": rumble = request.percent; break
                case "set_speaker_volume": speaker = request.percent; break
                case "get_app_settings":
                case "set_app_settings":
                case "reset_app_settings":
                    appSettings = msg.data
                    headset = !!appSettings.bt_audio_headset
                    break
                case "profile_list": profiles = msg.data; break
                case "profile_get":
                case "profile_select":
                case "profile_apply_desktop_preset":
                case "profile_clear_keyboard_preset":
                case "profile_reset":
                case "profile_patch":
                    editingProfile = msg.data
                    if (request.op === "profile_reset" || request.patch?.button_map?.bindings
                            || request.patch?.keyboard_preset?.bindings || (request.patch &&
                            ["name", "process_names", "niri_app_ids", "steam_app_ids", "foreground_only",
                             "wired_mode", "bt_mode", "rumble_percent", "speaker_volume"]
                                .some(key => key in request.patch)))
                        control("profile_list")
                    if (request.op === "profile_reset" || request.patch?.rumble_percent !== undefined
                            || request.patch?.speaker_volume !== undefined)
                        send("get_state", {})
                    break
                case "profile_save_for_foreground":
                    notify("已保存 · " + request.name)
                    control("profile_list")
                    break
                case "profile_delete":
                    control("profile_list")
                    control("profile_get")
                    break
                case "calibrate_gyro":
                    control("profile_get")
                    notify(request.reset ? "已重置陀螺仪" : "陀螺仪校准完成")
                    break
                case "poll_info": pollInfo = msg.data; break
                case "get_system_health": systemHealth = msg.data; break
                case "get_ops_log":
                case "clear_ops_log":
                    logBatch = []
                    opsLog = msg.data.slice(-200)
                    break
                case "get_diagnostics_report":
                    diagReport = msg.data.report
                    diagReportReady(diagReport)
                    if (msg.id === copyRequest) {
                        copyRequest = -1
                        clipboard.stdinEnabled = true
                        clipboard.running = true
                    }
                    break
                case "trigger_test": pulse(); break
                case "speaker_test": notify("扬声器测试已发送"); break
                case "audio_route":
                    headset = !!request.headset
                    if (headset !== appSettings.bt_audio_headset)
                        setAppSettings({ bt_audio_headset: headset })
                    notify(headset ? "蓝牙音频已切至 3.5mm 耳机" : "蓝牙音频已切至手柄扬声器")
                    break
                case "set_mode":
                    control("profile_list")
                    control("profile_get")
                    send("get_state", {})
                    break
                case "set_paused":
                case "set_hide_physical":
                case "set_mic_mute":
                case "set_audio_to_haptics":
                    // Refresh on acknowledgement instead of waiting for the next state tick.
                    send("get_state", {})
                    break
                case "set_triggers":
                    if (request.scope === "global")
                        globalTriggers = { left: request.left, right: request.right, sync: request.sync }
                    else
                        control("profile_get")
                    notify("扳机预设已应用")
                    break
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
            if (snapshot)
                announce(data)
            if (snapshot && snapshot.active_profile_id !== data.active_profile_id) {
                editingProfile = null
                refreshAll()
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
        case "ops_log":
            if (logsEnabled) {
                if (logBatch.length >= 200)
                    logBatch.shift()
                logBatch.push(data)
            }
            break
        case "telemetry":
            if (diagnostics || axesActive)
                telemetry = data
            break
        case "bt_debug":
            if (diagnostics)
                debugStats = data
            break
        }
    }

    function updateStreams(): void {
        if (!diagnostics && !axesActive)
            telemetry = null
        if (!diagnostics)
            debugStats = null
        subscribe()
    }
    onDiagnosticsChanged: updateStreams()
    onAxesActiveChanged: updateStreams()
    onLogsEnabledChanged: {
        subscribe()
        if (logsEnabled)
            refreshOpsLog()
        else
            logBatch = []
    }

    // Raw operations can arrive at HID rate; publish a bounded batch to QML.
    Timer {
        interval: 80
        repeat: true
        running: root.logsEnabled
        onTriggered: {
            if (root.logBatch.length) {
                root.opsLog = root.opsLog.concat(root.logBatch).slice(-200)
                root.logBatch = []
            }
        }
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
                root.refreshAll()
            } else {
                root.snapshot = null
                root.editingProfile = null
                root.profiles = []
                root.systemHealth = null
                root.pollInfo = null
                root.opsLog = []
                root.logBatch = []
                root.globalTriggers = null
                root.lowpassLimit = 400
                root.diagReport = ""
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
