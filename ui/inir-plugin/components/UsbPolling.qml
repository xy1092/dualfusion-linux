pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import "Modes.js" as Modes

RowLayout {
    id: root
    required property var service
    property bool compact: false
    signal inspect()
    readonly property var info: service.pollInfo
    readonly property var snapshot: service.snapshot
    // Streaming stats stay live after a rebind; poll_info is a point-in-time sample.
    readonly property int hz: snapshot?.polling.hz ?? info?.measured_hz ?? 0
    readonly property string rate: hz > 0 ? hz + " Hz" : "—"
    readonly property string source: info?.simulated ? service.t("模拟", "Mock") : service.t("实测", "Measured")
    readonly property string detail: "USB jspoll · " + service.t("启动请求 ", "Boot request ")
        + (info?.requested_boot_jspoll ?? "—") + service.t(" / 当前模块 ", " / Live module ")
        + (info?.active_module_jspoll ?? "—") + "\n" + source + " USB · "
        + (snapshot?.transport === "usb" ? rate : "—")
    Layout.fillWidth: true

    Text {
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        text: !root.compact ? root.detail : !root.service.online ? root.service.t("连接中…", "Connecting…")
            : !root.service.present ? root.service.t("未连接手柄", "No controller")
            : Modes.transport(root.snapshot?.transport) + " · " + root.source + " " + root.rate
        color: "#D1D5DB"
        font.pixelSize: 12 + root.service.fontDelta
        elide: Text.ElideRight
        wrapMode: root.compact ? Text.NoWrap : Text.Wrap
        MouseArea {
            anchors.fill: parent
            enabled: root.compact
            cursorShape: Qt.PointingHandCursor
            onClicked: root.inspect()
        }
    }
    Pill {
        visible: !!(root.info?.can_toggle || root.info?.simulated)
        enabled: root.service.online && !root.service.pollingBusy
        active: root.info?.active_module_jspoll === 1
        accent: root.service.accentColor
        horizontalPadding: 7
        text: root.service.pollingBusy ? root.service.t("切换中…", "Switching…")
              : active ? root.service.t("⚡ 1000Hz 已开", "⚡ 1000Hz On")
                       : root.service.t("⚡ 超频 1000Hz", "⚡ OC 1000Hz")
        hint: root.service.t("一键切换手柄 USB 1000Hz 超频", "Toggle USB 1000Hz controller overclock") + "\n" + root.detail
        onClicked: root.service.setUsbPolling(!active)
    }
}
