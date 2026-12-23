pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

RowLayout {
    id: root
    required property string label
    required property real current
    property real maximum: 100
    property real step: 1
    property string unit: "%"
    property string autoText: "跟随"
    property color accent: "#DDB898"
    signal commit(real amount)
    readonly property alias dragging: slider.pressed
    property bool compact: false
    spacing: compact ? 4 : 10

    Text {
        text: root.label
        Layout.preferredWidth: root.compact ? 52 : 62
        font.pixelSize: root.compact ? 12 : 13
        color: "#D4D7DF"
    }
    Slider {
        id: slider
        Layout.fillWidth: true
        Layout.minimumWidth: 34
        Accessible.name: root.label
        to: root.maximum
        stepSize: root.step
        snapMode: Slider.SnapAlways
        implicitHeight: 28
        background: Rectangle {
            x: slider.leftPadding
            y: (slider.height - height) / 2
            width: slider.availableWidth
            height: 4
            radius: 2
            color: "#525662"
            Rectangle {
                width: parent.width * slider.visualPosition
                height: parent.height
                radius: 2
                color: root.accent
            }
        }
        handle: Rectangle {
            x: slider.leftPadding + slider.visualPosition * (slider.availableWidth - width)
            y: (slider.height - height) / 2
            implicitWidth: 20
            implicitHeight: 20
            radius: 10
            color: slider.pressed ? "#434752" : "#343740"
            border.width: 1
            border.color: slider.visualFocus ? root.accent : "#38FFFFFF"
            Rectangle {
                anchors.centerIn: parent
                width: 9
                height: 9
                radius: 4.5
                color: root.accent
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
        text: !slider.pressed && root.current < 0 ? root.autoText
              : slider.value.toFixed(root.step < 1 ? 2 : 0) + root.unit
        Layout.preferredWidth: root.compact ? 38 : 48
        horizontalAlignment: Text.AlignRight
        color: "#F1F5F9"
        font.pixelSize: root.compact ? 12 : 13
        font.weight: Font.Medium
    }
}
