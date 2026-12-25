pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    readonly property var profile: service.editingProfile
    readonly property var pad: profile?.button_map
    readonly property var keys: profile?.keyboard_preset
    readonly property string hybridField: activeLayer === "base" ? "hybrid_key" : activeLayer + "_hybrid"
    readonly property bool split: !!profile?.touchpad.touch_split_click
    readonly property var chords: profile?.chords ?? []
    readonly property var sources: split ? Modes.sources : Modes.sources.filter(s => s.value < 24)
    readonly property bool keyboardMode: service.snapshot?.effective_mode === "keyboard"
    property bool keyboard: false
    property string activeLayer: "base"
    property bool changedOnly: false
    enabled: !!pad && !!keys
    spacing: 8
    onKeyboardModeChanged: keyboard = keyboardMode
    onVisibleChanged: if (visible) keyboard = keyboardMode

    function updatePad(patch: var): void {
        service.patchProfile({ button_map: patch }, profile.id)
    }

    function updateButton(bit: int, patch: var): void {
        const bindings = pad.bindings.slice()
        bindings[bit] = Object.assign({}, bindings[bit], patch)
        updatePad({ bindings: bindings })
    }

    function assignKey(bit: int, value: var): void {
        const bindings = keys.bindings.slice()
        bindings[bit] = value
        service.patchProfile({ keyboard_preset: { bindings: bindings } }, profile.id)
    }

    function resetMap(): void {
        updatePad({ modifier: 0, hold_threshold_ms: 400,
                    bindings: pad.bindings.map(() => ({ base: null, combo: null, hold: null, turbo_hz: 0 })) })
    }

    function addChord(a: int, b: int, target: var): void {
        if (a === b || chords.length >= 6 || chords.some(c =>
                (c.key_a === a && c.key_b === b) || (c.key_a === b && c.key_b === a))) {
            service.notify("请选择两个不同的按键，且不要重复组合")
            return
        }
        const chord = { key_a: a, key_b: b, target_button: target.Button ?? 0, target_key: target.Key ?? null }
        service.patchProfile({ chords: chords.concat(chord) }, profile.id)
    }

    function removeChord(index: int): void {
        service.patchProfile({ chords: chords.filter((_, i) => i !== index) }, profile.id)
    }

    function showBit(bit: int): bool {
        if (bit >= 24 && !split)
            return false
        const binding = pad?.bindings[bit]
        return keyboard || !changedOnly || (binding != null && (binding[activeLayer] != null
                || binding[hybridField] != null || binding.turbo_hz > 0))
    }

    component Chip: Pill {
        accent: root.service.accentColor
        horizontalPadding: 6
        implicitHeight: 28
        Layout.fillWidth: true
    }
    component Caption: Text {
        color: "#D4D7DF"
        font.pixelSize: 13 + root.service.fontDelta
    }
    component Selector: BindingPicker { service: root.service }

    DirectHint {
        service: root.service
        message: root.service.t("当前为原生直连：按键映射、背键与和弦仅在虚拟模式下生效",
                                "Direct mode: button remaps, paddles & chords require a virtual mode")
    }

    Chip {
        text: "伪装为 DualSense Edge (0DF2)"
        hint: "将虚拟 DS5 注册为 Edge，启用原生背键和 Fn 键输出"
        active: root.profile?.edge_persona ?? false
        onClicked: root.service.patchProfile({ edge_persona: !active }, root.profile.id)
    }

    RowLayout {
        Chip { text: "手柄映射"; active: !root.keyboard; onClicked: root.keyboard = false }
        Chip { text: "键盘键鼠"; active: root.keyboard; onClicked: root.keyboard = true }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: !root.keyboard
        spacing: 6
        RowLayout {
            Repeater {
                model: ["常规层", "组合层", "长按层"]
                delegate: Chip {
                    required property string modelData
                    required property int index
                    readonly property string name: ["base", "combo", "hold"][index]
                    text: modelData
                    active: root.activeLayer === name
                    onClicked: root.activeLayer = name
                }
            }
            Chip { text: "仅看已改"; active: root.changedOnly; onClicked: root.changedOnly = !root.changedOnly }
            Chip { text: "重置映射"; onClicked: root.resetMap() }
        }
        RowLayout {
            Caption { text: "Guide 键策略" }
            Selector {
                Layout.preferredWidth: 88
                model: [{ label: "自动", value: "Auto" }, { label: "原生", value: "Native" },
                        { label: "禁用", value: "Disabled" }]
                selection: root.profile?.guide_method
                onPicked: value => root.service.patchProfile({ guide_method: value }, root.profile.id)
            }
            Chip {
                text: "触控板左右分半点击"
                active: root.split
                onClicked: root.service.patchProfile({ touchpad: { touch_split_click: !active } }, root.profile.id)
            }
        }
        RowLayout {
            Caption { text: "组合修饰键" }
            Selector {
                model: Modes.modifiers
                selection: root.pad?.modifier ?? 0
                onPicked: value => root.updatePad({ modifier: value })
            }
        }
        RowLayout {
            Caption { text: "长按阈值" }
            Slider {
                id: hold
                Layout.fillWidth: true
                from: 150
                to: 1200
                stepSize: 10
                snapMode: Slider.SnapAlways
                palette.dark: root.service.accentColor
                palette.midlight: "#525662"
                handle: Rectangle {
                    x: hold.leftPadding + hold.visualPosition * (hold.availableWidth - width)
                    y: (hold.height - height) / 2
                    implicitWidth: 18
                    implicitHeight: 18
                    radius: 9
                    color: root.service.accentColor
                    border.width: hold.visualFocus ? 2 : 1
                    border.color: hold.visualFocus ? "#FFFFFF" : "#343740"
                }
                value: root.pad?.hold_threshold_ms ?? 400
                // Persist a drag on release, not once per pointer event.
                property int draft: -1
                onMoved: {
                    if (pressed)
                        draft = Math.round(value)
                    else
                        root.updatePad({ hold_threshold_ms: Math.round(value) })
                }
                onPressedChanged: {
                    if (!pressed && draft >= 0) {
                        root.updatePad({ hold_threshold_ms: draft })
                        draft = -1
                    }
                }
            }
            Caption { text: Math.round(hold.value) + " ms"; Layout.preferredWidth: 64 }
        }
        Caption { text: "双键组合  ·  " + root.chords.length + "/6"; color: root.service.accentColor }
        Repeater {
            model: root.chords
            delegate: RowLayout {
                id: pair
                required property int index
                required property var modelData
                readonly property var target: modelData.target_key ? { Key: modelData.target_key }
                                                                    : { Button: modelData.target_button }
                Caption {
                    Layout.fillWidth: true
                    elide: Text.ElideRight
                    text: Modes.buttons[pair.modelData.key_a] + " + " + Modes.buttons[pair.modelData.key_b]
                          + " → " + (Modes.actions.find(a => JSON.stringify(a.value) === JSON.stringify(pair.target))?.label ?? "自定义")
                }
                Chip { Layout.fillWidth: false; text: "删除"; onClicked: root.removeChord(pair.index) }
            }
        }
        RowLayout {
            visible: root.chords.length < 6
            Selector { id: first; model: root.sources; selection: 8; onPicked: value => selection = value }
            Caption { text: "+" }
            Selector { id: second; model: root.sources; selection: 9; onPicked: value => selection = value }
            Caption { text: "→" }
            Selector {
                id: targetPicker
                model: Modes.actions
                selection: Modes.actions[0].value
                onPicked: value => selection = value
            }
            Chip {
                Layout.fillWidth: false
                text: "添加"
                enabled: first.currentIndex >= 0 && second.currentIndex >= 0
                onClicked: root.addChord(first.selection, second.selection, targetPicker.selection)
            }
        }
        Caption { text: "快捷键优先输出；清除后恢复该层手柄映射。"; color: "#939BAB" }
        Caption {
            visible: root.changedOnly && !Modes.groups.some(group => group.bits.some(bit => root.showBit(bit)))
            text: "此层暂无修改"
            color: "#939BAB"
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.keyboard
        RowLayout {
            Chip { text: "一键桌面键鼠预设"; onClicked: root.service.applyDesktopPreset() }
            Chip { text: "清空键鼠映射"; onClicked: root.service.clearKeyboardPreset() }
        }
        Repeater {
            model: ["left", "right"]
            delegate: ColumnLayout {
                id: stick
                required property string modelData
                Layout.fillWidth: true
                Caption { text: stick.modelData === "left" ? "左摇杆" : "右摇杆" }
                RowLayout {
                    Repeater {
                        model: Modes.stickModes
                        delegate: Chip {
                            required property int index
                            required property string modelData
                            horizontalPadding: 4
                            text: ["关闭", "WASD", "方向键", "鼠标", "滚轮", "转盘滚轮"][index]
                            active: root.keys?.[stick.modelData] === modelData
                            onClicked: root.service.patchProfile({ keyboard_preset: { [stick.modelData]: modelData } }, root.profile.id)
                        }
                    }
                }
            }
        }
    }

    Repeater {
        model: Modes.groups
        delegate: ColumnLayout {
            id: group
            required property var modelData
            Layout.fillWidth: true
            visible: modelData.bits.some(bit => root.showBit(bit))
            spacing: 4
            Caption {
                text: group.modelData.title
                font.bold: true
                color: root.service.accentColor
            }
            Repeater {
                model: group.modelData.bits
                delegate: RowLayout {
                    id: row
                    required property int modelData
                    readonly property var binding: root.pad?.bindings[modelData]
                    readonly property int rate: binding?.turbo_hz ?? 0
                    Layout.fillWidth: true
                    visible: root.showBit(modelData)
                    Caption {
                        Layout.preferredWidth: 56
                        text: Modes.buttons[row.modelData]
                        horizontalAlignment: Text.AlignHCenter
                    }
                    Caption { text: "→"; color: "#868D9E" }
                    Selector {
                        model: root.keyboard ? Modes.keys : Modes.targets
                        selection: (root.keyboard ? root.keys?.bindings[row.modelData] : row.binding?.[root.activeLayer]) ?? null
                        onPicked: value => {
                            if (root.keyboard)
                                root.assignKey(row.modelData, value)
                            else
                                root.updateButton(row.modelData, { [root.activeLayer]: value })
                        }
                    }
                    Selector {
                        visible: !root.keyboard
                        model: Modes.hybrid
                        selection: row.binding?.[root.hybridField] ?? null
                        onPicked: value => root.updateButton(row.modelData, { [root.hybridField]: value })
                    }
                    Chip {
                        visible: !root.keyboard
                        Layout.fillWidth: false
                        Layout.preferredWidth: 76
                        text: "连发 " + (row.rate ? row.rate + " Hz" : "关")
                        active: row.rate > 0
                        onClicked: root.updateButton(row.modelData, {
                            turbo_hz: Modes.rates[(Modes.rates.indexOf(row.rate) + 1) % Modes.rates.length]
                        })
                    }
                }
            }
        }
    }
}
