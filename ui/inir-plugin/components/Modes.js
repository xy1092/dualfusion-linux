.pragma library

var slate = "#798090"
var champagne = "#D4D8E2"

// Calibrated Nothing OS 3.0 tokens
var bg = "#0C0D11"
var surface = "#15171D"
var tile = "#1E2129"
var tile2 = "#282C37"
var edge = "#353A47"
var paper = "#D4D8E2"
var ink = "#12141A"
var text = "#ECEFF5"
var muted = "#B8BDCA"
var dim = "#798090"
var danger = "#D9535A"

// IMPORTANT: Only these 5 protocol entries may use the `key: "..."` field (validated by check-ipc.py).
var all = [
    { key: "xbox360", name: "Xbox 360", enName: "Xbox 360", shortName: "Xbox", code: "X360", ledName: "XBOX 360", glyph: "A", ang: -90, color: "#79C99B", mineral: "#58B98B", deep: "#1F4234", mid: "#2F6B51" },
    { key: "direct", name: "原生直连", enName: "Native Direct", shortName: "直连", code: "DIR", ledName: "原生直连", glyph: "◎", ang: -18, color: "#73C6CC", mineral: "#59B2C4", deep: "#1D3C47", mid: "#2C6070" },
    { key: "virtual_ds5", name: "虚拟 DS5", enName: "Virtual DS5", shortName: "DS5", code: "DS5", ledName: "虚拟 DS5", glyph: "△", ang: 54, color: "#8EA9F0", mineral: "#7B9BE6", deep: "#243254", mid: "#3B538A" },
    { key: "keyboard", name: "键鼠映射", enName: "Keyboard", shortName: "键鼠", code: "KBM", ledName: "键鼠映射", glyph: "K", ang: 126, color: "#D9A66C", mineral: "#CFA25E", deep: "#45351E", mid: "#70542C" },
    { key: "ds4", name: "虚拟 DS4", enName: "DualShock 4", shortName: "DS4", code: "DS4", ledName: "虚拟 DS4", glyph: "○", ang: 198, color: "#D68298", mineral: "#CF748E", deep: "#452330", mid: "#73384D" }
]

function find(modeKey) {
    for (var i = 0; i < all.length; ++i) {
        if (all[i].key === modeKey)
            return all[i]
    }
    return all[1]
}

function indexOf(modeKey) {
    for (var i = 0; i < all.length; ++i) {
        if (all[i].key === modeKey)
            return i
    }
    return 1
}

function label(mode, english) {
    if (english && mode.key === "direct")
        return "Direct"
    if (english && mode.key === "keyboard")
        return "Keys"
    return mode.shortName
}

function next(modeKey, step) {
    var index = indexOf(modeKey)
    return all[(index + step + all.length) % all.length]
}

function transport(value) {
    if (value === "usb")
        return "USB"
    if (value === "bluetooth")
        return "BT"
    return "—"
}

// 5x7 LED dot-matrix font (Nothing OS telemetry & badge readouts)
var F5 = {
    "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
    "2": ["01110", "10001", "00001", "00110", "01000", "10000", "11111"],
    "3": ["11110", "00001", "00001", "01110", "00001", "00001", "11110"],
    "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
    "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
    "6": ["01110", "10000", "11110", "10001", "10001", "10001", "01110"],
    "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "9": ["01110", "10001", "10001", "01111", "00001", "00001", "01110"],
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "B": ["11110", "10001", "10001", "11110", "10001", "10001", "11110"],
    "C": ["01110", "10001", "10000", "10000", "10000", "10001", "01110"],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "E": ["11111", "10000", "11110", "10000", "10000", "10000", "11111"],
    "F": ["11111", "10000", "11110", "10000", "10000", "10000", "10000"],
    "G": ["01110", "10001", "10000", "10111", "10001", "10001", "01110"],
    "H": ["10001", "10001", "10001", "11111", "10001", "10001", "10001"],
    "I": ["01110", "00100", "00100", "00100", "00100", "00100", "01110"],
    "J": ["00111", "00010", "00010", "00010", "10010", "10010", "01100"],
    "K": ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
    "L": ["10000", "10000", "10000", "10000", "10000", "10000", "11111"],
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "P": ["11110", "10001", "10001", "11110", "10000", "10000", "10000"],
    "Q": ["01110", "10001", "10001", "10001", "10101", "10010", "01101"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "U": ["10001", "10001", "10001", "10001", "10001", "10001", "01110"],
    "V": ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
    "W": ["10001", "10001", "10001", "10101", "10101", "11011", "10001"],
    "X": ["10001", "10001", "01010", "00100", "01010", "10001", "10001"],
    "Y": ["10001", "10001", "01010", "00100", "00100", "00100", "00100"],
    "Z": ["11111", "00001", "00010", "00100", "01000", "10000", "11111"],
    "%": ["11001", "11010", "00010", "00100", "01000", "01011", "10011"],
    ".": ["000", "000", "000", "000", "000", "010", "010"],
    "-": ["00000", "00000", "00000", "11111", "00000", "00000", "00000"],
    " ": ["000", "000", "000", "000", "000", "000", "000"]
}

// GNU Unifont 16px pixel glyphs (16x16 CJK + 8x16 ASCII)
var U16 = {
    "虚": { w: 16, r: ["0100", "01f8", "0100", "3ffc", "2104", "2160", "2f88", "2108", "20f8", "2240", "3248", "2a48", "2a50", "4240", "5ffc", "8000"] },
    "拟": { w: 16, r: ["1008", "1088", "1048", "1228", "fa28", "1208", "1208", "1a08", "3208", "d208", "1210", "1298", "1324", "1224", "5042", "2082"] },
    "原": { w: 16, r: ["0000", "3ffe", "2080", "2100", "27f0", "2410", "2410", "27f0", "2410", "2410", "27f0", "2080", "2490", "4888", "5284", "8100"] },
    "生": { w: 16, r: ["0100", "1100", "1100", "1100", "3ffc", "2100", "4100", "8100", "0100", "3ff8", "0100", "0100", "0100", "0100", "fffe", "0000"] },
    "直": { w: 16, r: ["0100", "0100", "7ffc", "0100", "1ff0", "1010", "1010", "1ff0", "1010", "1ff0", "1010", "1ff0", "1010", "1010", "fffe", "0000"] },
    "连": { w: 16, r: ["0040", "2040", "17fe", "1080", "00a0", "0120", "f3fc", "1020", "1020", "1020", "17fe", "1020", "1020", "2820", "47fe", "0000"] },
    "键": { w: 16, r: ["2010", "2010", "3b7c", "2114", "41fe", "7a14", "a27c", "2710", "f97c", "2510", "25fe", "2210", "2a10", "3500", "28fe", "0000"] },
    "鼠": { w: 16, r: ["0600", "38f8", "2008", "3ef8", "2008", "2008", "3ff8", "0000", "2948", "2528", "2108", "2948", "252a", "210a", "2d66", "3182"] },
    "映": { w: 16, r: ["0020", "0020", "7820", "49fc", "4924", "4924", "7924", "4924", "4924", "4bfe", "4820", "7850", "4850", "0088", "0104", "0202"] },
    "射": { w: 16, r: ["0808", "1008", "3e08", "2208", "3efe", "2208", "3e08", "2208", "2248", "fe28", "0628", "0a08", "1208", "2208", "4a28", "0410"] },
    "寻": { w: 16, r: ["0000", "3ff8", "0008", "0008", "1ff8", "0008", "0008", "3ff8", "0020", "0020", "fffe", "0820", "0420", "0420", "00a0", "0040"] },
    "航": { w: 16, r: ["1040", "2020", "7c00", "45fc", "6400", "5400", "54f0", "fc90", "4490", "6490", "5490", "5492", "4492", "4512", "550e", "8a00"] },
    "中": { w: 16, r: ["0100", "0100", "0100", "0100", "3ff8", "2108", "2108", "2108", "2108", "2108", "3ff8", "2108", "0100", "0100", "0100", "0100"] },
    "全": { w: 16, r: ["0100", "0100", "0280", "0440", "0820", "1010", "2fe8", "c106", "0100", "0100", "1ff0", "0100", "0100", "0100", "7ffc", "0000"] },
    "局": { w: 16, r: ["0000", "3ff8", "2008", "2008", "3ff8", "2000", "2000", "3ffc", "2004", "27e4", "2424", "2424", "47e4", "4004", "8028", "0010"] },
    "默": { w: 16, r: ["0020", "fe28", "9224", "d624", "ba20", "93fe", "fe20", "1020", "fe20", "1050", "1e50", "e050", "0288", "aa88", "a904", "8202"] },
    "认": { w: 16, r: ["0040", "2040", "1040", "1040", "0040", "0040", "f040", "1040", "10a0", "10a0", "10a0", "1510", "1910", "1208", "0404", "0802"] },
    "游": { w: 16, r: ["0210", "2110", "1110", "17be", "8220", "4240", "43bc", "1284", "1288", "2288", "e2be", "2288", "2488", "2488", "29a8", "1010"] },
    "戏": { w: 16, r: ["0020", "0028", "0024", "7e24", "0220", "023e", "25e0", "1424", "0824", "0828", "1428", "1210", "2232", "404a", "0086", "0102"] },
    "方": { w: 16, r: ["0200", "0100", "0100", "fffe", "0400", "0400", "0400", "07f0", "0410", "0410", "0410", "0810", "0810", "1010", "20a0", "4040"] },
    "案": { w: 16, r: ["0100", "7ffc", "4004", "0400", "fffe", "0820", "1e40", "03c0", "3c38", "0100", "fffe", "0540", "0920", "3118", "c106", "0100"] },
    "D": { w: 8, r: ["00", "00", "00", "00", "78", "44", "42", "42", "42", "42", "42", "42", "44", "78", "00", "00"] },
    "S": { w: 8, r: ["00", "00", "00", "00", "3c", "42", "42", "40", "30", "0c", "02", "42", "42", "3c", "00", "00"] },
    "5": { w: 8, r: ["00", "00", "00", "00", "7e", "40", "40", "40", "7c", "02", "02", "02", "42", "3c", "00", "00"] },
    "4": { w: 8, r: ["00", "00", "00", "00", "04", "0c", "14", "24", "44", "44", "7e", "04", "04", "04", "00", "00"] },
    "X": { w: 8, r: ["00", "00", "00", "00", "42", "42", "24", "24", "18", "18", "24", "24", "42", "42", "00", "00"] },
    "B": { w: 8, r: ["00", "00", "00", "00", "7c", "42", "42", "42", "7c", "42", "42", "42", "42", "7c", "00", "00"] },
    "O": { w: 8, r: ["00", "00", "00", "00", "3c", "42", "42", "42", "42", "42", "42", "42", "42", "3c", "00", "00"] },
    "3": { w: 8, r: ["00", "00", "00", "00", "3c", "42", "42", "02", "1c", "02", "02", "42", "42", "3c", "00", "00"] },
    "6": { w: 8, r: ["00", "00", "00", "00", "1c", "20", "40", "40", "7c", "42", "42", "42", "42", "3c", "00", "00"] },
    "0": { w: 8, r: ["00", "00", "00", "00", "18", "24", "42", "46", "4a", "52", "62", "42", "24", "18", "00", "00"] },
    "x": { w: 8, r: ["00", "00", "00", "00", "00", "00", "42", "42", "24", "18", "18", "24", "42", "42", "00", "00"] },
    "b": { w: 8, r: ["00", "00", "00", "40", "40", "40", "5c", "62", "42", "42", "42", "42", "62", "5c", "00", "00"] },
    "o": { w: 8, r: ["00", "00", "00", "00", "00", "00", "3c", "42", "42", "42", "42", "42", "42", "3c", "00", "00"] },
    "-": { w: 8, r: ["00", "00", "00", "00", "00", "00", "00", "00", "00", "3c", "00", "00", "00", "00", "00", "00"] },
    "+": { w: 8, r: ["00", "00", "00", "00", "00", "00", "08", "08", "08", "7f", "08", "08", "08", "00", "00", "00"] },
    "·": { w: 8, r: ["00", "00", "00", "00", "00", "00", "00", "00", "18", "18", "00", "00", "00", "00", "00", "00"] },
    "/": { w: 8, r: ["00", "00", "00", "00", "02", "02", "04", "08", "08", "10", "10", "20", "40", "40", "00", "00"] },
    " ": { w: 5, r: ["00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00", "00"] }
}

function hexToRgb(h) {
    var s = String(h).replace("#", "")
    if (s.length === 8)
        s = s.slice(2)
    var n = parseInt(s, 16)
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

function lerpColor(a, b, t) {
    var k = Math.max(0, Math.min(1, t))
    var c1 = hexToRgb(a)
    var c2 = hexToRgb(b)
    return "rgb(" + Math.round(c1[0] + (c2[0] - c1[0]) * k) + ","
        + Math.round(c1[1] + (c2[1] - c1[1]) * k) + ","
        + Math.round(c1[2] + (c2[2] - c1[2]) * k) + ")"
}

function drawDotGrid(ctx, w, h, step, radius, color) {
    ctx.save()
    ctx.fillStyle = color || "rgba(184,189,202,0.18)"
    var r = radius || 0.85
    var s = step || 12
    for (var y = s * 0.5; y < h; y += s) {
        for (var x = s * 0.5; x < w; x += s) {
            ctx.beginPath()
            ctx.arc(x, y, r, 0, Math.PI * 2)
            ctx.fill()
        }
    }
    ctx.restore()
}

// Machined Emblem #5 with 24 perimeter dial ticks
function drawEmblem24(ctx, sz, online, paused, tint, ang, rip) {
    ctx.save()
    var cx = sz / 2
    var cy = sz / 2
    var r = sz * 0.31

    // 24 perimeter machined ticks
    ctx.save()
    ctx.translate(cx, cy)
    for (var i = 0; i < 24; ++i) {
        var a = (i / 24) * Math.PI * 2
        var major = (i % 6) === 0
        ctx.beginPath()
        ctx.moveTo(Math.cos(a) * (sz * 0.42), Math.sin(a) * (sz * 0.42))
        ctx.lineTo(Math.cos(a) * (sz * (major ? 0.485 : 0.46)), Math.sin(a) * (sz * (major ? 0.485 : 0.46)))
        ctx.strokeStyle = major ? "rgba(236,239,245,0.46)" : "rgba(236,239,245,0.16)"
        ctx.lineWidth = major ? 1.1 : 0.75
        ctx.stroke()
    }
    ctx.restore()

    // Connect/pulse ripple ring
    if (online && rip > 0.01) {
        ctx.beginPath()
        ctx.arc(cx, cy, sz * (0.24 + (1 - rip) * 0.24), 0, Math.PI * 2)
        ctx.strokeStyle = tint
        ctx.globalAlpha = rip * 0.45
        ctx.lineWidth = 1.4
        ctx.stroke()
        ctx.globalAlpha = 1
    }

    // Dual magnetic arcs + fusion core
    ctx.translate(cx, cy)
    ctx.rotate(ang * Math.PI / 180)
    ctx.lineCap = "round"
    ctx.lineWidth = Math.max(1.6, sz * 0.092)

    ctx.beginPath()
    ctx.arc(0, 0, r, -Math.PI * 0.86, -Math.PI * 0.14)
    ctx.strokeStyle = online ? "#ECEFF5" : "#6A7080"
    ctx.stroke()

    ctx.beginPath()
    ctx.arc(0, 0, r, Math.PI * 0.14, Math.PI * 0.86)
    ctx.strokeStyle = online ? tint : "#4C515E"
    ctx.stroke()

    ctx.beginPath()
    ctx.arc(0, 0, Math.max(1.5, sz * 0.072), 0, Math.PI * 2)
    if (online && !paused) {
        ctx.fillStyle = tint
        ctx.fill()
    } else {
        ctx.strokeStyle = online ? tint : "#707685"
        ctx.lineWidth = 1.2
        ctx.stroke()
    }
    ctx.restore()
}

// 34px Rest Orb: outer 270-deg battery arc (opening down) + subtle 24-tick ring + Emblem #5 dual-arcs
function drawOrb270(ctx, sz, online, paused, tint, ang, rip, batt) {
    ctx.save()
    var cx = sz / 2
    var cy = sz / 2
    var arcR = sz * 0.44
    var startA = Math.PI * 0.75
    var sweep = Math.PI * 1.5

    // Outer 270-deg battery arc
    ctx.lineCap = "round"
    ctx.lineWidth = 2.1
    ctx.strokeStyle = "rgba(236,239,245,0.16)"
    ctx.beginPath()
    ctx.arc(cx, cy, arcR, startA, startA + sweep)
    ctx.stroke()
    if (online && batt >= 0) {
        var frac = Math.max(0.02, Math.min(1, batt / 100))
        ctx.strokeStyle = batt <= 20 ? danger : tint
        ctx.beginPath()
        ctx.arc(cx, cy, arcR, startA, startA + sweep * frac)
        ctx.stroke()
    }

    // Subtle inner 24-tick machined ring
    ctx.save()
    ctx.translate(cx, cy)
    for (var i = 0; i < 24; ++i) {
        var a = (i / 24) * Math.PI * 2
        var major = (i % 6) === 0
        ctx.beginPath()
        ctx.moveTo(Math.cos(a) * (sz * 0.31), Math.sin(a) * (sz * 0.31))
        ctx.lineTo(Math.cos(a) * (sz * (major ? 0.355 : 0.34)), Math.sin(a) * (sz * (major ? 0.355 : 0.34)))
        ctx.strokeStyle = major ? "rgba(236,239,245,0.34)" : "rgba(236,239,245,0.12)"
        ctx.lineWidth = major ? 0.9 : 0.6
        ctx.stroke()
    }
    ctx.restore()

    // Inner Emblem #5 dual-arcs
    var r = sz * 0.215
    ctx.save()
    ctx.translate(cx, cy)
    if (online && rip > 0.01) {
        ctx.beginPath()
        ctx.arc(0, 0, sz * (0.20 + (1 - rip) * 0.22), 0, Math.PI * 2)
        ctx.strokeStyle = tint
        ctx.globalAlpha = rip * 0.42
        ctx.lineWidth = 1.2
        ctx.stroke()
        ctx.globalAlpha = 1
    }
    ctx.rotate(ang * Math.PI / 180)
    ctx.lineCap = "round"
    ctx.lineWidth = Math.max(1.7, sz * 0.068)
    ctx.beginPath()
    ctx.arc(0, 0, r, -Math.PI * 0.85, -Math.PI * 0.15)
    ctx.strokeStyle = online ? "#ECEFF5" : "#6A7080"
    ctx.stroke()
    ctx.beginPath()
    ctx.arc(0, 0, r, Math.PI * 0.15, Math.PI * 0.85)
    ctx.strokeStyle = online ? tint : "#4C515E"
    ctx.stroke()
    ctx.beginPath()
    ctx.arc(0, 0, Math.max(1.6, sz * 0.056), 0, Math.PI * 2)
    if (online && !paused) {
        ctx.fillStyle = tint
        ctx.fill()
    } else {
        ctx.strokeStyle = online ? tint : "#707685"
        ctx.lineWidth = 1.1
        ctx.stroke()
    }
    ctx.restore()
    ctx.restore()
}

function measureLed5x7(str, px) {
    var s = String(str || "").toUpperCase()
    var p = px || 1.6
    var x = 0
    for (var i = 0; i < s.length; ++i) {
        var g = F5[s[i]] || F5["-"]
        x += g[0].length + 1
    }
    return { w: Math.max(1, (x - 1) * p), h: 7 * p }
}

function drawLed5x7(ctx, str, ox, oy, px, fgColor, bgColor) {
    var s = String(str || "").toUpperCase()
    var p = px || 1.6
    var fg = fgColor || text
    var bgDot = bgColor || "rgba(53,58,71,0.38)"
    var x = 0
    var rLit = p * 0.43
    var rDim = p * 0.22
    ctx.save()
    for (var i = 0; i < s.length; ++i) {
        var g = F5[s[i]] || F5["-"]
        var cols = g[0].length
        for (var r = 0; r < 7; ++r) {
            var row = g[r]
            for (var c = 0; c < cols; ++c) {
                var cx = ox + (x + c) * p + p * 0.5
                var cy = oy + r * p + p * 0.5
                ctx.beginPath()
                if (row[c] === "1") {
                    ctx.fillStyle = fg
                    ctx.arc(cx, cy, rLit, 0, Math.PI * 2)
                } else {
                    ctx.fillStyle = bgDot
                    ctx.arc(cx, cy, rDim, 0, Math.PI * 2)
                }
                ctx.fill()
            }
        }
        x += cols + 1
    }
    ctx.restore()
    return { w: Math.max(1, (x - 1) * p), h: 7 * p }
}

function measureLed16(str, px) {
    var s = String(str || "")
    var p = px || 1.04
    var x = 0
    for (var i = 0; i < s.length; ++i) {
        var ch = s[i]
        var g = U16[ch]
        var w = g ? g.w : ((F5[ch.toUpperCase()] || F5["-"])[0].length + 2)
        var nextCh = s[i + 1]
        var nextG = nextCh ? U16[nextCh] : null
        var nextW = nextG ? nextG.w : 8
        var gap = (ch === " " || nextCh === " " || i === s.length - 1) ? 0 : (w >= 16 && nextW >= 16 ? 2 : 1)
        x += w + gap
    }
    return { w: Math.max(1, x * p), h: 16 * p }
}

function drawLed16(ctx, str, ox, oy, px, fgColor, showBgDots) {
    var s = String(str || "")
    var p = px || 1.04
    var fg = fgColor || text
    var x = 0
    var rLit = p * 0.52
    var rDim = p * 0.18
    ctx.save()
    for (var i = 0; i < s.length; ++i) {
        var ch = s[i]
        var g = U16[ch]
        var w
        if (g) {
            w = g.w
            for (var r = 0; r < 16; ++r) {
                var bits = parseInt(g.r[r] || "0", 16)
                var rr = w <= 8 ? Math.max(0, r - 1) : r
                for (var c = 0; c < w; ++c) {
                    var on = (bits >> (w - 1 - c)) & 1
                    var cx = ox + (x + c) * p + p * 0.5
                    var cy = oy + rr * p + p * 0.5
                    if (on) {
                        ctx.fillStyle = fg
                        ctx.beginPath()
                        ctx.arc(cx, cy, rLit, 0, Math.PI * 2)
                        ctx.fill()
                    } else if (showBgDots && ch !== " " && ((r + c) % 2 === 0)) {
                        ctx.fillStyle = "rgba(53,58,71,0.22)"
                        ctx.beginPath()
                        ctx.arc(cx, cy, rDim, 0, Math.PI * 2)
                        ctx.fill()
                    }
                }
            }
        } else {
            var fg5 = F5[ch.toUpperCase()] || F5["-"]
            var cols = fg5[0].length
            w = cols + 2
            for (var r5 = 0; r5 < 7; ++r5) {
                for (var c5 = 0; c5 < cols; ++c5) {
                    if (fg5[r5][c5] === "1") {
                        ctx.fillStyle = fg
                        ctx.beginPath()
                        ctx.arc(ox + (x + c5 + 1) * p + p * 0.5, oy + (r5 * 1.6 + 3.2) * p, p * 0.62, 0, Math.PI * 2)
                        ctx.fill()
                    }
                }
            }
        }
        var nextCh = s[i + 1]
        var nextG = nextCh ? U16[nextCh] : null
        var nextW = nextG ? nextG.w : 8
        var gap = (ch === " " || nextCh === " " || i === s.length - 1) ? 0 : (w >= 16 && nextW >= 16 ? 2 : 1)
        x += w + gap
    }
    ctx.restore()
    return { w: Math.max(1, x * p), h: 16 * p }
}

// Mathematically symmetric rounded-corner annular wedge path
function drawRoundedWedge(ctx, cx, cy, rIn, rOut, a0, a1, cr) {
    var daIn = Math.min((a1 - a0) * 0.35, Math.asin(Math.min(0.45, cr / rIn)))
    var daOut = Math.min((a1 - a0) * 0.35, Math.asin(Math.min(0.45, cr / rOut)))
    var x1 = cx + (rIn + cr) * Math.cos(a0), y1 = cy + (rIn + cr) * Math.sin(a0)
    var x2 = cx + (rOut - cr) * Math.cos(a0), y2 = cy + (rOut - cr) * Math.sin(a0)
    var cx2 = cx + rOut * Math.cos(a0), cy2 = cy + rOut * Math.sin(a0)
    var x3 = cx + rOut * Math.cos(a0 + daOut), y3 = cy + rOut * Math.sin(a0 + daOut)
    var cx4 = cx + rOut * Math.cos(a1), cy4 = cy + rOut * Math.sin(a1)
    var x4 = cx + (rOut - cr) * Math.cos(a1), y4 = cy + (rOut - cr) * Math.sin(a1)
    var x5 = cx + (rIn + cr) * Math.cos(a1), y5 = cy + (rIn + cr) * Math.sin(a1)
    var cx6 = cx + rIn * Math.cos(a1), cy6 = cy + rIn * Math.sin(a1)
    var x6 = cx + rIn * Math.cos(a1 - daIn), y6 = cy + rIn * Math.sin(a1 - daIn)
    var cx7 = cx + rIn * Math.cos(a0), cy7 = cy + rIn * Math.sin(a0)

    ctx.beginPath()
    ctx.moveTo(x1, y1)
    ctx.lineTo(x2, y2)
    ctx.quadraticCurveTo(cx2, cy2, x3, y3)
    ctx.arc(cx, cy, rOut, a0 + daOut, a1 - daOut, false)
    ctx.quadraticCurveTo(cx4, cy4, x4, y4)
    ctx.lineTo(x5, y5)
    ctx.quadraticCurveTo(cx6, cy6, x6, y6)
    ctx.arc(cx, cy, rIn, a1 - daIn, a0 + daIn, true)
    ctx.quadraticCurveTo(cx7, cy7, x1, y1)
    ctx.closePath()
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
function shortcut(label, keyCode, modifiers) {
    return { label: label, value: { Key: { key: keyCode, modifiers: modifiers } } }
}
var shortcuts = keys.slice(1).map(function (choice) {
    return choice.value.Mouse ? choice : shortcut(choice.label, choice.value.Key, 0)
}).concat([
    shortcut("Alt+Tab", codes.Tab, 4), shortcut("Alt+F4", codes.F4, 4),
    shortcut("Ctrl+C", 46, 1), shortcut("Ctrl+V", 47, 1), shortcut("Ctrl+Z", 44, 1),
    shortcut("Ctrl+Shift+Esc", codes.Esc, 3), shortcut("Super+D", codes.D, 8)
])
var hybrid = [{ label: "无快捷键", value: null }].concat(shortcuts)
var sources = buttons.map(function (lbl, bit) { return { label: lbl, value: bit } }).filter(function (s) { return s.label })
var actions = targets.slice(2).map(function (t) { return { label: t.label, value: { Button: t.value } } })
    .concat(shortcuts.map(function (t) { return { label: t.label, value: { Key: t.value } } }))
var swipes = [{ label: "不输出", value: "None" }].concat(actions)
