import QtQuick
import QtQuick.Controls.Basic
import "Modes.js" as Modes

// Matte Nothing OS 3.0 tile button (--tile / --tile2 / --edge border, --paper/--ink solid state).
Button {
    id: root
    property bool active: false
    property bool solid: false
    property color accent: Modes.paper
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
                return root.down ? "#BDC2CE" : root.hovered ? "#E0E4ED" : Modes.paper
            if (root.active)
                return root.down ? "#323745" : root.hovered ? "#2E3340" : Modes.tile2
            return root.down ? "#2D313D" : root.hovered ? Modes.tile2 : Modes.tile
        }
        border.width: 1
        border.color: {
            if (root.visualFocus)
                return Modes.paper
            if (root.solid && root.active)
                return Modes.paper
            if (root.active)
                return Qt.alpha(root.accent, 0.56)
            return root.hovered ? "#4A5060" : Modes.edge
        }
    }

    contentItem: Text {
        text: root.text
        textFormat: Text.PlainText
        color: (root.solid && root.active) ? Modes.ink : root.active ? Modes.text : (root.hovered ? Modes.text : Modes.muted)
        font.pixelSize: 12
        font.weight: (root.solid && root.active) || root.active ? Font.Bold : Font.Medium
        elide: Text.ElideRight
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
