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
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool hidePhysical: stateData?.hide_physical ?? false
    readonly property string target: frame?.slider_target ?? service.appSettings.slider_target
    readonly property bool gain: target === "a2h_gain"
    readonly property real amount: frame?.slider_value ?? (gain ? stateData?.audio_to_haptics?.gain ?? 1
                                          : target === "speaker_vol" ? service.speaker : Math.max(0, service.rumble))
    readonly property real sliderRatio: Math.max(0, Math.min(1, amount / (gain ? 4 : 100)))

    visible: frame?.open ?? false
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "inir:dualfusion-radial"
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    color: "transparent"
    implicitWidth: 764
    implicitHeight: 412
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    component Island: Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        radius: 20
        color: "#E6181A21"
        border.width: 1
        border.color: "#1FFFFFFF"
    }

    Island {
        anchors.right: wheel.left
        anchors.rightMargin: 20
        width: 82
        height: 258
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 17
            text: root.gain ? root.service.t("A2H 增益", "A2H gain")
                : root.target !== "speaker_vol" ? root.service.t("震动", "Rumble")
                : root.service.speaker < 0 ? root.service.t("音量跟随", "Follow") : root.service.t("音量", "Volume")
            color: "#CBD5E1"
            font.pixelSize: 12
        }
        Rectangle {
            anchors.centerIn: parent
            width: 8
            height: 166
            radius: 4
            color: "#343640"
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: parent.height * root.sliderRatio
                radius: 4
                color: Modes.champagne
                Behavior on height { NumberAnimation { duration: 75; easing.type: Easing.OutQuad } }
            }
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 16
            text: root.gain ? root.amount.toFixed(2) + "×"
                : root.amount < 0 ? root.service.t("跟随", "Auto") : Math.round(root.amount) + "%"
            color: Modes.champagne
            font.pixelSize: 14
            font.bold: true
        }
    }

    Item {
        id: wheel
        anchors.centerIn: parent
        width: 400
        height: 400

        Rectangle {
            anchors.centerIn: parent
            width: 388; height: 388; radius: 194
            color: "transparent"
            border.width: 1
            border.color: "#40DDB898"
        }

        // A static ring between sector changes; the stick marker moves independently.
        Canvas {
            anchors.fill: parent
            readonly property string selected: root.focusMode
            onSelectedChanged: requestPaint()
            onVisibleChanged: if (visible) requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                const step = 2 * Math.PI / Modes.all.length
                const half = step * 0.48
                Modes.all.forEach((mode, index) => {
                    const angle = index * step - Math.PI / 2
                    ctx.beginPath()
                    ctx.arc(200, 200, 187, angle - half, angle + half)
                    ctx.arc(200, 200, 96, angle + half, angle - half, true)
                    ctx.closePath()
                    ctx.fillStyle = "#EB181A21"
                    ctx.fill()
                    if (mode.key === selected) {
                        const glow = ctx.createRadialGradient(200, 200, 96, 200, 200, 187)
                        glow.addColorStop(0, Qt.alpha(mode.color, 0.10))
                        glow.addColorStop(0.6, Qt.alpha(mode.color, 0.28))
                        glow.addColorStop(1, Qt.alpha(mode.color, 0.50))
                        ctx.fillStyle = glow
                        ctx.fill()
                        ctx.strokeStyle = mode.color
                        ctx.lineWidth = 2
                        ctx.stroke()
                    }
                })
            }
        }

        Repeater {
            model: Modes.all
            delegate: Column {
                id: sector
                required property int index
                required property var modelData
                readonly property real angle: index * 2 * Math.PI / Modes.all.length - Math.PI / 2
                readonly property bool lit: root.focusMode === modelData.key
                x: 200 + 142 * Math.cos(angle) - width / 2
                y: 200 + 142 * Math.sin(angle) - height / 2
                spacing: 4
                scale: lit ? 1.09 : 1
                Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 38; height: 38; radius: 19
                    color: sector.lit ? sector.modelData.color : Qt.alpha(sector.modelData.color, 0.16)
                    border.width: 1
                    border.color: Qt.alpha(sector.modelData.color, 0.7)
                    Text {
                        anchors.centerIn: parent
                        text: sector.modelData.glyph
                        font.pixelSize: 22
                        font.bold: true
                        color: sector.lit ? "white" : sector.modelData.color
                    }
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Modes.label(sector.modelData, root.service.english)
                    font.pixelSize: 12
                    font.bold: sector.lit
                    color: sector.lit ? "white" : "#CBD5E1"
                }
            }
        }

        Rectangle {
            anchors.centerIn: parent
            width: 174; height: 174; radius: 87
            color: "#ED20222B"
            border.width: 1
            border.color: Qt.alpha(root.focusInfo.color, 0.45)
            Item {
                anchors.fill: parent
                rotation: root.frame?.right_stick_angle_deg ?? 0
                visible: (root.frame?.right_stick_magnitude ?? 0) > 0.15
                Rectangle {
                    anchors.right: parent.right
                    anchors.rightMargin: -4
                    anchors.verticalCenter: parent.verticalCenter
                    width: 8; height: 8; radius: 4
                    color: root.focusInfo.color
                }
            }
            Column {
                anchors.centerIn: parent
                spacing: 7
                CompactBadge {
                    anchors.horizontalCenter: parent.horizontalCenter
                    service: root.service
                    mode: root.focusMode
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.service.modeName(root.focusMode)
                    color: root.focusInfo.color
                    font.pixelSize: 16
                    font.bold: true
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.service.t("右摇杆选择 · 松开确认", "R-Stick · Release")
                    color: "#A9B0BE"
                    font.pixelSize: 11
                }
            }
        }
    }

    Island {
        anchors.left: wheel.right
        anchors.leftMargin: 20
        width: 156
        height: 240
        Column {
            anchors.centerIn: parent
            spacing: 10
            component Action: Row {
                id: action
                required property string glyph
                required property string label
                property bool active: false
                width: 128
                spacing: 10
                Rectangle {
                    width: 34; height: 32; radius: 10
                    color: action.active ? "#36DDB898" : "#12FFFFFF"
                    border.width: 1
                    border.color: action.active ? Modes.champagne : "#30FFFFFF"
                    Text {
                        anchors.centerIn: parent
                        text: action.glyph
                        color: Modes.champagne
                        font.bold: true
                        font.pixelSize: action.glyph === "R1" ? 13 : 18
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: action.label
                    color: action.active ? Modes.champagne : "#E2E8F0"
                    font.pixelSize: 12
                }
            }
            Action { glyph: "R1"; label: root.service.t("映射", "Bindings") }
            Action {
                glyph: "△"
                active: root.paused
                label: active ? root.service.t("继续", "Resume") : root.service.t("暂停", "Pause")
            }
            Action {
                glyph: "□"
                active: root.hidePhysical
                label: active ? root.service.t("已隐藏物理", "Hidden") : root.service.t("隐藏物理", "Hide physical")
            }
            Action { glyph: "×"; label: root.service.t("保存配置", "Save profile") }
            Action { glyph: "○"; label: root.service.t("关闭", "Close") }
        }
    }
}
