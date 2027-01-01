pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Modes.js" as Modes

// Nothing OS 3.0 Dotted Hero Mode Card: 24-tick Emblem #5 + 5 protocol dots + 16px LED dot-matrix mode name.
Item {
    id: root
    required property var service
    property bool showArc: false
    property color cutoutColor: Modes.surface
    property bool compact: false
    signal inspect()
    implicitHeight: compact ? 96 : 104

    readonly property var stateData: service.snapshot
    readonly property bool present: service.present
    readonly property bool paused: stateData?.paused ?? false
    readonly property bool edge: stateData?.model === "dualsense_edge"
    readonly property string mode: stateData?.effective_mode ?? "direct"
    readonly property var protocol: Modes.find(mode)
    readonly property color outputColor: !present || paused ? Modes.dim : protocol.color
    readonly property string ledLabel: !present
        ? (service.english ? "SCAN" : "寻航中")
        : (service.english ? protocol.code : protocol.ledName)
    property real detentAngle: 0
    property real searchAngle: 0
    property real ripple: 0

    onModeChanged: {
        detentAngle += 180
        emblemCanvas.requestPaint()
        modeLedCanvas.requestPaint()
    }
    onPresentChanged: {
        if (present) {
            searchAngle = 0
            rippleAnim.restart()
        }
        emblemCanvas.requestPaint()
        modeLedCanvas.requestPaint()
    }
    onOutputColorChanged: emblemCanvas.requestPaint()
    onPausedChanged: emblemCanvas.requestPaint()
    onLedLabelChanged: modeLedCanvas.requestPaint()
    onDetentAngleChanged: emblemCanvas.requestPaint()
    onSearchAngleChanged: emblemCanvas.requestPaint()
    onRippleChanged: emblemCanvas.requestPaint()

    Behavior on detentAngle {
        NumberAnimation { duration: 280; easing.type: Easing.OutCubic }
    }
    NumberAnimation on searchAngle {
        running: !root.present && root.visible
        from: 0
        to: 360
        duration: 7200
        loops: Animation.Infinite
    }
    NumberAnimation {
        id: rippleAnim
        target: root
        property: "ripple"
        from: 1
        to: 0
        duration: 520
        easing.type: Easing.OutQuad
    }
    Connections {
        target: root.service
        function onPulse(): void { rippleAnim.restart() }
    }

    Rectangle {
        id: heroCard
        anchors.fill: parent
        radius: 16
        clip: true
        color: Modes.tile
        border.width: 1
        border.color: cardArea.containsMouse ? Qt.alpha(root.outputColor, 0.56) : Modes.edge
        Behavior on border.color { ColorAnimation { duration: 140 } }

        // Subtle Nothing OS 10px dotted matrix backdrop
        Canvas {
            id: dotBg
            anchors.fill: parent
            onWidthChanged: requestPaint()
            onHeightChanged: requestPaint()
            onVisibleChanged: if (visible) requestPaint()
            Component.onCompleted: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                Modes.drawDotGrid(ctx, width, height, 10, 0.8, "rgba(184,189,202,0.16)")
            }
        }

        // Click or wheel anywhere on hero card to step protocols
        MouseArea {
            id: cardArea
            anchors.fill: parent
            enabled: root.service.online
            cursorShape: Qt.PointingHandCursor
            hoverEnabled: true
            ToolTip {
                visible: cardArea.containsMouse
                text: root.service.t("单击或滚轮切换输出协议", "Click or scroll to switch protocol")
                delay: 320
            }
            onClicked: root.service.mode(Modes.next(root.mode, 1).key)
            onWheel: wheel => {
                if (wheel.angleDelta.y !== 0) {
                    const step = wheel.angleDelta.y < 0 ? 1 : -1
                    root.service.mode(Modes.next(root.mode, step).key)
                }
            }
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.leftMargin: 11
            anchors.rightMargin: 11
            anchors.topMargin: 10
            anchors.bottomMargin: 10
            spacing: 4

            // Top row: 24-tick Emblem #5 + DUALSENSE + 5 interactive protocol dots
            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                Canvas {
                    id: emblemCanvas
                    Layout.preferredWidth: 36
                    Layout.preferredHeight: 36
                    Layout.alignment: Qt.AlignTop
                    antialiasing: true
                    onVisibleChanged: if (visible) requestPaint()
                    Component.onCompleted: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        const ang = -35 + root.detentAngle + (root.present ? 0 : root.searchAngle)
                        Modes.drawEmblem24(ctx, width, root.present, root.paused, root.outputColor, ang, root.ripple)
                    }
                }

                Item { Layout.fillWidth: true }

                ColumnLayout {
                    Layout.alignment: Qt.AlignTop | Qt.AlignRight
                    spacing: 6

                    Text {
                        Layout.alignment: Qt.AlignRight
                        text: root.edge ? "DS EDGE" : "DUALSENSE"
                        textFormat: Text.PlainText
                        color: Modes.muted
                        font.family: "monospace"
                        font.pixelSize: 9
                        font.letterSpacing: 0.8
                    }

                    Row {
                        Layout.alignment: Qt.AlignRight
                        spacing: 4
                        Repeater {
                            model: Modes.all
                            delegate: Rectangle {
                                id: protoDot
                                required property var modelData
                                readonly property bool active: root.mode === modelData.key
                                width: active ? 12 : 6
                                height: 6
                                radius: 3
                                color: active ? root.outputColor : (dotArea.containsMouse ? Modes.muted : Modes.edge)
                                Behavior on width { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                                Behavior on color { ColorAnimation { duration: 140 } }

                                MouseArea {
                                    id: dotArea
                                    anchors.fill: parent
                                    anchors.margins: -3
                                    enabled: root.service.online
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    ToolTip {
                                        visible: dotArea.containsMouse
                                        text: protoDot.modelData.name
                                        delay: 180
                                    }
                                    onClicked: mouse => {
                                        mouse.accepted = true
                                        root.service.mode(protoDot.modelData.key)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Item { Layout.fillHeight: true }

            // Bottom row: signal dot + 16px Unifont LED dot-matrix mode name + code
            RowLayout {
                Layout.fillWidth: true
                spacing: 5

                Rectangle {
                    width: 6
                    height: 6
                    radius: 3
                    color: root.outputColor
                }

                Canvas {
                    id: modeLedCanvas
                    readonly property real px: 1.02
                    Layout.preferredWidth: Math.ceil(Modes.measureLed16(root.ledLabel, px).w)
                    Layout.preferredHeight: Math.ceil(Modes.measureLed16(root.ledLabel, px).h)
                    antialiasing: true
                    onVisibleChanged: if (visible) requestPaint()
                    Component.onCompleted: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        Modes.drawLed16(ctx, root.ledLabel, 0, 0, px, Modes.text, false)
                    }
                }

                Item { Layout.fillWidth: true }

                Text {
                    text: (root.present ? root.protocol.code : "OFF") + " ▾"
                    textFormat: Text.PlainText
                    color: Modes.muted
                    font.family: "monospace"
                    font.pixelSize: 9
                    font.bold: true
                }
            }
        }
    }
}
