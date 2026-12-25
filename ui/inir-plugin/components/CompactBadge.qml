pragma ComponentBehavior: Bound

import QtQuick
import "Modes.js" as Modes

// One optical-jewel badge for the resting pill, hub and compass.
Item {
    id: root
    required property var service
    property string mode: service.snapshot?.effective_mode ?? "direct"
    property bool vertical: false
    readonly property var protocol: Modes.find(mode)
    readonly property var battery: service.radial?.battery ?? service.snapshot?.battery
    readonly property color tint: !service.present || service.snapshot.paused ? Modes.slate
                                 : service.snapshot.model === "dualsense_edge" ? "#A855F7" : "#3B82F6"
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
            ctx.arc(20, 20, 18.2, start, start + Math.PI * 1.5)
            ctx.strokeStyle = "#363B48"
            ctx.stroke()
            if (level > 0) {
                ctx.beginPath()
                ctx.arc(20, 20, 18.2, start, start + Math.PI * 1.5 * level / 100)
                ctx.strokeStyle = Qt.lighter(tint, 1.2)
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
            ctx.save()
            ctx.beginPath()
            ctx.arc(15, 15, 14, 0, Math.PI * 2)
            ctx.clip()
            if (connected) {
                const gloss = ctx.createRadialGradient(10, 9, 2, 16, 17, 18)
                gloss.addColorStop(0, Qt.lighter(tint, 1.38))
                gloss.addColorStop(0.5, tint)
                gloss.addColorStop(0.88, Qt.darker(tint, 1.52))
                gloss.addColorStop(1, "#0B1020")
                ctx.fillStyle = gloss
                ctx.fillRect(0, 0, 30, 30)

                const sheen = ctx.createLinearGradient(5, 3, 18, 16)
                sheen.addColorStop(0, "#66FFFFFF")
                sheen.addColorStop(0.55, "#14FFFFFF")
                sheen.addColorStop(1, "transparent")
                ctx.fillStyle = sheen
                ctx.beginPath()
                ctx.ellipse(4, 2, 18, 10)
                ctx.fill()
            } else {
                const idle = ctx.createRadialGradient(11, 10, 2, 15, 15, 16)
                idle.addColorStop(0, "#2C313E")
                idle.addColorStop(1, "#151821")
                ctx.fillStyle = idle
                ctx.fillRect(0, 0, 30, 30)
            }
            ctx.restore()
            ctx.beginPath()
            ctx.arc(15, 15, 13.5, 0, Math.PI * 2)
            ctx.lineWidth = 1.0
            ctx.strokeStyle = connected ? "#44FFFFFF" : "#3E4556"
            ctx.stroke()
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
        x: root.vertical ? 1 : 32
        y: root.vertical ? 32 : 1
        width: 38; height: 38; radius: 19
        color: "#14171F"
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
                ctx.save()
                ctx.beginPath()
                ctx.arc(16, 16, 15, 0, Math.PI * 2)
                ctx.clip()
                if (direct) {
                    const lens = ctx.createRadialGradient(12, 11, 2, 17, 18, 18)
                    lens.addColorStop(0, "#262F40")
                    lens.addColorStop(0.6, "#141822")
                    lens.addColorStop(1, "#0A0C12")
                    ctx.fillStyle = lens
                    ctx.fillRect(0, 0, 32, 32)

                    const glow = ctx.createRadialGradient(16, 16, 1, 16, 16, 12)
                    glow.addColorStop(0, Qt.alpha(tint, 0.36))
                    glow.addColorStop(1, "transparent")
                    ctx.fillStyle = glow
                    ctx.fillRect(0, 0, 32, 32)

                    ctx.lineWidth = 2.4
                    ctx.strokeStyle = tint
                    ctx.beginPath()
                    ctx.arc(16, 16, 12.2, 0, Math.PI * 2)
                    ctx.stroke()

                    ctx.beginPath()
                    ctx.arc(16, 16, 2.6, 0, Math.PI * 2)
                    ctx.fillStyle = "#F0F9FF"
                    ctx.fill()
                } else {
                    const gloss = ctx.createRadialGradient(11, 10, 2, 17, 18, 18)
                    gloss.addColorStop(0, Qt.lighter(tint, 1.36))
                    gloss.addColorStop(0.5, tint)
                    gloss.addColorStop(0.88, Qt.darker(tint, 1.5))
                    gloss.addColorStop(1, "#0B0E18")
                    ctx.fillStyle = gloss
                    ctx.fillRect(0, 0, 32, 32)

                    const sheen = ctx.createLinearGradient(5, 3, 18, 16)
                    sheen.addColorStop(0, "#60FFFFFF")
                    sheen.addColorStop(0.55, "#14FFFFFF")
                    sheen.addColorStop(1, "transparent")
                    ctx.fillStyle = sheen
                    ctx.beginPath()
                    ctx.ellipse(5, 2, 18, 10)
                    ctx.fill()
                }
                ctx.restore()
                ctx.beginPath()
                ctx.arc(16, 16, 14.5, 0, Math.PI * 2)
                ctx.lineWidth = 1.0
                ctx.strokeStyle = direct ? Qt.alpha(tint, 0.52) : "#48FFFFFF"
                ctx.stroke()
            }
            Text {
                anchors.centerIn: parent
                visible: root.mode !== "direct"
                text: root.protocol.glyph
                color: "white"
                style: Text.Raised
                styleColor: "#66000000"
                font.bold: true
                font.pixelSize: 15
            }
        }
    }
}
