pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root
    required property var service
    property bool mirrorTouch: false
    property bool showAccel: true
    readonly property real leftDeadzone: (service.editingProfile?.left_stick?.deadzone ?? 0.08) * 100
    readonly property real rightDeadzone: (service.editingProfile?.right_stick?.deadzone ?? 0.08) * 100
    readonly property var sample: service.telemetry
    readonly property var stats: service.debugStats
    readonly property var polling: service.snapshot?.polling
    readonly property var pollInfo: service.snapshot?.poll_info ?? service.pollInfo
    readonly property bool usb1000Active: (pollInfo?.module_jspoll === 1) || (pollInfo?.["usbhid.jspoll"] === 1)
    spacing: 6

    component Readout: Text {
        color: "#CBD5E1"
        font.pixelSize: 12 + root.service.fontDelta
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    component Stick: Rectangle {
        id: stick
        required property real axisX
        required property real axisY
        required property color tint
        required property real deadzone
        width: 92
        height: 92
        radius: 46
        color: "#25272F"
        border.color: "#3F4350"
        Rectangle {
            anchors.centerIn: parent
            width: 84 * stick.deadzone / 100
            height: width
            radius: width / 2
            color: Qt.alpha(stick.tint, 0.15)
            border.color: stick.tint
        }
        Rectangle {
            width: 8
            height: 8
            radius: 4
            x: 42 + (stick.axisX - 128) * 42 / 128
            y: 42 + (stick.axisY - 128) * 42 / 128
            color: stick.tint
            visible: root.sample !== null
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Stick {
            deadzone: root.leftDeadzone
            axisX: root.sample?.lx ?? 128
            axisY: root.sample?.ly ?? 128
            tint: "#60A5FA"
        }
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 94
            color: "#25272F"
            radius: 10
            border.color: "#3F4350"
            Readout {
                anchors.centerIn: parent
                text: root.sample ? "触控板" : "等待遥测…"
            }
            Canvas {
                anchors.fill: parent
                readonly property var points: root.sample?.touch
                readonly property bool mirror: root.mirrorTouch
                onPointsChanged: requestPaint()
                onMirrorChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    if (!points)
                        return
                    for (let i = 0; i < points.length; ++i) {
                        const point = points[i]
                        if (point.active) {
                            const x = point.x / 1919
                            ctx.fillStyle = i === 0 ? "#60A5FA" : "#C084FC"
                            ctx.beginPath()
                            ctx.arc(6 + (mirror ? 1 - x : x) * (width - 12),
                                    6 + point.y / 1079 * (height - 12), 6, 0, Math.PI * 2)
                            ctx.fill()
                        }
                    }
                }
            }
        }
        Stick {
            deadzone: root.rightDeadzone
            axisX: root.sample?.rx ?? 128
            axisY: root.sample?.ry ?? 128
            tint: "#C084FC"
        }
    }

    RowLayout {
        Readout { text: "L " + Math.round(root.leftDeadzone) + "%" }
        Pill {
            Layout.fillWidth: true
            horizontalPadding: 4
            accent: root.service.accentColor
            text: "触控板镜像"
            active: root.mirrorTouch
            onClicked: root.mirrorTouch = !root.mirrorTouch
        }
        Pill {
            Layout.fillWidth: true
            horizontalPadding: 4
            accent: root.service.accentColor
            text: "显示加速度"
            active: root.showAccel
            onClicked: root.showAccel = !root.showAccel
        }
        Readout { text: "R " + Math.round(root.rightDeadzone) + "%" }
    }

    RowLayout {
        Repeater {
            model: ["l2", "r2"]
            delegate: RowLayout {
                id: trigger
                required property string modelData
                readonly property int level: root.sample?.[modelData] ?? 0
                Readout { text: trigger.modelData.toUpperCase() }
                Rectangle {
                    Layout.fillWidth: true
                    height: 6
                    radius: 3
                    color: "#393D47"
                    Rectangle {
                        width: parent.width * trigger.level / 255
                        height: 6
                        radius: 3
                        color: root.service.accentColor
                    }
                }
                Readout { Layout.preferredWidth: 28; text: root.sample ? trigger.level : "—" }
            }
        }
    }

    Readout {
        Layout.fillWidth: true
        text: "Gyro   " + (root.sample?.gyro?.join("   ") ?? "—")
    }
    Readout {
        Layout.fillWidth: true
        visible: root.showAccel
        text: "Accel   " + (root.sample?.accel?.join("   ") ?? "—")
    }

    Canvas {
        Layout.fillWidth: true
        Layout.preferredHeight: 44
        readonly property var bins: root.sample?.polling_histogram
        readonly property color tint: root.service.accentColor
        onTintChanged: requestPaint()
        onBinsChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            if (!bins?.length)
                return
            const max = bins.reduce((a, b) => Math.max(a, b), 1)
            const step = width / bins.length
            ctx.fillStyle = tint
            for (let i = 0; i < bins.length; ++i) {
                const h = height * bins[i] / max
                ctx.fillRect(i * step, height - h, Math.max(1, step - 2), h)
            }
        }
    }
    // Inclusive upper bounds from dualfusion_core::telemetry::BUCKETS.
    Row {
        id: labels
        Layout.fillWidth: true
        visible: root.sample?.polling_histogram?.length === 10
        Repeater {
            model: ["250", "500", "1000", "1500", "2000", "3000", "4000", "8000", "16000", ">16k"]
            delegate: Readout {
                required property string modelData
                width: labels.width / 10
                font.pixelSize: 10
                horizontalAlignment: Text.AlignHCenter
                text: modelData
            }
        }
    }
    Readout {
        Layout.fillWidth: true
        color: root.usb1000Active ? "#7DD3FC" : "#FDBA74"
        text: "USB 1000Hz ⚡   " + (root.pollInfo?.simulated ? "模拟数据 · 非实测 USB 速率"
              : root.usb1000Active ? "内核 usbhid.jspoll=1 已生效" : "未激活 usbhid.jspoll=1")
    }
    Readout {
        Layout.fillWidth: true
        visible: !!root.pollInfo?.guidance
        wrapMode: Text.Wrap
        text: "轮询详情   " + (root.pollInfo?.guidance ?? "")
    }
    Readout {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: root.polling ? "间隔 (μs)   p50  " + root.polling.p50_us + "    p95  " + root.polling.p95_us
                             + "    p99  " + root.polling.p99_us + "    max  " + root.polling.max_us : "间隔 (μs)  —"
    }
    Readout {
        Layout.fillWidth: true
        text: "BT    0x31  " + (root.stats?.packets_31 ?? "—") + "    0x32  " + (root.stats?.packets_32 ?? "—")
              + "    0x36  " + (root.stats?.packets_36 ?? "—") + "    0xD4  " + (root.stats?.mic_packets ?? "—")
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: !!root.stats
        Readout { text: "蓝牙全功能实时电平"; color: root.service.accentColor }
        Repeater {
            model: [["触觉", "haptic_peak_pct"], ["音频", "audio_peak_pct"], ["麦克风", "mic_peak_pct"]]
            delegate: RowLayout {
                id: peak
                required property var modelData
                readonly property real level: root.stats?.[modelData[1]] ?? 0
                Layout.fillWidth: true
                Readout { Layout.preferredWidth: 50; text: peak.modelData[0] }
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 6
                    radius: 3
                    color: "#393D47"
                    Rectangle {
                        width: parent.width * Math.min(1, Math.max(0, peak.level / 100))
                        height: parent.height
                        radius: 3
                        color: peak.level > 95 ? "#FBBF24" : root.service.accentColor
                    }
                }
                Readout {
                    Layout.preferredWidth: 48
                    horizontalAlignment: Text.AlignRight
                    text: Math.round(peak.level) + "%"
                }
            }
        }
        Readout {
            Layout.fillWidth: true
            text: "Opus 版本  " + (root.stats?.opus_version ?? "—") + "   ·   写入错误  " + (root.stats?.write_errors ?? "—")
            color: root.stats?.write_errors ? "#FBBF24" : "#CBD5E1"
            wrapMode: Text.Wrap
        }
    }
    RowLayout {
        Layout.fillWidth: true
        enabled: root.service.present
        Repeater {
            model: [["左", "haptics_left"], ["右", "haptics_right"], ["双侧", "haptics_both"],
                    ["扬声器", "speaker"], ["扳机脉冲", "triggers"]]
            delegate: Pill {
                required property var modelData
                Layout.fillWidth: true
                horizontalPadding: 5
                accent: root.service.accentColor
                text: modelData[0]
                hint: modelData[1] === "speaker" ? "测试 · 扬声器提示音" : "测试 · " + modelData[0]
                onClicked: root.service.test(modelData[1])
            }
        }
    }
}
