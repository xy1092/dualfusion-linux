pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Wayland
import "Modes.js" as Modes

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
    readonly property var battery: frame?.battery ?? stateData?.battery
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool hidePhysical: stateData?.hide_physical ?? false
    readonly property string target: frame?.slider_target ?? service.appSettings.slider_target
    readonly property bool gain: target === "a2h_gain"
    readonly property real amount: frame?.slider_value ?? (gain ? stateData?.audio_to_haptics?.gain ?? 1
                                          : target === "speaker_vol" ? service.speaker : Math.max(0, service.rumble))
    readonly property real sliderRatio: Math.max(0, Math.min(1, amount / (gain ? 4 : 100)))
    readonly property string profileLabel: {
        const fg = stateData?.foreground
        if (fg && (fg.title || fg.app_id))
            return fg.title || fg.app_id
        const id = stateData?.active_profile_id
        return id && id !== "global" ? id : service.t("全局默认", "Global")
    }

    visible: frame?.open ?? false
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "inir:dualfusion-radial"
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    color: "transparent"
    implicitWidth: 644
    implicitHeight: 404
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    // Rounded annular sector helper (in Canvas 2D coordinates).
    function drawRoundedSector(ctx, cx, cy, rIn, rOut, a0, a1, cornerR) {
        const cOut = Math.min(cornerR, (rOut - rIn) * 0.35)
        const cIn = Math.min(cornerR * 0.75, (rOut - rIn) * 0.30)
        const daOut = cOut / rOut
        const daIn = cIn / rIn
        const p0x = cx + (rIn + cIn) * Math.cos(a0)
        const p0y = cy + (rIn + cIn) * Math.sin(a0)
        const p1x = cx + (rOut - cOut) * Math.cos(a0)
        const p1y = cy + (rOut - cOut) * Math.sin(a0)
        const p2x = cx + rOut * Math.cos(a0 + daOut)
        const p2y = cy + rOut * Math.sin(a0 + daOut)
        const p3x = cx + rOut * Math.cos(a1 - daOut)
        const p3y = cy + rOut * Math.sin(a1 - daOut)
        const p4x = cx + (rOut - cOut) * Math.cos(a1)
        const p4y = cy + (rOut - cOut) * Math.sin(a1)
        const p5x = cx + (rIn + cIn) * Math.cos(a1)
        const p5y = cy + (rIn + cIn) * Math.sin(a1)
        const p6x = cx + rIn * Math.cos(a1 - daIn)
        const p6y = cy + rIn * Math.sin(a1 - daIn)
        const p7x = cx + rIn * Math.cos(a0 + daIn)
        const p7y = cy + rIn * Math.sin(a0 + daIn)

        ctx.beginPath()
        ctx.moveTo(p0x, p0y)
        ctx.lineTo(p1x, p1y)
        ctx.quadraticCurveTo(cx + rOut * Math.cos(a0), cy + rOut * Math.sin(a0), p2x, p2y)
        ctx.arc(cx, cy, rOut, a0 + daOut, a1 - daOut, false)
        ctx.quadraticCurveTo(cx + rOut * Math.cos(a1), cy + rOut * Math.sin(a1), p4x, p4y)
        ctx.lineTo(p5x, p5y)
        ctx.quadraticCurveTo(cx + rIn * Math.cos(a1), cy + rIn * Math.sin(a1), p6x, p6y)
        ctx.arc(cx, cy, rIn, a1 - daIn, a0 + daIn, true)
        ctx.quadraticCurveTo(cx + rIn * Math.cos(a0), cy + rIn * Math.sin(a0), p0x, p0y)
        ctx.closePath()
    }

    Rectangle {
        id: card
        anchors.fill: parent
        anchors.margins: 12
        radius: 26
        color: "#EB1E2026"
        border.width: 1
        border.color: "#2EFFFFFF"

        // Left sleek vertical slider (Rumble / Speaker / Audio-to-Haptics Gain)
        Item {
            id: sliderArea
            x: 24
            y: 34
            width: 58
            height: 312

            Text {
                id: sliderTitle
                anchors.horizontalCenter: parent.horizontalCenter
                y: 0
                text: root.gain ? root.service.t("A2H 增益", "A2H gain")
                    : root.target !== "speaker_vol" ? root.service.t("震动", "Rumble")
                    : root.service.speaker < 0 ? root.service.t("音量跟随", "Follow") : root.service.t("音量", "Volume")
                color: "#CBD5E1"
                font.pixelSize: 12
                font.weight: Font.Medium
            }

            Item {
                id: trackBox
                anchors.horizontalCenter: parent.horizontalCenter
                y: 34
                width: 28
                height: 230

                Rectangle {
                    id: track
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 4
                    height: parent.height
                    radius: 2
                    color: "#525763"

                    Rectangle {
                        anchors.bottom: parent.bottom
                        width: parent.width
                        radius: 2
                        color: root.service.accentColor
                        height: parent.height * root.sliderRatio
                        Behavior on height { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }
                    }
                }

                Rectangle {
                    id: knobHalo
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: track.height * (1 - root.sliderRatio) - height / 2
                    width: 22
                    height: 22
                    radius: 11
                    color: "#383B44"
                    border.width: 1
                    border.color: "#36FFFFFF"
                    Behavior on y { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }

                    Rectangle {
                        anchors.centerIn: parent
                        width: 10
                        height: 10
                        radius: 5
                        color: root.service.accentColor
                    }
                }
            }

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: parent.bottom
                text: root.gain ? root.amount.toFixed(1) + "×"
                      : root.target === "speaker_vol" && root.amount < 0 ? root.service.t("跟随", "Follow") : Math.round(root.amount) + "%"
                color: "#F1F5F9"
                font.pixelSize: 13
                font.bold: true
            }
        }

        // Center-left precision 5-sector annular wheel
        Item {
            id: wheel
            x: 96
            y: 26
            width: 328
            height: 328

            Repeater {
                model: Modes.all
                delegate: Item {
                    id: slice
                    required property int index
                    required property var modelData
                    readonly property real angle: index * (2 * Math.PI / 5) - Math.PI / 2
                    readonly property bool highlighted: root.sector === modelData.key
                    readonly property bool currentActive: root.sector === "none" && root.activeMode === modelData.key
                    readonly property bool lit: highlighted || currentActive
                    property real pop: highlighted ? 12 : currentActive ? 6 : 0
                    Behavior on pop { NumberAnimation { duration: 95; easing.type: Easing.OutCubic } }

                    x: Math.cos(angle) * pop
                    y: Math.sin(angle) * pop
                    width: 328
                    height: 328

                    Canvas {
                        id: wedgeCanvas
                        anchors.fill: parent
                        readonly property bool isLit: slice.lit
                        readonly property color accent: slice.modelData.color
                        onIsLitChanged: requestPaint()
                        onVisibleChanged: if (visible) requestPaint()
                        Component.onCompleted: requestPaint()
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            const cx = width / 2
                            const cy = height / 2
                            const halfSpan = (Math.PI / 5) - 0.048
                            root.drawRoundedSector(ctx, cx, cy, 76, 146, slice.angle - halfSpan, slice.angle + halfSpan, 12)
                            if (isLit) {
                                ctx.fillStyle = accent
                                ctx.fill()
                                ctx.lineWidth = 1.4
                                ctx.strokeStyle = Qt.rgba(1, 1, 1, 0.28)
                                ctx.stroke()
                            } else {
                                ctx.fillStyle = "#31333A"
                                ctx.fill()
                                ctx.lineWidth = 1.2
                                ctx.strokeStyle = "#464954"
                                ctx.stroke()
                            }
                        }
                    }

                    Text {
                        x: 164 + 111 * Math.cos(slice.angle) - width / 2
                        y: 164 + 111 * Math.sin(slice.angle) - height / 2
                        text: slice.modelData.glyph
                        font.pixelSize: 28
                        font.bold: true
                        color: slice.lit ? "#FFFFFF" : slice.modelData.color
                    }
                }
            }

            // Inner matte center hub
            Rectangle {
                anchors.centerIn: parent
                width: 136
                height: 136
                radius: 68
                color: "#22242B"
                border.width: 1
                border.color: "#3A3D47"

                Canvas {
                    id: innerArc
                    anchors.fill: parent
                    readonly property real stickAngle: (root.frame?.right_stick_angle_deg ?? 0) * Math.PI / 180
                    readonly property real stickMag: root.frame?.right_stick_magnitude ?? 0
                    readonly property int modeIdx: Modes.all.findIndex(m => m.key === root.focusMode)
                    readonly property real modeAngle: (modeIdx >= 0 ? modeIdx : 0) * (2 * Math.PI / 5) - Math.PI / 2
                    readonly property color tint: root.focusInfo.color
                    onStickAngleChanged: requestPaint()
                    onStickMagChanged: requestPaint()
                    onModeIdxChanged: requestPaint()
                    onTintChanged: requestPaint()
                    onVisibleChanged: if (visible) requestPaint()
                    Component.onCompleted: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        const a = stickMag > 0.15 ? stickAngle : modeAngle
                        ctx.strokeStyle = tint
                        ctx.lineWidth = 3.5
                        ctx.lineCap = "round"
                        ctx.beginPath()
                        ctx.arc(width / 2, height / 2, width / 2 - 2, a - 0.36, a + 0.36)
                        ctx.stroke()
                    }
                }

                Column {
                    anchors.centerIn: parent
                    spacing: 4
                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 8
                        height: 8
                        radius: 4
                        color: root.focusInfo.color
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: root.service.modeName(root.focusInfo.key)
                        color: root.focusInfo.color
                        font.pixelSize: 15
                        font.bold: true
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 108
                        horizontalAlignment: Text.AlignHCenter
                        elide: Text.ElideRight
                        text: root.profileLabel
                        color: "#94A3B8"
                        font.pixelSize: 11
                        textFormat: Text.PlainText
                    }
                }
            }
        }

        // Right PlayStation diamond action cluster + R1 capsule + Battery indicator
        Item {
            id: rightCluster
            x: 444
            y: 52
            width: 154
            height: 292

            // Top R1 capsule
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 8
                width: 118
                height: 36
                radius: 18
                color: "#2C2E35"
                border.width: 1
                border.color: "#434651"
                Row {
                    anchors.centerIn: parent
                    spacing: 8
                    Text { text: "R1"; color: "#E6C2A3"; font.pixelSize: 13; font.bold: true }
                    Text { text: root.service.t("改键", "Remap"); color: "#E2E8F0"; font.pixelSize: 13 }
                }
            }

            component FaceBadge: Rectangle {
                id: badge
                required property string symbol
                required property string caption
                required property color glyphColor
                property bool active: false
                width: 54
                height: 54
                radius: 27
                color: badge.active ? "#355391" : "#2C2E35"
                border.width: 1
                border.color: badge.active ? "#60A5FA" : "#444854"

                Column {
                    anchors.centerIn: parent
                    spacing: 1
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: badge.symbol
                        color: badge.active ? "#93C5FD" : badge.glyphColor
                        font.pixelSize: 16
                        font.bold: true
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: badge.caption
                        color: badge.active ? "#F8FAFC" : "#CBD5E1"
                        font.pixelSize: 10
                    }
                }
            }

            // Diamond face-button arrangement (△ top, □ left, ○ right, × bottom)
            Item {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 66
                width: 146
                height: 146

                FaceBadge {
                    x: 46; y: 0
                    symbol: "△"
                    caption: root.paused ? root.service.t("继续", "Resume") : root.service.t("暂停", "Pause")
                    glyphColor: "#34D399"
                    active: root.paused
                }
                FaceBadge {
                    x: 0; y: 46
                    symbol: "□"
                    caption: root.service.t("隐藏", "Hide")
                    glyphColor: "#818CF8"
                    active: root.hidePhysical
                }
                FaceBadge {
                    x: 92; y: 46
                    symbol: "○"
                    caption: root.service.t("退出", "Exit")
                    glyphColor: "#FB7185"
                }
                FaceBadge {
                    x: 46; y: 92
                    symbol: "×"
                    caption: root.service.t("方案", "Profile")
                    glyphColor: "#60A5FA"
                }
            }

            // Bottom battery pill
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 238
                spacing: 8
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 28
                    height: 14
                    radius: 4
                    color: "transparent"
                    border.width: 2
                    border.color: !root.battery ? "#64748B" : root.battery.percent <= 20 ? "#FB7185" : "#34D399"
                    Rectangle {
                        x: 2; y: 2
                        height: 10
                        radius: 2
                        width: root.battery ? Math.max(2, 24 * root.battery.percent / 100) : 0
                        color: !root.battery ? "#64748B" : root.battery.percent <= 20 ? "#FB7185" : "#34D399"
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.battery ? root.battery.percent + "%" + (root.battery.charging ? " ⚡" : "") : root.service.t("未连手柄", "No pad")
                    color: root.battery ? "#E2E8F0" : "#94A3B8"
                    font.pixelSize: 13
                    font.bold: true
                }
            }
        }
    }
}
