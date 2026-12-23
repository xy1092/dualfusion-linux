.pragma library

var slate = "#64748B"
var champagne = "#DDB898"

var all = [
    { key: "xbox360", name: "Xbox 360", shortName: "Xbox", glyph: "A", color: "#28C76F" },
    { key: "direct", name: "原生直连", shortName: "直连", glyph: "◎", color: "#2DD4BF" },
    { key: "virtual_ds5", name: "虚拟 DS5", shortName: "DS5", glyph: "△", color: "#5B6EF5" },
    { key: "keyboard", name: "键盘鼠标", shortName: "键鼠", glyph: "K", color: "#D9822B" },
    { key: "ds4", name: "DualShock 4", shortName: "DS4", glyph: "○", color: "#E04F7B" }
]

function find(key) {
    for (var i = 0; i < all.length; ++i) {
        if (all[i].key === key)
            return all[i]
    }
    return all[1]
}

function label(mode, english) {
    if (english && mode.key === "direct")
        return "Direct"
    if (english && mode.key === "keyboard")
        return "Keys"
    return mode.shortName
}

function next(key, step) {
    var index = 1
    for (var i = 0; i < all.length; ++i) {
        if (all[i].key === key) {
            index = i
            break
        }
    }
    return all[(index + step + all.length) % all.length]
}

function transport(value) {
    if (value === "usb")
        return "USB"
    if (value === "bluetooth")
        return "BT"
    return "—"
}

// Array indices are physical bits; target and modifier values are masks.
// Bit 19 is reserved; 24 and 25 are logical touchpad clicks.
var buttons = ["↑", "→", "↓", "←", "□", "×", "○", "△",
               "L1", "R1", "L2", "R2", "创建", "选项", "L3", "R3",
               "PS", "触板", "静音", "", "Fn左", "Fn右", "左背键", "右背键", "触板左按", "触板右按"]
var groups = [
    { title: "面键", bits: [4, 5, 6, 7] },
    { title: "方向键", bits: [0, 2, 3, 1] },
    { title: "肩键与扳机", bits: [8, 9, 10, 11, 14, 15] },
    { title: "系统", bits: [12, 13, 16, 17, 18, 24, 25] },
    { title: "DualSense Edge", bits: [20, 21, 22, 23] }
]
function maskChoice(bit) {
    return { label: buttons[bit], value: 1 << bit }
}
var targets = [{ label: "默认直通", value: null }, { label: "禁用", value: 0 }]
    .concat([4, 5, 6, 7, 0, 2, 3, 1, 12, 13, 8, 9, 10, 11, 14, 15, 16, 17, 22, 23, 20, 21].map(maskChoice))
var modifiers = [{ label: "无", value: 0 }, { label: "触板按下", value: 1 << 17 }]
    .concat([8, 9, 18, 12, 13, 22, 23].map(maskChoice))
var rates = [0, 8, 12, 18, 25]
var stickModes = ["Off", "Wasd", "Arrows", "Mouse", "Scroll", "DialScroll"]

// KeyBinding uses Linux evdev codes, not Qt keys or XKB keycodes.
var keys = [{ label: "不输出", value: null }].concat(
    ["Left", "Right", "Middle", "Back", "Forward"].map(function (button, i) {
        return { label: "鼠标" + ["左键", "右键", "中键", "后退", "前进"][i], value: { Mouse: button } }
    }))
var codes = {
    Space: 57, Enter: 28, Esc: 1, Tab: 15, Backspace: 14, Ctrl: 29, Shift: 42, Alt: 56,
    W: 17, A: 30, S: 31, D: 32, "↑": 103, "↓": 108, "←": 105, "→": 106,
    E: 18, F: 33, R: 19, Q: 16, "1": 2, "2": 3, "3": 4, "4": 5,
    F1: 59, F2: 60, F3: 61, F4: 62, F5: 63, F6: 64, F7: 65, F8: 66,
    F9: 67, F10: 68, F11: 87, F12: 88
}
Object.keys(codes).forEach(function (name) {
    keys.push({ label: name, value: { Key: codes[name] } })
})

// KeyBinding.Key is a code, but KeyAction.Key carries both code and modifier bits.
function shortcut(label, key, modifiers) {
    return { label: label, value: { Key: { key: key, modifiers: modifiers } } }
}
var shortcuts = keys.slice(1).map(function (choice) {
    return choice.value.Mouse ? choice : shortcut(choice.label, choice.value.Key, 0)
}).concat([
    shortcut("Alt+Tab", codes.Tab, 4), shortcut("Alt+F4", codes.F4, 4),
    shortcut("Ctrl+C", 46, 1), shortcut("Ctrl+V", 47, 1), shortcut("Ctrl+Z", 44, 1),
    shortcut("Ctrl+Shift+Esc", codes.Esc, 3), shortcut("Super+D", codes.D, 8)
])
var hybrid = [{ label: "无快捷键", value: null }].concat(shortcuts)
var sources = buttons.map((label, bit) => ({ label: label, value: bit })).filter(s => s.label)
var actions = targets.slice(2).map(t => ({ label: t.label, value: { Button: t.value } }))
    .concat(shortcuts.map(t => ({ label: t.label, value: { Key: t.value } })))
var swipes = [{ label: "不输出", value: "None" }].concat(actions)
