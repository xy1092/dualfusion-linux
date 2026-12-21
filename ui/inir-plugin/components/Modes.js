.pragma library

const slate = "#64748B"
const all = [
    { key: "xbox360", name: "Xbox", glyph: "A", color: "#10B981" },
    { key: "direct", name: "Direct", glyph: "◎", color: "#38BDF8" },
    { key: "virtual_ds5", name: "DS5", glyph: "△", color: "#6366F1" },
    { key: "keyboard", name: "Keyboard", glyph: "K", color: "#F59E0B" },
    { key: "ds4", name: "DS4", glyph: "○", color: "#F43F5E" }
]

function find(key) {
    return all.find(mode => mode.key === key) || all[1]
}

function next(key, step) {
    return all[(all.indexOf(find(key)) + step + all.length) % all.length]
}

function transport(key) {
    return key === "usb" ? "USB" : key === "bluetooth" ? "BT" : "—"
}
