pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import "Modes.js" as Modes

// Overlapping optical-jewel dual-orb stage for DualFusion.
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
    readonly property color inputColor: paused ? Modes.slate : !present ? "#4B5263" : edge ? "#9333EA" : "#3B82F6"
    readonly property string mode: stateData?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property color outputColor: paused ? Modes.slate : protocol.color
    property real split: paused ? 7 : 0
    Behavior on split { NumberAnimation { duration: 190; easing.type: Easing.OutBack } }

    HoverHandler { id: stageHover }

    component Ripple: Rectangle {
        id: ripple
        anchors.centerIn: parent
        width: 82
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
            NumberAnimation { target: ripple; property: "scale"; from: 1; to: 1.72; duration: 540; easing.type: Easing.OutQuad }
            NumberAnimation { target: ripple; property: "opacity"; from: 0.88; to: 0; duration: 540 }
        }
    }

    // Balanced interlocking Venn stage
    Item {
        id: orbs
        anchors.horizontalCenter: parent.horizontalCenter
        y: 4
        width: 164
        height: 126

        // Ambient optical bloom behind both orbs
        Canvas {
            anchors.fill: parent
            antialiasing: true
            readonly property color leftTint: root.inputColor
            readonly property color rightTint: root.outputColor
            readonly property bool connected: root.present
            onLeftTintChanged: requestPaint()
            onRightTintChanged: requestPaint()
            onConnectedChanged: requestPaint()
            Component.onCompleted: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                if (!connected)
                    return
                const lg = ctx.createRadialGradient(54, 58, 8, 54, 58, 58)
                lg.addColorStop(0, Qt.alpha(leftTint, 0.24))
                lg.addColorStop(1, "transparent")
                ctx.fillStyle = lg
                ctx.fillRect(0, 0, width, height)

                const rg = ctx.createRadialGradient(110, 62, 8, 110, 62, 56)
                rg.addColorStop(0, Qt.alpha(rightTint, 0.22))
                rg.addColorStop(1, "transparent")
                ctx.fillStyle = rg
                ctx.fillRect(0, 0, width, height)
            }
        }

        // Left-back Input Orb (DualSense sapphire / Edge amethyst glass sphere)
        Item {
            id: input
            x: 4 - root.split
            y: 8
            width: 100
            height: 100
            readonly property var battery: root.stateData?.battery
            property real level: (battery?.percent ?? 0) / 100
            Behavior on level { NumberAnimation { duration: 360; easing.type: Easing.OutCubic } }

            Ripple { border.color: root.inputColor }

            // Outer precision battery gauge ring with luminous tip
            Canvas {
                anchors.fill: parent
                antialiasing: true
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
                    const cx = 50, cy = 50, r = 46.5
                    const start = Math.PI * 0.72
                    const span = Math.PI * 1.44
                    ctx.lineWidth = 2.8
                    ctx.lineCap = "round"
                    ctx.strokeStyle = "#2E3340"
                    ctx.beginPath()
                    ctx.arc(cx, cy, r, start, start + span)
                    ctx.stroke()
                    if (connected && progress > 0) {
                        const end = start + span * Math.min(1, progress)
                        const grad = ctx.createLinearGradient(8, 88, 92, 12)
                        grad.addColorStop(0, Qt.darker(tint, 1.15))
                        grad.addColorStop(1, Qt.lighter(tint, 1.25))
                        ctx.strokeStyle = grad
                        ctx.beginPath()
                        ctx.arc(cx, cy, r, start, end)
                        ctx.stroke()

                        const tx = cx + Math.cos(end) * r
                        const ty = cy + Math.sin(end) * r
                        const tip = ctx.createRadialGradient(tx, ty, 0.5, tx, ty, 5.5)
                        tip.addColorStop(0, "#FFFFFF")
                        tip.addColorStop(0.45, tint)
                        tip.addColorStop(1, "transparent")
                        ctx.fillStyle = tip
                        ctx.beginPath()
                        ctx.arc(tx, ty, 5.5, 0, Math.PI * 2)
                        ctx.fill()
                    }
                }
            }

            // Glass jewel sphere + subtle DualSense silhouette
            Canvas {
                anchors.centerIn: parent
                width: 80
                height: 80
                antialiasing: true
                readonly property color tint: root.inputColor
                readonly property bool connected: root.present
                readonly property bool isEdge: root.edge
                onTintChanged: requestPaint()
                onConnectedChanged: requestPaint()
                onIsEdgeChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const cx = 40, cy = 40, r = 38
                    ctx.save()
                    ctx.beginPath()
                    ctx.arc(cx, cy, r, 0, Math.PI * 2)
                    ctx.clip()

                    if (connected) {
                        const base = ctx.createRadialGradient(cx - 12, cy - 16, 4, cx + 6, cy + 10, 48)
                        base.addColorStop(0, Qt.lighter(tint, 1.38))
                        base.addColorStop(0.46, tint)
                        base.addColorStop(0.84, Qt.darker(tint, 1.55))
                        base.addColorStop(1, "#0B1020")
                        ctx.fillStyle = base
                        ctx.fillRect(0, 0, width, height)

                        // Studio upper-left glass specular crescent
                        const sheen = ctx.createLinearGradient(cx - 26, cy - 34, cx + 10, cy + 4)
                        sheen.addColorStop(0, "#70FFFFFF")
                        sheen.addColorStop(0.48, "#18FFFFFF")
                        sheen.addColorStop(1, "transparent")
                        ctx.fillStyle = sheen
                        ctx.beginPath()
                        ctx.ellipse(cx - 26, cy - 34, 42, 24)
                        ctx.fill()

                        // Subtle lower bounce light
                        const bounce = ctx.createRadialGradient(cx + 12, cy + 28, 2, cx + 10, cy + 24, 24)
                        bounce.addColorStop(0, Qt.alpha(Qt.lighter(tint, 1.6), 0.34))
                        bounce.addColorStop(1, "transparent")
                        ctx.fillStyle = bounce
                        ctx.fillRect(0, 0, width, height)
                    } else {
                        const idle = ctx.createRadialGradient(cx - 10, cy - 14, 4, cx, cy, 42)
                        idle.addColorStop(0, "#2C313E")
                        idle.addColorStop(0.68, "#1B1F29")
                        idle.addColorStop(1, "#12151C")
                        ctx.fillStyle = idle
                        ctx.fillRect(0, 0, width, height)
                    }

                    // Minimalist DualSense silhouette (centered slightly left for Venn balance)
                    if (connected) {
                        ctx.strokeStyle = "#E8F1FF"
                        ctx.fillStyle = "#E8F1FF"
                        ctx.lineWidth = 2.0
                        ctx.lineCap = "round"
                        ctx.lineJoin = "round"
                        ctx.globalAlpha = 0.88
                        const ox = cx - 6, oy = cy - 1
                        ctx.beginPath()
                        ctx.moveTo(ox - 11, oy - 7)
                        ctx.lineTo(ox + 11, oy - 7)
                        ctx.quadraticCurveTo(ox + 16, oy - 7, ox + 17, oy + 4)
                        ctx.quadraticCurveTo(ox + 18, oy + 12, ox + 12, oy + 11)
                        ctx.lineTo(ox + 7, oy + 4)
                        ctx.lineTo(ox - 7, oy + 4)
                        ctx.lineTo(ox - 12, oy + 11)
                        ctx.quadraticCurveTo(ox - 18, oy + 12, ox - 17, oy + 4)
                        ctx.quadraticCurveTo(ox - 16, oy - 7, ox - 11, oy - 7)
                        ctx.stroke()
                        // Subtle analog sticks
                        ctx.beginPath()
                        ctx.arc(ox - 6, oy - 1, 2.2, 0, Math.PI * 2)
                        ctx.arc(ox + 6, oy - 1, 2.2, 0, Math.PI * 2)
                        ctx.fill()
                        if (isEdge) {
                            ctx.strokeStyle = "#F5D0FE"
                            ctx.lineWidth = 1.6
                            ctx.beginPath()
                            ctx.moveTo(ox - 9, oy + 9)
                            ctx.lineTo(ox - 5, oy + 9)
                            ctx.moveTo(ox + 5, oy + 9)
                            ctx.lineTo(ox + 9, oy + 9)
                            ctx.stroke()
                        }
                        ctx.globalAlpha = 1.0
                    }
                    ctx.restore()

                    // Crisp glass rim
                    ctx.beginPath()
                    ctx.arc(cx, cy, r - 0.5, 0, Math.PI * 2)
                    ctx.lineWidth = 1.2
                    ctx.strokeStyle = connected ? "#48FFFFFF" : "#384152"
                    ctx.stroke()
                }

                Text {
                    anchors.centerIn: parent
                    anchors.horizontalCenterOffset: -6
                    visible: !root.present
                    text: "···"
                    font.pixelSize: 18
                    font.bold: true
                    color: "#7E8699"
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

        // Sleek battery pill integrated cleanly beneath left orb
        Rectangle {
            x: 24 - root.split
            y: 103
            height: 20
            width: Math.max(46, batLabel.implicitWidth + 14)
            radius: 10
            color: "#CC12151C"
            border.width: 1
            border.color: root.present ? Qt.alpha(root.edge ? "#C084FC" : "#60A5FA", 0.35) : "#2C313D"
            Text {
                id: batLabel
                anchors.centerIn: parent
                text: input.battery ? input.battery.percent + "%" + (input.battery.charging ? " ⚡" : "") : "—"
                color: root.present ? (root.edge ? "#D8B4FE" : "#93C5FD") : "#6B7280"
                font.pixelSize: 11
                font.bold: true
            }
        }

        // Right-front Output Orb (optical lens for Direct, faceted jewel for virtual protocols)
        Item {
            id: output
            x: 68 + root.split
            y: 22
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
                duration: 260
                easing.type: Easing.InOutCubic
            }

            // Soft Z-depth shadow + sleek dark bezel separating front orb cleanly
            Canvas {
                anchors.centerIn: parent
                width: 100
                height: 100
                antialiasing: true
                readonly property color rimBg: root.cutoutColor
                onRimBgChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const shadow = ctx.createRadialGradient(47, 52, 34, 47, 52, 50)
                    shadow.addColorStop(0, "#B0000000")
                    shadow.addColorStop(1, "transparent")
                    ctx.fillStyle = shadow
                    ctx.fillRect(0, 0, width, height)

                    ctx.beginPath()
                    ctx.arc(50, 50, 44.5, 0, Math.PI * 2)
                    ctx.fillStyle = rimBg
                    ctx.fill()
                }
            }

            Ripple { border.color: root.outputColor }

            Canvas {
                id: orbCanvas
                anchors.fill: parent
                antialiasing: true
                opacity: root.present ? 1.0 : 0.82
                readonly property var protocol: output.phase < 0.5 ? output.previous : output.shown
                readonly property color tint: root.paused ? Modes.slate : protocol.color
                scale: 0.24 + 0.76 * Math.abs(2 * output.phase - 1)
                onProtocolChanged: requestPaint()
                onTintChanged: requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    const cx = 44, cy = 44, r = 40.5
                    ctx.save()
                    ctx.beginPath()
                    ctx.arc(cx, cy, r, 0, Math.PI * 2)
                    ctx.clip()

                    if (protocol.key === "direct") {
                        // Smoked sapphire optical lens + luminous metallic ring + glowing core pin
                        const lens = ctx.createRadialGradient(cx - 10, cy - 14, 4, cx + 4, cy + 8, 46)
                        lens.addColorStop(0, "#262E3E")
                        lens.addColorStop(0.55, "#151923")
                        lens.addColorStop(1, "#0B0E14")
                        ctx.fillStyle = lens
                        ctx.fillRect(0, 0, width, height)

                        // Soft inner aurora halo
                        const innerGlow = ctx.createRadialGradient(cx, cy, 4, cx, cy, 34)
                        innerGlow.addColorStop(0, Qt.alpha(tint, 0.30))
                        innerGlow.addColorStop(0.65, Qt.alpha(tint, 0.08))
                        innerGlow.addColorStop(1, "transparent")
                        ctx.fillStyle = innerGlow
                        ctx.fillRect(0, 0, width, height)

                        // Upper-left glass lens reflection
                        const sheen = ctx.createLinearGradient(cx - 26, cy - 34, cx + 10, cy + 2)
                        sheen.addColorStop(0, "#38FFFFFF")
                        sheen.addColorStop(0.55, "#0CFFFFFF")
                        sheen.addColorStop(1, "transparent")
                        ctx.fillStyle = sheen
                        ctx.beginPath()
                        ctx.ellipse(cx - 26, cy - 34, 44, 22)
                        ctx.fill()

                        // Precision metallic-glow ring
                        const ringGrad = ctx.createLinearGradient(cx - 34, cy - 34, cx + 34, cy + 34)
                        ringGrad.addColorStop(0, Qt.lighter(tint, 1.35))
                        ringGrad.addColorStop(0.5, tint)
                        ringGrad.addColorStop(1, Qt.darker(tint, 1.2))
                        ctx.lineWidth = 4.2
                        ctx.strokeStyle = ringGrad
                        ctx.beginPath()
                        ctx.arc(cx, cy, 34.5, 0, Math.PI * 2)
                        ctx.stroke()

                        // Delicate inner precision reticle ring
                        ctx.lineWidth = 1.0
                        ctx.strokeStyle = Qt.alpha("#FFFFFF", 0.16)
                        ctx.beginPath()
                        ctx.arc(cx, cy, 24, 0, Math.PI * 2)
                        ctx.stroke()

                        // Central luminous jewel pin
                        const pinGlow = ctx.createRadialGradient(cx, cy, 1, cx, cy, 13)
                        pinGlow.addColorStop(0, "#FFFFFF")
                        pinGlow.addColorStop(0.35, tint)
                        pinGlow.addColorStop(1, "transparent")
                        ctx.fillStyle = pinGlow
                        ctx.beginPath()
                        ctx.arc(cx, cy, 13, 0, Math.PI * 2)
                        ctx.fill()

                        ctx.fillStyle = "#F0F9FF"
                        ctx.beginPath()
                        ctx.arc(cx, cy, 4.2, 0, Math.PI * 2)
                        ctx.fill()
                    } else {
                        const base = ctx.createRadialGradient(cx - 12, cy - 16, 4, cx + 6, cy + 10, 48)
                        base.addColorStop(0, Qt.lighter(tint, 1.36))
                        base.addColorStop(0.48, tint)
                        base.addColorStop(0.84, Qt.darker(tint, 1.52))
                        base.addColorStop(1, "#0B0E18")
                        ctx.fillStyle = base
                        ctx.fillRect(0, 0, width, height)

                        // Curved top-left specular glass sheen
                        const sheen = ctx.createLinearGradient(cx - 26, cy - 34, cx + 10, cy + 2)
                        sheen.addColorStop(0, "#68FFFFFF")
                        sheen.addColorStop(0.5, "#16FFFFFF")
                        sheen.addColorStop(1, "transparent")
                        ctx.fillStyle = sheen
                        ctx.beginPath()
                        ctx.ellipse(cx - 26, cy - 34, 44, 24)
                        ctx.fill()

                        // Lower bounce rim
                        const bounce = ctx.createRadialGradient(cx + 12, cy + 28, 2, cx + 10, cy + 24, 24)
                        bounce.addColorStop(0, Qt.alpha(Qt.lighter(tint, 1.55), 0.34))
                        bounce.addColorStop(1, "transparent")
                        ctx.fillStyle = bounce
                        ctx.fillRect(0, 0, width, height)
                    }
                    ctx.restore()

                    // Crisp glass edge bevel
                    ctx.beginPath()
                    ctx.arc(cx, cy, r - 0.5, 0, Math.PI * 2)
                    ctx.lineWidth = 1.2
                    ctx.strokeStyle = protocol.key === "direct" ? Qt.alpha(tint, 0.55) : "#4CFFFFFF"
                    ctx.stroke()
                }
            }

            // Rolling pure-white protocol glyph (hidden for Direct since optical lens is the glyph)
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
                        style: Text.Raised
                        styleColor: "#66000000"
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
