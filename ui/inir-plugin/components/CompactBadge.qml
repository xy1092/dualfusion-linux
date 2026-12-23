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

    Rectangle {
        x: 5; y: 5
        width: 30; height: 30; radius: 15
        gradient: Gradient {
            GradientStop { position: 0; color: root.tint }
            GradientStop { position: 1; color: Qt.darker(root.tint, 1.85) }
        }
        Text {
            anchors.centerIn: parent
            text: root.battery?.charging ? "ϟ" : root.service.present ? "" : "···"
            color: "white"
            font.pixelSize: 15
        }
    }

    Rectangle {
        x: root.vertical ? 1 : 33
        y: root.vertical ? 33 : 1
        width: 38; height: 38; radius: 19
        color: "#181A21"
        Rectangle {
            anchors.centerIn: parent
            width: 32; height: 32; radius: 16
            readonly property bool direct: root.mode === "direct"
            color: direct ? "#262B30" : root.protocol.color
            border.color: root.protocol.color
            border.width: direct ? 3 : 0
            Text {
                anchors.centerIn: parent
                text: root.mode === "direct" ? "•" : root.protocol.glyph
                color: root.mode === "direct" ? root.protocol.color : "white"
                font.bold: true
                font.pixelSize: 16
            }
        }
    }
}
