pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import "Modes.js" as Modes

Item {
    id: root
    required property var service
    signal inspect()
    implicitHeight: 202
    readonly property var stateData: service.snapshot
    readonly property bool present: service.present
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool edge: stateData?.model === "dualsense_edge"
    readonly property color inputColor: paused || !present ? Modes.slate : edge ? "#9333EA" : "#2563EB"
    readonly property string mode: stateData?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property color outputColor: paused ? Modes.slate : protocol.color
    property real split: paused ? 6 : 0
    Behavior on split { NumberAnimation { duration: 180; easing.type: Easing.OutBack } }

    component Ripple: Rectangle {
        id: ripple
        anchors.centerIn: parent
        width: 108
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
            NumberAnimation { target: ripple; property: "scale"; from: 1; to: 1.65; duration: 580; easing.type: Easing.OutQuad }
            NumberAnimation { target: ripple; property: "opacity"; from: 0.95; to: 0; duration: 580 }
        }
    }

    Item {
        id: input
        x: root.width * 0.25 - width / 2 - root.split
        y: 33 - root.split
        width: 120
        height: 120
        readonly property var battery: root.stateData?.battery
        property real level: (battery?.percent ?? 0) / 100
        Behavior on level { NumberAnimation { duration: 380; easing.type: Easing.OutCubic } }
        Ripple { border.color: root.inputColor }
        Rectangle {
            anchors.centerIn: parent
            width: 100
            height: width
            radius: width / 2
            border.color: Qt.lighter(root.inputColor, 1.35)
            gradient: Gradient {
                GradientStop { position: 0; color: root.present ? Qt.lighter(root.inputColor, 1.35) : "transparent" }
                GradientStop { position: 0.55; color: root.present ? root.inputColor : "transparent" }
                GradientStop { position: 1; color: root.present ? Qt.darker(root.inputColor, 1.6) : "transparent" }
            }
            Text {
                anchors.centerIn: parent
                text: !root.present ? "···" : root.edge ? "Edge" : "DS"
                font.pixelSize: 25
                font.bold: true
                color: "white"
            }
        }
        Canvas {
            id: gauge
            anchors.fill: parent
            readonly property real progress: input.level
            readonly property color tint: root.paused ? Modes.slate : root.edge ? "#C084FC" : "#60A5FA"
            onProgressChanged: requestPaint()
            onTintChanged: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                ctx.lineWidth = 4
                ctx.lineCap = "round"
                ctx.strokeStyle = "#39475B"
                ctx.beginPath()
                ctx.arc(60, 60, 57, 0, 2 * Math.PI)
                ctx.stroke()
                if (progress > 0) {
                    ctx.strokeStyle = tint
                    ctx.beginPath()
                    ctx.arc(60, 60, 57, -Math.PI / 2, (2 * progress - 0.5) * Math.PI)
                    ctx.stroke()
                }
            }
        }
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 99
            width: percent.implicitWidth + 18
            height: 24
            radius: 12
            color: "#0F192B"
            border.color: root.inputColor
            Text {
                id: percent
                anchors.centerIn: parent
                text: input.battery ? input.battery.percent + "%" + (input.battery.charging ? " ⚡" : "") : "—"
                font.pixelSize: 13
                font.bold: true
                color: "white"
            }
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            hoverEnabled: true
            ToolTip.visible: containsMouse
            ToolTip.text: "硬件测试与延迟分布"
            onClicked: root.inspect()
        }
    }

    Text {
        x: root.width * 0.25 - width / 2
        y: 173
        text: !root.present ? "等待连接" : root.edge ? "DualSense Edge" : "DualSense"
        color: "#CBD5E1"
        font.pixelSize: 14
    }

    Pill {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 76
        enabled: root.service.online
        active: root.paused
        text: active ? "▶" : "Ⅱ"
        hint: active ? "继续映射" : "暂停映射"
        Accessible.name: hint
        onClicked: root.service.send("set_paused", { paused: !root.paused })
    }

    Item {
        id: output
        x: root.width * 0.70 - 60 + root.split
        y: root.split
        width: 168
        height: 194
        property var shown: Modes.find(root.mode)
        property var previous: Modes.find(root.mode)
        property int direction: 1
        property real phase: 1
        HoverHandler { id: hover }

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
            duration: 290
            easing.type: Easing.InOutCubic
        }

        Item {
            width: 108
            height: 108
            x: 6
            y: 39
            Ripple { border.color: root.outputColor }
            Rectangle {
                anchors.fill: parent
                radius: width / 2
                color: "transparent"
                border.color: root.outputColor
                border.width: 3
            }
            Canvas {
                anchors.fill: parent
                opacity: root.present ? 1.0 : 0.42
                // Clip once per enamel. The scene graph scales the texture on each
                // frame; switch it at the narrowest point of the aperture.
                readonly property var protocol: output.phase < 0.5 ? output.previous : output.shown
                readonly property color tint: root.paused ? Modes.slate : protocol.color
                scale: 0.16 + 0.84 * Math.abs(2 * output.phase - 1)
                onProtocolChanged: requestPaint()
                onTintChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    ctx.beginPath()
                    ctx.arc(54, 54, 51, 0, 2 * Math.PI)
                    ctx.clip()
                    if (protocol.key === "direct") {
                        ctx.fillStyle = tint
                        ctx.beginPath()
                        ctx.arc(54, 54, 6, 0, 2 * Math.PI)
                        ctx.fill()
                    } else {
                        const gloss = ctx.createRadialGradient(38, 18, 2, 54, 54, 64)
                        gloss.addColorStop(0, Qt.lighter(tint, 1.45))
                        gloss.addColorStop(0.55, tint)
                        gloss.addColorStop(1, Qt.darker(tint, 1.6))
                        ctx.fillStyle = gloss
                        ctx.fillRect(0, 0, width, height)
                    }
                }
            }
            Item {
                opacity: root.present ? 1.0 : 0.78
                anchors.centerIn: parent
                width: 76
                height: 76
                clip: true
                Repeater {
                    model: 2
                    delegate: Text {
                        required property int index
                        width: 76
                        height: 76
                        y: (index - output.phase) * 76 * output.direction
                        text: (index ? output.shown : output.previous).glyph
                        color: "white"
                        font.pixelSize: 42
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
                onClicked: root.service.mode(Modes.next(root.mode, 1).key)
                onWheel: wheel => {
                    if (wheel.angleDelta.y !== 0) {
                        output.direction = wheel.angleDelta.y < 0 ? 1 : -1
                        root.service.mode(Modes.next(root.mode, output.direction).key)
                    }
                }
            }
        }
        ProtocolArc {
            x: 60
            width: 104
            height: 186
            selected: root.mode
            expanded: hover.hovered && root.service.online
            onChosen: key => root.service.mode(key)
        }
    }

    Text {
        x: root.width * 0.70 - width / 2
        y: 173
        visible: !hover.hovered || !root.service.online
        text: root.protocol.name
        color: root.outputColor
        font.pixelSize: 14
        font.bold: true
    }
}
