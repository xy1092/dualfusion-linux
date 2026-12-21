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

    // Non-focusable in-game radial wheel lives independently of the flyout.
    RadialOverlay {
        screen: root.screen ?? GlobalStates.focusedScreen
        service: ipc
    }

    component IconBtn: Rectangle {
        id: btn
        required property string glyph
        property string hint: ""
        property bool active: false
        property color accent: "#DDB898"
        signal triggered()
        width: 30
        height: 30
        radius: 9
        color: active ? Qt.alpha(accent, 0.22) : ma.containsMouse ? "#2F323B" : "transparent"
        border.width: active ? 1 : 0
        border.color: Qt.alpha(accent, 0.5)
        Text {
            anchors.centerIn: parent
            text: btn.glyph
            color: btn.active ? btn.accent : ma.containsMouse ? "#F8FAFC" : "#B0B6C3"
            font.pixelSize: 14
            font.bold: true
        }
        MouseArea {
            id: ma
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: btn.triggered()
        }
    }

    component ToggleSwitch: Rectangle {
        id: sw
        required property bool checked
        property color accent: "#DDB898"
        signal toggled()
        width: 42
        height: 22
        radius: 11
        color: checked ? accent : "#383B45"
        border.width: 1
        border.color: checked ? Qt.lighter(accent, 1.1) : "#26FFFFFF"
        Behavior on color { ColorAnimation { duration: 140 } }
        Rectangle {
            width: 16
            height: 16
            radius: 8
            y: 3
            x: sw.checked ? sw.width - width - 3 : 3
            color: sw.checked ? "#1C1814" : "#E5E7EB"
            Behavior on x { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: sw.toggled()
        }
    }

    component NavCard: Rectangle {
        id: nav
        required property string glyph
        required property string label
        property bool active: false
        signal triggered()
        implicitHeight: 38
        radius: 11
        color: active ? "#333640" : navMa.containsMouse ? "#2E313A" : "#25272F"
        border.width: 1
        border.color: active ? "#48DDB898" : "#18FFFFFF"
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 10
            spacing: 7
            Text { text: nav.glyph; color: "#C9CDD7"; font.pixelSize: 13 }
            Text {
                Layout.fillWidth: true
                text: nav.label
                color: "#E5E7EB"
                font.pixelSize: 12.5
                font.weight: Font.Medium
                elide: Text.ElideRight
            }
            Text { text: "›"; color: "#8B92A4"; font.pixelSize: 15 }
        }
        MouseArea {
            id: navMa
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: nav.triggered()
        }
    }

    PanelWindow {
        id: flyout
        readonly property var stateData: ipc.snapshot
        readonly property var polling: stateData?.polling
        readonly property var pollInfo: stateData?.poll_info
        readonly property var app: stateData?.foreground
        readonly property var audio: stateData?.audio_to_haptics
        readonly property var activeProto: Modes.find(stateData?.effective_mode ?? "direct")
        readonly property bool usb1000Ready: (pollInfo?.module_jspoll === 1) || (pollInfo?.["usbhid.jspoll"] === 1)
        readonly property string pollLabel: {
            if (!ipc.online)
                return "正在连接守护进程…"
            if (ipc.present) {
                const base = Modes.transport(stateData.transport) + " · " + polling.hz + " Hz"
                return stateData.transport === "usb" ? base + " ⚡" : base
            }
            return usb1000Ready ? "USB · 1000 Hz ⚡ 就绪" : "USB · 1000 Hz 需重启"
        }
        screen: root.screen ?? GlobalStates.focusedScreen
        visible: root.open
        color: "transparent"
        implicitWidth: 422
        implicitHeight: content.implicitHeight + 52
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
            radius: 22
            color: "#F01E2025"
            border.width: 1
            border.color: "#22FFFFFF"
            focus: true
            Keys.onEscapePressed: root.hide()

            ColumnLayout {
                id: content
                anchors.fill: parent
                anchors.margins: 18
                spacing: 12

                // Minimalist top bar matching DualFusion
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Rectangle {
                        width: 9
                        height: 9
                        radius: 4.5
                        color: flyout.activeProto.color
                    }
                    Text {
                        text: flyout.stateData?.active_profile_id === "global" || !flyout.stateData
                              ? "全局默认" : flyout.stateData.active_profile_id
                        color: "#F3F4F6"
                        font.pixelSize: 14
                        font.bold: true
                    }
                    Text {
                        text: root.drawer === "diagnostics" ? "· 硬件诊断"
                            : root.drawer === "settings" ? "· 高级设置" : "自动"
                        color: "#8B92A4"
                        font.pixelSize: 12.5
                        Layout.fillWidth: true
                    }
                    IconBtn {
                        glyph: flyout.stateData?.paused ? "▶" : "Ⅱ"
                        active: flyout.stateData?.paused ?? false
                        onTriggered: ipc.send("set_paused", { paused: !(flyout.stateData?.paused ?? false) })
                    }
                    IconBtn {
                        glyph: "◎"
                        active: ipc.radial !== null
                        onTriggered: ipc.send("radial_action", { action: ipc.radial ? "close" : "open" })
                    }
                    IconBtn {
                        glyph: "×"
                        onTriggered: root.hide()
                    }
                }

                // Signature overlapping Venn DualOrb hero
                DualOrb {
                    Layout.fillWidth: true
                    service: ipc
                    onInspect: root.toggleDrawer("diagnostics")
                }

                // Hardware polling status + signature warm champagne Hide Physical button
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: 32
                        radius: 10
                        color: pollMa.containsMouse ? "#282B33" : "transparent"
                        Row {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 4
                            spacing: 7
                            Rectangle {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 7
                                height: 7
                                radius: 3.5
                                color: ipc.present ? "#4285F4" : flyout.usb1000Ready ? "#2DD4BF" : "#F59E0B"
                            }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: flyout.pollLabel
                                color: "#D1D5DB"
                                font.pixelSize: 12.5
                            }
                        }
                        MouseArea {
                            id: pollMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.toggleDrawer("diagnostics")
                        }
                    }
                    Pill {
                        solid: true
                        accent: "#DDB898"
                        active: flyout.stateData?.hide_physical ?? false
                        text: active ? "🛡 已隐藏实体手柄" : "🛡 隐藏实体手柄"
                        hint: "虚拟输出模式下隐藏物理手柄防止双输入"
                        enabled: ipc.online
                        onClicked: ipc.send("set_hide_physical", { enabled: !active })
                    }
                }

                Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#1AFFFFFF" }

                // Primary compact controls (when no drawer is expanded)
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: root.drawer === ""
                    enabled: ipc.online
                    spacing: 10

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Level {
                            Layout.fillWidth: true
                            label: "震动"
                            current: ipc.rumble
                            onCommit: amount => ipc.send("set_rumble", { percent: amount })
                        }
                        IconBtn {
                            glyph: "📳"
                            onTriggered: ipc.test("haptics_both")
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Level {
                            Layout.fillWidth: true
                            label: "音量"
                            current: ipc.speaker
                            autoText: "跟随"
                            onCommit: amount => ipc.send("set_speaker_volume", { percent: amount })
                        }
                        IconBtn {
                            glyph: flyout.stateData?.muted ? "🔇" : "🎙"
                            active: flyout.stateData?.muted ?? false
                            accent: "#FB923C"
                            onTriggered: ipc.send("set_mic_mute", {
                                muted: !(flyout.stateData?.muted ?? false),
                                target: flyout.stateData?.mute_target ?? "controller"
                            })
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: "音频转触觉 (A2H)"
                            color: "#D4D7DF"
                            font.pixelSize: 13
                            Layout.fillWidth: true
                        }
                        Text {
                            visible: flyout.audio?.enabled ?? false
                            text: (flyout.audio?.gain ?? 1.0).toFixed(2) + "×"
                            color: "#DDB898"
                            font.pixelSize: 12.5
                        }
                        ToggleSwitch {
                            checked: flyout.audio?.enabled ?? false
                            onToggled: ipc.audio({ enabled: !(flyout.audio?.enabled ?? false) })
                        }
                    }

                    Level {
                        Layout.fillWidth: true
                        visible: flyout.audio?.enabled ?? false
                        label: "触觉增益"
                        current: flyout.audio?.gain ?? 1.0
                        maximum: 4
                        step: 0.05
                        unit: "×"
                        onCommit: amount => ipc.audio({ gain: amount })
                    }

                    // Dual sleek navigation cards matching DualFusion
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        NavCard {
                            Layout.fillWidth: true
                            glyph: "◈"
                            label: "硬件测试与诊断"
                            onTriggered: root.toggleDrawer("diagnostics")
                        }
                        NavCard {
                            Layout.fillWidth: true
                            glyph: "⚙"
                            label: "高级手感与设置"
                            onTriggered: root.toggleDrawer("settings")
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
                    color: "#DDB898"
                }

                // Clean footer bar
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Text {
                        text: ipc.online ? "✓ 已同步" : "○ 重连中"
                        color: ipc.online ? "#34D399" : "#F59E0B"
                        font.pixelSize: 12
                    }
                    Text {
                        Layout.fillWidth: true
                        text: flyout.app ? "· " + (flyout.app.title || flyout.app.app_id) : ""
                        color: "#7C8394"
                        font.pixelSize: 11.5
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                    }
                    Pill {
                        visible: !!flyout.app && root.drawer === ""
                        implicitHeight: 26
                        horizontalPadding: 8
                        text: "存为方案"
                        onClicked: ipc.saveForeground()
                    }
                    IconBtn {
                        glyph: "◎"
                        active: ipc.radial !== null
                        onTriggered: ipc.send("radial_action", { action: ipc.radial ? "close" : "open" })
                    }
                    IconBtn {
                        glyph: "◈"
                        active: root.drawer === "diagnostics"
                        onTriggered: root.toggleDrawer("diagnostics")
                    }
                    IconBtn {
                        glyph: "⚙"
                        active: root.drawer === "settings"
                        onTriggered: root.toggleDrawer("settings")
                    }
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
