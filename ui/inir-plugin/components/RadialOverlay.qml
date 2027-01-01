pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "Modes.js" as Modes

// Nothing OS 3.0 3-Column Stick-Focused Radial HUD (464x288).
// Quickshell creates PanelWindow via the active display backend at runtime.
PanelWindow { // qmllint disable uncreatable-type
    id: root
    required property var service
    readonly property var frame: service.radial
    readonly property var stateData: service.snapshot
    readonly property string placement: frame?.anchor ?? service.appSettings.radial_anchor ?? "center"
    readonly property string sector: frame?.highlighted_sector ?? "none"
    readonly property string activeMode: stateData?.effective_mode ?? "direct"
    readonly property string focusMode: sector !== "none" ? sector : activeMode
    readonly property var focusInfo: Modes.find(focusMode)
    readonly property int focusIndex: Modes.indexOf(focusMode)
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool hidePhysical: stateData?.hide_physical ?? false
    readonly property bool present: service.present
    readonly property var battery: frame?.battery ?? stateData?.battery
    readonly property int batteryPct: battery ? battery.percent : 0
    readonly property string target: frame?.slider_target ?? service.appSettings.slider_target
    readonly property bool gain: target === "a2h_gain"
    readonly property real amount: frame?.slider_value ?? (gain ? stateData?.audio_to_haptics?.gain ?? 1
                                          : target === "speaker_vol" ? service.speaker : Math.max(0, service.rumble))
    readonly property real sliderRatio: Math.max(0, Math.min(1, amount / (gain ? 4 : 100)))
    readonly property string sliderLedText: gain ? amount.toFixed(1) + "X"
        : amount < 0 ? "AUTO" : Math.round(amount) + "%"
    readonly property string hubLedText: !present
        ? (service.english ? "SCAN" : "寻航中")
        : (service.english ? focusInfo.code : focusInfo.ledName)
    readonly property real rawStickAngleDeg: frame?.right_stick_angle_deg ?? focusInfo.ang
    readonly property real rawStickMag: frame?.right_stick_magnitude ?? 0

    // Smooth wedge-expansion & stick-tracking animation state
    property var focusWeights: [0, 0, 1, 0, 0]
    property real stickX: 0
    property real stickY: 0
    property real targetStickX: 0
    property real targetStickY: 0
    property real emblemAngle: -35
    property bool animating: false

    function syncTargets(): void {
        const mag = rawStickMag > 0.12 ? Math.min(1, rawStickMag) : 0.72
        const deg = rawStickMag > 0.12 ? rawStickAngleDeg : focusInfo.ang
        const rad = deg * Math.PI / 180
        targetStickX = Math.cos(rad) * mag
        targetStickY = Math.sin(rad) * mag
        animating = true
    }

    onVisibleChanged: {
        if (visible) {
            const w = [0, 0, 0, 0, 0]
            w[focusIndex] = 1
            focusWeights = w
            syncTargets()
            stickX = targetStickX
            stickY = targetStickY
            wheelCanvas.requestPaint()
            hubEmblem.requestPaint()
            hubLed.requestPaint()
        }
    }
    onFocusIndexChanged: {
        emblemAngle += 180
        syncTargets()
        wheelCanvas.requestPaint()
        hubLed.requestPaint()
    }
    onRawStickAngleDegChanged: syncTargets()
    onRawStickMagChanged: syncTargets()
    onSliderLedTextChanged: leftLed.requestPaint()
    onBatteryPctChanged: battLed.requestPaint()
    onPresentChanged: {
        hubEmblem.requestPaint()
        hubLed.requestPaint()
        battLed.requestPaint()
    }

    Behavior on emblemAngle {
        NumberAnimation { duration: 260; easing.type: Easing.OutCubic }
    }
    onEmblemAngleChanged: if (visible) hubEmblem.requestPaint()

    Timer {
        interval: 16
        repeat: true
        running: root.visible && root.animating
        onTriggered: {
            let maxDiff = 0
            const nextW = root.focusWeights.slice()
            for (let i = 0; i < 5; ++i) {
                const tgt = i === root.focusIndex ? 1 : 0
                const d = tgt - nextW[i]
                nextW[i] += d * 0.24
                if (Math.abs(d) > maxDiff)
                    maxDiff = Math.abs(d)
            }
            root.focusWeights = nextW

            const dx = root.targetStickX - root.stickX
            const dy = root.targetStickY - root.stickY
            root.stickX += dx * 0.28
            root.stickY += dy * 0.28
            maxDiff = Math.max(maxDiff, Math.abs(dx), Math.abs(dy))

            wheelCanvas.requestPaint()
            if (maxDiff < 0.004) {
                for (let j = 0; j < 5; ++j)
                    nextW[j] = j === root.focusIndex ? 1 : 0
                root.focusWeights = nextW
                root.stickX = root.targetStickX
                root.stickY = root.targetStickY
                wheelCanvas.requestPaint()
                root.animating = false
            }
        }
    }

    visible: frame?.open ?? false
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "inir:dualfusion-radial"
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    color: "transparent"
    implicitWidth: 500
    implicitHeight: 320
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    Rectangle {
        id: hudCard
        anchors.centerIn: parent
        width: 464
        height: 288
        radius: 26
        color: "#F215171D"
        border.width: 1
        border.color: Modes.edge
        clip: true

        // 12px Nothing OS dot-grid backdrop
        Canvas {
            anchors.fill: parent
            onVisibleChanged: if (visible) requestPaint()
            Component.onCompleted: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                Modes.drawDotGrid(ctx, width, height, 12, 0.85, "rgba(184,189,202,0.18)")
            }
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 18
            anchors.rightMargin: 18
            anchors.topMargin: 16
            anchors.bottomMargin: 16
            spacing: 10

            // Left Column: Vertical Nothing Dotted Slider + 5x7 LED percentage
            ColumnLayout {
                Layout.preferredWidth: 46
                Layout.fillHeight: true
                Layout.topMargin: 14
                Layout.bottomMargin: 14
                spacing: 8

                Rectangle {
                    Layout.alignment: Qt.AlignHCenter
                    width: 28; height: 28; radius: 14
                    color: Modes.tile
                    border.width: 1
                    border.color: Modes.edge
                    Text {
                        anchors.centerIn: parent
                        text: root.gain ? "◈" : (root.target === "speaker_vol" ? "♪" : "∿")
                        textFormat: Text.PlainText
                        color: Modes.muted
                        font.pixelSize: 13
                        font.bold: true
                    }
                }

                // Vertical dotted track + matte paper fill & 12px circular knob
                Item {
                    id: vTrack
                    Layout.alignment: Qt.AlignHCenter
                    Layout.preferredWidth: 26
                    Layout.fillHeight: true

                    Canvas {
                        anchors.fill: parent
                        onHeightChanged: requestPaint()
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            ctx.fillStyle = Modes.dim
                            const cx = width / 2
                            for (let py = 3; py < height - 2; py += 7) {
                                ctx.beginPath()
                                ctx.arc(cx, py, 1.15, 0, Math.PI * 2)
                                ctx.fill()
                            }
                        }
                    }

                    Rectangle {
                        id: vFill
                        anchors.horizontalCenter: parent.horizontalCenter
                        anchors.bottom: parent.bottom
                        width: 3
                        height: parent.height * root.sliderRatio
                        radius: 2
                        color: Modes.paper
                        Behavior on height { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }
                    }

                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: Math.max(0, Math.min(parent.height - height, parent.height - vFill.height - height / 2))
                        width: 12; height: 12; radius: 6
                        color: Modes.paper
                        border.width: 2
                        border.color: Modes.surface
                    }
                }

                Canvas {
                    id: leftLed
                    Layout.alignment: Qt.AlignHCenter
                    readonly property real px: 1.35
                    Layout.preferredWidth: Math.ceil(Modes.measureLed5x7(root.sliderLedText, px).w)
                    Layout.preferredHeight: Math.ceil(Modes.measureLed5x7(root.sliderLedText, px).h)
                    antialiasing: true
                    onVisibleChanged: if (visible) requestPaint()
                    Component.onCompleted: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        Modes.drawLed5x7(ctx, root.sliderLedText, 0, 0, px, Modes.text, "rgba(53,58,71,0.38)")
                    }
                }
            }

            // Center Column: 248x248 Machined 60-Tick Ring + 5 Rounded Expanding Wedges + 94px Hub
            Item {
                Layout.preferredWidth: 248
                Layout.preferredHeight: 248
                Layout.alignment: Qt.AlignCenter

                Canvas {
                    id: wheelCanvas
                    anchors.fill: parent
                    antialiasing: true
                    onVisibleChanged: if (visible) requestPaint()
                    Component.onCompleted: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        const cx = 124
                        const cy = 124
                        const fMode = root.focusInfo

                        // Outer 60-tick machined instrument ring
                        for (let i = 0; i < 60; ++i) {
                            const a = (-90 + i * 6) * Math.PI / 180
                            const major = (i % 12) === 0
                            const r0 = major ? 116.5 : 118.5
                            const r1 = 122
                            ctx.beginPath()
                            ctx.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0)
                            ctx.lineTo(cx + Math.cos(a) * r1, cy + Math.sin(a) * r1)
                            ctx.strokeStyle = major ? "rgba(236,239,245,0.34)" : "rgba(236,239,245,0.14)"
                            ctx.lineWidth = major ? 1.25 : 0.85
                            ctx.stroke()
                        }

                        // 94px Center Hub Disc (r = 47)
                        ctx.beginPath()
                        ctx.arc(cx, cy, 47, 0, Math.PI * 2)
                        ctx.fillStyle = Modes.tile
                        ctx.fill()
                        ctx.lineWidth = 1.15
                        ctx.strokeStyle = Modes.lerpColor(Modes.edge, fMode.color, 0.55)
                        ctx.stroke()

                        // Continuous 360-deg stick-tracking inner directional arc (zero blur)
                        const sAng = Math.atan2(root.stickY, root.stickX)
                        const sMag = Math.min(1, Math.hypot(root.stickX, root.stickY))
                        if (sMag > 0.08) {
                            const arcSpan = (0.36 + 0.30 * sMag) * 0.5
                            ctx.save()
                            ctx.lineCap = "round"
                            ctx.lineWidth = 2.6
                            ctx.strokeStyle = fMode.color
                            ctx.beginPath()
                            ctx.arc(cx, cy, 52.5, sAng - arcSpan, sAng + arcSpan)
                            ctx.stroke()
                            ctx.restore()
                        }

                        // 5 Rounded Annular Wedge Sectors (pure matte --paper on focus)
                        const gapDeg = 6.5
                        const halfSpan = (72 - gapDeg) / 2
                        for (let idx = 0; idx < Modes.all.length; ++idx) {
                            const mo = Modes.all[idx]
                            const f = root.focusWeights[idx] ?? 0
                            const midRad = mo.ang * Math.PI / 180
                            const a0 = (mo.ang - halfSpan) * Math.PI / 180
                            const a1 = (mo.ang + halfSpan) * Math.PI / 180
                            const rIn = 59.5
                            const rOut = 103 + f * 9.5
                            const shift = f * 3.5
                            const wx = cx + Math.cos(midRad) * shift
                            const wy = cy + Math.sin(midRad) * shift

                            Modes.drawRoundedWedge(ctx, wx, wy, rIn, rOut, a0, a1, 8.5)
                            ctx.fillStyle = Modes.lerpColor(Modes.tile, Modes.paper, f)
                            ctx.fill()
                            ctx.lineWidth = f > 0.5 ? 1.2 : 1.0
                            ctx.strokeStyle = Modes.lerpColor(Modes.edge, Modes.paper, f * 0.85)
                            ctx.stroke()

                            // Mode signal pip near inner rim
                            const pr = rIn + 7.5
                            ctx.beginPath()
                            ctx.arc(wx + Math.cos(midRad) * pr, wy + Math.sin(midRad) * pr, 2.0 + f * 0.6, 0, Math.PI * 2)
                            ctx.fillStyle = mo.color
                            ctx.fill()

                            // Crisp monochrome geometric glyph (--muted -> --ink on --paper)
                            const gr = (rIn + rOut) * 0.5 + 3.2
                            const gx = wx + Math.cos(midRad) * gr
                            const gy = wy + Math.sin(midRad) * gr
                            const gCol = Modes.lerpColor(Modes.muted, Modes.ink, f)
                            const gScale = 1 + f * 0.14

                            ctx.save()
                            ctx.translate(gx, gy)
                            ctx.scale(gScale, gScale)
                            ctx.strokeStyle = gCol
                            ctx.fillStyle = gCol
                            ctx.lineCap = "round"
                            ctx.lineJoin = "round"
                            if (mo.key === "xbox360") {
                                ctx.font = "bold 17px sans-serif"
                                ctx.textAlign = "center"
                                ctx.textBaseline = "middle"
                                ctx.fillText("A", 0, 1)
                            } else if (mo.key === "direct") {
                                ctx.lineWidth = 2.2
                                ctx.beginPath(); ctx.arc(0, 0, 6.8, 0, Math.PI * 2); ctx.stroke()
                                ctx.beginPath(); ctx.arc(0, 0, 2.3, 0, Math.PI * 2); ctx.fill()
                            } else if (mo.key === "virtual_ds5") {
                                ctx.lineWidth = 2.2
                                ctx.beginPath()
                                ctx.moveTo(0, -7.2); ctx.lineTo(7.2, 5.6); ctx.lineTo(-7.2, 5.6)
                                ctx.closePath(); ctx.stroke()
                            } else if (mo.key === "keyboard") {
                                ctx.font = "bold 17px sans-serif"
                                ctx.textAlign = "center"
                                ctx.textBaseline = "middle"
                                ctx.fillText("K", 0, 1)
                            } else {
                                ctx.lineWidth = 2.2
                                ctx.beginPath(); ctx.arc(0, 0, 6.8, 0, Math.PI * 2); ctx.stroke()
                            }
                            ctx.restore()
                        }
                    }
                }

                // 94px Center Hub UI: mini 24-tick Emblem #5 + 16px LED mode name + profile name
                Column {
                    anchors.centerIn: parent
                    spacing: 5
                    width: 86

                    Canvas {
                        id: hubEmblem
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 22; height: 22
                        antialiasing: true
                        transform: Translate {
                            x: root.stickX * 2.5
                            y: root.stickY * 2.5
                        }
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            Modes.drawEmblem24(ctx, width, root.present, root.paused, root.focusInfo.color, root.emblemAngle, 0)
                        }
                    }

                    Canvas {
                        id: hubLed
                        anchors.horizontalCenter: parent.horizontalCenter
                        readonly property real px: 0.86
                        width: Math.ceil(Modes.measureLed16(root.hubLedText, px).w)
                        height: Math.ceil(Modes.measureLed16(root.hubLedText, px).h)
                        antialiasing: true
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            Modes.drawLed16(ctx, root.hubLedText, 0, 0, px, Modes.text, false)
                        }
                    }

                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: 4
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 4; height: 4; radius: 2
                            color: root.focusInfo.color
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(implicitWidth, 72)
                            text: root.service.profileLabel
                            textFormat: Text.PlainText
                            color: Modes.muted
                            font.family: "monospace"
                            font.pixelSize: 9
                            elide: Text.ElideRight
                        }
                    }
                }
            }

            // Right Column: [ R1 改键 ] + Spatial PS Diamond + Nothing Battery & 5x7 LED %
            ColumnLayout {
                Layout.preferredWidth: 122
                Layout.fillHeight: true
                Layout.topMargin: 14
                Layout.bottomMargin: 14
                spacing: 8

                // Slim [ R1 改键 ] capsule
                Rectangle {
                    Layout.alignment: Qt.AlignHCenter
                    implicitWidth: r1Row.implicitWidth + 24
                    implicitHeight: 28
                    radius: 14
                    color: Modes.tile
                    border.width: 1
                    border.color: Modes.edge
                    Row {
                        id: r1Row
                        anchors.centerIn: parent
                        spacing: 6
                        Text {
                            text: "R1"
                            textFormat: Text.PlainText
                            color: Modes.text
                            font.family: "monospace"
                            font.pixelSize: 10
                            font.bold: true
                        }
                        Text {
                            text: root.service.t("改键", "Remap")
                            textFormat: Text.PlainText
                            color: Modes.muted
                            font.pixelSize: 11
                            font.bold: true
                        }
                    }
                }

                // Monochrome spatial PlayStation diamond (118x118)
                Item {
                    Layout.alignment: Qt.AlignHCenter
                    Layout.preferredWidth: 118
                    Layout.preferredHeight: 118

                    component PsNode: Rectangle {
                        id: node
                        required property string shape
                        required property string caption
                        property bool active: false
                        width: 40; height: 40; radius: 20
                        color: active ? Modes.tile2 : Modes.tile
                        border.width: 1
                        border.color: active ? Qt.alpha(root.focusInfo.color, 0.65) : Modes.edge
                        Column {
                            anchors.centerIn: parent
                            spacing: 2
                            Canvas {
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: 12; height: 12
                                antialiasing: true
                                readonly property color strokeCol: node.active ? root.focusInfo.color : Modes.text
                                onStrokeColChanged: requestPaint()
                                onVisibleChanged: if (visible) requestPaint()
                                Component.onCompleted: requestPaint()
                                onPaint: {
                                    const ctx = getContext("2d")
                                    ctx.reset()
                                    ctx.strokeStyle = strokeCol
                                    ctx.lineWidth = 1.6
                                    ctx.lineCap = "round"
                                    ctx.lineJoin = "round"
                                    if (node.shape === "tri") {
                                        ctx.beginPath()
                                        ctx.moveTo(6, 2); ctx.lineTo(10.5, 10); ctx.lineTo(1.5, 10); ctx.closePath()
                                        ctx.stroke()
                                    } else if (node.shape === "sq") {
                                        ctx.beginPath()
                                        ctx.roundedRect(2.2, 2.2, 7.6, 7.6, 1.2, 1.2)
                                        ctx.stroke()
                                    } else if (node.shape === "cir") {
                                        ctx.beginPath()
                                        ctx.arc(6, 6, 4.1, 0, Math.PI * 2)
                                        ctx.stroke()
                                    } else {
                                        ctx.beginPath()
                                        ctx.moveTo(2.6, 2.6); ctx.lineTo(9.4, 9.4)
                                        ctx.moveTo(9.4, 2.6); ctx.lineTo(2.6, 9.4)
                                        ctx.stroke()
                                    }
                                }
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: node.caption
                                textFormat: Text.PlainText
                                color: node.active ? Modes.text : Modes.muted
                                font.pixelSize: 9
                                font.bold: true
                            }
                        }
                    }

                    PsNode {
                        x: 59 - width / 2; y: 19 - height / 2
                        shape: "tri"
                        active: root.paused
                        caption: active ? root.service.t("继续", "Go") : root.service.t("暂停", "Hold")
                    }
                    PsNode {
                        x: 20 - width / 2; y: 59 - height / 2
                        shape: "sq"
                        active: root.hidePhysical
                        caption: active ? root.service.t("已隐", "Hid") : root.service.t("隐藏", "Hide")
                    }
                    PsNode {
                        x: 98 - width / 2; y: 59 - height / 2
                        shape: "cir"
                        caption: root.service.t("退出", "Exit")
                    }
                    PsNode {
                        x: 59 - width / 2; y: 99 - height / 2
                        shape: "x"
                        caption: root.service.t("方案", "Prof")
                    }
                }

                // Bottom monochrome battery bar + 5x7 LED %
                Row {
                    Layout.alignment: Qt.AlignHCenter
                    spacing: 7
                    Item {
                        anchors.verticalCenter: parent.verticalCenter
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
                                color: root.present ? Modes.text : Modes.dim
                            }
                        }
                        Rectangle {
                            x: 15; y: 3; width: 2; height: 3; radius: 1
                            color: Modes.muted
                        }
                    }
                    Canvas {
                        id: battLed
                        anchors.verticalCenter: parent.verticalCenter
                        readonly property string str: root.present ? root.batteryPct + "%" : "--"
                        readonly property real px: 1.4
                        width: Math.ceil(Modes.measureLed5x7(str, px).w)
                        height: Math.ceil(Modes.measureLed5x7(str, px).h)
                        antialiasing: true
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            Modes.drawLed5x7(ctx, str, 0, 0, px, Modes.text, "rgba(53,58,71,0.38)")
                        }
                    }
                }
            }
        }
    }
}
