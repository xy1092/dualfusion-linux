pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    property int tab: 0
    readonly property var profile: service.editingProfile
    readonly property var audio: service.snapshot?.audio_to_haptics
    readonly property var touch: profile?.touchpad
    readonly property var gyro: profile?.gyro
    readonly property var rgb: profile?.lightbar_mode?.CustomRgb
    property string scope: "profile"
    property bool editRight: false
    readonly property var pair: scope === "global" ? service.globalTriggers : profile?.adaptive_triggers
    readonly property bool synced: pair?.sync ?? true
    readonly property var leftEffect: asWire(pair?.left)
    readonly property var rightEffect: asWire(pair?.right)
    readonly property var effect: editRight && !synced ? rightEffect : leftEffect
    readonly property bool weapon: effect.mode === "weapon"
    readonly property bool slope: effect.mode === "slope_feedback"
    readonly property bool vibration: effect.mode === "vibration"
    readonly property var bowPreset: ({ Bow: { start_zone: 2, end_zone: 6, force: 6, snap: 5 } })
    readonly property var presets: [
        { mode: "off" },
        { mode: "feedback", position: 3, strength: 5 },
        { mode: "weapon", position: 2, end_position: 6, strength: 5 },
        { mode: "vibration", position: 2, amplitude: 4, frequency_hz: 20 },
        { mode: "slope_feedback", position: 1, end_position: 8, strength: 2, end_strength: 7 },
        asWire(bowPreset)
    ]
    enabled: service.online && !!profile
    spacing: 8

    function patch(section: string, changes: var): void {
        service.patchProfile({ [section]: changes }, profile.id)
    }

    function bindSwipe(index: int, value: var): void {
        const targets = touch.swipe_targets.slice()
        targets[index] = value
        patch("touchpad", { swipe_targets: targets })
    }

    // profile_get returns serde variants, but set_triggers takes tagged DTOs.
    function asWire(value: var): var {
        if (value?.mode)
            return value
        if (value?.Feedback)
            return { mode: "feedback", position: value.Feedback.start_pos, strength: value.Feedback.force }
        if (value?.Weapon)
            return { mode: "weapon", position: value.Weapon.start_pos,
                     end_position: value.Weapon.end_pos, strength: value.Weapon.force }
        if (value?.Vibration)
            return { mode: "vibration", position: value.Vibration.start_pos,
                     amplitude: value.Vibration.amplitude, frequency_hz: value.Vibration.frequency_hz }
        if (value?.MultiFeedback)
            return { mode: "multi_feedback", strengths: value.MultiFeedback.strengths }
        if (value?.MultiVibration)
            return { mode: "multi_vibration", amplitudes: value.MultiVibration.amplitudes,
                     frequency_hz: value.MultiVibration.frequency_hz }
        if (value?.Raw)
            return { mode: "raw", bytes: value.Raw }
        if (value?.Bow) {
            // v1 has no Bow variant; use the same pair encoding as dualfusion-proto.
            const b = value.Bow
            if (b.start_zone >= b.end_zone || b.end_zone > 8)
                return { mode: "off" }
            const zones = (1 << b.start_zone) | (1 << b.end_zone)
            const force = Math.min(7, b.force) | (Math.min(7, b.snap) << 3)
            return { mode: "raw", bytes: [0x22, zones & 255, zones >> 8, force, 0, 0, 0, 0, 0, 0, 0] }
        }
        if (value?.SlopeFeedback) {
            const s = value.SlopeFeedback
            return { mode: "slope_feedback", position: s.start_pos, end_position: s.end_pos,
                     strength: s.start_force, end_strength: s.end_force }
        }
        return { mode: "off" }
    }

    function applyEffect(next: var, sync: bool): void {
        if (scope === "profile" && next === presets[5]) {
            patch("adaptive_triggers", sync ? { sync: true, left: bowPreset, right: bowPreset }
                                            : { sync: false, [editRight ? "right" : "left"]: bowPreset })
            return
        }
        service.send("set_triggers", {
            scope: scope, sync: sync,
            left: sync || !editRight ? next : leftEffect,
            right: sync || editRight ? next : rightEffect
        })
    }
    function adjust(field: string, amount: int): void {
        const next = Object.assign({}, effect, { [field]: amount })
        if (next.end_position !== undefined)
            next.end_position = Math.max(next.position + 1, next.end_position)
        applyEffect(next, synced)
    }

    component Chip: Pill {
        Layout.fillWidth: true
        horizontalPadding: 5
        implicitHeight: 29
        accent: root.service.accentColor
    }
    component Caption: Text {
        Layout.fillWidth: true
        color: "#ACB3C1"
        font.pixelSize: 12 + root.service.fontDelta
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }
    component Choices: GridLayout {
        id: choices
        required property var options
        required property var selected
        signal picked(var value)
        Layout.fillWidth: true
        columns: options.length
        uniformCellWidths: true
        columnSpacing: 4
        rowSpacing: 4
        Repeater {
            model: choices.options
            delegate: Chip {
                required property var modelData
                text: modelData[0]
                active: choices.selected === modelData[1]
                onClicked: choices.picked(modelData[1])
            }
        }
    }

    // Level has a fixed zero origin. Use a bounded slider for nonzero minima.
    component RangeLevel: RowLayout {
        id: row
        required property string label
        required property real current
        required property real minimum
        required property real maximum
        property real step: 1
        property string unit: ""
        signal commit(real amount)
        Layout.fillWidth: true
        Caption { text: row.label; Layout.fillWidth: false; Layout.preferredWidth: 68; color: "#D4D7DF" }
        Slider {
            id: slider
            Layout.fillWidth: true
            Accessible.name: row.label
            implicitHeight: 28
            from: row.minimum
            to: row.maximum
            stepSize: row.step
            snapMode: Slider.SnapAlways
            palette.dark: root.service.accentColor
            palette.midlight: "#525662"
            handle: Rectangle {
                x: slider.leftPadding + slider.visualPosition * (slider.availableWidth - width)
                y: (slider.height - height) / 2
                implicitWidth: 18
                implicitHeight: 18
                radius: 9
                color: root.service.accentColor
                border.width: slider.visualFocus ? 2 : 1
                border.color: slider.visualFocus ? "#FFFFFF" : "#343740"
            }
            Binding on value {
                when: !slider.pressed
                value: row.current
                restoreMode: Binding.RestoreNone
            }
            property real draft: -1
            onMoved: {
                if (pressed)
                    draft = value
                else
                    row.commit(value)
            }
            onPressedChanged: {
                if (!pressed && draft >= 0) {
                    row.commit(draft)
                    draft = -1
                }
            }
        }
        Caption {
            Layout.fillWidth: false
            Layout.preferredWidth: 58
            horizontalAlignment: Text.AlignRight
            color: "#F3F4F6"
            text: slider.value.toFixed(row.step < 1 ? 1 : 0) + row.unit
        }
    }
    component Meter: Level {
        Layout.fillWidth: true
        accent: root.service.accentColor
    }

    DirectHint {
        service: root.service
        message: root.service.t("当前为原生直连：灯条与手动扳机直接生效；触控板/体感/Edge 需切至虚拟模式",
                                "Direct mode: lightbar & manual triggers apply directly; touchpad, gyro & Edge require a virtual mode")
    }

    Choices {
        options: [["灯效与音频", 0], ["触控板", 1], ["陀螺仪", 2], ["自适应扳机", 3]]
        selected: root.tab
        onPicked: value => root.tab = value
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 0
        spacing: 7
        Caption { text: "灯条颜色" }
        Choices {
            columns: 4
            options: [["关闭", "Off"], ["钴蓝", "Blue"], ["翠绿", "Emerald"], ["兰紫", "Purple"],
                      ["绯红", "Red"], ["电量渐变", "BatteryGradient"], ["自定义", "CustomRgb"]]
            selected: root.rgb ? "CustomRgb" : root.profile?.lightbar_mode
            onPicked: value => root.patch("lightbar_mode", value === "CustomRgb"
                                           ? { CustomRgb: root.rgb ?? [221, 184, 152] } : value)
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 20
                radius: 6
                color: root.rgb ? Qt.rgba(root.rgb[0] / 255, root.rgb[1] / 255, root.rgb[2] / 255, 1) : "transparent"
            }
        }
        Repeater {
            model: root.rgb ? ["红", "绿", "蓝"] : []
            delegate: Meter {
                required property int index
                required property string modelData
                label: modelData
                current: root.rgb?.[index] ?? 0
                maximum: 255
                unit: ""
                accent: ["#F87171", "#34D399", "#60A5FA"][index]
                onCommit: amount => {
                    const color = root.rgb.slice()
                    color[index] = Math.round(amount)
                    root.patch("lightbar_mode", { CustomRgb: color })
                }
            }
        }
        Caption { text: "静音键目标" }
        Choices {
            options: [["手柄麦克风", "controller"], ["系统默认麦克风", "default_system_mic"]]
            selected: root.service.snapshot?.mute_target
            onPicked: value => root.service.setMuteTarget(value)
        }
        Caption { text: "蓝牙音频路由" }
        Choices {
            options: [["手柄扬声器", false], ["3.5mm 耳机", true]]
            selected: root.service.headset
            // The service persists bt_audio_headset after audio_route succeeds.
            onPicked: value => root.service.setAudioRoute(value)
        }
        Chip {
            text: "允许蓝牙麦克风  ·  " + (active ? "开" : "关")
            active: root.service.appSettings.allow_bt_mic
            onClicked: root.service.setAppSettings({ allow_bt_mic: !active })
        }
        Caption { text: "蓝牙独立默认模式" }
        RowLayout {
            Repeater {
                model: Modes.all
                delegate: Chip {
                    required property var modelData
                    accent: modelData.color
                    text: modelData.shortName
                    active: root.service.snapshot?.bt_mode === modelData.key
                    onClicked: root.service.modeFor(modelData.key, "bluetooth")
                }
            }
        }
        Caption { text: "音频转触觉 · A2H" }
        RangeLevel {
            label: "低通频率"
            minimum: 80
            maximum: root.service.lowpassLimit
            current: root.audio?.lowpass_hz ?? 180
            unit: " Hz"
            onCommit: amount => root.service.audio({ lowpass_hz: amount })
        }
        Meter {
            label: "触觉阈值"
            maximum: 1
            step: 0.01
            unit: ""
            current: root.audio?.threshold ?? 0
            onCommit: amount => root.service.audio({ threshold: amount })
        }
        Meter {
            label: "声道分离"
            maximum: 1
            step: 0.01
            unit: ""
            current: root.audio?.stereo_separation ?? 1
            onCommit: amount => root.service.audio({ stereo_separation: amount })
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 1
        spacing: 8
        Caption { text: "触控板模式" }
        Choices {
            options: [["原生直通", "Native"], ["触控板鼠标", "Mouse"], ["转盘滚轮", "DialScroll"]]
            selected: root.touch?.mode
            onPicked: value => root.patch("touchpad", { mode: value })
        }
        Chip {
            text: "触控板左右分半点击"
            active: !!root.touch?.touch_split_click
            onClicked: root.patch("touchpad", { touch_split_click: !active })
        }
        Caption { text: "四向划动绑定  ·  鼠标模式下请开启双指手势" }
        GridLayout {
            Layout.fillWidth: true
            columns: 2
            uniformCellWidths: true
            Repeater {
                model: ["上", "下", "左", "右"]
                delegate: RowLayout {
                    id: swipe
                    required property int index
                    required property string modelData
                    Layout.fillWidth: true
                    Caption { Layout.fillWidth: false; text: swipe.modelData }
                    BindingPicker {
                        service: root.service
                        model: Modes.swipes
                        selection: root.touch?.swipe_targets[swipe.index] ?? "None"
                        onPicked: value => root.bindSwipe(swipe.index, value)
                    }
                }
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            visible: root.touch?.mode !== "Native"
            RangeLevel {
                label: "灵敏度"
                minimum: 20
                maximum: 250
                unit: "%"
                current: root.touch?.sensitivity_percent ?? 100
                onCommit: amount => root.patch("touchpad", { sensitivity_percent: amount })
            }
            Meter {
                label: "惯性"
                current: root.touch?.inertia_percent ?? 40
                onCommit: amount => root.patch("touchpad", { inertia_percent: amount })
            }
            GridLayout {
                columns: 2
                uniformCellWidths: true
                Layout.fillWidth: true
                Repeater {
                    model: [["轻触左键", "tap_to_click"], ["双指右键", "two_finger_right_click"],
                            ["双指滚轮", "two_finger_scroll"], ["四向手势", "gestures"]]
                    delegate: Chip {
                        required property var modelData
                        text: modelData[0]
                        active: root.touch?.[modelData[1]] ?? false
                        onClicked: root.patch("touchpad", { [modelData[1]]: !active })
                    }
                }
            }
            Caption { visible: root.touch?.mode === "DialScroll"; text: "转盘区域" }
            Choices {
                visible: root.touch?.mode === "DialScroll"
                options: [["整块", "Full"], ["左区", "Left"], ["右区", "Right"]]
                selected: root.touch?.dial_region
                onPicked: value => root.patch("touchpad", { dial_region: value })
            }
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 2
        spacing: 8
        Caption { text: "陀螺仪输出" }
        Choices {
            options: [["关闭", "Off"], ["右摇杆", "RightStick"], ["鼠标", "Mouse"], ["Flick Stick", "FlickStick"]]
            selected: root.gyro?.mode
            onPicked: value => root.patch("gyro", { mode: value })
        }
        ColumnLayout {
            Layout.fillWidth: true
            visible: root.gyro?.mode !== "Off"
            Caption { text: "触发方式" }
            Choices {
                options: [["按住", "Hold"], ["按住暂停", "Suppress"], ["切换", "Toggle"], ["常开", "Always"]]
                selected: root.gyro?.trigger_mode
                onPicked: value => root.patch("gyro", { trigger_mode: value })
            }
            Caption { text: "激活输入" }
            Choices {
                columns: 3
                options: [["常开", "Always"], ["L2", "HoldL2"], ["R2", "HoldR2"],
                          ["触摸触控板", "HoldTouch"], ["触控板左半", "HoldTouchLeft"],
                          ["触控板右半", "HoldTouchRight"], ["静音键切换", "ToggleMute"]]
                selected: root.gyro?.activation
                onPicked: value => root.patch("gyro", { activation: value })
            }
            RangeLevel {
                label: "灵敏度"
                minimum: 0.1
                maximum: 5
                step: 0.1
                unit: "×"
                current: root.gyro?.sensitivity ?? 1
                onCommit: amount => root.patch("gyro", { sensitivity: amount })
            }
            Meter {
                label: "平滑"
                maximum: 40
                unit: " ms"
                current: root.gyro?.smoothing_ms ?? 8
                onCommit: amount => root.patch("gyro", { smoothing_ms: amount })
            }
            Meter {
                label: "死区"
                maximum: 50
                unit: ""
                current: root.gyro?.deadzone ?? 0
                onCommit: amount => root.patch("gyro", { deadzone: amount })
            }
            RangeLevel {
                visible: root.gyro?.mode === "FlickStick"
                label: "转向时长"
                minimum: 20
                maximum: 300
                unit: " ms"
                current: root.gyro?.flick_time_ms ?? 100
                onCommit: amount => root.patch("gyro", { flick_time_ms: amount })
            }
            RangeLevel {
                visible: root.gyro?.mode === "FlickStick"
                label: "每度像素"
                minimum: 0.2
                maximum: 6
                step: 0.1
                current: root.gyro?.pixels_per_degree ?? 1
                onCommit: amount => root.patch("gyro", { pixels_per_degree: amount })
            }
            Caption { text: "当前零偏  ·  " + (root.gyro?.bias?.map(v => v.toFixed(2)).join("   /   ") ?? "—") }
            RowLayout {
                Chip { text: "静止校准"; enabled: root.service.present; onClicked: root.service.calibrateGyro(false, root.profile.id) }
                Chip { text: "清除零偏"; onClicked: root.service.calibrateGyro(true, root.profile.id) }
            }
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.tab === 3
        spacing: 8
        Choices {
            options: [["当前方案", "profile"], ["全局覆写", "global"]]
            selected: root.scope
            onPicked: value => { root.editRight = false; root.scope = value }
        }
        Chip {
            id: xboxImpulse
            text: "Xbox 冲击扳机 (Series 0B13 四马达)"
            active: root.profile?.xbox_impulse_triggers ?? true
            onClicked: root.patch("xbox_impulse_triggers", !active)
        }
        Meter {
            visible: xboxImpulse.active
            label: "冲击强度"
            current: root.profile?.xbox_impulse_strength ?? 100
            onCommit: amount => root.patch("xbox_impulse_strength", amount)
        }
        Chip {
            text: "覆盖原生扳机"
            active: !!root.profile?.override_native_triggers
            onClicked: root.patch("override_native_triggers", !active)
        }
        Chip {
            visible: !!root.service.globalTriggers
            text: "清除全局覆写"
            onClicked: root.service.control("clear_global_triggers")
        }
        Caption {
            visible: root.scope === "global" && !root.pair
            text: "无全局覆写，选择效果后应用。"
        }
        RowLayout {
            Chip {
                text: "L2 / R2 同步"
                active: root.synced
                onClicked: root.applyEffect(root.effect, !active)
            }
            Chip { visible: !root.synced; text: "L2"; active: !root.editRight; onClicked: root.editRight = false }
            Chip { visible: !root.synced; text: "R2"; active: root.editRight; onClicked: root.editRight = true }
        }
        Choices {
            columns: 3
            options: [["关闭", 0], ["恒定阻力", 1], ["武器扳机", 2], ["脉冲震动", 3], ["斜坡阻力", 4], ["弓箭", 5]]
            selected: !root.pair ? -1 : root.presets.findIndex(p => p.mode === root.effect.mode
                      && (p.mode !== "raw" || JSON.stringify(p.bytes) === JSON.stringify(root.effect.bytes)))
            onPicked: value => root.applyEffect(root.presets[value], root.synced)
        }
        Caption {
            visible: root.effect.mode.startsWith("multi_") || root.effect.mode === "raw"
            text: root.effect.mode === "raw" && root.effect.bytes[0] === 0x22 ? "弓箭 · Bow" : "自定义 · " + root.effect.mode
        }
        RangeLevel {
            visible: root.effect.position !== undefined
            label: "起始位置"
            minimum: root.weapon ? 2 : 0
            maximum: root.weapon ? 7 : root.slope ? 8 : 9
            current: root.effect.position ?? 0
            onCommit: amount => root.adjust("position", amount)
        }
        RangeLevel {
            visible: root.weapon || root.slope
            label: "结束位置"
            minimum: (root.effect.position ?? 0) + 1
            maximum: root.weapon ? 8 : 9
            current: root.effect.end_position ?? 9
            onCommit: amount => root.adjust("end_position", amount)
        }
        RangeLevel {
            visible: root.effect.position !== undefined
            label: root.vibration ? "振幅" : "力度"
            minimum: 1
            maximum: 8
            current: root.effect.amplitude ?? root.effect.strength ?? 1
            onCommit: amount => root.adjust(root.vibration ? "amplitude" : "strength", amount)
        }
        RangeLevel {
            visible: root.slope
            label: "末端力度"
            minimum: 1
            maximum: 8
            current: root.effect.end_strength ?? 1
            onCommit: amount => root.adjust("end_strength", amount)
        }
        RangeLevel {
            visible: root.vibration
            label: "频率"
            minimum: 1
            maximum: 40
            unit: " Hz"
            current: root.effect.frequency_hz ?? 1
            onCommit: amount => root.adjust("frequency_hz", amount)
        }
        Chip {
            text: "测试扳机脉冲"
            enabled: root.service.present
            onClicked: root.service.test("triggers")
        }
    }
}
