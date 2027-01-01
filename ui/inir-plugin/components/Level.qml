pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Modes.js" as Modes

// Nothing OS 3.0 dotted slider track + matte paper fill & 12px circular knob.
RowLayout {
    id: root
    required property string label
    required property real current
    property real maximum: 100
    property real step: 1
    property string unit: "%"
    property string autoText: "跟随"
    property color accent: Modes.paper
    property bool compact: false
    property bool hideLabel: false
    property bool hideValue: false
    signal commit(real amount)
    readonly property alias dragging: slider.pressed
    spacing: compact ? 6 : 10

    Text {
        visible: !root.hideLabel && root.label.length > 0
        text: root.label
        textFormat: Text.PlainText
        Layout.preferredWidth: root.compact ? 48 : 62
        font.pixelSize: root.compact ? 11 : 13
        color: Modes.muted
    }

    Slider {
        id: slider
        Layout.fillWidth: true
        Layout.minimumWidth: 34
        Accessible.name: root.label
        to: root.maximum
        stepSize: root.step
        snapMode: Slider.SnapAlways
        implicitHeight: root.compact ? 22 : 26
        leftPadding: 6
        rightPadding: 6

        background: Item {
            x: slider.leftPadding
            y: (slider.height - height) / 2
            width: slider.availableWidth
            height: 6

            // Nothing OS dotted track
            Canvas {
                id: dottedTrack
                anchors.fill: parent
                onWidthChanged: requestPaint()
                onVisibleChanged: if (visible) requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    ctx.fillStyle = Modes.dim
                    const cy = height / 2
                    for (let px = 2; px < width - 1; px += 7) {
                        ctx.beginPath()
                        ctx.arc(px, cy, 1.15, 0, Math.PI * 2)
                        ctx.fill()
                    }
                }
            }

            // Matte paper fill bar
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: Math.max(0, parent.width * slider.visualPosition)
                height: 3
                radius: 2
                color: Modes.paper
            }
        }

        handle: Item {
            x: slider.leftPadding + slider.visualPosition * (slider.availableWidth - width)
            y: (slider.height - height) / 2
            implicitWidth: 16
            implicitHeight: 16
            Rectangle {
                anchors.centerIn: parent
                width: 12
                height: 12
                radius: 6
                color: Modes.paper
                border.width: 2
                border.color: slider.visualFocus ? root.accent : Modes.tile
                scale: slider.pressed ? 1.18 : (slider.hovered ? 1.1 : 1)
                Behavior on scale { NumberAnimation { duration: 100; easing.type: Easing.OutQuad } }
            }
        }

        property real draft: -1
        Binding on value {
            when: !slider.pressed
            value: Math.max(0, root.current)
            restoreMode: Binding.RestoreNone
        }
        onMoved: {
            if (pressed)
                draft = value
            else
                root.commit(value)
        }
        onPressedChanged: {
            if (!pressed && draft >= 0) {
                root.commit(draft)
                draft = -1
            }
        }
    }

    Text {
        visible: !root.hideValue
        text: !slider.pressed && root.current < 0 ? root.autoText
              : slider.value.toFixed(root.step < 1 ? 2 : 0) + root.unit
        textFormat: Text.PlainText
        Layout.preferredWidth: root.compact ? 36 : 48
        horizontalAlignment: Text.AlignRight
        color: slider.pressed ? Modes.text : Modes.muted
        font.family: "monospace"
        font.pixelSize: root.compact ? 10 : 12
        font.weight: Font.Medium
    }
}
