pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Wayland
import "Modes.js" as Modes

PanelWindow {
    id: root
    required property var service
    readonly property var frame: service.radial
    readonly property string placement: frame?.anchor ?? "center"
    readonly property string sector: frame?.highlighted_sector ?? "none"
    readonly property var battery: frame?.battery ?? service.snapshot?.battery
    readonly property bool gain: frame?.slider_target === "a2h_gain"
    readonly property real amount: frame?.slider_value ?? 0

    visible: frame?.open ?? false
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "inir:dualfusion-radial"
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    color: "transparent"
    implicitWidth: 556
    implicitHeight: 336
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    Rectangle {
        anchors.fill: parent
        anchors.margins: 16
        radius: 38
        color: "#EB0C1424"
        border.color: "#405B7493"

        Column {
            x: 18
            y: 36
            width: 78
            spacing: 10
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                color: "#CBD5E1"
                font.pixelSize: 13
                text: root.gain ? "触觉增益" : root.frame?.slider_target === "speaker_vol" ? "扬声器" : "震动"
            }
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 16
                height: 164
                radius: 8
                color: "#273750"
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    radius: 8
                    color: "#7DD3FC"
                    height: parent.height * Math.max(0, Math.min(1, root.amount / (root.gain ? 4 : 100)))
                    Behavior on height { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }
                }
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.gain ? root.amount.toFixed(2) + "×" : Math.round(root.amount) + "%"
                color: "white"
                font.bold: true
            }
        }

        Item {
            id: wheel
            x: 94
            y: 6
            width: 260
            height: 260
            Repeater {
                model: Modes.all
                delegate: Item {
                    id: slice
                    required property int index
                    required property var modelData
                    readonly property real angle: index * (2 * Math.PI / 5) - Math.PI / 2
                    readonly property bool selected: root.sector === modelData.key
                    property real offset: selected ? 10 : 0
                    Behavior on offset { NumberAnimation { duration: 85; easing.type: Easing.OutCubic } }
                    x: Math.cos(angle) * offset
                    y: Math.sin(angle) * offset
                    width: 260
                    height: 260
                    opacity: selected || root.sector === "none" ? 1 : 0.48
                    Canvas {
                        anchors.fill: parent
                        onPaint: {
                            const ctx = getContext("2d")
                            ctx.reset()
                            ctx.lineWidth = 60
                            ctx.strokeStyle = slice.modelData.color
                            ctx.beginPath()
                            ctx.arc(130, 130, 88, slice.angle - 0.595, slice.angle + 0.595)
                            ctx.stroke()
                        }
                    }
                    Column {
                        x: 130 + 88 * Math.cos(slice.angle) - width / 2
                        y: 130 + 88 * Math.sin(slice.angle) - height / 2
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: slice.modelData.glyph
                            font.pixelSize: 22
                            font.bold: true
                            color: "white"
                        }
                        Text {
                            text: slice.modelData.name
                            font.pixelSize: 11
                            font.bold: true
                            color: "white"
                        }
                    }
                }
            }

            Canvas {
                anchors.centerIn: parent
                width: 108
                height: 108
                readonly property real angle: (root.frame?.right_stick_angle_deg ?? 0) * Math.PI / 180
                readonly property real magnitude: root.frame?.right_stick_magnitude ?? 0
                readonly property color tint: root.sector === "none" ? Modes.slate : Modes.find(root.sector).color
                onAngleChanged: requestPaint()
                onMagnitudeChanged: requestPaint()
                onTintChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    if (magnitude > 0) {
                        ctx.strokeStyle = tint
                        ctx.lineWidth = 5
                        ctx.lineCap = "round"
                        ctx.beginPath()
                        ctx.arc(54, 54, 49, angle - 0.45 * magnitude, angle + 0.45 * magnitude)
                        ctx.stroke()
                    }
                }
            }
            Text {
                anchors.centerIn: parent
                text: root.sector === "none" ? "R" : Modes.find(root.sector).glyph
                color: root.sector === "none" ? Modes.slate : Modes.find(root.sector).color
                font.pixelSize: 32
                font.bold: true
            }
        }

        Column {
            x: 367
            y: 42
            spacing: 12
            Repeater {
                model: [["R1", "映射", "quick_remap"], ["△", "暂停 / 继续", "toggle_pause"],
                        ["□", "隐藏物理", "toggle_hide_physical"], ["×", "保存游戏配置", "save_for_foreground"],
                        ["○", "关闭", "close"]]
                delegate: Row {
                    required property var modelData
                    spacing: 8
                    opacity: !root.frame?.quick_actions?.length || root.frame.quick_actions.includes(modelData[2]) ? 1 : 0.43
                    Text { width: 26; text: parent.modelData[0]; color: "#7DD3FC"; font.bold: true; font.pixelSize: 16 }
                    Text { text: parent.modelData[1]; color: "#E2E8F0"; font.pixelSize: 14 }
                }
            }
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 269
            spacing: 9
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: 28
                height: 14
                radius: 4
                color: "transparent"
                border.color: "#94A3B8"
                Rectangle {
                    x: 3
                    y: 3
                    radius: 2
                    width: 22 * (root.battery?.percent ?? 0) / 100
                    height: 8
                    color: (root.battery?.percent ?? 0) <= 20 ? "#F43F5E" : "#10B981"
                }
            }
            Text {
                color: "#E2E8F0"
                text: (root.battery ? root.battery.percent + "%" + (root.battery.charging ? " ⚡" : "") : "—")
                      + "   ·   " + Modes.transport(root.service.snapshot?.transport)
            }
        }
    }
}
