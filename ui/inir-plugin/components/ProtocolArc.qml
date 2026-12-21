pragma ComponentBehavior: Bound

import QtQuick
import "Modes.js" as Modes

// Vertical slightly-curved 5-mode selector list gliding out to the right of the dual orb,
// matching DualFusion's signature hover protocol rail.
Item {
    id: root
    required property string selected
    required property bool expanded
    signal chosen(string key)

    opacity: expanded ? 1 : 0
    enabled: expanded
    x: expanded ? 0 : -8
    Behavior on opacity { NumberAnimation { duration: 140; easing.type: Easing.OutQuad } }
    Behavior on x { NumberAnimation { duration: 170; easing.type: Easing.OutCubic } }

    Repeater {
        model: Modes.all
        delegate: Rectangle {
            id: row
            required property var modelData
            required property int index
            readonly property bool active: root.selected === modelData.key
            readonly property real curveX: Math.sin((index / 4) * Math.PI) * 10
            x: 12 - curveX
            y: index * 30
            width: 84
            height: 26
            radius: 13
            color: active ? Qt.alpha(modelData.color, 0.20)
                 : area.containsMouse ? "#2F323B" : "transparent"
            border.width: active ? 1 : 0
            border.color: Qt.alpha(modelData.color, 0.45)

            Row {
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.leftMargin: 8
                spacing: 7

                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 12
                    height: 12
                    radius: 6
                    color: row.modelData.key === "direct" ? "transparent" : row.modelData.color
                    border.width: row.modelData.key === "direct" ? 2.2 : 0
                    border.color: row.modelData.color
                    Rectangle {
                        anchors.centerIn: parent
                        visible: row.modelData.key === "direct"
                        width: 4
                        height: 4
                        radius: 2
                        color: row.modelData.color
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.shortName
                    color: row.active ? row.modelData.color : "#C9CDD7"
                    font.pixelSize: 12.5
                    font.weight: row.active ? Font.DemiBold : Font.Normal
                }
            }

            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.chosen(row.modelData.key)
            }
        }
    }
}
