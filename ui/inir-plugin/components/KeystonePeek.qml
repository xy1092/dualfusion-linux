pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import "Modes.js" as Modes

// The same controls form a horizontal peek, a side blade or the hub's live rail.
GridLayout {
    id: root
    required property var service
    required property bool portrait
    property bool rail: false
    readonly property var snapshot: service.snapshot
    readonly property bool dragging: rumble.dragging || speaker.dragging
    signal navigate(string page)
    columns: portrait ? 1 : 3
    columnSpacing: 8
    rowSpacing: portrait ? 10 : 8

    component Chip: Pill {
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        horizontalPadding: 5
        accent: root.service.accentColor
    }

    Item {
        Layout.row: 0
        Layout.column: root.portrait ? 0 : 1
        Layout.fillWidth: true
        Layout.preferredHeight: root.rail ? 164 : 134
        DualOrb {
            anchors.centerIn: parent
            width: parent.width / scale
            scale: root.rail ? 1 : 0.82
            service: root.service
            showArc: false
            onInspect: root.navigate("diagnostics")
        }
    }

    GridLayout {
        Layout.row: root.portrait ? 1 : 0
        Layout.column: 0
        Layout.preferredWidth: 126
        Layout.fillWidth: root.portrait
        columns: root.portrait ? 2 : 1
        uniformCellWidths: true
        Chip {
            text: root.service.profileLabel + "  ▾"
            onClicked: root.navigate("profiles")
        }
        Chip {
            visible: root.rail
            enabled: root.service.online
            text: root.service.t("测试震动", "Test rumble")
            onClicked: root.service.test("haptics_both")
        }
        Chip {
            visible: !root.rail
            readonly property var pollInfo: root.service.pollInfo
            readonly property bool canToggle: !!(pollInfo?.can_toggle || pollInfo?.simulated)
            readonly property bool overclocked: pollInfo?.active_module_jspoll === 1
            readonly property int hz: root.snapshot?.polling.hz ?? pollInfo?.measured_hz ?? 0
            enabled: root.service.online && !root.service.pollingBusy
            active: canToggle && overclocked
            text: root.service.pollingBusy ? root.service.t("切换中…", "Switching…")
                : canToggle
                  ? (overclocked ? root.service.t("⚡ 1000Hz 已开", "⚡ 1000Hz On")
                                 : root.service.t("⚡ 超频 1000Hz", "⚡ OC 1000Hz"))
                : Modes.transport(root.snapshot?.transport) + " · " + (hz ? hz + " Hz" : "—")
            hint: (canToggle
                ? root.service.t("一键切换手柄 USB 1000Hz 超频", "Toggle USB 1000Hz controller overclock")
                : root.service.t("点击查看轮询诊断", "Open polling diagnostics"))
                + (hz > 0 ? "\n" + Modes.transport(root.snapshot?.transport) + " · " + hz + " Hz" : "")
            onClicked: {
                if (canToggle)
                    root.service.setUsbPolling(!overclocked)
                else
                    root.navigate("diagnostics")
            }
        }
    }

    component JewelRow: RowLayout {
        id: jewels
        required property var modes
        Layout.fillWidth: true
        uniformCellSizes: true
        enabled: root.service.online
        Repeater {
            model: jewels.modes
            delegate: Chip {
                id: jewel
                required property var modelData
                text: Modes.label(modelData, root.service.english)
                accent: modelData.color
                active: root.snapshot?.effective_mode === modelData.key
                onClicked: root.service.mode(modelData.key)
                contentItem: Item {
                    Row {
                        anchors.centerIn: parent
                        spacing: 5
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 17; height: 17; radius: 9
                            color: jewel.modelData.key === "direct" ? "#252A31" : jewel.accent
                            border.color: jewel.accent
                            border.width: 1
                            Text {
                                anchors.centerIn: parent
                                text: jewel.modelData.key === "direct" ? "•" : jewel.modelData.glyph
                                color: jewel.modelData.key === "direct" ? jewel.accent : "white"
                                font.pixelSize: 11
                                font.bold: true
                            }
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: jewel.text
                            color: jewel.active ? jewel.accent : "#E5E7EB"
                            font.pixelSize: 12
                            font.bold: jewel.active
                        }
                    }
                }
            }
        }
    }

    ColumnLayout {
        Layout.row: root.portrait ? 2 : 1
        Layout.column: 0
        Layout.columnSpan: root.columns
        Layout.fillWidth: true
        JewelRow { modes: root.portrait ? Modes.all.slice(0, 3) : Modes.all }
        JewelRow { visible: root.portrait; modes: Modes.all.slice(3) }
    }

    GridLayout {
        Layout.row: root.portrait ? 3 : 2
        Layout.column: 0
        Layout.columnSpan: root.columns
        Layout.fillWidth: true
        columns: root.portrait ? 1 : 2
        uniformCellWidths: true
        columnSpacing: 12
        enabled: root.service.online
        RowLayout {
            Layout.fillWidth: true
            Level {
                id: rumble
                Layout.fillWidth: true
                compact: true
                label: root.service.t("震动强度", "Rumble")
                current: root.service.rumble
                accent: root.service.accentColor
                onCommit: amount => root.service.send("set_rumble", { percent: amount })
            }
            Chip {
                Layout.fillWidth: false
                implicitWidth: 34
                property int previous: 100
                active: root.service.rumble === 0
                text: active ? "Ⅱ" : "∿"
                hint: root.service.t("静音 / 恢复震动", "Mute / restore rumble")
                onClicked: {
                    if (!active)
                        previous = root.service.rumble
                    root.service.send("set_rumble", { percent: active ? previous : 0 })
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Level {
                id: speaker
                Layout.fillWidth: true
                compact: true
                label: root.service.t("扬声器", "Speaker")
                current: root.service.mirroredSpeaker >= 0 ? root.service.mirroredSpeaker : root.service.speaker
                autoText: root.service.t("跟随", "Auto")
                accent: root.service.accentColor
                onCommit: amount => root.service.send("set_speaker_volume", { percent: amount })
            }
            Chip {
                Layout.fillWidth: false
                implicitWidth: 40
                property int previous: 50
                active: root.service.speaker < 0
                text: root.service.t("自动", "Auto")
                hint: root.service.t("跟随系统音量", "Follow system volume")
                onClicked: {
                    if (!active)
                        previous = root.service.speaker
                    root.service.patchProfile({ speaker_volume: active ? previous : -1 }, root.snapshot.active_profile_id)
                }
            }
        }
    }

    RowLayout {
        Layout.row: root.portrait ? 4 : 3
        Layout.column: 0
        Layout.columnSpan: root.columns
        Layout.fillWidth: true
        uniformCellSizes: true
        enabled: root.service.online
        Chip {
            active: root.snapshot?.edge_persona ?? false
            text: "Edge · 0DF2"
            onClicked: root.service.patchProfile({ edge_persona: !active }, root.snapshot.active_profile_id)
        }
        Chip {
            active: root.snapshot?.audio_to_haptics.enabled ?? false
            text: root.service.t("A2H 触觉", "A2H haptics")
            onClicked: root.service.audio({ enabled: !active })
        }
    }

    GridLayout {
        Layout.row: root.portrait ? 5 : 0
        Layout.column: root.portrait ? 0 : 2
        Layout.preferredWidth: 126
        Layout.fillWidth: root.portrait
        columns: root.portrait ? 2 : 1
        uniformCellWidths: true
        Chip {
            enabled: root.service.online
            active: root.snapshot?.hide_physical ?? false
            text: !active ? root.service.t("隐藏物理", "Hide physical")
                : !root.service.present || root.snapshot.effective_mode === "direct"
                  ? root.service.t("隐藏待命", "Standby")
                : root.snapshot.isolation_degraded ? root.service.t("部分隐藏", "Partial (evdev)")
                : root.service.t("已隐藏物理", "Hidden")
            onClicked: root.service.send("set_hide_physical", { enabled: !active })
        }
        Chip {
            visible: !root.rail
            solid: true
            active: true
            text: root.service.t("展开大舱 ↘", "Open hub ↘")
            onClicked: root.navigate("")
        }
        Chip {
            visible: root.rail
            enabled: root.service.online
            active: root.snapshot?.muted ?? false
            text: active ? root.service.t("已静音", "Mic muted") : root.service.t("麦克风", "Mic on")
            onClicked: root.service.send("set_mic_mute", {
                muted: !active, target: root.snapshot.mute_target
            })
        }
    }

    UsbPolling {
        Layout.row: 6
        Layout.column: 0
        visible: root.rail
        service: root.service
        compact: true
        onInspect: root.navigate("diagnostics")
    }
}
