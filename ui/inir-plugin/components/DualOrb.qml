pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import "Modes.js" as Modes

// Overlapping Tactile Jewel dual-orb stage matching DualFusion's signature Venn composition.
Item {
    id: root
    required property var service
    property bool showArc: true
    signal inspect()
    implicitHeight: 164
    readonly property var stateData: service.snapshot
    readonly property bool present: service.present
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool edge: stateData?.model === "dualsense_edge"
    readonly property color inputColor: paused ? Modes.slate : !present ? "#4B5263" : edge ? "#9333EA" : "#4285F4"
    readonly property string mode: stateData?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property color outputColor: paused ? Modes.slate : protocol.color
    property real split: paused ? 7 : 0
    Behavior on split { NumberAnimation { duration: 190; easing.type: Easing.OutBack } }

    HoverHandler { id: stageHover }

    component Ripple: Rectangle {
        id: ripple
        anchors.centerIn: parent
        width: 86
        height: width
        radius: width / 2
        color: "transparent"
        border.width: 2
        opacity: 0
        Connections {
            target: root.service
            function onPulse(): void { wave.restart() }
        }
        ParallelAnimation {
            id: wave
            NumberAnimation { target: ripple; property: "scale"; from: 1; to: 1.7; duration: 540; easing.type: Easing.OutQuad }
            NumberAnimation { target: ripple; property: "opacity"; from: 0.9; to: 0; duration: 540 }
        }
    }

    // Centered overlapping Venn pair
    Item {
        id: orbs
        anchors.horizontalCenter: parent.horizontalCenter
        y: 6
        width: 158
        height: 128

        // Left-back Input Orb (DualSense cobalt / Edge orchid / waiting hollow ring)
        Item {
            id: input
            x: 10 - root.split
            y: 4 - root.split
            width: 104
            height: 104
            readonly property var battery: root.stateData?.battery
            property real level: (battery?.percent ?? 0) / 100
            Behavior on level { NumberAnimation { duration: 360; easing.type: Easing.OutCubic } }

            Ripple { border.color: root.inputColor }

            // Outer 270° battery gauge arc
            Canvas {
                anchors.fill: parent
                readonly property real progress: input.level
                readonly property color tint: root.paused ? Modes.slate : root.edge ? "#C084FC" : "#60A5FA"
                readonly property bool connected: root.present
                onProgressChanged: requestPaint()
                onTintChanged: requestPaint()
                onConnectedChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    ctx.lineWidth = 3.6
                    ctx.lineCap = "round"
                    const start = Math.PI * 0.62
                    const span = Math.PI * 1.48
                    ctx.strokeStyle = "#393D47"
                    ctx.beginPath()
                    ctx.arc(52, 52, 49, start, start + span)
                    ctx.stroke()
                    if (connected && progress > 0) {
                        ctx.strokeStyle = tint
                        ctx.beginPath()
                        ctx.arc(52, 52, 49, start, start + span * Math.min(1, progress))
                        ctx.stroke()
                    }
                }
            }

            Rectangle {
                anchors.centerIn: parent
                width: 82
                height: 82
                radius: 41
                color: root.present ? "transparent" : "#25272F"
                border.width: root.present ? 0 : 2
                border.color: "#4C5261"
                gradient: root.present ? filledGrad : null

                Gradient {
                    id: filledGrad
                    GradientStop { position: 0.0; color: Qt.lighter(root.inputColor, 1.18) }
                    GradientStop { position: 0.62; color: root.inputColor }
                    GradientStop { position: 1.0; color: Qt.darker(root.inputColor, 1.32) }
                }

                Text {
                    anchors.centerIn: parent
                    anchors.horizontalCenterOffset: -6
                    anchors.verticalCenterOffset: -4
                    visible: !root.present || root.edge
                    text: !root.present ? "···" : "E"
                    font.pixelSize: 18
                    font.bold: true
                    color: root.present ? "#F8FAFC" : "#7E8699"
                }
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                hoverEnabled: true
                ToolTip.visible: containsMouse
                ToolTip.text: root.service.t("点击打开硬件测试与延迟直方图", "Hardware tests and latency histogram")
                onClicked: root.inspect()
            }
        }

        // Crisp battery percentage under left orb
        Text {
            x: 36 - root.split
            y: 108
            text: input.battery ? input.battery.percent + "%" + (input.battery.charging ? "⚡" : "") : "—"
            color: root.present ? (root.edge ? "#C084FC" : "#60A5FA") : "#6B7280"
            font.pixelSize: 12
            font.bold: true
        }

        // Right-front Output Orb (overlapping lower-right with dark cutout rim)
        Item {
            id: output
            x: 66 + root.split
            y: 36 + root.split
            width: 88
            height: 88
            property var shown: Modes.find(root.mode)
            property var previous: Modes.find(root.mode)
            property int direction: 1
            property real phase: 1

            Connections {
                target: root
                function onModeChanged(): void {
                    output.previous = output.shown
                    output.shown = Modes.find(root.mode)
                    roll.restart()
                }
            }

            NumberAnimation {
                id: roll
                target: output
                property: "phase"
                from: 0
                to: 1
                duration: 270
                easing.type: Easing.InOutCubic
            }

            // Cutout rim separating front orb from back orb cleanly
            Rectangle {
                anchors.centerIn: parent
                width: 92
                height: 92
                radius: 46
                color: "#1E2025"
            }

            Ripple { border.color: root.outputColor }

            Canvas {
                id: orbCanvas
                anchors.fill: parent
                opacity: root.present ? 1.0 : 0.78
                readonly property var protocol: output.phase < 0.5 ? output.previous : output.shown
                readonly property color tint: root.paused ? Modes.slate : protocol.color
                scale: 0.20 + 0.80 * Math.abs(2 * output.phase - 1)
                onProtocolChanged: requestPaint()
                onTintChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const cx = width / 2
                    const cy = height / 2
                    if (protocol.key === "direct") {
                        // Exact DualFusion Direct style: dark smoked core + aurora cyan ring + center dot
                        ctx.fillStyle = "#262B30"
                        ctx.beginPath()
                        ctx.arc(cx, cy, 40, 0, Math.PI * 2)
                        ctx.fill()
                        ctx.lineWidth = 7.5
                        ctx.strokeStyle = tint
                        ctx.beginPath()
                        ctx.arc(cx, cy, 37.5, 0, Math.PI * 2)
                        ctx.stroke()
                        ctx.fillStyle = tint
                        ctx.beginPath()
                        ctx.arc(cx, cy, 5.5, 0, Math.PI * 2)
                        ctx.fill()
                    } else {
                        ctx.beginPath()
                        ctx.arc(cx, cy, 41, 0, Math.PI * 2)
                        ctx.clip()
                        const gloss = ctx.createRadialGradient(cx - 12, cy - 16, 4, cx, cy, 48)
                        gloss.addColorStop(0, Qt.lighter(tint, 1.24))
                        gloss.addColorStop(0.62, tint)
                        gloss.addColorStop(1, Qt.darker(tint, 1.35))
                        ctx.fillStyle = gloss
                        ctx.fillRect(0, 0, width, height)
                    }
                }
            }

            // Rolling pure-white protocol glyph (hidden for Direct since ring+dot is the glyph)
            Item {
                anchors.centerIn: parent
                width: 58
                height: 58
                clip: true
                opacity: root.present ? 1.0 : 0.85
                Repeater {
                    model: 2
                    delegate: Text {
                        required property int index
                        readonly property var itemMode: index ? output.shown : output.previous
                        width: 58
                        height: 58
                        y: (index - output.phase) * 58 * output.direction
                        visible: itemMode.key !== "direct"
                        text: itemMode.glyph
                        color: "#FFFFFF"
                        font.pixelSize: 34
                        font.bold: true
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }

            MouseArea {
                anchors.fill: parent
                enabled: root.service.online
                cursorShape: Qt.PointingHandCursor
                hoverEnabled: true
                ToolTip.visible: containsMouse
                ToolTip.text: root.service.t("单击或滚轮切换输出协议", "Click or scroll to change output")
                onClicked: root.service.mode(Modes.next(root.mode, 1).key)
                onWheel: wheel => {
                    if (wheel.angleDelta.y !== 0) {
                        output.direction = wheel.angleDelta.y < 0 ? 1 : -1
                        root.service.mode(Modes.next(root.mode, output.direction).key)
                    }
                }
            }
        }
    }

    // Hover protocol list cleanly aligned on the right margin
    Item {
        anchors.right: parent.right
        y: 6
        visible: root.showArc
        width: 98
        height: 150
        ProtocolArc {
            anchors.fill: parent
            selected: root.mode
            expanded: stageHover.hovered && root.service.online
            onChosen: key => root.service.mode(key)
        }
    }

    // Centered hero label: DualSense → Xbox 360
    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 140
        spacing: 7
        Text {
            text: !root.present ? root.service.t("等待连接", "Waiting") : root.edge ? "DualSense Edge" : "DualSense"
            color: root.present ? "#F3F4F6" : "#9CA3AF"
            font.pixelSize: 15
            font.bold: true
        }
        Text {
            text: "→"
            color: "#6B7280"
            font.pixelSize: 14
        }
        Text {
            text: root.service.modeName(root.protocol.key)
            color: root.outputColor
            font.pixelSize: 15
            font.bold: true
        }
    }
}
