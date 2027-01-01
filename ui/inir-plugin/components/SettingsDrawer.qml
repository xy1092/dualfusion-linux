pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    required property var pillSettings
    property int tab: 0
    readonly property var prefs: service.appSettings
    readonly property var health: service.systemHealth
    readonly property var positions: [
        [root.service.t("中央", "Center"), "center"],
        [root.service.t("左上", "Top left"), "top_left"],
        [root.service.t("顶中", "Top"), "top_center"],
        [root.service.t("右上", "Top right"), "top_right"],
        [root.service.t("左下", "Bottom left"), "bottom_left"],
        [root.service.t("底中", "Bottom"), "bottom_center"],
        [root.service.t("右下", "Bottom right"), "bottom_right"]
    ]
    property var frozenLog: null
    readonly property var entries: visible && tab === 3 ? groupedLog(frozenLog ?? service.opsLog) : []
    property bool preview: false
    enabled: service.online
    spacing: 8
    onVisibleChanged: if (!visible) frozenLog = null
    onEnabledChanged: if (!enabled) frozenLog = null
    onTabChanged: if (tab !== 3) frozenLog = null

    // The live buffer is chronological. Ignore only frame counters (also
    // embedded in DS4/DS5 output); never merge separate runs or mutate IPC data.
    function groupedLog(events: var): var {
        const rows = []
        const counters = /\b(sequence|sensor_timestamp):\s*\d+/g
        let lastInput, lastOutput
        for (const event of events) {
            let input = event.raw_input
            let output = event.mapped_output
            if (input.startsWith("RawFrame")) {
                input = input.replace(counters, "")
                if (output.includes("RawFrame"))
                    output = output.replace(counters, "")
            }
            if (rows.length && input === lastInput && output === lastOutput) {
                const row = rows[rows.length - 1]
                row.count++
                row.event = event
            } else {
                rows.push({ event: event, count: 1 })
                lastInput = input
                lastOutput = output
            }
        }
        return rows
    }

    function inputLabel(raw: string): string {
        if (raw === "control")
            return root.service.t("控制操作", "Control")
        if (!raw.startsWith("RawFrame"))
            return raw
        const axes = raw.match(/lx:\s*(\d+),\s*ly:\s*(\d+),\s*rx:\s*(\d+),\s*ry:\s*(\d+),\s*l2:\s*(\d+),\s*r2:\s*(\d+)/)
        const buttons = raw.match(/\bbuttons:\s*(\d+)/)
        if (!axes || !buttons)
            return raw
        return "L(" + axes[1] + "," + axes[2] + ") R(" + axes[3] + "," + axes[4] + ")"
             + " · L2/R2 " + axes[5] + "/" + axes[6] + " · btn=0x" + Number(buttons[1]).toString(16)
    }

    function controlLabel(action: string): string {
        const labels = {
            "mode updated": root.service.t("切换输出模式", "Change mode"),
            "pause": root.service.t("暂停映射", "Pause mapping"),
            "resume": root.service.t("恢复映射", "Resume mapping"),
            "profile saved": root.service.t("保存配置方案", "Save profile"),
            "profile deleted": root.service.t("删除配置方案", "Delete profile"),
            "profile reset": root.service.t("重置配置方案", "Reset profile"),
            "settings updated": root.service.t("更新软件设置", "Update settings"),
            "app settings updated": root.service.t("更新软件设置", "Update settings"),
            "gyro bias updated": root.service.t("更新陀螺仪零偏", "Update gyro bias"),
            "hide_physical: true": root.service.t("隐藏实体手柄", "Hide controller"),
            "hide_physical: false": root.service.t("显示实体手柄", "Show controller")
        }
        const mode = action.match(/^mode (\w+): (\w+)$/)
        if (mode)
            return root.service.t("切换输出模式 · ", "Change mode · ") + Modes.transport(mode[1].toLowerCase()) + " · " + mode[2]
        if (action.startsWith("profile selected: "))
            return root.service.t("切换配置方案 · ", "Switch profile · ") + action.slice("profile selected: ".length)
        if (action.startsWith("trigger preset: "))
            return root.service.t("更新扳机预设 · ", "Trigger preset · ")
                 + (action.includes("Global") ? root.service.t("全局", "Global") : root.service.t("当前方案", "Profile"))
                 + (action.includes("sync=true") ? root.service.t(" · 同步", " · Synced") : root.service.t(" · 独立", " · Independent"))
        return Object.prototype.hasOwnProperty.call(labels, action) ? labels[action] : action
    }

    function keyNames(words: string): string {
        const names = []
        words.split(",").forEach((word, index) => {
            const digits = word.trim()
            if (!digits || digits === "0")
                return
            // Decode each decimal u64 as two halves, preserving low bits even
            // when a high key such as Space exceeds JS integer precision.
            let lo = 0, hi = 0
            for (const digit of digits) {
                const next = lo * 10 + Number(digit)
                lo = next >>> 0
                hi = hi * 10 + Math.floor(next / 4294967296)
            }
            for (let bit = 0; bit < 64; ++bit) {
                if (((bit < 32 ? lo : hi) >>> (bit % 32)) & 1) {
                    const code = index * 64 + bit
                    names.push(Object.keys(Modes.codes).find(name => Modes.codes[name] === code) ?? "KEY_" + code)
                }
            }
        })
        return names.join("+")
    }

    function outputLabel(raw: string, mapped: string): string {
        if (raw === "control")
            return controlLabel(mapped)
        if (!mapped.startsWith("MappedOutput"))
            return mapped
        const pad = mapped.match(/gamepad:\s*Some\((\w+)/)
        const modes = { Xbox360: "Xbox360", Ds4: "DualShock 4", VirtualDs5: "Virtual DS5" }
        const parts = [pad ? modes[pad[1]] ?? pad[1] : root.service.t("键鼠输出", "Keyboard/mouse")]
        const buttons = Number(mapped.match(/\bbuttons:\s*(\d+)/)?.[1])
        const mouse = Number(mapped.match(/mouse_buttons:\s*(\d+)/)?.[1])
        const keys = mapped.match(/\bkeys:\s*\[([\d,\s]*)\]/)
        if (buttons)
            parts.push("btn=0x" + buttons.toString(16))
        if (keys && /[1-9]/.test(keys[1]))
            parts.push(keyNames(keys[1]))
        if (mouse)
            parts.push(root.service.t("鼠标键 0x", "Mouse 0x") + mouse.toString(16))
        const move = mapped.match(/\bdx:\s*([-\d.]+),\s*dy:\s*([-\d.]+)/)
        const wheel = mapped.match(/wheel_x:\s*([-\d.]+),\s*wheel_y:\s*([-\d.]+)/)
        if (move && (Number(move[1]) || Number(move[2])))
            parts.push(root.service.t("移动(", "Move(") + Number(move[1]) + "," + Number(move[2]) + ")")
        if (wheel && (Number(wheel[1]) || Number(wheel[2])))
            parts.push(root.service.t("滚轮(", "Wheel(") + Number(wheel[1]) + "," + Number(wheel[2]) + ")")
        return parts.join(" · ")
    }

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
        text: label + (active ? root.service.t("  ·  开", "  ·  On") : root.service.t("  ·  关", "  ·  Off"))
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
        property string detail: ok ? root.service.t("就绪", "Ready") : root.service.t("未就绪", "Not ready")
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
            text: root.health ? statusRow.detail : root.service.t("检查中", "Checking")
            color: statusRow.ok ? "#34D399" : "#FBBF24"
        }
    }

    RowLayout {
        Repeater {
            model: [root.service.t("常规", "General"), root.service.t("外观", "Style"),
                    root.service.t("系统", "System"), root.service.t("调试", "Debug")]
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
        Options {
            label: root.service.t("语言", "Language")
            field: "language"
            options: [["简体中文", "zh_cn"], ["English", "en"], [root.service.t("跟随系统", "System"), "system"]]
        }
        Toggle { label: root.service.t("自动按游戏切换", "Auto-switch game profiles"); field: "auto_switch" }
        Toggle { label: root.service.t("状态切换 HUD 提示", "Show status HUD"); field: "hud_enabled" }
        Toggle { label: root.service.t("允许蓝牙无线麦克风", "Allow Bluetooth mic"); field: "allow_bt_mic" }
        Options {
            label: root.service.t("呼出轮盘触发键", "Radial shortcut")
            field: "radial_trigger"
            columns: 3
            options: [
                [root.service.t("长按静音", "Hold mute"), "MuteHold"],
                [root.service.t("PS + 选项", "PS + Options"), "PsOptions"],
                [root.service.t("PS + 创建", "PS + Create"), "PsCreate"],
                [root.service.t("触板 + 选项", "Pad + Options"), "TouchOptions"],
                [root.service.t("L1+R1+选项", "L1+R1+Options"), "L1R1Options"],
                [root.service.t("关闭", "Off"), "Disabled"]
            ]
        }
        Options {
            label: root.service.t("轮盘左侧滑杆目标", "Radial slider")
            field: "slider_target"
            options: [
                [root.service.t("震动强度", "Rumble"), "rumble"],
                [root.service.t("扬声器音量", "Volume"), "speaker_vol"],
                [root.service.t("A2H 增益", "A2H gain"), "a2h_gain"]
            ]
        }
        Chip {
            text: root.service.radial ? root.service.t("关闭轮盘", "Close radial") : root.service.t("打开轮盘", "Open radial")
            onClicked: root.service.send("radial_action", { action: root.service.radial ? "close" : "open" })
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 1
        spacing: 7
        Caption { text: root.service.t("静息药丸显示", "Resting pill") }
        RowLayout {
            uniformCellSizes: true
            Repeater {
                model: [
                    [root.service.t("贴边潜伏", "Tucked"), "tucked"],
                    [root.service.t("始终双球", "Always"), "always"],
                    [root.service.t("仅连手柄", "Connected"), "connected"],
                    [root.service.t("完全隐藏", "Hidden"), "hidden"]
                ]
                delegate: Chip {
                    required property var modelData
                    text: modelData[0]
                    active: root.pillSettings.pillVisibility === modelData[1]
                    onClicked: root.pillSettings.pillVisibility = modelData[1]
                }
            }
        }
        Caption { text: root.service.t("药丸停靠位置", "Pill edge") }
        RowLayout {
            uniformCellSizes: true
            Repeater {
                model: [
                    [root.service.t("右上", "Top right"), "top-right"],
                    [root.service.t("顶中", "Top"), "top"],
                    [root.service.t("底中", "Bottom"), "bottom"],
                    [root.service.t("左中", "Left"), "left"],
                    [root.service.t("右中", "Right"), "right"]
                ]
                delegate: Chip {
                    required property var modelData
                    text: modelData[0]
                    active: root.pillSettings.pillEdge === modelData[1]
                    onClicked: root.pillSettings.pillEdge = modelData[1]
                }
            }
        }
        Chip {
            active: root.pillSettings.hoverPeekEnabled
            text: root.service.t("悬停快控", "Hover peek")
                  + (active ? root.service.t("  ·  开", "  ·  On") : root.service.t("  ·  关", "  ·  Off"))
            onClicked: root.pillSettings.hoverPeekEnabled = !active
        }
        Toggle { label: root.service.t("紧凑主面板模式", "Compact panel"); field: "compact_mode" }
        Caption { text: root.service.t("界面主题", "Theme") }
        RowLayout {
            uniformCellSizes: true
            Repeater {
                model: [
                    [root.service.t("深色黑曜石", "Nothing Dark"), false],
                    [root.service.t("浅色纸感", "Nothing Light"), true]
                ]
                delegate: Chip {
                    required property var modelData
                    text: modelData[0]
                    active: root.pillSettings.lightTheme === modelData[1]
                    onClicked: root.pillSettings.lightTheme = modelData[1]
                }
            }
        }
        Options {
            label: root.service.t("卡片材质", "Surface")
            field: "surface_style"
            options: [
                [root.service.t("实底", "Solid"), "solid"],
                [root.service.t("磨砂", "Frosted"), "frosted"],
                [root.service.t("极透", "Clear"), "ultra"]
            ]
        }
        Caption { text: root.service.t("主题强调色", "Accent color") }
        RowLayout {
            spacing: 4
            Repeater {
                model: [
                    [root.service.t("暖香槟", "Gold"), "champagne", "#DDB898"],
                    [root.service.t("极光青", "Aurora"), "aurora", "#4CE0C6"],
                    [root.service.t("钴蓝", "Blue"), "cobalt", "#4285F4"],
                    [root.service.t("兰紫", "Orchid"), "orchid", "#A855F7"],
                    [root.service.t("翠绿", "Jade"), "emerald", "#22C55E"]
                ]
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
            label: root.service.t("界面字号", "Text size")
            field: "ui_scale"
            options: [
                [root.service.t("紧凑", "Compact"), "compact"],
                [root.service.t("标准", "Standard"), "standard"],
                [root.service.t("舒适", "Large"), "comfortable"]
            ]
        }
        Options { label: root.service.t("轮盘停靠位置", "Radial position"); field: "radial_anchor"; columns: 3; options: root.positions }
        Options { label: root.service.t("HUD 提示位置", "HUD position"); field: "hud_anchor"; columns: 3; options: root.positions }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 2
        spacing: 7
        Caption { text: root.service.t("系统与硬件 · Linux", "System & hardware · Linux") }
        UsbPolling { service: root.service }
        Status { label: root.service.t("虚拟 DualSense / Edge (/dev/uhid)", "DualSense / Edge (/dev/uhid)"); ok: !!root.health?.uhid_accessible }
        Status { label: root.service.t("虚拟 Xbox / DS4 / 键鼠 (/dev/uinput)", "Xbox / DS4 / KBM (/dev/uinput)"); ok: !!root.health?.uinput_accessible }
        Status {
            label: root.service.t("物理 HID 设备 (/dev/hidraw*)", "Physical HID (/dev/hidraw*)")
            ok: (root.health?.hidraw_count ?? 0) > 0
            detail: (root.health?.hidraw_count ?? 0) + root.service.t(" 个", " devices")
        }
        Status { label: root.service.t("最小权限隐藏助手 (dualfusion-acl-helper)", "ACL helper (dualfusion-acl-helper)"); ok: !!root.health?.acl_helper_present }
        Status {
            label: root.service.t("PipeWire 音频与触觉桥", "PipeWire audio & haptics")
            ok: !!root.health?.pipewire_online && !!root.health?.usb_sink_ready
            detail: !root.health?.pipewire_online ? root.service.t("离线", "Offline")
                    : ok ? root.service.t("在线 · USB 就绪", "Online · USB ready") : root.service.t("在线 · 无 USB 输出", "Online · No USB")
        }
        Caption { text: root.service.t("版本与协议   DualFusion Linux v", "DualFusion Linux v") + (root.health?.version ?? "—") + " · IPC v1" }
        RowLayout {
            Chip { text: root.service.t("刷新硬件状态", "Refresh hardware"); onClicked: root.service.refreshAll() }
            Chip {
                text: active ? root.service.t("确认恢复默认设置", "Confirm reset") : root.service.t("恢复软件默认设置", "Reset settings")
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
                text: root.service.t("刷新日志", "Refresh")
                onClicked: { root.frozenLog = null; root.service.refreshOpsLog() }
            }
            Chip {
                text: root.service.t("清空", "Clear")
                onClicked: { root.frozenLog = null; root.service.clearOpsLog() }
            }
            Chip { text: root.service.t("一键复制诊断报告", "Copy report"); onClicked: root.service.copyDiagReport() }
        }
        RowLayout {
            Caption { text: root.service.t("输入 → 映射输出  ·  最新在前", "Input → output · newest first") }
            Chip {
                Layout.fillWidth: false
                text: active ? root.service.t("继续滚动", "Resume") : root.service.t("暂停滚动", "Pause")
                active: root.frozenLog !== null
                onClicked: root.frozenLog = active ? null : root.service.opsLog
            }
        }
        ListView {
            id: logView
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(205, Math.max(68, contentHeight))
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            spacing: 4
            model: visible ? root.entries.length : 0
            ScrollBar.vertical: ScrollBar {}
            Caption { anchors.centerIn: parent; text: root.service.t("暂无操作记录", "No activity"); visible: !logView.count }
            delegate: Rectangle {
                id: record
                required property int index
                readonly property var group: root.entries[root.entries.length - 1 - index]
                readonly property var entry: group?.event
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
                            text: root.inputLabel(record.entry?.raw_input ?? "")
                            color: "#E2E8F0"
                            wrapMode: Text.Wrap
                            maximumLineCount: record.expanded ? 100 : 2
                        }
                        Rectangle {
                            visible: (record.group?.count ?? 0) > 1
                            implicitWidth: repeats.implicitWidth + 10
                            implicitHeight: repeats.implicitHeight + 4
                            radius: 6
                            color: Qt.alpha(root.service.accentColor, 0.12)
                            Caption {
                                id: repeats
                                anchors.centerIn: parent
                                color: root.service.accentColor
                                text: "×" + (record.group?.count ?? 1)
                            }
                        }
                        Caption {
                            Layout.fillWidth: false
                            text: Math.round((record.entry?.timestamp_us ?? 0) / 1000) + " ms"
                        }
                    }
                    Caption {
                        color: root.service.accentColor
                        text: "→ " + root.outputLabel(record.entry?.raw_input ?? "", record.entry?.mapped_output ?? "")
                        wrapMode: Text.Wrap
                        maximumLineCount: record.expanded ? 100 : 2
                    }
                    Caption {
                        visible: record.expanded && !!record.entry && record.entry.raw_input !== "control"
                        text: visible && record.entry ? record.entry.raw_input + "\n" + record.entry.mapped_output : ""
                        wrapMode: Text.WrapAnywhere
                        elide: Text.ElideNone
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
            text: root.preview ? root.service.t("收起诊断报告", "Hide report") : root.service.t("预览诊断报告", "Preview report")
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
