pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic

ComboBox {
    required property var service
    id: picker
    required property var selection
    signal picked(var value)
    Layout.fillWidth: true
    Layout.minimumWidth: 0
    implicitHeight: 29
    textRole: "label"
    currentIndex: model.findIndex(item => JSON.stringify(item.value) === JSON.stringify(selection))
    displayText: currentIndex < 0 ? "自定义" : currentText
    onActivated: index => picked(model[index].value)
    font.pixelSize: 13 + picker.service.fontDelta
    palette.button: "#30333C"
    palette.window: "#25272F"
    palette.base: "#25272F"
    palette.buttonText: "#F3F4F6"
    palette.text: "#F3F4F6"
    palette.windowText: "#F3F4F6"
    palette.highlight: picker.service.accentColor
    palette.highlightedText: "#17191F"
    indicator: Text {
        x: picker.width - width - 12
        anchors.verticalCenter: parent.verticalCenter
        text: "⌄"
        color: "#BCC2D0"
        font.pixelSize: 16
    }
    background: Rectangle {
        radius: 8
        color: picker.hovered ? "#383B45" : "#2B2E36"
        border.width: 1
        border.color: picker.popup.visible ? picker.service.accentColor : "#1AFFFFFF"
    }
}
