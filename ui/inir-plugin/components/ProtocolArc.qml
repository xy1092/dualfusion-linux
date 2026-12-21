pragma ComponentBehavior: Bound

import QtQuick
import "Modes.js" as Modes

Item {
    id: root
    required property string selected
    required property bool expanded
    signal chosen(string key)

    opacity: expanded ? 1 : 0
    enabled: expanded
    scale: expanded ? 1 : 0.72
    transformOrigin: Item.Left
    Behavior on opacity { NumberAnimation { duration: 110 } }
    Behavior on scale { NumberAnimation { duration: 165; easing.type: Easing.OutCubic } }

    Repeater {
        model: Modes.all
        delegate: Pill {
            id: option
            required property var modelData
            required property int index
            readonly property real angle: (index - 2) * 0.69
            width: 34
            height: 34
            x: Math.cos(angle) * 84 - width / 2
            y: root.height / 2 + Math.sin(angle) * 77 - height / 2
            horizontalPadding: 0
            text: modelData.glyph
            accent: modelData.color
            active: root.selected === modelData.key
            hint: modelData.name
            Accessible.name: hint
            background: Rectangle {
                radius: width / 2
                color: option.hovered ? Qt.lighter("#233249", 1.4) : "#18263A"
                border.color: option.accent
                border.width: option.active ? 3 : 1
            }
            onClicked: root.chosen(modelData.key)
        }
    }
}
