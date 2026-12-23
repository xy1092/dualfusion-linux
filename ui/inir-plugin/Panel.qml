pragma ComponentBehavior: Bound

import QtQuick
import QtCore
import QtQuick.Layouts
import QtQuick.Controls.Basic as Controls
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs
import "components"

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
        { name: "mapping", title: ipc.t("映射与背键", "Bindings"), item: mapping },
        { name: "axes", title: ipc.t("摇杆曲线", "Sticks"), item: axes },
        { name: "feel", title: ipc.t("高级手感", "Effects"), item: feel },
        { name: "profiles", title: ipc.t("游戏方案", "Profiles"), item: profiles },
        { name: "diagnostics", title: ipc.t("诊断", "Diagnostics"), item: diagnostics },
        { name: "settings", title: ipc.t("设置", "Settings"), item: settings }
    ]
    readonly property var currentPage: pages.find(page => page.name === drawer)

    property alias pillEdge: pillPrefs.pillEdge
    property alias hoverPeekEnabled: pillPrefs.hoverPeekEnabled
    property alias pillVisibility: pillPrefs.pillVisibility
    property bool pillPinned: false
    property bool peeking: false
    readonly property string pillState: open ? "hub" : peeking ? "peek" : expiry.running ? "toast" : "rest"
    readonly property bool vertical: pillEdge === "left" || pillEdge === "right"
    readonly property bool compassLink: ipc.radial?.open ?? false
    readonly property bool tucked: pillState === "rest" && !compassLink
                                   && (pillVisibility === "tucked" || (pillVisibility === "connected" && ipc.present))
    readonly property bool showRest: pillVisibility === "always" || pillVisibility === "tucked"
                                     || (pillVisibility === "connected" && ipc.present)
    readonly property bool surfaceVisible: open || peeking || expiry.running || compassLink || showRest
    readonly property int edgeInsetX: root.tucked && root.vertical ? 0 : (root.tucked && root.pillEdge === "top-right" ? 16 : 6)
    readonly property int edgeInsetY: root.tucked && !root.vertical ? 0 : 6
    readonly property string mode: ipc.snapshot?.effective_mode ?? "direct"
    property string compassStart: ""
    property string toastKind: ""
    readonly property string toastTitle: {
        if (toastKind === "mic")
            return ipc.snapshot?.muted ? ipc.t("麦克风静音", "Mic muted") : ipc.t("麦克风开启", "Mic on")
        if (toastKind === "profile")
            return ipc.profileLabel
        return ipc.modeName(mode)
    }
    readonly property string toastSub: {
        if (toastKind === "mic")
            return ipc.t("麦克风", "MIC")
        if (toastKind === "profile")
            return ipc.t("方案切换", "PROFILE")
        const hz = ipc.snapshot?.polling.hz
        return hz ? hz + " Hz" : ""
    }
    readonly property string toastText: {
        if (toastKind === "mic")
            return ipc.snapshot?.muted ? ipc.t("麦克风已静音", "Mic muted") : ipc.t("麦克风已开启", "Mic on")
        if (toastKind === "profile")
            return ipc.t("方案 · ", "Profile · ") + ipc.profileLabel
        const hz = ipc.snapshot?.polling.hz
        return ipc.modeName(mode) + (hz ? " · " + hz + " Hz" : "")
    }

    Settings {
        id: pillPrefs
        location: StandardPaths.writableLocation(StandardPaths.ConfigLocation) + "/dualfusion-pill.ini"
        property string pillEdge: "top-right"
        property bool hoverPeekEnabled: true
        property string pillVisibility: "tucked"
    }

    function show(): void { open = true }
    function hide(): void {
        open = false
        peeking = false
        expiry.stop()
    }
    function toggle(): void { open = !open }
    function toggleDrawer(name: string): void {
        drawer = drawer === name ? "" : name
    }
    function navigate(name: string): void {
        open = true
        drawer = name
    }
    function toast(kind: string): void {
        if (open || peeking || compassLink)
            return
        toastKind = kind
        expiry.restart()
    }
    onPeekingChanged: {
        if (peeking && ipc.online)
            ipc.control("poll_info")
    }
    onOpenChanged: {
        alive = open
        breath.stop()
        peeking = false
        expiry.stop()
        if (open && ipc.online)
            ipc.control("poll_info")
        if (!open)
            drawer = ""
    }
    onCompassLinkChanged: {
        if (compassLink) {
            compassStart = mode
            breath.stop()
            expiry.stop()
        } else if (ipc.online && mode !== compassStart) {
            toast("mode")
        }
    }

    Timer { id: expiry; interval: 2000 }
    Timer {
        id: breath
        interval: 90
        onTriggered: {
            if (root.pillState === "rest" && !root.compassLink && root.hoverPeekEnabled)
                root.peeking = true
        }
    }
    Timer {
        interval: 260
        running: root.peeking && !hover.hovered && !bridgeHover.hovered && !root.pillPinned && !peek.dragging
        onTriggered: root.peeking = false
    }

    DualFusionService {
        id: ipc
        logsEnabled: root.open && root.drawer === "settings" && settings.tab === 3
        axesActive: root.open && root.drawer === "axes"
        diagnostics: root.open && root.drawer === "diagnostics"
        onQuickRemapRequested: root.navigate("mapping")
        onPillNotification: kind => root.toast(kind)
    }

    RadialOverlay {
        id: compass
        screen: root.targetScreen
        service: ipc
    }

    StatusHud {
        screen: root.targetScreen
        service: ipc
        // Leave the separate HUD for pause events and changes during editing.
        suppressed: root.compassLink || expiry.running
    }

    component View: Item {
        required property string name
        anchors.centerIn: parent
        enabled: root.pillState === name
        visible: enabled || opacity > 0
        opacity: enabled ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 150; easing.type: Easing.InOutQuad } }
    }

    component Morph: NumberAnimation {
        duration: root.pillState === "rest" ? 360 : 500
        easing.type: root.pillState === "rest" ? Easing.OutCubic : Easing.OutBack
        easing.overshoot: 0.55
    }

    // Keep the layer surface stable; only the animated, rounded pill takes input.
    PanelWindow { // qmllint disable uncreatable-type
        id: pillWindow
        screen: root.targetScreen
        visible: root.surfaceVisible || surface.opacity > 0
        implicitWidth: 952
        implicitHeight: 648
        color: "transparent"
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "inir:dualfusion-pill"
        WlrLayershell.keyboardFocus: root.open ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
        exclusionMode: ExclusionMode.Ignore
        mask: Region {
            Region { item: surface; radius: surface.radius }
            Region { item: root.peeking ? edgeBridge : null }
        }
        anchors {
            top: root.pillEdge === "top-right" || root.pillEdge === "top"
            bottom: root.pillEdge === "bottom"
            left: root.pillEdge === "left"
            right: root.pillEdge === "right" || root.pillEdge === "top-right"
        }

        // Bridges the 6px floating gap between peek and the anchored screen edge so
        // parking the cursor against pixel 0 of the monitor never triggers hover-leave bounce.
        Item {
            id: edgeBridge
            visible: root.peeking
            x: root.pillEdge === "left" ? 0
               : root.pillEdge === "right" ? surface.x + surface.width : surface.x
            y: root.pillEdge === "top" || root.pillEdge === "top-right" ? 0
               : root.pillEdge === "bottom" ? surface.y + surface.height : surface.y
            width: root.pillEdge === "left" ? Math.max(0, surface.x)
                   : root.pillEdge === "right" ? Math.max(0, parent.width - (surface.x + surface.width))
                   : surface.width
            height: root.pillEdge === "top" || root.pillEdge === "top-right" ? Math.max(0, surface.y)
                    : root.pillEdge === "bottom" ? Math.max(0, parent.height - (surface.y + surface.height))
                    : surface.height
            HoverHandler { id: bridgeHover }
        }

        Rectangle {
            anchors.fill: surface
            anchors.margins: -4
            radius: surface.radius + 4
            color: "transparent"
            border.width: 5
            border.color: surface.border.color
            opacity: root.compassLink || breath.running ? 0.24 : 0
            Behavior on opacity { NumberAnimation { duration: 90 } }
        }
        Rectangle {
            id: surface
            objectName: "keystone"
            readonly property int baseRadius: root.tucked ? 10 : (expiry.running ? 28 : 24)
            property real animInsetX: root.edgeInsetX
            property real animInsetY: root.edgeInsetY
            Behavior on animInsetX { Morph {} }
            Behavior on animInsetY { Morph {} }
            x: pillWindow.anchors.left ? animInsetX : pillWindow.anchors.right ? parent.width - width - animInsetX : (parent.width - width) / 2
            y: pillWindow.anchors.top ? animInsetY : pillWindow.anchors.bottom ? parent.height - height - animInsetY : (parent.height - height) / 2
            width: root.open ? hub.width : root.peeking ? peekView.width : expiry.running ? toastView.width : rest.width
            height: root.open ? hub.height : root.peeking ? peekView.height : expiry.running ? toastView.height : rest.height
            radius: baseRadius
            topLeftRadius: root.tucked && (root.pillEdge === "left" || root.pillEdge === "top" || root.pillEdge === "top-right") ? 0 : baseRadius
            topRightRadius: root.tucked && (root.pillEdge === "right" || root.pillEdge === "top" || root.pillEdge === "top-right") ? 0 : baseRadius
            bottomLeftRadius: root.tucked && (root.pillEdge === "left" || root.pillEdge === "bottom") ? 0 : baseRadius
            bottomRightRadius: root.tucked && (root.pillEdge === "right" || root.pillEdge === "bottom") ? 0 : baseRadius
            opacity: !root.surfaceVisible ? 0 : (root.tucked && !breath.running && !hover.hovered ? 0.84 : 1)
            clip: true
            color: root.open ? ipc.surfaceColor : "#E8181A21"
            border.width: 1
            border.color: root.compassLink ? compass.focusInfo.color
                          : breath.running || expiry.running ? ipc.accentColor : "#1FFFFFFF"
            Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.InOutQuad } }
            Behavior on width { Morph {} }
            Behavior on height { Morph {} }
            Behavior on border.color { ColorAnimation { duration: 90 } }
            Behavior on radius { NumberAnimation { duration: 180 } }
            focus: true
            Keys.onEscapePressed: root.hide()

            HoverHandler {
                id: hover
                onHoveredChanged: {
                    if (hovered && root.hoverPeekEnabled && root.pillState === "rest" && !root.compassLink)
                        breath.start()
                    else
                        breath.stop()
                }
            }
            MouseArea {
                anchors.fill: parent
                enabled: root.pillState === "rest" || root.pillState === "toast"
                cursorShape: Qt.PointingHandCursor
                onPressed: breath.stop()
                onClicked: {
                    expiry.stop()
                    root.peeking = true
                }
            }
            TapHandler {
                acceptedButtons: Qt.RightButton
                enabled: !root.open
                onPressedChanged: if (pressed) breath.stop()
                onTapped: {
                    root.hide()
                    ipc.send("radial_action", { action: root.compassLink ? "close" : "open" })
                }
            }

            View {
                id: rest
                name: "rest"
                width: root.tucked ? (root.vertical ? 14 : 76) : (root.vertical ? 58 : 108)
                height: root.tucked ? (root.vertical ? 72 : 14) : (root.vertical ? 96 : 48)
                CompactBadge {
                    visible: !root.tucked
                    anchors.centerIn: parent
                    service: ipc
                    vertical: root.vertical
                    mode: compass.focusMode
                    scale: breath.running ? 1.07 : 1
                    Behavior on scale { NumberAnimation { duration: 90 } }
                }
                Rectangle {
                    visible: root.tucked
                    anchors.centerIn: parent
                    width: root.vertical ? 3 : 34
                    height: root.vertical ? 34 : 3
                    radius: 2
                    color: breath.running || hover.hovered ? ipc.accentColor : compass.focusInfo.color
                    opacity: breath.running || hover.hovered ? 1 : 0.78
                    Behavior on color { ColorAnimation { duration: 140 } }
                }
            }

            View {
                id: toastView
                name: "toast"
                width: root.vertical ? 96 : 320
                height: root.vertical ? 188 : 56
                RowLayout {
                    visible: !root.vertical
                    anchors.fill: parent
                    anchors.leftMargin: 15
                    anchors.rightMargin: 15
                    spacing: 8
                    CompactBadge { service: ipc }
                    Text {
                        Layout.fillWidth: true
                        text: root.toastText
                        textFormat: Text.PlainText
                        color: "#F3F4F6"
                        font.pixelSize: 13
                        font.bold: true
                        elide: Text.ElideRight
                        horizontalAlignment: Text.AlignHCenter
                    }
                    RowLayout {
                        spacing: 3
                        Repeater {
                            model: [17, 9, 24, 9, 17]
                            delegate: Rectangle {
                                id: hBar
                                required property int modelData
                                width: 3
                                height: modelData
                                radius: 2
                                color: ipc.accentColor
                                SequentialAnimation on scale {
                                    running: expiry.running && !root.vertical
                                    loops: Animation.Infinite
                                    NumberAnimation { to: 0.36; duration: 280 + hBar.modelData * 10; easing.type: Easing.InOutSine }
                                    NumberAnimation { to: 1; duration: 360; easing.type: Easing.InOutSine }
                                }
                            }
                        }
                    }
                }
                ColumnLayout {
                    visible: root.vertical
                    anchors.fill: parent
                    anchors.topMargin: 16
                    anchors.bottomMargin: 16
                    anchors.leftMargin: 8
                    anchors.rightMargin: 8
                    spacing: 8
                    CompactBadge {
                        Layout.alignment: Qt.AlignHCenter
                        service: ipc
                        vertical: true
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        Text {
                            Layout.fillWidth: true
                            text: root.toastTitle
                            textFormat: Text.PlainText
                            color: "#F3F4F6"
                            font.pixelSize: 12
                            font.bold: true
                            elide: Text.ElideRight
                            horizontalAlignment: Text.AlignHCenter
                        }
                        Text {
                            visible: root.toastSub.length > 0
                            Layout.fillWidth: true
                            text: root.toastSub
                            textFormat: Text.PlainText
                            color: ipc.accentColor
                            font.pixelSize: 11
                            font.family: "monospace"
                            elide: Text.ElideRight
                            horizontalAlignment: Text.AlignHCenter
                        }
                    }
                    RowLayout {
                        Layout.alignment: Qt.AlignHCenter
                        spacing: 3
                        Repeater {
                            model: [15, 8, 20, 8, 15]
                            delegate: Rectangle {
                                id: vBar
                                required property int modelData
                                width: 3
                                height: modelData
                                radius: 2
                                color: ipc.accentColor
                                SequentialAnimation on scale {
                                    running: expiry.running && root.vertical
                                    loops: Animation.Infinite
                                    NumberAnimation { to: 0.36; duration: 280 + vBar.modelData * 10; easing.type: Easing.InOutSine }
                                    NumberAnimation { to: 1; duration: 360; easing.type: Easing.InOutSine }
                                }
                            }
                        }
                    }
                }
            }

            View {
                id: peekView
                name: "peek"
                width: root.vertical ? 276 : 476
                height: root.vertical ? 484 : 304
                KeystonePeek {
                    id: peek
                    anchors.centerIn: parent
                    width: parent.width - 32
                    portrait: root.vertical
                    service: ipc
                    onNavigate: page => root.navigate(page)
                }
            }

            View {
                id: hub
                name: "hub"
                width: 920
                height: 616
                RowLayout {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.margins: 16
                    height: 56
                    spacing: 6
                    CompactBadge { service: ipc; scale: 0.85 }
                    Repeater {
                        model: [{ name: "", title: ipc.t("概览", "Overview") }].concat(root.pages)
                        delegate: Pill {
                            required property var modelData
                            Layout.fillWidth: true
                            accent: ipc.accentColor
                            text: modelData.title
                            active: modelData.name === root.drawer
                            onClicked: root.drawer = modelData.name
                        }
                    }
                    Pill {
                        active: root.pillPinned
                        accent: ipc.accentColor
                        text: active ? ipc.t("已固定", "Pinned") : ipc.t("固定", "Pin")
                        onClicked: root.pillPinned = !active
                    }
                    Pill {
                        text: "×"
                        hint: ipc.t("收起", "Collapse")
                        onClicked: root.hide()
                    }
                }
                Rectangle {
                    width: parent.width
                    height: 1
                    y: 56
                    color: "#1FFFFFFF"
                }
                RowLayout {
                    anchors.fill: parent
                    anchors.topMargin: 72
                    anchors.leftMargin: 20
                    anchors.rightMargin: 20
                    anchors.bottomMargin: 18
                    spacing: 18
                    KeystonePeek {
                        Layout.minimumWidth: 270
                        Layout.maximumWidth: 270
                        portrait: true
                        rail: true
                        service: ipc
                        onNavigate: page => root.navigate(page)
                    }
                    Rectangle { Layout.fillHeight: true; width: 1; color: "#1FFFFFFF" }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: ipc.appSettings.compact_mode ? 5 : 10
                        RowLayout {
                            Layout.fillWidth: true
                            Text {
                                Layout.fillWidth: true
                                readonly property var app: ipc.snapshot?.foreground
                                text: !ipc.online ? ipc.t("重连中…", "Reconnecting…")
                                    : root.currentPage?.title ?? (app?.title || app?.app_id || ipc.profileLabel)
                                textFormat: Text.PlainText
                                color: "#F3F4F6"
                                font.pixelSize: 15 + ipc.fontDelta
                                font.bold: true
                                elide: Text.ElideRight
                            }
                            Pill {
                                active: ipc.snapshot?.paused ?? false
                                accent: ipc.accentColor
                                text: active ? ipc.t("继续", "Resume") : ipc.t("暂停", "Pause")
                                onClicked: ipc.send("set_paused", { paused: !active })
                            }
                            Pill {
                                active: root.compassLink
                                accent: ipc.accentColor
                                text: ipc.t("◎ 罗盘", "◎ Compass")
                                onClicked: ipc.send("radial_action", { action: active ? "close" : "open" })
                            }
                        }
                        Level {
                            Layout.fillWidth: true
                            visible: !root.drawer && !!ipc.snapshot?.audio_to_haptics.enabled
                            label: ipc.t("触觉增益", "Gain")
                            current: ipc.snapshot?.audio_to_haptics.gain ?? 1
                            maximum: 4
                            step: 0.05
                            unit: "×"
                            accent: ipc.accentColor
                            onCommit: amount => ipc.audio({ gain: amount })
                        }

                        Flickable {
                            id: scroll
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            Layout.minimumHeight: 0
                            clip: true
                            contentWidth: width
                            // Only the visible page contributes, including after a short/long tab switch.
                            contentHeight: (root.currentPage?.item ?? profiles).implicitHeight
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
                                    visible: !root.drawer || root.drawer === "profiles"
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
                                    pillSettings: pillPrefs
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
