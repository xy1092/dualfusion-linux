pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import "Modes.js" as Modes

// Nothing OS 3.0 Rest Capsule (108x48 H / 58x96 V) or standalone 24-tick Emblem #5.
Item {
    id: root
    required property var service
    property string mode: service.snapshot?.effective_mode ?? "direct"
    property bool vertical: false
    property bool emblemOnly: false
    property int emblemSize: 34
    readonly property var protocol: Modes.find(mode)
    readonly property var battery: service.radial?.battery ?? service.snapshot?.battery
    readonly property int batteryPercent: battery ? battery.percent : -1
    readonly property bool present: service.present
    readonly property bool paused: service.snapshot?.paused ?? false
    readonly property color modeColor: !present || paused ? Modes.dim : protocol.color
    readonly property string codeText: !present ? "----" : protocol.code
    readonly property string battText: !present ? "--"
        : battery ? battery.percent + "%" + (battery.charging ? "⚡" : "") : "—"
    property real detentAngle: 0
    property real searchAngle: 0
    property real ripple: 0

    implicitWidth: emblemOnly ? emblemSize : (vertical ? 50 : 94)
    implicitHeight: emblemOnly ? emblemSize : (vertical ? 80 : 38)

    onModeChanged: detentAngle += 180
    onPresentChanged: {
        if (present) {
            searchAngle = 0
            rippleAnim.restart()
        }
        orbCanvas.requestPaint()
        ledCanvas.requestPaint()
    }
    onModeColorChanged: {
        orbCanvas.requestPaint()
        ledCanvas.requestPaint()
    }
    onCodeTextChanged: ledCanvas.requestPaint()
    onBatteryPercentChanged: orbCanvas.requestPaint()
    onPausedChanged: orbCanvas.requestPaint()
    onDetentAngleChanged: orbCanvas.requestPaint()
    onSearchAngleChanged: orbCanvas.requestPaint()
    onRippleChanged: orbCanvas.requestPaint()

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

    // Standalone 24-tick Emblem #5 (used in Toast, Hub header, Radial hub)
    Canvas {
        id: soloEmblem
        visible: root.emblemOnly
        anchors.centerIn: parent
        width: root.emblemSize
        height: root.emblemSize
        antialiasing: true
        readonly property real drawAngle: -35 + root.detentAngle + (root.present ? 0 : root.searchAngle)
        readonly property color tint: root.modeColor
        readonly property bool online: root.present
        readonly property bool pausedState: root.paused
        readonly property real rip: root.ripple
        onDrawAngleChanged: if (visible) requestPaint()
        onTintChanged: if (visible) requestPaint()
        onOnlineChanged: if (visible) requestPaint()
        onPausedStateChanged: if (visible) requestPaint()
        onRipChanged: if (visible) requestPaint()
        onVisibleChanged: if (visible) requestPaint()
        Component.onCompleted: if (visible) requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            Modes.drawEmblem24(ctx, width, online, pausedState, tint, drawAngle, rip)
        }
    }

    // Full Nothing OS 3.0 Rest Capsule: 34px 270-deg Battery Orb + 5x7 LED Code + Mono Battery %
    GridLayout {
        visible: !root.emblemOnly
        anchors.fill: parent
        columns: root.vertical ? 1 : 2
        columnSpacing: 6
        rowSpacing: 4

        Canvas {
            id: orbCanvas
            Layout.preferredWidth: 34
            Layout.preferredHeight: 34
            Layout.alignment: Qt.AlignCenter
            antialiasing: true
            onVisibleChanged: if (visible) requestPaint()
            Component.onCompleted: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                const ang = -35 + root.detentAngle + (root.present ? 0 : root.searchAngle)
                Modes.drawOrb270(ctx, width, root.present, root.paused, root.modeColor, ang, root.ripple, root.batteryPercent)
            }
        }

        ColumnLayout {
            Layout.alignment: root.vertical ? Qt.AlignHCenter : (Qt.AlignRight | Qt.AlignVCenter)
            Layout.fillWidth: !root.vertical
            spacing: 3

            Canvas {
                id: ledCanvas
                readonly property real px: root.vertical ? 1.25 : 1.35
                Layout.alignment: root.vertical ? Qt.AlignHCenter : Qt.AlignRight
                Layout.preferredWidth: Math.ceil(Modes.measureLed5x7(root.codeText, px).w)
                Layout.preferredHeight: Math.ceil(Modes.measureLed5x7(root.codeText, px).h)
                antialiasing: true
                onPxChanged: requestPaint()
                onVisibleChanged: if (visible) requestPaint()
                Component.onCompleted: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    Modes.drawLed5x7(ctx, root.codeText, 0, 0, px, root.modeColor, "rgba(53,58,71,0.38)")
                }
            }

            Text {
                Layout.alignment: root.vertical ? Qt.AlignHCenter : Qt.AlignRight
                text: root.battText
                textFormat: Text.PlainText
                color: Modes.muted
                font.family: "monospace"
                font.pixelSize: 10
                font.bold: true
            }
        }
    }
}
