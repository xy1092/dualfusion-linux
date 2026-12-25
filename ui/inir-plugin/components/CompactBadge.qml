pragma ComponentBehavior: Bound

import QtQuick
import "Modes.js" as Modes

// Matte-satin lacquer mini badge for the resting pill, hub and compass.
Item {
    id: root
    required property var service
    property string mode: service.snapshot?.effective_mode ?? "direct"
    property bool vertical: false
    readonly property var protocol: Modes.find(mode)
    readonly property var battery: service.radial?.battery ?? service.snapshot?.battery
    readonly property color tint: !service.present || service.snapshot.paused ? Modes.slate
                                 : service.snapshot.model === "dualsense_edge" ? "#8B4BD6" : "#3B6CE6"
    implicitWidth: vertical ? 40 : 68
    implicitHeight: vertical ? 68 : 40

    Canvas {
        width: 40
        height: 40
        rotation: root.vertical ? 90 : 0
        antialiasing: true
        readonly property int level: root.battery?.percent ?? 0
        readonly property color tint: root.tint
        onLevelChanged: requestPaint()
        onTintChanged: requestPaint()
        onVisibleChanged: if (visible) requestPaint()
        Component.onCompleted: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            const start = Math.PI * 0.75
            ctx.lineCap = "round"
            ctx.lineWidth = 2.0
            ctx.beginPath()
            ctx.arc(20, 20, 18, start, start + Math.PI * 1.5)
            ctx.strokeStyle = "#363B48"
            ctx.stroke()
            if (level > 0) {
                ctx.beginPath()
                ctx.arc(20, 20, 18, start, start + Math.PI * 1.5 * level / 100)
                ctx.strokeStyle = Qt.lighter(tint, 1.15)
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
            ctx.arc(15, 15, 13.8, 0, Math.PI * 2)
            if (connected) {
                const coat = ctx.createLinearGradient(5, 4, 25, 26)
                coat.addColorStop(0, Qt.lighter(tint, 1.09))
                coat.addColorStop(0.55, tint)
                coat.addColorStop(1, Qt.darker(tint, 1.18))
                ctx.fillStyle = coat
                ctx.fill()
                ctx.lineWidth = 1.0
                ctx.strokeStyle = "#24FFFFFF"
                ctx.stroke()
            } else {
                const idle = ctx.createLinearGradient(5, 4, 25, 26)
                idle.addColorStop(0, "#292D36")
                idle.addColorStop(1, "#1D2028")
                ctx.fillStyle = idle
                ctx.fill()
                ctx.lineWidth = 1.2
                ctx.strokeStyle = "#3E4350"
                ctx.stroke()
            }
        }
        Text {
            anchors.centerIn: parent
            text: root.battery?.charging ? "ϟ" : root.service.present ? "" : "···"
            color: root.service.present ? "#F8FAFC" : "#7A8294"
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
                    const core = ctx.createLinearGradient(5, 4, 27, 28)
                    core.addColorStop(0, "#272C35")
                    core.addColorStop(1, "#1C2027")
                    ctx.beginPath()
                    ctx.arc(16, 16, 14.5, 0, Math.PI * 2)
                    ctx.fillStyle = core
                    ctx.fill()

                    ctx.lineWidth = 2.8
                    ctx.strokeStyle = tint
                    ctx.beginPath()
                    ctx.arc(16, 16, 13.1, 0, Math.PI * 2)
                    ctx.stroke()

                    ctx.beginPath()
                    ctx.arc(16, 16, 2.5, 0, Math.PI * 2)
                    ctx.fillStyle = tint
                    ctx.fill()
                } else {
                    ctx.beginPath()
                    ctx.arc(16, 16, 14.5, 0, Math.PI * 2)
                    const coat = ctx.createLinearGradient(5, 4, 27, 28)
                    coat.addColorStop(0, Qt.lighter(tint, 1.09))
                    coat.addColorStop(0.55, tint)
                    coat.addColorStop(1, Qt.darker(tint, 1.18))
                    ctx.fillStyle = coat
                    ctx.fill()
                    ctx.lineWidth = 1.0
                    ctx.strokeStyle = "#24FFFFFF"
                    ctx.stroke()
                }
            }
            Text {
                anchors.centerIn: parent
                visible: root.mode !== "direct"
                text: root.protocol.glyph
                color: "#F8FAFC"
                font.bold: true
                font.pixelSize: 15
            }
        }
    }
}
