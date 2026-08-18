import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: window
    visible: true
    width: 980
    height: 680
    minimumWidth: 660
    minimumHeight: 520
    title: "Loom Assistant"
    color: bg

    // Loom dark palette (matches Loom Welcome)
    readonly property color bg: "#101722"
    readonly property color panel: "#16222e"
    readonly property color panelAlt: "#1a2733"
    readonly property color textPrimary: "#d7fff6"
    readonly property color textBody: "#c8d4e3"
    readonly property color accent: "#aee9dc"
    readonly property color badgeReplay: "#2b4a3f"
    readonly property color badgeReadOnly: "#3a3f4b"
    readonly property color danger: "#e0826d"
    readonly property color success: "#aee9dc"
    readonly property bool wide: window.width >= 860

    // Terminal-state badge colors
    readonly property color terminalCompleted: "#aee9dc"
    readonly property color terminalCancelled: "#e0c06d"
    readonly property color terminalFailed: "#e0826d"
    readonly property color terminalIdle: textBody

    function terminalBadgeColor(state) {
        if (state === "completed") return terminalCompleted;
        if (state === "cancelled") return terminalCancelled;
        if (state === "failed") return terminalFailed;
        return terminalIdle;
    }

    header: ToolBar {
        height: 52
        background: Rectangle { color: panel }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 14
            spacing: 12

            Image {
                source: "org.loom.Assistant.svg"
                sourceSize.width: 30
                sourceSize.height: 30
                Layout.alignment: Qt.AlignVCenter
            }

            Label {
                text: "LOOM"
                color: textPrimary
                font.bold: true
                font.pixelSize: 18
            }

            Label {
                text: "Assistant"
                color: textBody
                font.pixelSize: 18
            }

            Item { Layout.fillWidth: true }

            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                color: badgeReplay
                radius: 4
                height: 24
                implicitWidth: replayBadge.implicitWidth + 16
                Label {
                    id: replayBadge
                    anchors.centerIn: parent
                    text: "Replay mode"
                    color: textPrimary
                    font.pixelSize: 12
                }
            }

            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                color: badgeReadOnly
                radius: 4
                height: 24
                implicitWidth: readOnlyBadge.implicitWidth + 16
                Label {
                    id: readOnlyBadge
                    anchors.centerIn: parent
                    text: "Read-only"
                    color: textPrimary
                    font.pixelSize: 12
                }
            }
        }
    }

    footer: ColumnLayout {
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            color: panel
            height: 46
            Label {
                anchors.centerIn: parent
                text: "Demonstration mode. Responses come from deterministic local fixtures. No model is connected and no system changes can be made."
                color: textBody
                font.pixelSize: 12
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }
    }

    GridLayout {
        anchors.fill: parent
        anchors.margins: 14
        columns: wide ? 2 : 1
        rows: wide ? 1 : 2
        columnSpacing: 14
        rowSpacing: 14

        // Left: conversation / event timeline
        Rectangle {
            color: panel
            radius: 8
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    Label {
                        text: "Timeline"
                        color: textPrimary
                        font.bold: true
                    }
                    Item { Layout.fillWidth: true }
                    Label {
                        text: backend.busy ? "Running…" : (backend.providerName.length > 0 ? "Provider: " + backend.providerName : "No run yet")
                        color: textBody
                        font.pixelSize: 12
                    }
                    Rectangle {
                        color: terminalBadgeColor(backend.terminalState)
                        radius: 4
                        height: 22
                        implicitWidth: stateLabel.implicitWidth + 14
                        visible: backend.terminalState.length > 0
                        Label {
                            id: stateLabel
                            anchors.centerIn: parent
                            text: "State: " + (backend.terminalState.length > 0 ? backend.terminalState : "—")
                            color: bg
                            font.pixelSize: 12
                            font.bold: true
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: panelAlt
                }

                Label {
                    text: backend.errorMessage
                    visible: backend.errorMessage.length > 0
                    color: danger
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    font.pixelSize: 13
                }

                ListView {
                    id: timeline
                    objectName: "timeline"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 10
                    boundsBehavior: Flickable.StopAtBounds
                    model: backend.eventModel
                    ScrollBar.vertical: ScrollBar { }

                    delegate: Rectangle {
                        id: eventDelegate
                        objectName: "timelineEvent"

                        // Explicit width from the view and a nonzero height
                        // derived from content, so delegates never overlap.
                        width: ListView.view.width
                        implicitHeight: contentColumn.implicitHeight + 24
                        height: implicitHeight
                        color: panelAlt
                        radius: 6

                        // Left accent bar distinguishing the event kind.
                        Rectangle {
                            width: 3
                            anchors {
                                left: parent.left
                                top: parent.top
                                bottom: parent.bottom
                            }
                            radius: 1
                            color: eventAccent(modelData)
                        }

                        ColumnLayout {
                            id: contentColumn
                            anchors {
                                left: parent.left
                                right: parent.right
                                top: parent.top
                                margins: 12
                            }
                            spacing: 6

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 8

                                Label {
                                    text: eventTitle(modelData)
                                    color: eventTitleColor(modelData)
                                    font.bold: true
                                    font.pixelSize: 13
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                    // Provider-controlled text is inert plain text.
                                    textFormat: Text.PlainText
                                }

                                Label {
                                    text: eventKindLabel(modelData)
                                    color: textBody
                                    font.pixelSize: 11
                                    textFormat: Text.PlainText
                                }
                            }

                            Label {
                                objectName: "timelineEventBody"
                                Layout.fillWidth: true
                                visible: eventDetail(modelData).length > 0
                                text: eventDetail(modelData)
                                color: textBody
                                font.pixelSize: 13
                                wrapMode: Text.WordWrap
                                // All provider-controlled text is rendered as inert plain text.
                                textFormat: Text.PlainText
                            }
                        }
                    }
                }
            }
        }

        // Right: activity panel (stacks below on narrow windows)
        Rectangle {
            color: panel
            radius: 8
            Layout.fillWidth: !wide
            Layout.preferredWidth: wide ? 250 : -1
            Layout.fillHeight: true
            Layout.minimumHeight: 200

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 12

                Label {
                    text: "Demonstration"
                    color: textPrimary
                    font.bold: true
                }

                Label {
                    text: "Choose a fixed, safe demonstration and run it. Results come from a local replay of validated protocol events."
                    color: textBody
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    font.pixelSize: 12
                }

                ListView {
                    id: scenarioList
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 6
                    model: backend.scenarioModel
                    focus: true
                    keyNavigationWraps: true
                    ScrollBar.vertical: ScrollBar { }

                    delegate: ItemDelegate {
                        width: scenarioList.width
                        highlighted: ListView.isCurrentItem
                        onClicked: scenarioList.currentIndex = index
                        contentItem: Label {
                            text: modelData.name
                            color: highlighted ? bg : textBody
                            wrapMode: Text.WordWrap
                            font.pixelSize: 13
                        }
                        background: Rectangle {
                            color: highlighted ? accent : panelAlt
                            radius: 4
                        }
                    }
                }

                Button {
                    id: runButton
                    objectName: "runButton"
                    Layout.fillWidth: true
                    text: "Run demonstration"
                    enabled: !backend.busy
                    onClicked: backend.runScenario(scenarioList.currentIndex)
                    focusPolicy: Qt.StrongFocus

                    contentItem: Label {
                        text: runButton.text
                        color: runButton.enabled ? bg : "#9aa7b5"
                        font.pixelSize: 13
                        font.bold: true
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                        textFormat: Text.PlainText
                    }
                    background: Rectangle {
                        implicitWidth: 120
                        implicitHeight: 36
                        radius: 6
                        color: !runButton.enabled ? "#22303c"
                             : runButton.down ? "#8fd8c9"
                             : runButton.activeFocus ? "#c9f5ec"
                             : runButton.hovered ? "#c9f5ec"
                             : accent
                        border.color: runButton.activeFocus ? textPrimary : "transparent"
                        border.width: runButton.activeFocus ? 2 : 0
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: liveInferenceLabel.implicitHeight + 16
                    height: implicitHeight
                    color: panelAlt
                    radius: 6

                    Label {
                        id: liveInferenceLabel
                        anchors.fill: parent
                        anchors.margins: 8
                        text: "Live inference is not connected in Loom 0.0.4."
                        color: textBody
                        font.pixelSize: 12
                        wrapMode: Text.WordWrap
                        verticalAlignment: Text.AlignVCenter
                        textFormat: Text.PlainText
                    }
                }
            }
        }
    }

    function eventTitle(e) {
        switch (e.kind) {
        case "started": return "Started";
        case "text": return "Assistant";
        case "observation_request": return "Requested observation";
        case "observation_status": return "Observation status";
        case "completed": return "Completed";
        case "cancelled": return "Cancelled";
        case "failed": return "Failed";
        default: return e.kind;
        }
    }

    function eventTitleColor(e) {
        switch (e.kind) {
        case "completed": return success;
        case "cancelled": return terminalCancelled;
        case "failed": return danger;
        default: return textPrimary;
        }
    }

    function eventDetail(e) {
        switch (e.kind) {
        case "text": return e.text;
        case "observation_request": return "Capability: " + e.capability + (e.tool_call_id.length > 0 ? "  ·  Call: " + e.tool_call_id : "");
        case "observation_status": return "Capability: " + e.capability + "  ·  Status: " + e.status + " (recorded, not executed in replay mode)";
        case "failed": return e.message;
        default: return "";
        }
    }

    function eventKindLabel(e) {
        switch (e.kind) {
        case "started": return "started";
        case "text": return "assistant";
        case "observation_request": return "observation requested";
        case "observation_status": return "observation result";
        case "completed": return "completed";
        case "cancelled": return "cancelled";
        case "failed": return "failed";
        default: return e.kind;
        }
    }

    // Restrained accent used for the delegate's left bar and kind label.
    function eventAccent(e) {
        switch (e.kind) {
        case "started": return terminalIdle;
        case "text": return accent;
        case "observation_request": return "#6aa9d9";
        case "observation_status": return "#8fa3b8";
        case "completed": return success;
        case "cancelled": return terminalCancelled;
        case "failed": return danger;
        default: return terminalIdle;
        }
    }
}
