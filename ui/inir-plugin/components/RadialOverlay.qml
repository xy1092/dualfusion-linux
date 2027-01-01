pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import "Modes.js" as Modes

// Transparent 760x456 Restrained Mineral Glass Radial HUD (Style 1, ZERO outer card).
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
    readonly property string sliderText: gain ? amount.toFixed(1) + "X"
        : amount < 0 ? "AUTO" : Math.round(amount) + "%"
    readonly property string hubTitle: !present
        ? (service.english ? "Scanning" : "寻航中")
        : (service.english ? focusInfo.enName : focusInfo.name)
    readonly property real rawStickAngleDeg: frame?.right_stick_angle_deg ?? focusInfo.ang
    readonly property real rawStickMag: frame?.right_stick_magnitude ?? 0

    // Smooth wedge-expansion & 360-deg stick-tracking animation state
    property var focusWeights: [0, 0, 1, 0, 0]
    property real stickX: 0
    property real stickY: 0
    property real targetStickX: 0
    property real targetStickY: 0
    property bool animating: false

    function syncTargets(): void {
        const mag = rawStickMag > 0.12 ? Math.min(1, rawStickMag) : 0.78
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
        }
    }
    onFocusIndexChanged: {
        syncTargets()
        wheelCanvas.requestPaint()
    }
    onRawStickAngleDegChanged: syncTargets()
    onRawStickMagChanged: syncTargets()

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
    implicitWidth: 760
    implicitHeight: 456
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    // 100% transparent floating root — ZERO rectangular backdrop card!
    Item {
        anchors.centerIn: parent
        width: 740
        height: 436

        RowLayout {
            anchors.fill: parent
            spacing: 28

            // ============================================================
            // Left Column: Floating Smoked-Glass Vertical Slider Pill
            // ============================================================
            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                Layout.preferredWidth: 52
                Layout.preferredHeight: 312
                radius: 26
                color: "#E00F1117"
                border.width: 1
                border.color: "#22FFFFFF"

                ColumnLayout {
                    anchors.fill: parent
                    anchors.topMargin: 16
                    anchors.bottomMargin: 16
                    spacing: 12

                    Canvas {
                        Layout.alignment: Qt.AlignHCenter
                        width: 22; height: 22
                        antialiasing: true
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            ctx.strokeStyle = "rgba(235, 237, 242, 0.85)"
                            ctx.lineWidth = 1.9
                            ctx.lineCap = "round"
                            ctx.lineJoin = "round"
                            ctx.beginPath()
                            ctx.moveTo(2, 11); ctx.lineTo(5, 11); ctx.lineTo(7.2, 6)
                            ctx.lineTo(10.4, 16); ctx.lineTo(13.6, 8); ctx.lineTo(16.2, 12.5)
                            ctx.lineTo(18, 11); ctx.lineTo(20, 11)
                            ctx.stroke()
                        }
                    }

                    Item {
                        Layout.alignment: Qt.AlignHCenter
                        Layout.preferredWidth: 24
                        Layout.fillHeight: true

                        Rectangle {
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.top: parent.top
                            anchors.bottom: parent.bottom
                            width: 8
                            radius: 4
                            color: "#22FFFFFF"
                        }

                        Rectangle {
                            id: vFill
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.bottom: parent.bottom
                            width: 8
                            height: Math.max(8, parent.height * root.sliderRatio)
                            radius: 4
                            gradient: Gradient {
                                GradientStop { position: 0.0; color: root.focusInfo.mineral }
                                GradientStop { position: 1.0; color: root.focusInfo.deep }
                            }
                            Behavior on height { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }
                        }

                        Rectangle {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: Math.max(0, Math.min(parent.height - height, parent.height - vFill.height - height / 2))
                            width: 18; height: 18; radius: 9
                            color: "#ECEBE6"
                            border.width: 2
                            border.color: root.focusInfo.mineral
                        }
                    }

                    Text {
                        Layout.alignment: Qt.AlignHCenter
                        text: root.sliderText
                        textFormat: Text.PlainText
                        color: "#E8EBF2"
                        font.family: "monospace"
                        font.pixelSize: 12
                        font.bold: true
                    }
                }
            }

            // ============================================================
            // Center: 436x436 Transparent Restrained Mineral Glass Wheel
            // ============================================================
            Item {
                Layout.preferredWidth: 436
                Layout.preferredHeight: 436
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
                        const cx = 218
                        const cy = 218
                        const fMode = root.focusInfo

                        // 1. Five translucent smoked-glass wedges with anodized mineral velvet focus
                        const gapDeg = 5.4
                        const halfSpan = (72 - gapDeg) / 2
                        for (let idx = 0; idx < Modes.all.length; ++idx) {
                            const mo = Modes.all[idx]
                            const f = root.focusWeights[idx] ?? 0
                            const midRad = mo.ang * Math.PI / 180
                            const a0 = (mo.ang - halfSpan) * Math.PI / 180
                            const a1 = (mo.ang + halfSpan) * Math.PI / 180
                            const rIn = 88 + f * 4.5
                            const rOut = 176 + f * 15

                            Modes.drawRoundedWedge(ctx, cx, cy, rIn, rOut, a0, a1, 14)
                            ctx.fillStyle = "rgba(16, 18, 25, 0.80)"
                            ctx.fill()

                            if (f > 0.02) {
                                const grad = ctx.createLinearGradient(
                                    cx + Math.cos(midRad) * rIn, cy + Math.sin(midRad) * rIn,
                                    cx + Math.cos(midRad) * rOut, cy + Math.sin(midRad) * rOut
                                )
                                grad.addColorStop(0, mo.deep)
                                grad.addColorStop(1, mo.mid)
                                ctx.save()
                                ctx.globalAlpha = f * 0.92
                                ctx.fillStyle = grad
                                ctx.fill()
                                ctx.restore()
                            }

                            ctx.save()
                            if (f > 0.08) {
                                ctx.strokeStyle = mo.mineral
                                ctx.globalAlpha = 0.35 + f * 0.55
                                ctx.lineWidth = 1.65
                            } else {
                                ctx.strokeStyle = "rgba(255, 255, 255, 0.12)"
                                ctx.lineWidth = 1.15
                            }
                            ctx.stroke()
                            ctx.restore()

                            // Crisp geometric mode glyph (mineral color idle -> warm white focused)
                            const gr = (rIn + rOut) * 0.5
                            const gx = cx + Math.cos(midRad) * gr
                            const gy = cy + Math.sin(midRad) * gr
                            const gCol = Modes.lerpColor(mo.mineral, "#F5F6FA", f)
                            const gScale = 1 + f * 0.14

                            ctx.save()
                            ctx.translate(gx, gy)
                            ctx.scale(gScale, gScale)
                            ctx.strokeStyle = gCol
                            ctx.fillStyle = gCol
                            ctx.lineWidth = 3.2
                            ctx.lineCap = "round"
                            ctx.lineJoin = "round"
                            if (mo.key === "xbox360") {
                                ctx.beginPath()
                                ctx.moveTo(0, -15); ctx.lineTo(13, 14)
                                ctx.moveTo(0, -15); ctx.lineTo(-13, 14)
                                ctx.moveTo(-7.5, 4.5); ctx.lineTo(7.5, 4.5)
                                ctx.stroke()
                            } else if (mo.key === "direct") {
                                ctx.beginPath(); ctx.arc(0, 0, 14, 0, Math.PI * 2); ctx.stroke()
                                ctx.beginPath(); ctx.arc(0, 0, 5, 0, Math.PI * 2); ctx.fill()
                            } else if (mo.key === "virtual_ds5") {
                                ctx.beginPath()
                                ctx.moveTo(0, -14.5); ctx.lineTo(14.5, 11.5); ctx.lineTo(-14.5, 11.5)
                                ctx.closePath(); ctx.stroke()
                            } else if (mo.key === "keyboard") {
                                ctx.beginPath()
                                ctx.moveTo(-9, -14); ctx.lineTo(-9, 14)
                                ctx.moveTo(10, -13.5); ctx.lineTo(-8, 0.8); ctx.lineTo(11, 14)
                                ctx.stroke()
                            } else {
                                ctx.beginPath(); ctx.arc(0, 0, 13.5, 0, Math.PI * 2); ctx.stroke()
                            }
                            ctx.restore()
                        }

                        // 2. Floating Smoked-Glass Center Hub Disc (r = 79)
                        const hubR = 79
                        ctx.beginPath()
                        ctx.arc(cx, cy, hubR, 0, Math.PI * 2)
                        ctx.fillStyle = "rgba(15, 17, 23, 0.88)"
                        ctx.fill()
                        ctx.lineWidth = 1.3
                        ctx.strokeStyle = "rgba(255, 255, 255, 0.13)"
                        ctx.stroke()

                        // 3. Continuous 360-deg stick-tracking mineral arc on hub rim (zero blur)
                        const sAng = Math.atan2(root.stickY, root.stickX)
                        const sMag = Math.min(1, Math.hypot(root.stickX, root.stickY))
                        if (sMag > 0.08) {
                            const arcSpan = (22 + 10 * sMag) * Math.PI / 180
                            ctx.save()
                            ctx.lineCap = "round"
                            ctx.lineWidth = 3.6
                            ctx.strokeStyle = fMode.mineral
                            ctx.globalAlpha = Math.min(1, 0.45 + 0.55 * sMag)
                            ctx.beginPath()
                            ctx.arc(cx, cy, hubR + 1.5, sAng - arcSpan, sAng + arcSpan)
                            ctx.stroke()
                            ctx.restore()
                        }
                    }
                }

                // Center Hub Overlay: Mineral dot + Bold Mode Title + Mineral Profile Name
                Column {
                    anchors.centerIn: parent
                    spacing: 8
                    width: 142

                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 10; height: 10; radius: 5
                        color: root.focusInfo.mineral
                        transform: Translate {
                            x: root.stickX * 3
                            y: root.stickY * 3
                        }
                    }

                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 138
                        horizontalAlignment: Text.AlignHCenter
                        text: root.hubTitle
                        textFormat: Text.PlainText
                        color: "#F2F4F8"
                        font.pixelSize: 20
                        font.bold: true
                        elide: Text.ElideRight
                    }

                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 130
                        horizontalAlignment: Text.AlignHCenter
                        text: root.service.profileLabel
                        textFormat: Text.PlainText
                        color: root.focusInfo.mineral
                        font.pixelSize: 12
                        font.bold: true
                        elide: Text.ElideRight
                    }
                }
            }

            // ============================================================
            // Right Column: Floating [R1 改键模式] + Muted Mineral △□○✕ Diamond + Battery
            // ============================================================
            ColumnLayout {
                Layout.preferredWidth: 188
                Layout.alignment: Qt.AlignVCenter
                spacing: 18

                // Floating [ R1 改键模式 ] smoked-glass capsule
                Rectangle {
                    Layout.alignment: Qt.AlignHCenter
                    implicitWidth: r1Row.implicitWidth + 32
                    implicitHeight: 36
                    radius: 18
                    color: "#E00F1117"
                    border.width: 1
                    border.color: "#26FFFFFF"
                    Row {
                        id: r1Row
                        anchors.centerIn: parent
                        spacing: 8
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: r1Key.implicitWidth + 12
                            height: 20
                            radius: 6
                            color: "#2ACFA25E"
                            border.width: 1
                            border.color: "#60CFA25E"
                            Text {
                                id: r1Key
                                anchors.centerIn: parent
                                text: "R1"
                                textFormat: Text.PlainText
                                color: "#D8B377"
                                font.family: "monospace"
                                font.pixelSize: 11
                                font.bold: true
                            }
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: root.service.t("改键模式", "Remap")
                            textFormat: Text.PlainText
                            color: "#E8EBF2"
                            font.pixelSize: 13
                            font.bold: true
                        }
                    }
                }

                // Muted Mineral PlayStation Diamond (184x184)
                Item {
                    Layout.alignment: Qt.AlignHCenter
                    Layout.preferredWidth: 184
                    Layout.preferredHeight: 184

                    component PsNode: Rectangle {
                        id: node
                        required property string shape
                        required property string caption
                        required property color accent
                        required property color deepFill
                        property bool active: false
                        width: 62; height: 62; radius: 31
                        color: active ? Qt.alpha(deepFill, 0.90) : "#E00F1117"
                        border.width: 1
                        border.color: active ? Qt.alpha(accent, 0.86) : "#26FFFFFF"
                        Column {
                            anchors.centerIn: parent
                            spacing: 3
                            Canvas {
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: 16; height: 16
                                antialiasing: true
                                readonly property color strokeCol: node.active ? "#F5F7FB" : node.accent
                                onStrokeColChanged: requestPaint()
                                onVisibleChanged: if (visible) requestPaint()
                                Component.onCompleted: requestPaint()
                                onPaint: {
                                    const ctx = getContext("2d")
                                    ctx.reset()
                                    ctx.strokeStyle = strokeCol
                                    ctx.lineWidth = 2.0
                                    ctx.lineCap = "round"
                                    ctx.lineJoin = "round"
                                    if (node.shape === "tri") {
                                        ctx.beginPath()
                                        ctx.moveTo(8, 2.5); ctx.lineTo(14, 13.5); ctx.lineTo(2, 13.5); ctx.closePath()
                                        ctx.stroke()
                                    } else if (node.shape === "sq") {
                                        ctx.beginPath()
                                        ctx.roundedRect(3, 3, 10, 10, 1.5, 1.5)
                                        ctx.stroke()
                                    } else if (node.shape === "cir") {
                                        ctx.beginPath()
                                        ctx.arc(8, 8, 5.5, 0, Math.PI * 2)
                                        ctx.stroke()
                                    } else {
                                        ctx.beginPath()
                                        ctx.moveTo(3.5, 3.5); ctx.lineTo(12.5, 12.5)
                                        ctx.moveTo(12.5, 3.5); ctx.lineTo(3.5, 12.5)
                                        ctx.stroke()
                                    }
                                }
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: node.caption
                                textFormat: Text.PlainText
                                color: "#EAEDF5"
                                font.pixelSize: 11
                                font.bold: true
                            }
                        }
                    }

                    PsNode {
                        x: 61; y: 0
                        shape: "tri"
                        accent: "#58B98B"
                        deepFill: "#2F6B51"
                        active: root.paused
                        caption: active ? root.service.t("继续", "Go") : root.service.t("暂停", "Hold")
                    }
                    PsNode {
                        x: 0; y: 61
                        shape: "sq"
                        accent: "#7B9BE6"
                        deepFill: "#3B538A"
                        active: root.hidePhysical
                        caption: active ? root.service.t("已隐", "Hid") : root.service.t("隐藏", "Hide")
                    }
                    PsNode {
                        x: 122; y: 61
                        shape: "cir"
                        accent: "#CF748E"
                        deepFill: "#73384D"
                        caption: root.service.t("退出", "Exit")
                    }
                    PsNode {
                        x: 61; y: 122
                        shape: "x"
                        accent: "#9B8EE0"
                        deepFill: "#4A4278"
                        caption: root.service.t("方案", "Prof")
                    }
                }

                // Floating Smoked-Glass Battery Pill
                Rectangle {
                    Layout.alignment: Qt.AlignHCenter
                    implicitWidth: battRow.implicitWidth + 28
                    implicitHeight: 32
                    radius: 16
                    color: "#E00F1117"
                    border.width: 1
                    border.color: "#22FFFFFF"
                    Row {
                        id: battRow
                        anchors.centerIn: parent
                        spacing: 8
                        Item {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 24; height: 12
                            Rectangle {
                                width: 21; height: 12; radius: 3
                                color: "transparent"
                                border.width: 1
                                border.color: "#C858B98B"
                                Rectangle {
                                    x: 2; y: 2
                                    width: Math.max(0, Math.round(17 * Math.min(1, root.batteryPct / 100)))
                                    height: 8; radius: 1
                                    color: root.present ? "#58B98B" : "#798090"
                                }
                            }
                            Rectangle {
                                x: 22; y: 3; width: 2; height: 6; radius: 1
                                color: "#C858B98B"
                            }
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: root.present ? root.batteryPct + "%" : "--"
                            textFormat: Text.PlainText
                            color: "#E5E8F0"
                            font.family: "monospace"
                            font.pixelSize: 12
                            font.bold: true
                        }
                    }
                }
            }
        }
    }
}
