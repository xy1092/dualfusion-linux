import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root
    required property var service
    required property string message
    visible: (service.snapshot?.effective_mode ?? "direct") === "direct"
    Layout.fillWidth: true
    implicitHeight: 36
    radius: 10
    color: Qt.alpha(service.accentColor, 0.08)
    border.width: 1
    border.color: Qt.alpha(service.accentColor, 0.28)

    Text {
        anchors.left: parent.left
        anchors.leftMargin: 10
        anchors.right: action.left
        anchors.rightMargin: 8
        anchors.verticalCenter: parent.verticalCenter
        text: root.message
        textFormat: Text.PlainText
        color: root.service.accentColor
        font.pixelSize: 12 + root.service.fontDelta
        font.letterSpacing: root.service.english ? -0.35 : 0
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 10
        elide: Text.ElideRight
    }

    Pill {
        id: action
        anchors.right: parent.right
        anchors.rightMargin: 5
        anchors.verticalCenter: parent.verticalCenter
        implicitHeight: 26
        horizontalPadding: 8
        active: true
        solid: true
        accent: root.service.accentColor
        text: root.service.t("切至虚拟 DS5", "Switch to DS5")
        hint: root.message
        onClicked: root.service.mode("virtual_ds5")
    }
}
