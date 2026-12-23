pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland

// Quickshell creates PanelWindow via the active display backend at runtime.
PanelWindow { // qmllint disable uncreatable-type
    id: root
    required property var service
    readonly property string placement: service.appSettings.hud_anchor
    property bool suppressed: false
    readonly property bool allowed: service.appSettings.hud_enabled && service.online && !suppressed

    visible: allowed && (expiry.running || toast.opacity > 0)
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "inir:dualfusion-status"
    exclusionMode: ExclusionMode.Ignore
    mask: Region {}
    color: "transparent"
    // Pad the transparent surface equally so centered axes stay centered.
    readonly property int edge: 24
    implicitWidth: Math.min(460, row.implicitWidth + 40) + 2 * edge
    implicitHeight: 48 + 2 * edge
    anchors {
        top: root.placement.startsWith("top_")
        bottom: root.placement.startsWith("bottom_")
        left: root.placement.endsWith("_left")
        right: root.placement.endsWith("_right")
    }

    Connections {
        target: root.service
        function onHudSeqChanged(): void {
            if (root.allowed)
                expiry.restart()
        }
    }
    onAllowedChanged: if (!allowed) expiry.stop()
    Timer { id: expiry; interval: 1600 }

    Rectangle {
        id: toast
        anchors.fill: parent
        anchors.margins: root.edge
        radius: height / 2
        color: "#EB1E2025"
        border.color: "#26FFFFFF"
        border.width: 1
        opacity: expiry.running ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 150; easing.type: Easing.OutQuad } }

        RowLayout {
            id: row
            anchors.fill: parent
            anchors.leftMargin: 20
            anchors.rightMargin: 20
            spacing: 10
            Rectangle {
                width: 9
                height: 9
                radius: 5
                color: root.service.hudAccent
            }
            Text {
                text: root.service.hudTitle
                textFormat: Text.PlainText
                elide: Text.ElideRight
                color: "#F3F4F6"
                font.pixelSize: 14 + root.service.fontDelta
                font.bold: true
            }
            Text {
                Layout.fillWidth: true
                text: root.service.hudDetail === "global" ? root.service.t("全局默认", "Global") : root.service.hudDetail
                textFormat: Text.PlainText
                elide: Text.ElideRight
                color: "#B0B6C3"
                font.pixelSize: 13 + root.service.fontDelta
            }
        }
    }
}
