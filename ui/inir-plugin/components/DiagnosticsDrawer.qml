pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root
    required property var service
    required property real deadzone
    required property bool mirrorTouch
    required property bool showAccel
    readonly property var sample: service.telemetry
    readonly property var stats: service.debugStats
    readonly property var polling: service.snapshot?.polling
    readonly property var pollInfo: service.snapshot?.poll_info
    readonly property bool usb1000Active: (pollInfo?.module_jspoll === 1) || (pollInfo?.["usbhid.jspoll"] === 1)
    spacing: 8

    component Readout: Text {
        color: "#CBD5E1"
        font.pixelSize: 12
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    component Stick: Rectangle {
        id: stick
        required property real axisX
        required property real axisY
        required property color tint
        width: 92
        height: 92
        radius: 46
        color: "#0E192A"
        border.color: "#51617C"
        Rectangle {
            anchors.centerIn: parent
            width: 84 * root.deadzone / 100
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
            axisX: root.sample?.lx ?? 128
            axisY: root.sample?.ly ?? 128
            tint: "#60A5FA"
        }
        Rectangle {
            Layout.alignment: Qt.AlignHCenter
            width: 166
            height: 94
            color: "#0E192A"
            radius: 10
            border.color: "#51617C"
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
            axisX: root.sample?.rx ?? 128
            axisY: root.sample?.ry ?? 128
            tint: "#C084FC"
        }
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
                    color: "#304059"
                    Rectangle {
                        width: parent.width * trigger.level / 255
                        height: 6
                        radius: 3
                        color: "#7DD3FC"
                    }
                }
                Readout { Layout.preferredWidth: 28; text: root.sample ? trigger.level : "—" }
            }
        }
    }

    Readout {
        Layout.fillWidth: true
        text: "Gyro   " + (root.sample?.gyro?.join("   ") ?? "—")
              + (root.showAccel ? "      Accel   " + (root.sample?.accel?.join("   ") ?? "—") : "")
    }

    Canvas {
        Layout.fillWidth: true
        Layout.preferredHeight: 44
        readonly property var bins: root.sample?.polling_histogram
        onBinsChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            if (!bins?.length)
                return
            const max = bins.reduce((a, b) => Math.max(a, b), 1)
            const step = width / bins.length
            ctx.fillStyle = "#7DD3FC"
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
        text: "USB 1000Hz ⚡   "
              + (root.usb1000Active ? "内核 usbhid.jspoll=1 已生效（免驱动自动超频）"
                                    : "未激活 usbhid.jspoll=1（NixOS 开启后重启生效）")
    }
    Readout {
        Layout.fillWidth: true
        visible: !!root.pollInfo?.guidance
        text: "轮询详情   " + (root.pollInfo?.guidance ?? "")
    }
    Readout {
        text: root.polling ? "间隔 (μs)   p50  " + root.polling.p50_us + "    p95  " + root.polling.p95_us
                             + "    p99  " + root.polling.p99_us + "    max  " + root.polling.max_us : "间隔 (μs)  —"
    }
    Readout {
        Layout.fillWidth: true
        text: "BT    0x31  " + (root.stats?.packets_31 ?? "—") + "    0x32  " + (root.stats?.packets_32 ?? "—")
              + "    0x36  " + (root.stats?.packets_36 ?? "—") + "    0xD4  " + (root.stats?.mic_packets ?? "—")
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
                text: modelData[0]
                hint: modelData[1] === "speaker" ? "测试 · 扬声器提示音" : "测试 · " + modelData[0]
                onClicked: root.service.test(modelData[1])
            }
        }
    }
}
