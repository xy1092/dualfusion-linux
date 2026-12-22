pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    readonly property var pad: service.editingProfile?.button_map
    readonly property var keys: service.editingProfile?.keyboard_preset
    readonly property bool keyboardMode: service.snapshot?.effective_mode === "keyboard"
    property bool keyboard: false
    property string activeLayer: "base"
    property bool changedOnly: false
    enabled: !!pad && !!keys
    spacing: 8
    onKeyboardModeChanged: keyboard = keyboardMode
    onVisibleChanged: if (visible) keyboard = keyboardMode

    function updatePad(patch: var): void {
        service.patchProfile({ button_map: Object.assign({}, pad, patch) })
    }

    function updateButton(bit: int, patch: var): void {
        const bindings = pad.bindings.slice()
        bindings[bit] = Object.assign({}, bindings[bit], patch)
        updatePad({ bindings: bindings })
    }

    function assignKey(bit: int, value: var): void {
        const bindings = keys.bindings.slice()
        bindings[bit] = value
        service.patchProfile({ keyboard_preset: { bindings: bindings } })
    }

    function resetMap(): void {
        updatePad({ modifier: 0, hold_threshold_ms: 400,
                    bindings: pad.bindings.map(() => ({ base: null, combo: null, hold: null, turbo_hz: 0 })) })
    }

    function showBit(bit: int): bool {
        const binding = pad?.bindings[bit]
        return keyboard || !changedOnly || (binding != null && (binding[activeLayer] != null || binding.turbo_hz > 0))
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
    component Selector: ComboBox {
        id: picker
        required property var selection
        signal picked(var value)
        Layout.fillWidth: true
        implicitHeight: 29
        textRole: "label"
        currentIndex: model.findIndex(item => JSON.stringify(item.value) === JSON.stringify(selection))
        displayText: currentIndex < 0 ? "自定义" : currentText
        onActivated: index => picked(model[index].value)
        font.pixelSize: 13 + root.service.fontDelta
        palette.button: "#30333C"
        palette.window: "#25272F"
        palette.base: "#25272F"
        palette.buttonText: "#F3F4F6"
        palette.text: "#F3F4F6"
        palette.windowText: "#F3F4F6"
        palette.highlight: root.service.accentColor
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
            border.color: picker.popup.visible ? root.service.accentColor : "#1AFFFFFF"
        }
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
                            onClicked: root.service.patchProfile({ keyboard_preset: { [stick.modelData]: modelData } })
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
                    Chip {
                        visible: !root.keyboard
                        Layout.fillWidth: false
                        Layout.preferredWidth: 90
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
