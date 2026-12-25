import QtQuick
import QtQuick.Controls.Basic

Button {
    id: root
    property bool active: false
    property bool solid: false
    property color accent: "#DDB898"
    property string hint: ""
    implicitHeight: 32
    horizontalPadding: 11
    verticalPadding: 4
    hoverEnabled: true
    opacity: enabled ? 1 : 0.42

    ToolTip {
        visible: root.hovered && root.hint !== ""
        text: root.hint
        delay: 240
    }

    background: Rectangle {
        radius: 10
        color: {
            if (root.solid && root.active)
                return root.down ? Qt.darker(root.accent, 1.12) : root.hovered ? Qt.lighter(root.accent, 1.06) : root.accent
            if (root.active)
                return Qt.alpha(root.accent, 0.16 + (root.down ? 0.12 : root.hovered ? 0.06 : 0))
            return root.down ? "#3A3D47" : root.hovered ? "#32353E" : "#272930"
        }
        border.width: 1
        border.color: {
            if (root.visualFocus)
                return "#E2E8F0"
            if (root.solid && root.active)
                return Qt.lighter(root.accent, 1.15)
            if (root.active)
                return Qt.alpha(root.accent, 0.48)
            return "#1AFFFFFF"
        }
    }
    contentItem: Text {
        text: root.text
        textFormat: Text.PlainText
        color: (root.solid && root.active) ? "#1C1814" : root.active ? root.accent : "#E5E7EB"
        font.pixelSize: 13
        font.weight: (root.solid && root.active) ? Font.Bold : Font.Medium
        elide: Text.ElideRight
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
