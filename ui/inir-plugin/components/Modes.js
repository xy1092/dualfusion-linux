.pragma library

var slate = "#64748B"
var champagne = "#DDB898"

var all = [
    { key: "xbox360", name: "Xbox 360", shortName: "Xbox", glyph: "A", color: "#28C76F" },
    { key: "direct", name: "原生直连", shortName: "直连", glyph: "◎", color: "#2DD4BF" },
    { key: "virtual_ds5", name: "虚拟 DS5", shortName: "DS5", glyph: "△", color: "#5B6EF5" },
    { key: "keyboard", name: "键盘鼠标", shortName: "键盘", glyph: "K", color: "#D9822B" },
    { key: "ds4", name: "DualShock 4", shortName: "DS4", glyph: "○", color: "#E04F7B" }
]

function find(key) {
    for (var i = 0; i < all.length; ++i) {
        if (all[i].key === key)
            return all[i]
    }
    return all[1]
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
