pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.Basic
import "Modes.js" as Modes

ColumnLayout {
    id: root
    required property var service
    readonly property var profile: service.editingProfile
    readonly property string editingId: profile?.id ?? ""
    readonly property var foreground: service.snapshot?.foreground
    readonly property string source: ({ niri: "Niri", steam: "Steam", process: "进程" })[foreground?.source] ?? "前台"
    property string confirmAction: ""
    spacing: 8
    enabled: service.online
    onEditingIdChanged: {
        entry.clear()
        rename.clear()
        confirmAction = ""
    }
    onVisibleChanged: if (!visible) confirmAction = ""

    function confirm(action: string): bool {
        if (confirmAction === action) {
            confirmAction = ""
            return true
        }
        confirmAction = action
        expiry.restart()
        return false
    }
    Timer { id: expiry; interval: 3500; onTriggered: root.confirmAction = "" }

    function addBinding(field: string): void {
        const input = entry.text.trim()
        if (!input || !profile || profile.is_global)
            return
        const steam = field === "steam_app_ids"
        if (steam && (!/^[0-9]+$/.test(input) || Number(input) < 1 || Number(input) > 4294967295)) {
            service.notify("请输入有效的 Steam AppID")
            return
        }
        const value = steam ? Number(input) : input
        const list = profile[field]
        if (list.includes(value)) {
            service.notify("此绑定已存在")
            return
        }
        service.patchProfile({ [field]: list.concat(value) }, editingId)
        entry.clear()
    }

    function removeBinding(field: string, value: var): void {
        service.patchProfile({ [field]: profile[field].filter(v => v !== value) }, editingId)
    }

    component Chip: Pill {
        Layout.fillWidth: true
        horizontalPadding: 6
        implicitHeight: 29
        accent: root.service.accentColor
    }
    component Caption: Text {
        Layout.fillWidth: true
        color: "#AFB5C4"
        font.pixelSize: 12 + root.service.fontDelta
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    component Input: TextField {
        id: inputField
        Layout.fillWidth: true
        implicitHeight: 32
        placeholderTextColor: "#9098A8"
        color: "#F1F5F9"
        selectionColor: root.service.accentColor
        selectedTextColor: "#17191F"
        font.pixelSize: 13 + root.service.fontDelta
        leftPadding: 10
        maximumLength: 255
        background: Rectangle {
            radius: 9
            color: "#252831"
            border.width: 1
            border.color: inputField.activeFocus ? root.service.accentColor : "#343843"
        }
    }

    function renameProfile(): void {
        const name = rename.text.trim()
        if (name && profile) {
            service.patchProfile({ name: name }, profile.id)
            rename.clear()
        }
    }

    RowLayout {
        Chip {
            text: "自动按游戏切换"
            active: root.service.appSettings.auto_switch
            onClicked: root.service.setAppSettings({ auto_switch: !active })
        }
        Chip {
            text: "保存当前前台为方案"
            enabled: !!root.foreground
            onClicked: root.service.saveForeground()
        }
    }
    Caption {
        text: root.foreground ? [root.source, root.foreground.app_id, root.foreground.title].filter(Boolean).join(" · ")
                              : "当前未检测到前台应用"
        maximumLineCount: 2
        wrapMode: Text.WrapAnywhere
    }

    Caption {
        text: "生效 · " + (root.service.snapshot?.active_profile_id ?? "—")
        color: "#34D399"
    }
    Caption {
        text: "编辑 · " + (root.service.snapshot?.editing_profile_id ?? root.editingId)
        color: root.service.accentColor
    }
    RowLayout {
        enabled: !!root.profile
        Input {
            id: rename
            placeholderText: root.profile?.name ?? "方案名称"
            onAccepted: root.renameProfile()
        }
        Chip {
            Layout.fillWidth: false
            text: "方案重命名"
            enabled: !!rename.text.trim()
            onClicked: root.renameProfile()
        }
    }
    RowLayout {
        enabled: !!root.profile
        Chip {
            text: "导出配置 JSON"
            onClicked: root.service.control("profile_export", { profile_id: root.editingId })
        }
        Chip {
            text: active ? "确认覆盖参数 · 保留绑定" : "从剪贴板导入 JSON"
            active: root.confirmAction === "import"
            onClicked: if (root.confirm("import")) root.service.importProfile(root.editingId)
        }
    }
    Repeater {
        model: root.service.profiles
        delegate: Rectangle {
            id: card
            required property var modelData
            readonly property bool editing: modelData.id === root.editingId
            readonly property bool live: modelData.id === root.service.snapshot?.active_profile_id
            readonly property int count: modelData.niri_app_ids.length + modelData.steam_app_ids.length
                                         + modelData.process_names.length
            Layout.fillWidth: true
            implicitHeight: 60
            radius: 11
            color: selectArea.containsMouse ? "#333640" : "#272A32"
            border.width: 1
            border.color: editing ? Qt.alpha(root.service.accentColor, 0.65) : "#1AFFFFFF"

            MouseArea {
                id: selectArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.service.selectProfile(card.modelData.id)
            }
            RowLayout {
                anchors.fill: parent
                anchors.margins: 9
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    RowLayout {
                        Caption {
                            text: (card.modelData.is_global ? "全局 · " : "") + card.modelData.name
                            color: "#F1F5F9"
                            font.bold: true
                            font.pixelSize: 14 + root.service.fontDelta
                        }
                        Caption { visible: card.live; Layout.fillWidth: false; text: "● 生效中"; color: "#34D399" }
                        Caption { visible: card.editing; Layout.fillWidth: false; text: "编辑中"; color: root.service.accentColor }
                    }
                    Caption {
                        text: "USB " + Modes.find(card.modelData.wired_mode).shortName
                              + "   ·   BT " + Modes.find(card.modelData.bt_mode).shortName
                              + "   ·   " + card.count + " 个绑定"
                    }
                }
                Chip {
                    readonly property string actionId: "delete:" + card.modelData.id
                    visible: !card.modelData.is_global
                    Layout.fillWidth: false
                    Layout.preferredWidth: 70
                    text: active ? "确认删除" : "删除"
                    active: root.confirmAction === actionId
                    accent: "#FB7185"
                    onClicked: if (root.confirm(actionId)) root.service.deleteProfile(card.modelData.id)
                }
            }
        }
    }

    ColumnLayout {
        visible: !!root.profile && !root.profile.is_global
        Layout.fillWidth: true
        spacing: 7
        Caption { text: "当前方案 · " + (root.profile?.name ?? "") }
        Chip {
            text: "仅前台窗口生效  ·  " + (active ? "开" : "关")
            active: root.profile?.foreground_only ?? false
            onClicked: root.service.patchProfile({ foreground_only: !active }, root.editingId)
        }
        Repeater {
            model: [["Niri AppID", "niri_app_ids"], ["Steam AppID", "steam_app_ids"], ["进程名", "process_names"]]
            delegate: ColumnLayout {
                id: bindings
                required property var modelData
                readonly property string field: modelData[1]
                readonly property var values: root.profile?.[field] ?? []
                Layout.fillWidth: true
                visible: values.length > 0
                Caption { text: bindings.modelData[0] }
                Flow {
                    id: chips
                    Layout.fillWidth: true
                    Layout.preferredHeight: childrenRect.height
                    spacing: 4
                    Repeater {
                        model: bindings.values
                        delegate: Chip {
                            id: bindingChip
                            required property var modelData
                            width: Math.min(chips.width, implicitWidth)
                            hint: "移除 " + modelData
                            text: String(modelData)
                            contentItem: RowLayout {
                                Caption {
                                    text: bindingChip.text
                                    color: "#E5E7EB"
                                    elide: Text.ElideMiddle
                                }
                                Caption { text: "×"; Layout.fillWidth: false; color: "#F1F5F9" }
                            }
                            onClicked: root.removeBinding(bindings.field, modelData)
                        }
                    }
                }
            }
        }
        Input {
            id: entry
            placeholderText: "输入 Niri AppID、进程名或 Steam AppID"
        }
        RowLayout {
            enabled: entry.text.trim().length > 0
            Chip { text: "添加 Niri AppID"; onClicked: root.addBinding("niri_app_ids") }
            Chip { text: "添加进程名"; onClicked: root.addBinding("process_names") }
            Chip { text: "添加 Steam ID"; onClicked: root.addBinding("steam_app_ids") }
        }
    }
    Chip {
        enabled: !!root.profile
        active: root.confirmAction === "reset"
        text: active ? "确认恢复 · 保留名称与绑定" : "恢复此方案默认参数"
        onClicked: if (root.confirm("reset")) root.service.resetProfile()
    }
}
