pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic

ColumnLayout {
    id: root
    required property var service
    readonly property var profile: service.editingProfile
    property bool rightStick: false
    property bool syncSticks: false
    property bool r2: false
    property bool syncTriggers: false
    readonly property var stick: rightStick ? profile?.right_stick : profile?.left_stick
    readonly property var trigger: r2 ? profile?.r2_trigger : profile?.l2_trigger
    readonly property var curve: stick?.curve ?? "Linear"
    readonly property var sample: service.axesActive ? service.telemetry : null
    readonly property real raw: {
        if (!sample)
            return 0
        const x = (rightStick ? sample.rx : sample.lx) - 128
        const y = (rightStick ? sample.ry : sample.ly) - 128
        return Math.min(1, Math.hypot(x / (x < 0 ? 128 : 127), y / (y < 0 ? 128 : 127)))
    }
    enabled: !!stick && !!trigger
    spacing: 7

    // Patch just the changed field, preserving each side's other calibration.
    function patchStick(change: var): void {
        service.patchProfile(syncSticks ? { left_stick: change, right_stick: change }
                             : rightStick ? { right_stick: change } : { left_stick: change }, profile.id)
    }
    function patchTrigger(change: var): void {
        service.patchProfile(syncTriggers ? { l2_trigger: change, r2_trigger: change }
                             : r2 ? { r2_trigger: change } : { l2_trigger: change }, profile.id)
    }
    function byte(percent: real): int { return Math.round(percent * 255 / 100) }
    function percent(value: int): int { return Math.round(value * 100 / 255) }

    // StickConfig::apply operates on radius, not independent X/Y components.
    function response(input: real): real {
        const dead = Math.max(0, Math.min(0.5, inner.preview / 100))
        if (input <= dead)
            return 0
        const end = 1 - Math.max(0, Math.min(0.49, outer.preview / 100))
        const t = Math.min(1, (input - dead) / (end - dead))
        let shaped = t
        if (curve === "Precision")
            shaped = t * t
        else if (curve === "Dynamic")
            shaped = t * t * (3 - 2 * t)
        else if (curve === "Aggressive")
            shaped = Math.sqrt(t)
        else if (curve.Custom !== undefined)
            shaped = Math.pow(t, Math.max(0.1, Math.min(8, exponent.preview)))
        const boost = Math.max(0, Math.min(1, anti.preview / 100)) * Math.min(1, t * 20)
        return boost + (1 - boost) * shaped
    }

    component Chip: Pill {
        accent: root.service.accentColor
        Layout.fillWidth: true
        horizontalPadding: 6
        implicitHeight: 28
    }
    component Caption: Text {
        color: "#D4D7DF"
        font.pixelSize: 13 + root.service.fontDelta
    }
    component Scale: RowLayout {
        id: controlRow
        required property string label
        required property real current
        required property real maximum
        property real minimum: 0
        property real step: 1
        readonly property real preview: slider.pressed ? slider.value : current
        signal commit(real amount)
        Layout.fillWidth: true
        Caption {
            Layout.preferredWidth: 78
            text: controlRow.label
        }
        Slider {
            id: slider
            Layout.fillWidth: true
            implicitHeight: 26
            Accessible.name: controlRow.label
            from: controlRow.minimum
            to: controlRow.maximum
            stepSize: controlRow.step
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
                value: controlRow.current
                restoreMode: Binding.RestoreNone
            }
            property real draft: -1
            onMoved: {
                if (pressed)
                    draft = value
                else
                    controlRow.commit(value)
            }
            onPressedChanged: {
                if (!pressed && draft >= 0) {
                    controlRow.commit(draft)
                    draft = -1
                }
            }
        }
        Caption {
            Layout.preferredWidth: 44
            horizontalAlignment: Text.AlignRight
            text: controlRow.step < 1 ? controlRow.preview.toFixed(1) : Math.round(controlRow.preview) + "%"
        }
    }

    DirectHint {
        service: root.service
        message: root.service.t("当前为原生直连：摇杆曲线与死区仅在虚拟模式下生效",
                                "Direct mode: stick curves & deadzones require a virtual mode")
    }

    RowLayout {
        Chip { text: "左摇杆"; active: !root.rightStick; onClicked: root.rightStick = false }
        Chip { text: "右摇杆"; active: root.rightStick; onClicked: root.rightStick = true }
        Chip { text: "同步双摇杆"; active: root.syncSticks; onClicked: root.syncSticks = !root.syncSticks }
        Chip {
            text: "互换左右摇杆"
            active: root.profile?.swap_sticks ?? false
            onClicked: root.service.patchProfile({ swap_sticks: !active }, root.profile.id)
        }
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 120
        radius: 10
        color: "#272A32"
        Canvas {
            id: plot
            anchors.fill: parent
            anchors.margins: 8
            readonly property color tint: root.service.accentColor
            readonly property real dead: inner.preview / 100
            readonly property real cap: outer.preview / 100
            readonly property real lift: anti.preview / 100
            readonly property real power: exponent.preview
            readonly property var preset: root.curve
            onTintChanged: requestPaint()
            onDeadChanged: requestPaint()
            onCapChanged: requestPaint()
            onLiftChanged: requestPaint()
            onPowerChanged: requestPaint()
            onPresetChanged: requestPaint()
            onVisibleChanged: if (visible) requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                ctx.fillStyle = "#424650"
                ctx.fillRect(0, 0, width * dead, height)
                ctx.fillStyle = Qt.alpha(tint, 0.12)
                ctx.fillRect(width * (1 - cap), 0, width * cap, height)
                ctx.strokeStyle = "#515560"
                ctx.beginPath()
                for (let i = 1; i < 4; ++i) {
                    ctx.moveTo(width * i / 4, 0)
                    ctx.lineTo(width * i / 4, height)
                    ctx.moveTo(0, height * i / 4)
                    ctx.lineTo(width, height * i / 4)
                }
                ctx.moveTo(0, height)
                ctx.lineTo(width, 0)
                ctx.stroke()
                ctx.strokeStyle = tint
                ctx.lineWidth = 2
                ctx.beginPath()
                ctx.moveTo(0, height - 1)
                for (let x = 1; x <= width; ++x)
                    ctx.lineTo(x, 1 + (1 - root.response(x / width)) * (height - 2))
                ctx.stroke()
            }
            // Move the dot at telemetry rate without redrawing the static curve.
            Rectangle {
                visible: !!root.sample
                x: plot.width * root.raw - radius
                y: 1 + (1 - root.response(root.raw)) * (plot.height - 2) - radius
                width: 10
                height: 10
                radius: 5
                color: plot.tint
                border.width: 2
                border.color: "#FFFFFF"
            }
            Caption {
                x: 5
                y: 3
                text: "输入 → 输出" + (root.sample ? "   " + Math.round(root.raw * 100) + "% → "
                                                         + Math.round(root.response(root.raw) * 100) + "%" : "")
                font.pixelSize: 11 + root.service.fontDelta
            }
        }
    }

    RowLayout {
        Repeater {
            model: ["Linear", "Precision", "Dynamic", "Aggressive", "Custom"]
            delegate: Chip {
                required property int index
                required property string modelData
                text: ["线性", "精准", "动态", "激进", "自定义"][index]
                active: modelData === "Custom" ? root.curve.Custom !== undefined : root.curve === modelData
                onClicked: if (!active) root.patchStick({ curve: modelData === "Custom" ? { Custom: 1.5 } : modelData })
            }
        }
    }
    Scale {
        id: exponent
        visible: root.curve.Custom !== undefined
        label: "响应指数"
        current: root.curve.Custom ?? 1.5
        minimum: 0.3
        maximum: 3
        step: 0.1
        onCommit: amount => root.patchStick({ curve: { Custom: amount } })
    }
    Scale {
        id: inner
        label: "内死区"
        current: (root.stick?.deadzone ?? 0) * 100
        maximum: 50
        onCommit: amount => root.patchStick({ deadzone: amount / 100 })
    }
    Scale {
        id: outer
        label: "外死区"
        current: (root.stick?.outer_deadzone ?? 0) * 100
        maximum: 40
        onCommit: amount => root.patchStick({ outer_deadzone: amount / 100 })
    }
    Scale {
        id: anti
        label: "反死区"
        current: (root.stick?.anti_deadzone ?? 0) * 100
        maximum: 40
        onCommit: amount => root.patchStick({ anti_deadzone: amount / 100 })
    }
    RowLayout {
        Chip {
            text: "反转 X 轴"
            active: root.stick?.invert_x ?? false
            onClicked: root.patchStick({ invert_x: !active })
        }
        Chip {
            text: "反转 Y 轴"
            active: root.stick?.invert_y ?? false
            onClicked: root.patchStick({ invert_y: !active })
        }
    }
    Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#22FFFFFF" }
    RowLayout {
        Chip { text: "L2"; active: !root.r2; onClicked: root.r2 = false }
        Chip { text: "R2"; active: root.r2; onClicked: root.r2 = true }
        Chip { text: "同步 L2/R2"; active: root.syncTriggers; onClicked: root.syncTriggers = !root.syncTriggers }
    }
    Scale {
        label: "扳机死区"
        current: root.percent(root.trigger?.deadzone ?? 0)
        maximum: 90
        onCommit: amount => root.patchTrigger({ deadzone: root.byte(amount) })
    }
    RowLayout {
        Chip {
            text: "一触即发"
            active: root.trigger?.hair_trigger != null
            onClicked: root.patchTrigger({ hair_trigger: active ? null : root.byte(50) })
        }
        Chip {
            text: "快速触发"
            active: root.trigger?.rapid_trigger != null
            onClicked: root.patchTrigger({ rapid_trigger: active ? null : root.byte(10) })
        }
    }
    Scale {
        visible: root.trigger?.hair_trigger != null
        label: "触发阈值"
        current: root.percent(root.trigger?.hair_trigger ?? 128)
        minimum: 5
        maximum: 95
        onCommit: amount => root.patchTrigger({ hair_trigger: root.byte(amount) })
    }
    Scale {
        visible: root.trigger?.rapid_trigger != null
        label: "触发行程"
        current: root.percent(root.trigger?.rapid_trigger ?? 26)
        minimum: 2
        maximum: 40
        onCommit: amount => root.patchTrigger({ rapid_trigger: root.byte(amount) })
    }
}
