pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic

ColumnLayout {
    id: root
    required property var service
    property int tab: 0
    readonly property var prefs: service.appSettings
    readonly property var health: service.systemHealth
    readonly property var positions: [["中央", "center"], ["左上", "top_left"], ["顶中", "top_center"],
                                      ["右上", "top_right"], ["左下", "bottom_left"],
                                      ["底中", "bottom_center"], ["右下", "bottom_right"]]
    property var frozenLog: null
    readonly property var entries: frozenLog ?? service.opsLog
    property bool preview: false
    enabled: service.online
    spacing: 8
    onVisibleChanged: if (!visible) frozenLog = null
    onEnabledChanged: if (!enabled) frozenLog = null
    onTabChanged: if (tab !== 3) frozenLog = null

    component Chip: Pill {
        Layout.fillWidth: true
        horizontalPadding: 5
        implicitHeight: 29
        accent: root.service.accentColor
    }
    component Caption: Text {
        Layout.fillWidth: true
        color: "#B7BECC"
        font.pixelSize: 12 + root.service.fontDelta
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }
    component Toggle: Chip {
        required property string label
        required property string field
        active: root.prefs[field]
        text: label + (active ? "  ·  开" : "  ·  关")
        onClicked: root.service.setAppSettings({ [field]: !active })
    }
    component Options: ColumnLayout {
        id: group
        required property string label
        required property string field
        required property var options
        property int columns: options.length
        Layout.fillWidth: true
        spacing: 4
        Caption { text: group.label }
        GridLayout {
            Layout.fillWidth: true
            columns: group.columns
            uniformCellWidths: true
            rowSpacing: 4
            columnSpacing: 4
            Repeater {
                model: group.options
                delegate: Chip {
                    required property var modelData
                    text: modelData[0]
                    active: root.prefs[group.field] === modelData[1]
                    onClicked: root.service.setAppSettings({ [group.field]: modelData[1] })
                }
            }
        }
    }
    component Status: RowLayout {
        id: statusRow
        required property string label
        required property bool ok
        property string detail: ok ? "就绪" : "未就绪"
        Layout.fillWidth: true
        implicitHeight: 26
        Caption {
            Layout.fillWidth: false
            Layout.preferredWidth: 16
            text: !root.health ? "—" : statusRow.ok ? "✓" : "!"
            color: statusRow.ok ? "#34D399" : "#FBBF24"
            font.bold: true
        }
        Caption { text: statusRow.label; color: "#E2E8F0" }
        Caption {
            Layout.fillWidth: false
            text: root.health ? statusRow.detail : "检查中"
            color: statusRow.ok ? "#34D399" : "#FBBF24"
        }
    }

    RowLayout {
        Repeater {
            model: ["常规", "外观", "系统", "调试"]
            delegate: Chip {
                required property int index
                required property string modelData
                active: index === root.tab
                text: modelData
                onClicked: root.tab = index
            }
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 0
        spacing: 8
        Toggle { label: "自动按游戏切换"; field: "auto_switch" }
        Toggle { label: "状态切换 HUD 提示"; field: "hud_enabled" }
        Toggle { label: "允许蓝牙无线麦克风"; field: "allow_bt_mic" }
        Options {
            label: "呼出轮盘触发键"
            field: "radial_trigger"
            columns: 3
            options: [["长按静音", "MuteHold"], ["PS + 选项", "PsOptions"], ["PS + 创建", "PsCreate"],
                      ["触板 + 选项", "TouchOptions"], ["L1+R1+选项", "L1R1Options"], ["关闭", "Disabled"]]
        }
        Options {
            label: "轮盘左侧滑杆目标"
            field: "slider_target"
            options: [["震动强度", "rumble"], ["扬声器音量", "speaker_vol"], ["A2H 增益", "a2h_gain"]]
        }
        Chip {
            text: root.service.radial ? "关闭轮盘" : "打开轮盘"
            onClicked: root.service.send("radial_action", { action: root.service.radial ? "close" : "open" })
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 1
        spacing: 7
        Toggle { label: "紧凑主面板模式"; field: "compact_mode" }
        Options {
            label: "卡片材质"
            field: "surface_style"
            options: [["实底", "solid"], ["磨砂", "frosted"], ["极透", "ultra"]]
        }
        Caption { text: "主题强调色" }
        RowLayout {
            spacing: 4
            Repeater {
                model: [["暖香槟", "champagne", "#DDB898"], ["极光青", "aurora", "#4CE0C6"],
                        ["钴蓝", "cobalt", "#4285F4"], ["兰紫", "orchid", "#A855F7"], ["翠绿", "emerald", "#22C55E"]]
                delegate: Chip {
                    id: swatch
                    required property var modelData
                    text: modelData[0]
                    accent: modelData[2]
                    active: root.prefs.accent_preset === modelData[1]
                    onClicked: root.service.setAppSettings({ accent_preset: modelData[1] })
                    contentItem: RowLayout {
                        spacing: 4
                        Rectangle { width: 9; height: 9; radius: 5; color: swatch.accent }
                        Caption { text: swatch.text; color: "#F1F5F9" }
                    }
                }
            }
        }
        Options {
            label: "界面字号"
            field: "ui_scale"
            options: [["紧凑", "compact"], ["标准", "standard"], ["舒适", "comfortable"]]
        }
        Options { label: "轮盘停靠位置"; field: "radial_anchor"; options: root.positions }
        Options { label: "HUD 提示位置"; field: "hud_anchor"; options: root.positions }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 2
        spacing: 7
        Caption { text: "系统与硬件 · Linux" }
        Status { label: "USB 1000Hz (usbhid.jspoll=1)"; ok: !!root.health?.jspoll_ready }
        Status { label: "虚拟 DualSense / Edge (/dev/uhid)"; ok: !!root.health?.uhid_accessible }
        Status { label: "虚拟 Xbox / DS4 / 键鼠 (/dev/uinput)"; ok: !!root.health?.uinput_accessible }
        Status {
            label: "物理 HID 设备 (/dev/hidraw*)"
            ok: (root.health?.hidraw_count ?? 0) > 0
            detail: (root.health?.hidraw_count ?? 0) + " 个"
        }
        Status { label: "最小权限隐藏助手 (dualfusion-acl-helper)"; ok: !!root.health?.acl_helper_present }
        Status {
            label: "PipeWire 音频与触觉桥"
            ok: !!root.health?.pipewire_online && !!root.health?.usb_sink_ready
            detail: !root.health?.pipewire_online ? "离线" : ok ? "在线 · USB 就绪" : "在线 · 无 USB 输出"
        }
        Caption { text: "版本与协议   DualFusion Linux v" + (root.health?.version ?? "—") + " · IPC v1" }
        RowLayout {
            Chip { text: "刷新硬件状态"; onClicked: root.service.refreshAll() }
            Chip {
                text: active ? "确认恢复默认设置" : "恢复软件默认设置"
                active: confirmReset.running
                onClicked: {
                    if (active) {
                        confirmReset.stop()
                        root.service.resetAppSettings()
                    } else {
                        confirmReset.start()
                    }
                }
                onVisibleChanged: if (!visible) confirmReset.stop()
                Timer { id: confirmReset; interval: 3500 }
            }
        }
    }
    ColumnLayout {
        visible: root.tab === 3
        Layout.fillWidth: true
        spacing: 7
        RowLayout {
            Chip {
                text: "刷新日志"
                onClicked: { root.frozenLog = null; root.service.refreshOpsLog() }
            }
            Chip {
                text: "清空"
                onClicked: { root.frozenLog = null; root.service.clearOpsLog() }
            }
            Chip { text: "一键复制诊断报告"; onClicked: root.service.copyDiagReport() }
        }
        RowLayout {
            Caption { text: "输入 → 映射输出  ·  最新在前" }
            Chip {
                Layout.fillWidth: false
                text: active ? "继续滚动" : "暂停滚动"
                active: root.frozenLog !== null
                onClicked: root.frozenLog = active ? null : root.service.opsLog
            }
        }
        ListView {
            id: logView
            Layout.fillWidth: true
            Layout.preferredHeight: 205
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            spacing: 4
            model: visible ? root.entries.length : 0
            ScrollBar.vertical: ScrollBar {}
            Caption { anchors.centerIn: parent; text: "暂无操作记录"; visible: !logView.count }
            delegate: Rectangle {
                id: record
                required property int index
                readonly property var entry: root.entries[root.entries.length - 1 - index]
                width: logView.width - 10
                height: lines.implicitHeight + 12
                radius: 8
                color: "#282B33"
                ColumnLayout {
                    id: lines
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 6
                    spacing: 2
                    RowLayout {
                        Caption {
                            text: record.entry?.raw_input ?? ""
                            color: "#E2E8F0"
                            wrapMode: Text.WrapAnywhere
                            maximumLineCount: record.expanded ? 100 : 1
                        }
                        Caption {
                            Layout.fillWidth: false
                            text: Math.round((record.entry?.timestamp_us ?? 0) / 1000) + " ms"
                        }
                    }
                    Caption {
                        color: root.service.accentColor
                        text: "→ " + (record.entry?.mapped_output ?? "")
                        wrapMode: Text.WrapAnywhere
                        maximumLineCount: record.expanded ? 100 : 1
                    }
                }
                property bool expanded: false
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (!root.frozenLog)
                            root.frozenLog = root.service.opsLog
                        record.expanded = !record.expanded
                    }
                }
            }
        }
        Chip {
            visible: root.service.diagReport.length > 0
            text: root.preview ? "收起诊断报告" : "预览诊断报告"
            onClicked: root.preview = !root.preview
        }
        Flickable {
            Layout.fillWidth: true
            Layout.preferredHeight: 132
            visible: root.preview && root.service.diagReport.length > 0
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            contentWidth: width
            contentHeight: report.implicitHeight
            ScrollBar.vertical: ScrollBar {}
            Caption {
                id: report
                width: parent.width - 10
                text: root.service.diagReport
                wrapMode: Text.WrapAnywhere
                elide: Text.ElideNone
            }
        }
    }
}
