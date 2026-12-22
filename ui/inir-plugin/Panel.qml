pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic as Controls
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
    readonly property var targetScreen: root.screen ?? GlobalStates.focusedScreen
    property string drawer: ""
    readonly property alias service: ipc
    readonly property string warningText: (ipc.snapshot?.health_warnings ?? []).join(" · ")
    readonly property var pages: [
        { name: "mapping", glyph: "⌨", title: ipc.t("按键与键鼠映射", "Button mapping"), item: mapping },
        { name: "axes", glyph: "✛", title: ipc.t("摇杆曲线与扳机", "Sticks & triggers"), item: axes },
        { name: "feel", glyph: "✦", title: ipc.t("高级手感与扳机", "Feel & effects"), item: feel },
        { name: "profiles", glyph: "▤", title: ipc.t("游戏方案管理", "Game profiles"), item: profiles },
        { name: "diagnostics", glyph: "◈", title: ipc.t("硬件诊断与蓝牙", "Diagnostics & BT"), item: diagnostics },
        { name: "settings", glyph: "⚙", title: ipc.t("软件全局设置", "Settings"), item: settings }
    ]
    readonly property var currentPage: pages.find(page => page.name === drawer)

    function show(): void { open = true }
    function hide(): void { open = false }
    function toggle(): void { open = !open }
    function toggleDrawer(name: string): void {
        drawer = drawer === name ? "" : name
    }
    onOpenChanged: {
        alive = open
        if (open && ipc.online)
            ipc.control("poll_info")
        if (!open)
            drawer = ""
    }

    DualFusionService {
        id: ipc
        logsEnabled: root.open && root.drawer === "settings" && settings.tab === 3
        axesActive: root.open && root.drawer === "axes"
        diagnostics: root.open && root.drawer === "diagnostics"
        onQuickRemapRequested: {
            root.open = true
            root.drawer = "mapping"
        }
    }

    // Non-focusable in-game radial wheel lives independently of the flyout.
    RadialOverlay {
        screen: root.targetScreen
        service: ipc
    }

    StatusHud {
        screen: root.targetScreen
        service: ipc
    }

    component IconBtn: Rectangle {
        id: btn
        required property string glyph
        property string hint: ""
        property bool active: false
        property color accent: ipc.accentColor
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
            font.pixelSize: 14 + ipc.fontDelta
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
        property color accent: ipc.accentColor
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
        signal triggered()
        implicitHeight: 34
        radius: 11
        color: navMa.containsMouse ? "#2E313A" : "#25272F"
        border.width: 1
        border.color: navMa.containsMouse ? Qt.alpha(ipc.accentColor, 0.5) : "#18FFFFFF"
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 10
            spacing: 7
            Text { text: nav.glyph; color: ipc.accentColor; font.pixelSize: 13 + ipc.fontDelta }
            Text {
                Layout.fillWidth: true
                text: nav.label
                color: "#E5E7EB"
                font.pixelSize: 13 + ipc.fontDelta
                font.weight: Font.Medium
                elide: Text.ElideRight
            }
            Text { text: "›"; color: "#8B92A4"; font.pixelSize: 15 + ipc.fontDelta }
        }
        MouseArea {
            id: navMa
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: nav.triggered()
        }
    }

    // Quickshell creates PanelWindow via the active display backend at runtime.
    PanelWindow { // qmllint disable uncreatable-type
        id: flyout
        readonly property var stateData: ipc.snapshot
        readonly property var polling: stateData?.polling
        readonly property var app: stateData?.foreground
        readonly property var audio: stateData?.audio_to_haptics
        readonly property bool virtualEdge: stateData?.effective_mode === "virtual_ds5"
                && (stateData.edge_persona || stateData.model === "dualsense_edge")
        readonly property var activeProto: Modes.find(stateData?.effective_mode ?? "direct")
        readonly property string pollLabel: Modes.transport(stateData?.transport)
            + (ipc.pollInfo?.simulated ? ipc.t(" · 模拟 ", " · Mock ") : " · ")
            + (polling?.hz > 0 ? polling.hz + " Hz" : "—")
        screen: root.targetScreen
        visible: root.open
        color: "transparent"
        implicitWidth: 422
        implicitHeight: Math.min(content.implicitHeight + 54, root.targetScreen?.height ?? 1080)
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
            color: ipc.surfaceColor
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
                    Pill {
                        visible: root.drawer !== ""
                        text: ipc.t("← 返回主面板", "← Back")
                        active: true
                        accent: ipc.accentColor
                        onClicked: root.drawer = ""
                    }
                    Rectangle {
                        visible: root.drawer === ""
                        implicitHeight: 28
                        implicitWidth: profileRow.implicitWidth + 14
                        Layout.maximumWidth: 168
                        radius: 8
                        color: profileMa.containsMouse ? "#2B2E37" : "transparent"
                        RowLayout {
                            id: profileRow
                            anchors.centerIn: parent
                            width: Math.min(implicitWidth, parent.width - 12)
                            spacing: 7
                            Rectangle {
                                width: 9
                                height: 9
                                radius: 5
                                color: flyout.activeProto.color
                            }
                            Text {
                                Layout.fillWidth: true
                                text: {
                                    const id = flyout.stateData?.active_profile_id
                                    if (!id || id === "global")
                                        return ipc.t("全局默认", "Global")
                                    const found = ipc.profiles.find(p => p.id === id)
                                    return found?.name || id
                                }
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                color: "#F3F4F6"
                                font.pixelSize: 14 + ipc.fontDelta
                                font.bold: true
                            }
                            Text {
                                text: "▾"
                                color: "#8B92A4"
                                font.pixelSize: 11 + ipc.fontDelta
                            }
                        }
                        MouseArea {
                            id: profileMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.toggleDrawer("profiles")
                        }
                    }
                    Rectangle {
                        visible: root.drawer === ""
                        implicitHeight: 24
                        implicitWidth: autoLabel.implicitWidth + 12
                        radius: 7
                        color: autoMa.containsMouse ? "#2B2E37" : (ipc.appSettings.auto_switch ? "#22252D" : "#2D2520")
                        border.width: 1
                        border.color: ipc.appSettings.auto_switch ? "#1EFFFFFF" : Qt.alpha(ipc.accentColor, 0.45)
                        Text {
                            id: autoLabel
                            anchors.centerIn: parent
                            text: ipc.appSettings.auto_switch ? ipc.t("自动", "Auto") : ipc.t("手动", "Manual")
                            color: ipc.appSettings.auto_switch ? "#9CA3AF" : ipc.accentColor
                            font.pixelSize: 12 + ipc.fontDelta
                        }
                        MouseArea {
                            id: autoMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: ipc.setAppSettings({ auto_switch: !ipc.appSettings.auto_switch })
                        }
                    }
                    Item {
                        visible: root.drawer === ""
                        Layout.fillWidth: true
                    }
                    Text {
                        visible: root.drawer !== ""
                        text: root.currentPage?.title ?? ""
                        color: "#8B92A4"
                        font.pixelSize: 13 + ipc.fontDelta
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    IconBtn {
                        visible: root.drawer === ""
                        glyph: ipc.appSettings.compact_mode ? "▣" : "▢"
                        active: ipc.appSettings.compact_mode
                        onTriggered: ipc.setAppSettings({ compact_mode: !ipc.appSettings.compact_mode })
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
                    visible: root.drawer === ""
                    Layout.fillWidth: true
                    service: ipc
                    onInspect: root.toggleDrawer("diagnostics")
                }

                // Hardware polling status + signature warm champagne Hide Physical button
                RowLayout {
                    visible: root.drawer === ""
                    Layout.fillWidth: true
                    spacing: 8
                    UsbPolling {
                        service: ipc
                        compact: true
                        onInspect: root.toggleDrawer("diagnostics")
                    }
                    Pill {
                        solid: true
                        accent: ipc.accentColor
                        active: flyout.stateData?.hide_physical ?? false
                        text: !active ? ipc.t("🛡 隐藏手柄", "🛡 Hide pad")
                              : !ipc.present
                                ? ipc.t("🛡 隐藏待命", "🛡 Standby")
                                : flyout.stateData?.effective_mode === "direct"
                                  ? ipc.t("🛡 隐藏待命（直连）", "🛡 Standby (Direct)")
                                  : flyout.stateData?.isolation_degraded
                                    ? ipc.t("🛡 部分隐藏（仅 evdev）", "🛡 Partial (evdev)")
                                    : ipc.t("🛡 已隐藏", "🛡 Hidden")
                        hint: ipc.t("虚拟输出模式下隐藏物理手柄防止双输入", "Hide physical controller to prevent duplicate input")
                        enabled: ipc.online
                        onClicked: ipc.send("set_hide_physical", { enabled: !active })
                    }
                }

                Rectangle {
                    visible: root.drawer === ""
                    Layout.fillWidth: true
                    implicitHeight: 1
                    color: "#1AFFFFFF"
                }

                Rectangle {
                    visible: root.drawer !== ""
                    Layout.fillWidth: true
                    implicitHeight: 26
                    radius: 8
                    color: "#12FFFFFF"
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        spacing: 7
                        Rectangle {
                            width: 7
                            height: 7
                            radius: 4
                            color: ipc.present ? flyout.activeProto.color : Modes.slate
                        }
                        Text {
                            Layout.fillWidth: true
                            text: !ipc.online ? ipc.t("正在连接守护进程…", "Connecting…") : !ipc.present ? ipc.t("未连接手柄", "No controller")
                                  : (flyout.stateData?.model === "dualsense_edge" ? "DualSense Edge" : "DualSense")
                                    + " → " + (flyout.virtualEdge ? ipc.t("虚拟 Edge", "DSE") : ipc.modeName(flyout.activeProto.key))
                            elide: Text.ElideRight
                            color: "#E5E7EB"
                            font.pixelSize: 12 + ipc.fontDelta
                        }
                        Text {
                            readonly property var battery: flyout.stateData?.battery
                            visible: ipc.present
                            text: (battery ? battery.percent + "%" + (battery.charging ? " ⚡" : "") + " · " : "")
                                  + flyout.pollLabel
                            color: "#B7BECC"
                            font.pixelSize: 12 + ipc.fontDelta
                        }
                    }
                }

                // Full-size controls and navigation
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: root.drawer === "" && !ipc.appSettings.compact_mode
                    enabled: ipc.online
                    spacing: 10

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Level {
                            accent: ipc.accentColor
                            Layout.fillWidth: true
                            label: ipc.t("震动", "Rumble")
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
                            accent: ipc.accentColor
                            Layout.fillWidth: true
                            label: ipc.speaker < 0 && ipc.mirroredSpeaker >= 0 ? ipc.t("跟随", "Follow") : ipc.t("音量", "Volume")
                            current: ipc.mirroredSpeaker >= 0 ? ipc.mirroredSpeaker : ipc.speaker
                            autoText: ipc.t("跟随", "Follow")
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
                            text: ipc.t("音频转触觉 (A2H)", "Audio to haptics (A2H)")
                            color: "#D4D7DF"
                            font.pixelSize: 13 + ipc.fontDelta
                            Layout.fillWidth: true
                        }
                        Text {
                            visible: flyout.audio?.enabled ?? false
                            text: (flyout.audio?.gain ?? 1.0).toFixed(2) + "×"
                            color: ipc.accentColor
                            font.pixelSize: 13 + ipc.fontDelta
                        }
                        ToggleSwitch {
                            checked: flyout.audio?.enabled ?? false
                            onToggled: ipc.audio({ enabled: !(flyout.audio?.enabled ?? false) })
                        }
                    }

                    Level {
                        accent: ipc.accentColor
                        Layout.fillWidth: true
                        visible: flyout.audio?.enabled ?? false
                        label: ipc.t("触觉增益", "Gain")
                        current: flyout.audio?.gain ?? 1.0
                        maximum: 4
                        step: 0.05
                        unit: "×"
                        onCommit: amount => ipc.audio({ gain: amount })
                    }

                    GridLayout {
                        Layout.fillWidth: true
                        columns: 2
                        uniformCellWidths: true
                        rowSpacing: 6
                        columnSpacing: 8
                        Repeater {
                            model: root.pages
                            delegate: NavCard {
                                required property var modelData
                                Layout.fillWidth: true
                                glyph: modelData.glyph
                                label: modelData.title
                                onTriggered: root.toggleDrawer(modelData.name)
                            }
                        }
                    }
                }

                Flickable {
                    id: scroll
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignTop
                    Layout.preferredHeight: Math.min(contentHeight, 560)
                    Layout.maximumHeight: Layout.preferredHeight
                    Layout.fillHeight: true
                    Layout.minimumHeight: 0
                    visible: root.drawer !== ""
                    clip: true
                    contentWidth: width
                    // Only the visible page contributes, including after a short/long tab switch.
                    contentHeight: root.currentPage?.item.implicitHeight ?? 0
                    function resetPosition(): void {
                        cancelFlick()
                        contentY = originY
                    }
                    boundsBehavior: Flickable.StopAtBounds
                    flickableDirection: Flickable.VerticalFlick
                    Controls.ScrollBar.vertical: Controls.ScrollBar {}
                    Connections {
                        target: root
                        function onDrawerChanged(): void { scroll.resetPosition() }
                    }
                    ColumnLayout {
                        id: drawers
                        width: scroll.width - 10
                        height: scroll.contentHeight
                        MappingDrawer {
                            id: mapping
                            Layout.fillWidth: true
                            visible: root.drawer === "mapping"
                            service: ipc
                        }
                        AxesDrawer {
                            id: axes
                            Layout.fillWidth: true
                            visible: root.drawer === "axes"
                            service: ipc
                        }
                        FeelDrawer {
                            id: feel
                            Layout.fillWidth: true
                            visible: root.drawer === "feel"
                            service: ipc
                            onTabChanged: scroll.resetPosition()
                        }
                        ProfilesDrawer {
                            id: profiles
                            Layout.fillWidth: true
                            visible: root.drawer === "profiles"
                            service: ipc
                        }
                        DiagnosticsDrawer {
                            id: diagnostics
                            Layout.fillWidth: true
                            visible: ipc.diagnostics
                            service: ipc
                        }
                        SettingsDrawer {
                            id: settings
                            Layout.fillWidth: true
                            visible: root.drawer === "settings"
                            service: ipc
                            onTabChanged: scroll.resetPosition()
                        }
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: ipc.notice || root.warningText
                    visible: text !== ""
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.pixelSize: 12 + ipc.fontDelta
                    color: ipc.accentColor
                }

                // Clean footer bar
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Text {
                        text: ipc.online ? ipc.t("✓ 已同步", "✓ Synced") : ipc.t("○ 重连中", "○ Reconnecting")
                        color: ipc.online ? "#34D399" : "#F59E0B"
                        font.pixelSize: 12 + ipc.fontDelta
                    }
                    Text {
                        Layout.fillWidth: true
                        text: flyout.app ? "· " + (flyout.app.title || flyout.app.app_id) : ""
                        color: "#7C8394"
                        font.pixelSize: 12 + ipc.fontDelta
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                    }
                    Pill {
                        visible: !!flyout.app && root.drawer === "" && !ipc.appSettings.compact_mode
                        accent: ipc.accentColor
                        implicitHeight: 26
                        horizontalPadding: 8
                        text: ipc.t("存为方案", "Save profile")
                        onClicked: ipc.saveForeground()
                    }
                    IconBtn {
                        visible: !ipc.appSettings.compact_mode || root.drawer !== ""
                        glyph: "◎"
                        active: ipc.radial !== null
                        onTriggered: ipc.send("radial_action", { action: ipc.radial ? "close" : "open" })
                    }
                    IconBtn {
                        visible: !ipc.appSettings.compact_mode || root.drawer !== ""
                        glyph: "◈"
                        active: root.drawer === "diagnostics"
                        onTriggered: root.toggleDrawer("diagnostics")
                    }
                    IconBtn {
                        visible: !ipc.appSettings.compact_mode || root.drawer !== ""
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
