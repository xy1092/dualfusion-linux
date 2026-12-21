import QtQuick
import QtQuick.Controls.Basic

Button {
    id: root
    property bool active: false
    property color accent: "#7DD3FC"
    property string hint: ""
    implicitHeight: 32
    horizontalPadding: 10
    verticalPadding: 4
    hoverEnabled: true
    opacity: enabled ? 1 : 0.44
    ToolTip.visible: hovered && hint !== ""
    ToolTip.text: hint
    ToolTip.delay: 240

    background: Rectangle {
        radius: height / 2
        color: Qt.alpha(root.active ? root.accent : "#DBEAFE",
                        (root.active ? 0.17 : 0.07) + (root.down ? 0.2 : root.hovered ? 0.09 : 0))
        border.color: root.visualFocus ? "white" : root.active ? Qt.alpha(root.accent, 0.45) : "#14FFFFFF"
    }
    contentItem: Text {
        text: root.text
        textFormat: Text.PlainText
        color: root.active ? root.accent : "#E2E8F0"
        font.pixelSize: 13
        font.weight: Font.DemiBold
        elide: Text.ElideRight
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
