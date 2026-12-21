pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    readonly property var dataState: service.snapshot
    readonly property var audio: dataState?.audio_to_haptics
    property int tab: 0
    // Display preferences only: ProfileDto v1 has no stick/touch/gyro fields.
    property real deadzone: 15
    property bool mirrorTouch: false
    property bool showAccel: true
    signal inspect()
    spacing: 12

    component Caption: Text {
        Layout.fillWidth: true
        color: "#9CA3AF"
        font.pixelSize: 12
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    RowLayout {
        spacing: 4
        Repeater {
            model: ["通用", "摇杆与扳机", "触控与陀螺仪", "音频与蓝牙", "配置"]
            delegate: Pill {
                required property int index
                required property string modelData
                Layout.fillWidth: true
                horizontalPadding: 6
                text: modelData
                active: root.tab === index
                onClicked: root.tab = index
            }
        }
    }
    StackLayout {
        currentIndex: root.tab
        ColumnLayout {
            spacing: 10
            Caption { text: "同步静音按键与橙色指示灯" }
            RowLayout {
                enabled: root.service.online
                Repeater {
                    model: [["手柄麦克风", "controller"], ["系统默认麦克风", "default_system_mic"]]
                    delegate: Pill {
                        required property var modelData
                        active: root.dataState?.mute_target === modelData[1]
                        text: modelData[0]
                        onClicked: root.service.send("set_mic_mute", { muted: root.dataState.muted, target: modelData[1] })
                    }
                }
            }
            Caption { text: "长按静音键打开轮盘 · 右摇杆选择，松开确认" }
            Pill {
                text: root.service.radial ? "关闭轮盘" : "打开轮盘"
                enabled: root.service.online
                onClicked: root.service.send("radial_action", { action: root.service.radial ? "close" : "open" })
            }
        }
        ColumnLayout {
            Level {
                Layout.fillWidth: true
                label: "诊断死区圈"
                current: root.deadzone
                maximum: 50
                onCommit: amount => root.deadzone = amount
            }
            Caption { text: "配置扳机预设 · 同时应用至 L2 / R2" }
            RowLayout {
                enabled: root.service.online
                Repeater {
                    model: [{ name: "关闭", effect: { mode: "off" } },
                            { name: "阻力", effect: { mode: "feedback", position: 3, strength: 6 } },
                            { name: "武器", effect: { mode: "weapon", position: 2, end_position: 6, strength: 4 } }]
                    delegate: Pill {
                        required property var modelData
                        text: modelData.name
                        onClicked: root.service.send("set_triggers", {
                            scope: "profile", sync: true, left: modelData.effect, right: modelData.effect
                        })
                    }
                }
            }
        }
        ColumnLayout {
            Caption { text: "仅调整本次诊断视图，不改变游戏输入" }
            RowLayout {
                Pill {
                    active: root.mirrorTouch
                    text: "触控板水平镜像"
                    onClicked: root.mirrorTouch = !root.mirrorTouch
                }
                Pill {
                    active: root.showAccel
                    text: "显示加速度"
                    onClicked: root.showAccel = !root.showAccel
                }
            }
            Pill { text: "查看双指触控与陀螺仪"; onClicked: root.inspect() }
        }
        ColumnLayout {
            enabled: root.service.online
            spacing: 8
            Level {
                Layout.fillWidth: true
                label: "扬声器"
                current: root.service.speaker
                onCommit: amount => root.service.send("set_speaker_volume", { percent: amount })
            }
            Level {
                Layout.fillWidth: true
                label: "触觉阈值"
                maximum: 1
                step: 0.01
                unit: ""
                current: root.audio?.threshold ?? 0
                onCommit: amount => root.service.audio({ threshold: amount })
            }
            Caption { text: "蓝牙音频输出路由（0x36 Opus 扬声器 / 耳机）" }
            RowLayout {
                Repeater {
                    model: [["手柄扬声器", false], ["3.5mm 耳机", true]]
                    delegate: Pill {
                        required property var modelData
                        Layout.fillWidth: true
                        active: root.service.headset === modelData[1]
                        text: modelData[0]
                        onClicked: root.service.setAudioRoute(modelData[1])
                    }
                }
            }
            Caption { text: "蓝牙独立默认模式（建议虚拟 DS5 享 4ch 满血触觉）" }
            RowLayout {
                spacing: 4
                Repeater {
                    model: Modes.all
                    delegate: Pill {
                        required property var modelData
                        Layout.fillWidth: true
                        horizontalPadding: 4
                        accent: modelData.color
                        active: root.dataState?.bt_mode === modelData.key
                        text: modelData.glyph + " " + modelData.name
                        onClicked: root.service.modeFor(modelData.key, "bluetooth")
                    }
                }
            }
        }
        ColumnLayout {
            Caption { text: "当前配置   " + (root.dataState?.active_profile_id ?? "—") }
            Caption { text: "编辑配置   " + (root.dataState?.editing_profile_id ?? "—") }
            Caption {
                text: "USB   " + Modes.find(root.dataState?.wired_mode).name
                      + "      BT   " + Modes.find(root.dataState?.bt_mode).name
            }
            Pill {
                text: "保存当前前台应用配置"
                enabled: !!root.dataState?.foreground
                onClicked: root.service.saveForeground()
            }
        }
    }
}
