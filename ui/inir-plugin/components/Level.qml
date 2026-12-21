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
    signal commit(real amount)

    Text {
        text: root.label
        Layout.preferredWidth: 86
        font.pixelSize: 13
        color: "#CBD5E1"
    }
    Slider {
        id: slider
        Layout.fillWidth: true
        Accessible.name: root.label
        to: root.maximum
        stepSize: root.step
        snapMode: Slider.SnapAlways
        implicitHeight: 32
        background: Rectangle {
            x: slider.leftPadding
            y: (slider.height - height) / 2
            width: slider.availableWidth
            height: 6
            radius: 3
            color: "#43526A"
            Rectangle {
                width: parent.width * slider.visualPosition
                height: parent.height
                radius: 3
                color: "#7DD3FC"
            }
        }
        handle: Rectangle {
            x: slider.leftPadding + slider.visualPosition * (slider.availableWidth - width)
            y: (slider.height - height) / 2
            implicitWidth: 18
            implicitHeight: 18
            radius: 9
            color: slider.pressed ? "#7DD3FC" : "#E0F2FE"
            border.color: slider.visualFocus ? "#38BDF8" : "#64748B"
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
        text: !slider.pressed && root.current < 0 ? "—"
              : slider.value.toFixed(root.step < 1 ? 2 : 0) + root.unit
        Layout.preferredWidth: 60
        horizontalAlignment: Text.AlignRight
        color: "#BAE6FD"
        font.pixelSize: 13
    }
}
