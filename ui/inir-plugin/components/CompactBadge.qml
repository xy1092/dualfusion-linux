pragma ComponentBehavior: Bound

import QtQuick
import "Modes.js" as Modes

// One badge for the edge, hub and compass. Only the layout turns, never the glyph.
Item {
    id: root
    required property var service
    property string mode: service.snapshot?.effective_mode ?? "direct"
    property bool vertical: false
    readonly property var protocol: Modes.find(mode)
    readonly property var battery: service.radial?.battery ?? service.snapshot?.battery
    readonly property color tint: !service.present || service.snapshot.paused ? Modes.slate
                                 : service.snapshot.model === "dualsense_edge" ? "#C084FC" : "#60A5FA"
    implicitWidth: vertical ? 40 : 68
    implicitHeight: vertical ? 68 : 40

    Canvas {
        width: 40
        height: 40
        rotation: root.vertical ? 90 : 0
        readonly property int level: root.battery?.percent ?? 0
        readonly property color tint: root.tint
        onLevelChanged: requestPaint()
        onTintChanged: requestPaint()
        onVisibleChanged: if (visible) requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            const start = Math.PI * 0.75
            ctx.lineCap = "round"
            ctx.lineWidth = 2
            ctx.beginPath()
            ctx.arc(20, 20, 18, start, start + Math.PI * 1.5)
            ctx.strokeStyle = "#464B57"
            ctx.stroke()
            if (level > 0) {
                ctx.beginPath()
                ctx.arc(20, 20, 18, start, start + Math.PI * 1.5 * level / 100)
                ctx.strokeStyle = tint
                ctx.stroke()
            }
        }
    }

    Canvas {
        x: 5; y: 5
        width: 30; height: 30
        antialiasing: true
        readonly property color tint: root.tint
        readonly property bool connected: root.service.present
        onTintChanged: requestPaint()
        onConnectedChanged: requestPaint()
        onVisibleChanged: if (visible) requestPaint()
        Component.onCompleted: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            ctx.beginPath()
            ctx.arc(15, 15, 14, 0, Math.PI * 2)
            if (connected) {
                const gloss = ctx.createRadialGradient(10, 9, 2, 15, 15, 17)
                gloss.addColorStop(0, Qt.lighter(tint, 1.24))
                gloss.addColorStop(0.6, tint)
                gloss.addColorStop(1, Qt.darker(tint, 1.38))
                ctx.fillStyle = gloss
                ctx.fill()
            } else {
                const idle = ctx.createRadialGradient(11, 10, 2, 15, 15, 16)
                idle.addColorStop(0, "#2C303B")
                idle.addColorStop(1, "#1F222A")
                ctx.fillStyle = idle
                ctx.fill()
                ctx.lineWidth = 1.5
                ctx.strokeStyle = "#4C5261"
                ctx.stroke()
            }
        }
        Text {
            anchors.centerIn: parent
            text: root.battery?.charging ? "ϟ" : root.service.present ? "" : "···"
            color: root.service.present ? "white" : "#7E8699"
            font.pixelSize: 13
            font.bold: true
        }
    }

    Rectangle {
        x: root.vertical ? 1 : 33
        y: root.vertical ? 33 : 1
        width: 38; height: 38; radius: 19
        color: "#181A21"
        Canvas {
            anchors.centerIn: parent
            width: 32; height: 32
            antialiasing: true
            readonly property bool direct: root.mode === "direct"
            readonly property color tint: root.protocol.color
            onDirectChanged: requestPaint()
            onTintChanged: requestPaint()
            onVisibleChanged: if (visible) requestPaint()
            Component.onCompleted: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                if (direct) {
                    ctx.beginPath()
                    ctx.arc(16, 16, 14.5, 0, Math.PI * 2)
                    ctx.fillStyle = "#262B30"
                    ctx.fill()
                    ctx.lineWidth = 3
                    ctx.strokeStyle = tint
                    ctx.stroke()
                    ctx.beginPath()
                    ctx.arc(16, 16, 2.5, 0, Math.PI * 2)
                    ctx.fillStyle = tint
                    ctx.fill()
                } else {
                    ctx.beginPath()
                    ctx.arc(16, 16, 15, 0, Math.PI * 2)
                    const gloss = ctx.createRadialGradient(11, 10, 2, 16, 16, 18)
                    gloss.addColorStop(0, Qt.lighter(tint, 1.24))
                    gloss.addColorStop(0.62, tint)
                    gloss.addColorStop(1, Qt.darker(tint, 1.35))
                    ctx.fillStyle = gloss
                    ctx.fill()
                }
            }
            Text {
                anchors.centerIn: parent
                visible: root.mode !== "direct"
                text: root.protocol.glyph
                color: "white"
                font.bold: true
                font.pixelSize: 15
            }
        }
    }
}
