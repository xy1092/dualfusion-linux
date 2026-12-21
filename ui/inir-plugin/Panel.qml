pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs
import "components"
import "components/Modes.js" as Modes

Scope {
    id: root
    property bool open: false
    property bool alive: false
    property var screen: null
    property string drawer: ""
    readonly property alias service: ipc

    function show(): void { open = true }
    function hide(): void { open = false }
    function toggle(): void { open = !open }
    function toggleDrawer(name: string): void {
        drawer = drawer === name ? "" : name
    }
    onOpenChanged: {
        alive = open
        if (!open)
            drawer = ""
    }

    DualFusionService {
        id: ipc
        diagnostics: root.open && root.drawer === "diagnostics"
    }

    // The game overlay lives independently of the interactive flyout.
    RadialOverlay {
        screen: root.screen ?? GlobalStates.focusedScreen
        service: ipc
    }

    PanelWindow {
        id: flyout
        readonly property var stateData: ipc.snapshot
        readonly property var polling: stateData?.polling
        readonly property var pollInfo: stateData?.poll_info
        readonly property var app: stateData?.foreground
        readonly property var audio: stateData?.audio_to_haptics
        readonly property bool usb1000Ready: (pollInfo?.module_jspoll === 1) || (pollInfo?.["usbhid.jspoll"] === 1)
        readonly property string pollBadgeText: {
            if (!ipc.online)
                return "重连中"
            if (ipc.present) {
                const base = Modes.transport(stateData.transport) + " · " + polling.hz + " Hz"
                return stateData.transport === "usb" ? base + " ⚡" : base
            }
            return usb1000Ready ? "USB 1000Hz ⚡ · 待连接" : "等待手柄 · 1000Hz 需重启"
        }
        screen: root.screen ?? GlobalStates.focusedScreen
        visible: root.open
        color: "transparent"
        implicitWidth: 478
        implicitHeight: content.implicitHeight + 48
        anchors.top: true
        anchors.right: true
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand
        WlrLayershell.namespace: "inir:dualfusion-panel"
        exclusionMode: ExclusionMode.Ignore

        Rectangle {
            anchors.fill: parent
            anchors.topMargin: 12
            anchors.rightMargin: 12
            anchors.leftMargin: 6
            anchors.bottomMargin: 6
            radius: 32
            border.color: "#405E789C"
            gradient: Gradient {
                GradientStop { position: 0; color: "#F3223048" }
                GradientStop { position: 1; color: "#F20D1626" }
            }
            focus: true
            Keys.onEscapePressed: root.hide()

            ColumnLayout {
                id: content
                anchors.centerIn: parent
                width: 426
                spacing: 10

                RowLayout {
                    Text {
                        text: "DualFusion"
                        color: "#F8FAFC"
                        font.pixelSize: 19
                        font.bold: true
                        Layout.fillWidth: true
                    }
                    Pill {
                        active: ipc.present || flyout.usb1000Ready
                        accent: flyout.usb1000Ready ? "#38BDF8" : "#60A5FA"
                        text: flyout.pollBadgeText
                        hint: ipc.present && flyout.polling
                              ? "p50  " + flyout.polling.p50_us + " μs   ·   p99  " + flyout.polling.p99_us + " μs"
                              : (flyout.pollInfo?.guidance ?? "点击查看 USB 1000Hz 超频与回报率诊断")
                        onClicked: root.toggleDrawer("diagnostics")
                    }
                    Pill {
                        text: "设置"
                        active: root.drawer === "settings"
                        onClicked: root.toggleDrawer("settings")
                    }
                    Pill { text: "×"; hint: "关闭"; onClicked: root.hide() }
                }

                DualOrb {
                    Layout.fillWidth: true
                    service: ipc
                    onInspect: root.toggleDrawer("diagnostics")
                }

                Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#23DBEAFE" }

                ColumnLayout {
                    Layout.fillWidth: true
                    visible: root.drawer === ""
                    enabled: ipc.online
                    spacing: 6
                    Level {
                        Layout.fillWidth: true
                        label: "震动强度"
                        current: ipc.rumble
                        onCommit: amount => ipc.send("set_rumble", { percent: amount })
                    }
                    Level {
                        Layout.fillWidth: true
                        label: "音频触觉增益"
                        current: flyout.audio?.gain ?? 0
                        maximum: 4
                        step: 0.05
                        unit: "×"
                        onCommit: amount => ipc.audio({ gain: amount })
                    }
                    RowLayout {
                        Pill {
                            Layout.fillWidth: true
                            text: "音频转触觉"
                            active: flyout.audio?.enabled ?? false
                            onClicked: ipc.audio({ enabled: !active })
                        }
                        Pill {
                            Layout.fillWidth: true
                            text: "隐藏物理手柄"
                            active: flyout.stateData?.hide_physical ?? false
                            onClicked: ipc.send("set_hide_physical", { enabled: !active })
                        }
                        Pill {
                            Layout.fillWidth: true
                            active: flyout.stateData?.muted ?? false
                            accent: "#FB923C"
                            text: active ? "● 已静音" : "○ 麦克风"
                            onClicked: ipc.send("set_mic_mute", { muted: !active, target: flyout.stateData.mute_target })
                        }
                    }
                    RowLayout {
                        Text {
                            Layout.fillWidth: true
                            text: flyout.app ? ({ niri: "Niri", steam: "Steam", proc: "Proc" })[flyout.app.source]
                                               + " · " + flyout.app.app_id : "无前台应用"
                            color: "#94A3B8"
                            font.pixelSize: 13
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                        }
                        Pill {
                            text: "保存前台配置"
                            enabled: !!flyout.app
                            onClicked: ipc.saveForeground()
                        }
                    }
                }

                DiagnosticsDrawer {
                    Layout.fillWidth: true
                    visible: ipc.diagnostics
                    service: ipc
                    deadzone: settings.deadzone
                    mirrorTouch: settings.mirrorTouch
                    showAccel: settings.showAccel
                }
                SettingsDrawer {
                    id: settings
                    Layout.fillWidth: true
                    visible: root.drawer === "settings"
                    service: ipc
                    onInspect: root.drawer = "diagnostics"
                }
                Text {
                    Layout.fillWidth: true
                    text: ipc.notice || flyout.stateData?.health_warnings?.join(" · ") || ""
                    visible: text !== ""
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.pixelSize: 12
                    color: "#FDBA74"
                }
            }
        }
    }

    IpcHandler {
        target: "dualfusion"
        function toggle(): void { root.toggle() }
        function open(): void { root.show() }
        function close(): void { root.hide() }
    }
}
