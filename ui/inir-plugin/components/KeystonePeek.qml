pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Modes.js" as Modes

// Nothing OS 3.0 KeystonePeek: Horizontal (476x304), Vertical (276x484), and Hub Left Rail.
ColumnLayout {
    id: root
    required property var service
    required property bool portrait
    property bool rail: false
    readonly property var snapshot: service.snapshot
    readonly property var profile: service.editingProfile
    readonly property string mode: snapshot?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property bool isDirect: mode === "direct"
    readonly property bool present: service.present
    readonly property bool paused: snapshot?.paused ?? false
    readonly property color modeColor: !present || paused ? Modes.dim : protocol.color
    readonly property var battery: snapshot?.battery
    readonly property int batteryPct: battery ? battery.percent : 0
    readonly property bool dragging: rumble.dragging || speaker.dragging
    readonly property bool compassOpen: service.radial?.open ?? false
    signal navigate(string page)

    spacing: 8

    property var lastLightbarMode: "Blue"
    property string lastTouchpadMode: "Mouse"
    property string lastGyroMode: ""
    property var lastTriggers: ({
        sync: true,
        left: { Feedback: { start_pos: 3, force: 5 } },
        right: { Feedback: { start_pos: 3, force: 5 } }
    })

    function isTriggerEffectOff(eff: var): bool {
        return !eff || eff === "Off" || eff.mode === "off"
    }

    function syncLastModes(): void {
        const lm = profile?.lightbar_mode
        if (lm && lm !== "Off")
            lastLightbarMode = lm
        const tm = profile?.touchpad?.mode
        if (tm && tm !== "Native")
            lastTouchpadMode = tm
        const gm = profile?.gyro?.mode
        if (gm && gm !== "Off")
            lastGyroMode = gm
        const at = profile?.adaptive_triggers
        if (at && (!isTriggerEffectOff(at.left) || !isTriggerEffectOff(at.right)))
            lastTriggers = { sync: !!at.sync, left: at.left, right: at.right }
    }

    onProfileChanged: syncLastModes()
    Component.onCompleted: syncLastModes()

    readonly property color lightbarColor: {
        const lm = profile?.lightbar_mode
        if (!lm || lm === "Off")
            return Modes.dim
        if (lm === "Blue")
            return "#2563EB"
        if (lm === "Emerald")
            return "#10B981"
        if (lm === "Purple")
            return "#9333EA"
        if (lm === "Red")
            return "#EF4444"
        if (lm === "BatteryGradient") {
            const t = Math.max(0, Math.min(1, batteryPct / 100))
            return Qt.rgba(1 - t, t, 0, 1)
        }
        if (lm?.CustomRgb && lm.CustomRgb.length === 3)
            return Qt.rgba(lm.CustomRgb[0] / 255, lm.CustomRgb[1] / 255, lm.CustomRgb[2] / 255, 1)
        return modeColor
    }

    readonly property bool triggersOn: {
        const pair = service.globalTriggers ?? profile?.adaptive_triggers
        if (!pair)
            return false
        return !isTriggerEffectOff(pair.left) || !isTriggerEffectOff(pair.right)
    }
    readonly property bool a2hOn: snapshot?.audio_to_haptics?.enabled ?? false
    readonly property bool touchOn: (profile?.touchpad?.mode ?? "Native") !== "Native"
    readonly property bool gyroOn: (profile?.gyro?.mode ?? "Off") !== "Off"
    readonly property bool ledOn: (profile?.lightbar_mode ?? "Blue") !== "Off"

    readonly property var keycapModel: {
        const en = service.english
        const trig = { id: "trig", icon: "trig", label: en ? "Triggers" : "扳机", sub: triggersOn ? "ACT" : "OFF", active: triggersOn, navOnly: false, drawer: "feel" }
        const a2h = { id: "a2h", icon: "wave", label: en ? "Haptics" : "触觉", sub: a2hOn ? "4CH" : "OFF", active: a2hOn, navOnly: false, drawer: "feel" }
        const touch = { id: "touch", icon: "mouse", label: en ? "Touch" : "触控", sub: touchOn ? "PAD" : "OFF", active: touchOn, navOnly: false, drawer: "feel" }
        const gyro = { id: "gyro", icon: "gyro", label: en ? "Gyro" : (mode === "keyboard" ? "陀螺" : "体感"), sub: gyroOn ? "AIM" : "OFF", active: gyroOn, navOnly: false, drawer: "feel" }
        const led = { id: "led", icon: "led", label: en ? "Lightbar" : "灯条", sub: ledOn ? "LED" : "OFF", active: ledOn, navOnly: false, drawer: "feel" }
        const map = { id: "map", icon: "map", label: en ? "Mapping" : "映射", sub: "MAP", active: false, navOnly: true, drawer: "mapping" }
        const pauseCap = { id: "paused", icon: "pause", label: en ? "Pause" : "暂停", sub: paused ? "HOLD" : "RUN", active: paused, navOnly: false, drawer: "" }

        if (mode === "direct")
            return [trig, a2h, gyro, led]
        if (mode === "xbox360")
            return [gyro, trig, a2h, map]
        if (mode === "keyboard")
            return [touch, gyro, map, pauseCap]
        if (mode === "ds4")
            return [touch, gyro, a2h, map]
        return [trig, a2h, touch, map]
    }

    function activateKeycap(cap: var): void {
        if (!service.online)
            return
        if (cap.navOnly) {
            root.navigate(cap.drawer)
            return
        }
        if (cap.id === "a2h") {
            service.audio({ enabled: !root.a2hOn })
        } else if (cap.id === "paused") {
            service.send("set_paused", { paused: !root.paused })
        } else if (cap.id === "touch" && profile) {
            const nextTouch = root.touchOn ? "Native" : (root.lastTouchpadMode || "Mouse")
            service.patchProfile({ touchpad: { mode: nextTouch } }, profile.id)
        } else if (cap.id === "gyro" && profile) {
            const fallbackGyro = root.mode === "keyboard" ? "Mouse" : "RightStick"
            const nextMode = root.gyroOn ? "Off" : (root.lastGyroMode || fallbackGyro)
            service.patchProfile({ gyro: { mode: nextMode } }, profile.id)
        } else if (cap.id === "led" && profile) {
            const nextLight = root.ledOn ? "Off" : (root.lastLightbarMode && root.lastLightbarMode !== "Off" ? root.lastLightbarMode : "Blue")
            service.patchProfile({ lightbar_mode: nextLight }, profile.id)
        } else if (cap.id === "trig" && profile) {
            if (root.triggersOn) {
                if (service.globalTriggers)
                    service.control("clear_global_triggers")
                service.patchProfile({
                    adaptive_triggers: { sync: true, left: "Off", right: "Off" },
                    override_native_triggers: false
                }, profile.id)
            } else {
                service.patchProfile({
                    adaptive_triggers: root.lastTriggers,
                    override_native_triggers: true
                }, profile.id)
            }
        } else if (cap.drawer) {
            root.navigate(cap.drawer)
        }
    }

    function drawMiniIcon(ctx: var, kind: string, col: color): void {
        ctx.reset()
        ctx.strokeStyle = col
        ctx.fillStyle = col
        ctx.lineWidth = 1.65
        ctx.lineCap = "round"
        ctx.lineJoin = "round"
        if (kind === "trig") {
            ctx.beginPath()
            ctx.moveTo(4, 4)
            ctx.lineTo(9.5, 4)
            ctx.arcTo(13, 4, 13, 8, 3.5)
            ctx.lineTo(13, 13)
            ctx.lineTo(10.5, 13)
            ctx.lineTo(10.5, 9.2)
            ctx.arcTo(10.5, 7, 8.2, 7, 2.2)
            ctx.lineTo(4, 7)
            ctx.closePath()
            ctx.stroke()
        } else if (kind === "wave") {
            ctx.beginPath()
            ctx.moveTo(1.5, 8.5)
            ctx.lineTo(4, 8.5)
            ctx.lineTo(6, 4)
            ctx.lineTo(8.5, 12.5)
            ctx.lineTo(10.5, 6.5)
            ctx.lineTo(12, 8.5)
            ctx.lineTo(14.5, 8.5)
            ctx.stroke()
        } else if (kind === "mouse") {
            ctx.beginPath()
            ctx.roundedRect(4.5, 2, 7, 12, 3.5, 3.5)
            ctx.stroke()
            ctx.beginPath()
            ctx.moveTo(8, 5)
            ctx.lineTo(8, 7.5)
            ctx.stroke()
        } else if (kind === "gyro") {
            ctx.beginPath()
            ctx.arc(8, 8, 5.8, 0, Math.PI * 2)
            ctx.stroke()
            ctx.beginPath()
            ctx.ellipse(2.2, 5.6, 11.6, 4.8)
            ctx.stroke()
            ctx.beginPath()
            ctx.arc(8, 8, 1.4, 0, Math.PI * 2)
            ctx.fill()
        } else if (kind === "led") {
            ctx.beginPath()
            ctx.arc(8, 8, 3.2, 0, Math.PI * 2)
            ctx.stroke()
            for (let i = 0; i < 8; ++i) {
                const a = i * Math.PI / 4
                ctx.beginPath()
                ctx.moveTo(8 + Math.cos(a) * 5.2, 8 + Math.sin(a) * 5.2)
                ctx.lineTo(8 + Math.cos(a) * 6.8, 8 + Math.sin(a) * 6.8)
                ctx.stroke()
            }
        } else if (kind === "map") {
            ctx.beginPath()
            ctx.roundedRect(2, 4.5, 12, 7, 3, 3)
            ctx.stroke()
            ctx.beginPath()
            ctx.moveTo(5.5, 6.6)
            ctx.lineTo(5.5, 9.4)
            ctx.moveTo(4.1, 8)
            ctx.lineTo(6.9, 8)
            ctx.stroke()
            ctx.beginPath()
            ctx.arc(10.2, 7.3, 0.9, 0, Math.PI * 2)
            ctx.arc(11.6, 8.7, 0.9, 0, Math.PI * 2)
            ctx.fill()
        } else if (kind === "pause") {
            ctx.beginPath()
            ctx.moveTo(5.5, 4)
            ctx.lineTo(5.5, 12)
            ctx.moveTo(10.5, 4)
            ctx.lineTo(10.5, 12)
            ctx.stroke()
        } else if (kind === "shield") {
            ctx.beginPath()
            ctx.moveTo(8, 2)
            ctx.lineTo(13, 4.2)
            ctx.lineTo(13, 7.8)
            ctx.quadraticCurveTo(13, 12, 8, 14)
            ctx.quadraticCurveTo(3, 12, 3, 7.8)
            ctx.lineTo(3, 4.2)
            ctx.closePath()
            ctx.stroke()
        } else if (kind === "mic") {
            ctx.beginPath()
            ctx.roundedRect(5.8, 2, 4.4, 7.2, 2.2, 2.2)
            ctx.stroke()
            ctx.beginPath()
            ctx.arc(8, 7.5, 4.2, 0, Math.PI)
            ctx.moveTo(8, 11.7)
            ctx.lineTo(8, 14)
            ctx.moveTo(6, 14)
            ctx.lineTo(10, 14)
            ctx.stroke()
        }
    }

    // Row 1: Top Header (28px)
    RowLayout {
        Layout.fillWidth: true
        Layout.preferredHeight: 28
        spacing: 5

        // Profile selector pill
        Rectangle {
            id: profPill
            Layout.preferredHeight: 28
            Layout.maximumWidth: root.portrait ? 116 : 168
            implicitWidth: profRow.implicitWidth + 18
            radius: 14
            color: profArea.containsMouse ? Modes.tile2 : Modes.tile
            border.width: 1
            border.color: Modes.edge
            RowLayout {
                id: profRow
                anchors.centerIn: parent
                spacing: 5
                Rectangle {
                    width: 6; height: 6; radius: 3
                    color: root.present ? root.modeColor : Modes.dim
                }
                Text {
                    Layout.maximumWidth: root.portrait ? 74 : 122
                    text: root.service.profileLabel
                    textFormat: Text.PlainText
                    color: Modes.text
                    font.pixelSize: 11
                    font.bold: true
                    elide: Text.ElideRight
                }
                Text {
                    text: "▾"
                    textFormat: Text.PlainText
                    color: Modes.muted
                    font.pixelSize: 10
                }
            }
            MouseArea {
                id: profArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.navigate("profiles")
            }
        }

        Item { Layout.fillWidth: true }

        // Battery + Transport chip -> diagnostics
        Rectangle {
            Layout.preferredHeight: 28
            implicitWidth: battRow.implicitWidth + 16
            radius: 14
            color: battArea.containsMouse ? Modes.tile2 : Modes.tile
            border.width: 1
            border.color: Modes.edge
            RowLayout {
                id: battRow
                anchors.centerIn: parent
                spacing: 5
                // Mini Nothing battery icon
                Item {
                    visible: !root.portrait
                    width: 17; height: 9
                    Rectangle {
                        width: 15; height: 9; radius: 2
                        color: "transparent"
                        border.width: 1
                        border.color: Modes.muted
                        Rectangle {
                            x: 2; y: 2
                            width: Math.max(0, Math.round(11 * Math.min(1, root.batteryPct / 100)))
                            height: 5; radius: 1
                            color: root.present ? (root.batteryPct <= 20 ? Modes.danger : root.modeColor) : Modes.dim
                        }
                    }
                    Rectangle {
                        x: 15; y: 3; width: 2; height: 3; radius: 1
                        color: Modes.muted
                    }
                }
                Text {
                    text: !root.present ? "--"
                        : (root.portrait ? root.batteryPct + "%"
                           : root.batteryPct + "% · " + Modes.transport(root.snapshot?.transport))
                    textFormat: Text.PlainText
                    color: Modes.text
                    font.family: "monospace"
                    font.pixelSize: 10
                    font.bold: true
                }
            }
            MouseArea {
                id: battArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                ToolTip {
                    visible: battArea.containsMouse
                    text: root.service.t("电量与硬件诊断", "Battery & diagnostics")
                    delay: 280
                }
                onClicked: root.navigate("diagnostics")
            }
        }

        // Lightbar pill (horizontal only; vertical puts it in bottom bar)
        Rectangle {
            visible: !root.portrait
            Layout.preferredHeight: 28
            implicitWidth: ledRow.implicitWidth + 16
            radius: 14
            color: ledArea.containsMouse ? Modes.tile2 : Modes.tile
            border.width: 1
            border.color: Modes.edge
            RowLayout {
                id: ledRow
                anchors.centerIn: parent
                spacing: 5
                Rectangle {
                    width: 7; height: 7; radius: 4
                    color: root.lightbarColor
                }
                Text {
                    text: root.service.t("灯条", "LED")
                    textFormat: Text.PlainText
                    color: Modes.text
                    font.pixelSize: 11
                    font.bold: true
                }
            }
            MouseArea {
                id: ledArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.navigate("feel")
            }
        }

        // Radial HUD toggle circular button
        Rectangle {
            Layout.preferredWidth: 28
            Layout.preferredHeight: 28
            radius: 14
            color: root.compassOpen ? Modes.paper : (radArea.containsMouse ? Modes.tile2 : Modes.tile)
            border.width: 1
            border.color: root.compassOpen ? Modes.paper : Modes.edge
            Text {
                anchors.centerIn: parent
                text: "◎"
                textFormat: Text.PlainText
                color: root.compassOpen ? Modes.ink : (radArea.containsMouse ? Modes.text : Modes.muted)
                font.pixelSize: 13
                font.bold: true
            }
            MouseArea {
                id: radArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                ToolTip {
                    visible: radArea.containsMouse
                    text: root.service.t("切换无焦点轮盘 HUD", "Toggle radial HUD")
                    delay: 280
                }
                onClicked: root.service.send("radial_action", { action: root.compassOpen ? "close" : "open" })
            }
        }

        // Settings circular button
        Rectangle {
            Layout.preferredWidth: 28
            Layout.preferredHeight: 28
            radius: 14
            color: setArea.containsMouse ? Modes.tile2 : Modes.tile
            border.width: 1
            border.color: Modes.edge
            Text {
                anchors.centerIn: parent
                text: "⚙"
                textFormat: Text.PlainText
                color: setArea.containsMouse ? Modes.text : Modes.muted
                font.pixelSize: 13
            }
            MouseArea {
                id: setArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                ToolTip {
                    visible: setArea.containsMouse
                    text: root.service.t("软件设置", "Settings")
                    delay: 280
                }
                onClicked: root.navigate("settings")
            }
        }
    }

    // Row 2: Bento Grid (direct child of KeystonePeek so pollChip is nested exactly 1 level deep!)
    GridLayout {
        id: bentoGrid
        Layout.fillWidth: true
        columns: root.portrait ? 2 : 3
        columnSpacing: root.portrait ? 7 : 8
        rowSpacing: 7

        // Hero Dotted Mode Card
        DualOrb {
            Layout.row: 0
            Layout.column: 0
            Layout.columnSpan: root.portrait ? 2 : 1
            Layout.fillWidth: root.portrait
            Layout.preferredWidth: root.portrait ? -1 : 196
            Layout.preferredHeight: root.portrait ? 96 : 98
            service: root.service
            compact: root.portrait
            onInspect: root.navigate("diagnostics")
        }

        // Hide Physical / Mic Mute (Direct) Bento Tile
        Button {
            id: hideMicTile
            Layout.row: root.portrait ? 1 : 0
            Layout.column: root.portrait ? 0 : 1
            Layout.fillWidth: true
            Layout.preferredHeight: root.portrait ? 62 : 98
            readonly property bool active: root.isDirect
                ? (root.snapshot?.muted ?? false)
                : (root.snapshot?.hide_physical ?? false)
            readonly property string ledState: root.isDirect
                ? (active ? "MUT" : "LIVE")
                : (active ? "ON" : "OFF")
            enabled: root.service.online
            hoverEnabled: true
            leftPadding: 10
            rightPadding: 10
            topPadding: 8
            bottomPadding: 8
            onClicked: {
                if (root.isDirect) {
                    root.service.send("set_mic_mute", {
                        muted: !active,
                        target: root.snapshot?.mute_target ?? "controller"
                    })
                } else {
                    root.service.send("set_hide_physical", { enabled: !active })
                }
            }
            background: Rectangle {
                radius: root.portrait ? 14 : 16
                color: hideMicTile.active ? Modes.tile2 : Modes.tile
                border.width: 1
                border.color: hideMicTile.active
                    ? Qt.alpha(root.modeColor, 0.54)
                    : (hideMicTile.hovered ? "#4A5060" : Modes.edge)
            }
            contentItem: ColumnLayout {
                spacing: 4
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Canvas {
                        width: 12; height: 12
                        readonly property string iconKind: root.isDirect ? "mic" : "shield"
                        readonly property color iconColor: hideMicTile.active ? root.modeColor : Modes.muted
                        onIconKindChanged: requestPaint()
                        onIconColorChanged: requestPaint()
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.save()
                            ctx.scale(0.75, 0.75)
                            root.drawMiniIcon(ctx, iconKind, iconColor)
                            ctx.restore()
                        }
                    }
                    Text {
                        text: root.isDirect ? "MIC" : "HIDE"
                        textFormat: Text.PlainText
                        color: Modes.muted
                        font.family: "monospace"
                        font.pixelSize: 9
                        font.bold: true
                    }
                    Item { Layout.fillWidth: true }
                    Rectangle {
                        width: 6; height: 6; radius: 3
                        color: hideMicTile.active ? root.modeColor : Modes.dim
                    }
                }
                Item { Layout.fillHeight: true }
                GridLayout {
                    Layout.fillWidth: true
                    columns: root.portrait ? 2 : 1
                    rowSpacing: 5
                    columnSpacing: 4
                    Text {
                        text: root.isDirect
                            ? (root.portrait ? root.service.t("静麦", "Mic") : root.service.t("手柄静麦", "Mic mute"))
                            : (root.portrait ? root.service.t("隐藏", "Hide") : root.service.t("隐藏实体", "Hide phys"))
                        textFormat: Text.PlainText
                        color: hideMicTile.active ? Modes.text : Modes.muted
                        font.pixelSize: 11
                        font.bold: true
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    Canvas {
                        readonly property real px: root.portrait ? 1.55 : 1.85
                        readonly property string str: hideMicTile.ledState
                        readonly property color col: hideMicTile.active ? root.modeColor : Modes.text
                        Layout.preferredWidth: Math.ceil(Modes.measureLed5x7(str, px).w)
                        Layout.preferredHeight: Math.ceil(Modes.measureLed5x7(str, px).h)
                        antialiasing: true
                        onStrChanged: requestPaint()
                        onColChanged: requestPaint()
                        onPxChanged: requestPaint()
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            Modes.drawLed5x7(ctx, str, 0, 0, px, col, "rgba(53,58,71,0.38)")
                        }
                    }
                }
            }
        }

        // High-Frequency USB Polling Chip (MUST preserve overclocked / active / text("1000") / contentItem contract!)
        Button {
            id: pollChip
            Layout.row: root.portrait ? 1 : 0
            Layout.column: root.portrait ? 1 : 2
            Layout.fillWidth: true
            Layout.preferredHeight: root.portrait ? 62 : 98
            readonly property var pollInfo: root.service.pollInfo
            readonly property bool canToggle: !!(pollInfo?.can_toggle || pollInfo?.simulated)
            readonly property bool overclocked: pollInfo?.active_module_jspoll === 1
            readonly property int hz: root.snapshot?.polling.hz ?? pollInfo?.measured_hz ?? 0
            readonly property bool active: canToggle && overclocked
            enabled: root.service.online && !root.service.pollingBusy
            hoverEnabled: true
            leftPadding: 10
            rightPadding: 10
            topPadding: 8
            bottomPadding: 8
            text: root.service.pollingBusy ? root.service.t("切换中…", "Switching…")
                : canToggle
                  ? (overclocked ? "1000Hz ON" : "1000Hz OC")
                : Modes.transport(root.snapshot?.transport) + " · " + (hz ? hz + " Hz" : "—")
            ToolTip {
                visible: pollChip.hovered
                text: (pollChip.canToggle
                    ? root.service.t("一键切换手柄 USB 1000Hz 超频", "Toggle USB 1000Hz controller overclock")
                    : root.service.t("点击查看轮询诊断", "Open polling diagnostics"))
                    + (pollChip.hz > 0 ? "\n" + Modes.transport(root.snapshot?.transport) + " · " + pollChip.hz + " Hz" : "")
                delay: 280
            }
            onClicked: {
                if (canToggle)
                    root.service.setUsbPolling(!overclocked)
                else
                    root.navigate("diagnostics")
            }
            background: Rectangle {
                radius: root.portrait ? 14 : 16
                color: pollChip.active ? Modes.tile2 : Modes.tile
                border.width: 1
                border.color: pollChip.active
                    ? Qt.alpha(root.modeColor, 0.54)
                    : (pollChip.hovered ? "#4A5060" : Modes.edge)
            }
            contentItem: Item {
                readonly property bool truncated: pollLabel.truncated
                implicitWidth: Math.min(pollChip.availableWidth, Math.max(pollHead.implicitWidth, pollLed.implicitWidth))
                implicitHeight: pollCol.implicitHeight

                ColumnLayout {
                    id: pollCol
                    anchors.fill: parent
                    spacing: 4

                    RowLayout {
                        id: pollHead
                        Layout.fillWidth: true
                        spacing: 3
                        Text {
                            text: pollChip.active ? "⚡ OC" : "⚡ POLL"
                            textFormat: Text.PlainText
                            color: pollChip.active ? root.modeColor : Modes.muted
                            font.family: "monospace"
                            font.pixelSize: 9
                            font.bold: true
                        }
                        Item { Layout.fillWidth: true }
                        Rectangle {
                            width: 18; height: 18; radius: 9
                            color: pollDiagArea.containsMouse ? Modes.paper : Modes.surface
                            border.width: 1
                            border.color: pollDiagArea.containsMouse ? Modes.paper : Modes.edge
                            Text {
                                anchors.centerIn: parent
                                text: "›"
                                textFormat: Text.PlainText
                                color: pollDiagArea.containsMouse ? Modes.ink : Modes.muted
                                font.pixelSize: 11
                                font.bold: true
                            }
                            MouseArea {
                                id: pollDiagArea
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: mouse => {
                                    mouse.accepted = true
                                    root.navigate("diagnostics")
                                }
                            }
                        }
                    }

                    Item { Layout.fillHeight: true }

                    Text {
                        id: pollLabel
                        visible: !root.portrait
                        text: root.service.t("高频轮询", "Polling")
                        textFormat: Text.PlainText
                        color: pollChip.active ? Modes.text : Modes.muted
                        font.pixelSize: 11
                        font.bold: true
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }

                    Canvas {
                        id: pollLed
                        readonly property real px: root.portrait ? 1.55 : 1.80
                        readonly property string codeStr: !root.present ? "----"
                            : pollChip.canToggle ? (pollChip.overclocked ? "1KHZ" : "250H")
                            : (pollChip.hz >= 900 ? "1KHZ" : (pollChip.hz > 0 ? pollChip.hz + "H" : "----"))
                        readonly property color col: pollChip.active ? root.modeColor : Modes.text
                        Layout.preferredWidth: Math.ceil(Modes.measureLed5x7(codeStr, px).w)
                        Layout.preferredHeight: Math.ceil(Modes.measureLed5x7(codeStr, px).h)
                        antialiasing: true
                        onCodeStrChanged: requestPaint()
                        onColChanged: requestPaint()
                        onPxChanged: requestPaint()
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            Modes.drawLed5x7(ctx, codeStr, 0, 0, px, col, "rgba(53,58,71,0.38)")
                        }
                    }
                }
            }
        }
    }

    // Row 3: Framed Dual Dotted Sliders (Rumble + Speaker Auto)
    Rectangle {
        Layout.fillWidth: true
        Layout.preferredHeight: root.portrait ? 64 : 62
        radius: 15
        color: Modes.tile
        border.width: 1
        border.color: Modes.edge
        enabled: root.service.online

        ColumnLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 10
            anchors.topMargin: 5
            anchors.bottomMargin: 5
            spacing: 2

            // Rumble slider row
            RowLayout {
                Layout.fillWidth: true
                spacing: 6
                Rectangle {
                    id: rmbMute
                    property int previous: 100
                    readonly property bool muted: root.service.rumble === 0
                    Layout.preferredWidth: 22
                    Layout.preferredHeight: 22
                    radius: 11
                    color: rmbArea.containsMouse ? Modes.tile2 : "transparent"
                    Text {
                        anchors.centerIn: parent
                        text: rmbMute.muted ? "Ⅱ" : "∿"
                        textFormat: Text.PlainText
                        color: rmbMute.muted ? Modes.danger : Modes.muted
                        font.pixelSize: 12
                        font.bold: true
                    }
                    MouseArea {
                        id: rmbArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        ToolTip {
                            visible: rmbArea.containsMouse
                            text: root.service.t("震动强度 · 点击静音/恢复", "Rumble · click to mute/restore")
                            delay: 260
                        }
                        onClicked: {
                            if (!rmbMute.muted)
                                rmbMute.previous = Math.max(10, root.service.rumble)
                            root.service.send("set_rumble", { percent: rmbMute.muted ? rmbMute.previous : 0 })
                        }
                    }
                }
                Level {
                    id: rumble
                    Layout.fillWidth: true
                    compact: true
                    hideLabel: root.portrait
                    label: root.service.t("震动", "Rmb")
                    current: root.service.rumble
                    accent: root.modeColor
                    onCommit: amount => root.service.send("set_rumble", { percent: amount })
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: Qt.alpha(Modes.edge, 0.65)
            }

            // Speaker slider + Auto toggle row
            RowLayout {
                Layout.fillWidth: true
                spacing: 6
                Rectangle {
                    id: spkMute
                    property int previous: 50
                    readonly property bool muted: root.service.speaker === 0
                    Layout.preferredWidth: 22
                    Layout.preferredHeight: 22
                    radius: 11
                    color: spkArea.containsMouse ? Modes.tile2 : "transparent"
                    Text {
                        anchors.centerIn: parent
                        text: spkMute.muted ? "×" : "♪"
                        textFormat: Text.PlainText
                        color: spkMute.muted ? Modes.danger : Modes.muted
                        font.pixelSize: 12
                        font.bold: true
                    }
                    MouseArea {
                        id: spkArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        ToolTip {
                            visible: spkArea.containsMouse
                            text: root.service.t("手柄扬声器 · 点击静音/恢复", "Speaker · click to mute/restore")
                            delay: 260
                        }
                        onClicked: {
                            if (!spkMute.muted && root.service.speaker > 0)
                                spkMute.previous = root.service.speaker
                            root.service.send("set_speaker_volume", { percent: spkMute.muted ? spkMute.previous : 0 })
                        }
                    }
                }
                Level {
                    id: speaker
                    Layout.fillWidth: true
                    compact: true
                    hideLabel: root.portrait
                    hideValue: true
                    label: root.service.t("扬声", "Spk")
                    current: root.service.mirroredSpeaker >= 0 ? root.service.mirroredSpeaker : root.service.speaker
                    autoText: root.service.t("自动", "Auto")
                    accent: root.modeColor
                    onCommit: amount => root.service.send("set_speaker_volume", { percent: amount })
                }
                Rectangle {
                    id: autoBtn
                    property int previous: 50
                    readonly property bool isAuto: root.service.speaker < 0
                    Layout.preferredWidth: 38
                    Layout.preferredHeight: 20
                    radius: 6
                    color: isAuto ? Qt.alpha(root.modeColor, 0.18) : (autoArea.containsMouse ? Modes.tile2 : "transparent")
                    border.width: isAuto ? 1 : 0
                    border.color: Qt.alpha(root.modeColor, 0.48)
                    Text {
                        anchors.centerIn: parent
                        text: autoBtn.isAuto ? root.service.t("自动", "Auto") : Math.max(0, root.service.speaker) + "%"
                        textFormat: Text.PlainText
                        color: autoBtn.isAuto ? root.modeColor : Modes.muted
                        font.family: autoBtn.isAuto ? "" : "monospace"
                        font.pixelSize: 10
                        font.bold: autoBtn.isAuto
                    }
                    MouseArea {
                        id: autoArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        ToolTip {
                            visible: autoArea.containsMouse
                            text: root.service.t("跟随系统音量", "Follow system volume")
                            delay: 260
                        }
                        onClicked: {
                            if (!autoBtn.isAuto)
                                autoBtn.previous = Math.max(10, root.service.speaker)
                            if (root.snapshot?.active_profile_id)
                                root.service.patchProfile({ speaker_volume: autoBtn.isAuto ? autoBtn.previous : -1 }, root.snapshot.active_profile_id)
                        }
                    }
                }
            }
        }
    }

    // Row 4: Option B Hardware Squircle Keycaps + Top-Right LED Pinhole (1x4 horizontal, 2x2 vertical)
    GridLayout {
        Layout.fillWidth: true
        columns: root.portrait ? 2 : 4
        columnSpacing: 7
        rowSpacing: 7
        uniformCellWidths: true

        Repeater {
            model: root.keycapModel
            delegate: Rectangle {
                id: keycap
                required property var modelData
                readonly property bool isOn: modelData.active
                readonly property bool isNav: modelData.navOnly
                Layout.fillWidth: true
                Layout.preferredHeight: root.portrait ? 65 : 64
                radius: 15
                color: isOn ? Modes.tile2 : Modes.tile
                border.width: 1
                border.color: isOn
                    ? Qt.alpha(root.modeColor, 0.56)
                    : (capArea.containsMouse ? "#4A5060" : Modes.edge)
                scale: capArea.pressed ? 0.96 : 1
                Behavior on scale { NumberAnimation { duration: 110; easing.type: Easing.OutCubic } }
                Behavior on border.color { ColorAnimation { duration: 140 } }

                ColumnLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 9
                    anchors.rightMargin: 9
                    anchors.topMargin: 8
                    anchors.bottomMargin: 8
                    spacing: 2

                    // Top row: crisp vector icon left + 6px hardware LED pinhole right
                    RowLayout {
                        Layout.fillWidth: true
                        Canvas {
                            width: 16; height: 16
                            antialiasing: true
                            readonly property string iconKind: keycap.modelData.icon
                            readonly property color iconColor: keycap.isOn ? root.modeColor : (keycap.isNav || capArea.containsMouse ? Modes.text : Modes.muted)
                            onIconKindChanged: requestPaint()
                            onIconColorChanged: requestPaint()
                            onVisibleChanged: if (visible) requestPaint()
                            Component.onCompleted: requestPaint()
                            onPaint: root.drawMiniIcon(getContext("2d"), iconKind, iconColor)
                        }
                        Item { Layout.fillWidth: true }
                        // Hardware LED Pinhole
                        Rectangle {
                            width: 6; height: 6; radius: 3
                            color: keycap.isOn ? root.modeColor : Modes.surface
                            border.width: 1
                            border.color: keycap.isOn ? root.modeColor : Modes.edge
                        }
                    }

                    Item { Layout.fillHeight: true }

                    // Bottom label + mono status readout
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            text: keycap.modelData.label
                            textFormat: Text.PlainText
                            color: keycap.isOn || keycap.isNav || capArea.containsMouse ? Modes.text : Modes.muted
                            font.pixelSize: 11
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Text {
                            text: keycap.modelData.sub
                            textFormat: Text.PlainText
                            color: keycap.isOn ? Modes.muted : Modes.dim
                            font.family: "monospace"
                            font.pixelSize: 9
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }

                MouseArea {
                    id: capArea
                    anchors.fill: parent
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    ToolTip {
                        visible: capArea.containsMouse
                        text: keycap.modelData.navOnly
                            ? root.service.t("点击打开 " + keycap.modelData.label, "Open " + keycap.modelData.label)
                            : root.service.t("左键切换 · 右键打开详情页", "Left-click toggle · Right-click details")
                        delay: 280
                    }
                    onClicked: mouse => {
                        if (mouse.button === Qt.RightButton && keycap.modelData.drawer)
                            root.navigate(keycap.modelData.drawer)
                        else
                            root.activateKeycap(keycap.modelData)
                    }
                }
            }
        }
    }

    // Row 5 (Vertical / Rail Footer Bar, 28px)
    RowLayout {
        visible: root.portrait
        Layout.fillWidth: true
        Layout.preferredHeight: 28
        spacing: 6

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 28
            radius: 14
            color: vLedArea.containsMouse ? Modes.tile2 : Modes.tile
            border.width: 1
            border.color: Modes.edge
            RowLayout {
                anchors.centerIn: parent
                spacing: 5
                Rectangle { width: 7; height: 7; radius: 4; color: root.lightbarColor }
                Text {
                    text: root.service.t("灯条色彩", "Lightbar")
                    textFormat: Text.PlainText
                    color: Modes.text
                    font.pixelSize: 11
                    font.bold: true
                }
            }
            MouseArea {
                id: vLedArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.navigate("feel")
            }
        }

        Pill {
            visible: !root.rail
            Layout.preferredHeight: 28
            implicitHeight: 28
            solid: true
            active: true
            accent: Modes.paper
            text: root.service.t("大舱 ↘", "Hub ↘")
            onClicked: root.navigate("")
        }

        Pill {
            visible: root.rail
            Layout.preferredHeight: 28
            implicitHeight: 28
            enabled: root.service.online
            accent: root.modeColor
            text: root.service.t("测试震动", "Rumble")
            onClicked: root.service.test("haptics_both")
        }
    }
}
