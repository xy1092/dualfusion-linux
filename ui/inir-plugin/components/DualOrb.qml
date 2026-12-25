pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import "Modes.js" as Modes

// Overlapping matte-satin lacquer dual-orb stage (clean industrial finish, zero glossy glare).
Item {
    id: root
    required property var service
    property bool showArc: true
    property color cutoutColor: "#181A21"
    signal inspect()
    implicitHeight: 164
    readonly property var stateData: service.snapshot
    readonly property bool present: service.present
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool edge: stateData?.model === "dualsense_edge"
    readonly property color inputColor: paused ? Modes.slate : !present ? "#3A3F4B" : edge ? "#8B4BD6" : "#3B6CE6"
    readonly property string mode: stateData?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property color outputColor: paused ? Modes.slate : protocol.color
    property real split: paused ? 7 : 0
    Behavior on split { NumberAnimation { duration: 190; easing.type: Easing.OutBack } }

    HoverHandler { id: stageHover }

    component Ripple: Rectangle {
        id: ripple
        anchors.centerIn: parent
        width: 84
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
            NumberAnimation { target: ripple; property: "scale"; from: 1; to: 1.65; duration: 520; easing.type: Easing.OutQuad }
            NumberAnimation { target: ripple; property: "opacity"; from: 0.78; to: 0; duration: 520 }
        }
    }

    // Balanced Venn composition
    Item {
        id: orbs
        anchors.horizontalCenter: parent.horizontalCenter
        y: 6
        width: 158
        height: 126

        // Left-back Input Orb (velvety matte-lacquer sphere)
        Item {
            id: input
            x: 8 - root.split
            y: 4 - root.split
            width: 100
            height: 100
            readonly property var battery: root.stateData?.battery
            property real level: (battery?.percent ?? 0) / 100
            Behavior on level { NumberAnimation { duration: 360; easing.type: Easing.OutCubic } }

            Ripple { border.color: root.inputColor }

            // Clean matte battery arc
            Canvas {
                anchors.fill: parent
                antialiasing: true
                readonly property real progress: input.level
                readonly property color tint: root.paused ? Modes.slate : root.edge ? "#B884F5" : "#6B9BF5"
                readonly property bool connected: root.present
                onProgressChanged: requestPaint()
                onTintChanged: requestPaint()
                onConnectedChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    ctx.lineWidth = 3.2
                    ctx.lineCap = "round"
                    const start = Math.PI * 0.64
                    const span = Math.PI * 1.46
                    ctx.strokeStyle = "#323642"
                    ctx.beginPath()
                    ctx.arc(50, 50, 47, start, start + span)
                    ctx.stroke()
                    if (connected && progress > 0) {
                        ctx.strokeStyle = tint
                        ctx.beginPath()
                        ctx.arc(50, 50, 47, start, start + span * Math.min(1, progress))
                        ctx.stroke()
                    }
                }
            }

            // Matte satin sphere (soft diffused top-left to bottom-right lacquer finish)
            Canvas {
                anchors.centerIn: parent
                width: 80
                height: 80
                antialiasing: true
                readonly property color tint: root.inputColor
                readonly property bool connected: root.present
                onTintChanged: requestPaint()
                onConnectedChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const cx = 40, cy = 40, r = 38.5
                    ctx.beginPath()
                    ctx.arc(cx, cy, r, 0, Math.PI * 2)
                    if (connected) {
                        const coat = ctx.createLinearGradient(12, 8, 68, 72)
                        coat.addColorStop(0, Qt.lighter(tint, 1.09))
                        coat.addColorStop(0.52, tint)
                        coat.addColorStop(1, Qt.darker(tint, 1.18))
                        ctx.fillStyle = coat
                        ctx.fill()

                        const rim = ctx.createLinearGradient(10, 8, 70, 72)
                        rim.addColorStop(0, "#2EFFFFFF")
                        rim.addColorStop(0.5, "#0AFFFFFF")
                        rim.addColorStop(1, "#24000000")
                        ctx.lineWidth = 1.2
                        ctx.strokeStyle = rim
                        ctx.stroke()
                    } else {
                        const idle = ctx.createLinearGradient(12, 8, 68, 72)
                        idle.addColorStop(0, "#292D36")
                        idle.addColorStop(1, "#1D2028")
                        ctx.fillStyle = idle
                        ctx.fill()
                        ctx.lineWidth = 1.5
                        ctx.strokeStyle = "#3E4350"
                        ctx.stroke()
                    }
                }

                Text {
                    anchors.centerIn: parent
                    anchors.horizontalCenterOffset: -6
                    anchors.verticalCenterOffset: -3
                    visible: !root.present || root.edge
                    text: !root.present ? "···" : "E"
                    font.pixelSize: 17
                    font.bold: true
                    color: root.present ? "#F1F5F9" : "#7A8294"
                }
            }

            MouseArea {
                id: inputArea
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                hoverEnabled: true
                ToolTip {
                    visible: inputArea.containsMouse
                    text: root.service.t("点击打开硬件测试与延迟直方图", "Hardware tests and latency histogram")
                    delay: 240
                }
                onClicked: root.inspect()
            }
        }

        // Clean battery percentage under left orb
        Text {
            x: 34 - root.split
            y: 106
            text: input.battery ? input.battery.percent + "%" + (input.battery.charging ? "⚡" : "") : "—"
            color: root.present ? (root.edge ? "#C497F7" : "#7DA7F6") : "#6B7280"
            font.pixelSize: 12
            font.bold: true
        }

        // Right-front Output Orb (overlapping lower-right with crisp matte cutout)
        Item {
            id: output
            x: 64 + root.split
            y: 32 + root.split
            width: 86
            height: 86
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
                duration: 250
                easing.type: Easing.InOutCubic
            }

            // Crisp matte separation rim matching active surface
            Rectangle {
                anchors.centerIn: parent
                width: 90
                height: 90
                radius: 45
                color: root.cutoutColor
            }

            Ripple { border.color: root.outputColor }

            Canvas {
                id: orbCanvas
                anchors.fill: parent
                antialiasing: true
                opacity: root.present ? 1.0 : 0.80
                readonly property var protocol: output.phase < 0.5 ? output.previous : output.shown
                readonly property color tint: root.paused ? Modes.slate : protocol.color
                scale: 0.22 + 0.78 * Math.abs(2 * output.phase - 1)
                onProtocolChanged: requestPaint()
                onTintChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const cx = 43, cy = 43, r = 39.5
                    if (protocol.key === "direct") {
                        // Matte charcoal-slate disc + anodized matte protocol ring + crisp center pin
                        const core = ctx.createLinearGradient(12, 10, 74, 76)
                        core.addColorStop(0, "#272C35")
                        core.addColorStop(1, "#1C2027")
                        ctx.beginPath()
                        ctx.arc(cx, cy, r, 0, Math.PI * 2)
                        ctx.fillStyle = core
                        ctx.fill()

                        const ring = ctx.createLinearGradient(10, 10, 76, 76)
                        ring.addColorStop(0, Qt.lighter(tint, 1.08))
                        ring.addColorStop(1, Qt.darker(tint, 1.12))
                        ctx.lineWidth = 5.5
                        ctx.strokeStyle = ring
                        ctx.beginPath()
                        ctx.arc(cx, cy, 36.2, 0, Math.PI * 2)
                        ctx.stroke()

                        ctx.beginPath()
                        ctx.arc(cx, cy, 5.2, 0, Math.PI * 2)
                        ctx.fillStyle = tint
                        ctx.fill()
                    } else {
                        // Velvety matte-lacquer protocol sphere
                        ctx.beginPath()
                        ctx.arc(cx, cy, r, 0, Math.PI * 2)
                        const coat = ctx.createLinearGradient(12, 10, 74, 76)
                        coat.addColorStop(0, Qt.lighter(tint, 1.09))
                        coat.addColorStop(0.52, tint)
                        coat.addColorStop(1, Qt.darker(tint, 1.18))
                        ctx.fillStyle = coat
                        ctx.fill()

                        const rim = ctx.createLinearGradient(10, 8, 76, 76)
                        rim.addColorStop(0, "#2CFFFFFF")
                        rim.addColorStop(0.5, "#08FFFFFF")
                        rim.addColorStop(1, "#26000000")
                        ctx.lineWidth = 1.2
                        ctx.strokeStyle = rim
                        ctx.stroke()
                    }
                }
            }

            // Crisp pure-white protocol glyph
            Item {
                anchors.centerIn: parent
                width: 56
                height: 56
                clip: true
                opacity: root.present ? 1.0 : 0.85
                Repeater {
                    model: 2
                    delegate: Text {
                        required property int index
                        readonly property var itemMode: index ? output.shown : output.previous
                        width: 56
                        height: 56
                        y: (index - output.phase) * 56 * output.direction
                        visible: itemMode.key !== "direct"
                        text: itemMode.glyph
                        color: "#F8FAFC"
                        font.pixelSize: 32
                        font.bold: true
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }

            MouseArea {
                id: outputArea
                anchors.fill: parent
                enabled: root.service.online
                cursorShape: Qt.PointingHandCursor
                hoverEnabled: true
                ToolTip {
                    visible: outputArea.containsMouse
                    text: root.service.t("单击或滚轮切换输出协议", "Click or scroll to change output")
                    delay: 240
                }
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
            font.pixelSize: 14
            font.bold: true
        }
        Text {
            text: "→"
            color: "#6B7280"
            font.pixelSize: 13
        }
        Text {
            text: Modes.label(root.protocol, root.service.english)
            color: root.outputColor
            font.pixelSize: 14
            font.bold: true
        }
    }
}
