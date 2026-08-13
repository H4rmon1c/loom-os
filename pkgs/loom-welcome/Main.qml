import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    property int page: 0
    property string status: backend.flathubEnabled ? "Flathub is enabled for this user." : "Flathub is not enabled."

    visible: true
    width: 760
    height: 520
    minimumWidth: 620
    minimumHeight: 440
    title: "Loom Welcome"
    color: "#101722"

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 36
        spacing: 18

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: page

            ColumnLayout {
                spacing: 14

                Label {
                    text: "Welcome to Loom"
                    font.pixelSize: 32
                    color: "#d7fff6"
                }

                Label {
                    text: "Loom is a NixOS desktop designed to be understandable, recoverable, and eventually manageable through a constrained local-first assistant."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

                Label {
                    text: "Loom is built on NixOS. Your normal desktop settings remain yours to change."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

                Button {
                    text: "Open System Settings"
                    onClicked: backend.openSettings()
                }

            }

            ColumnLayout {
                spacing: 14

                Label {
                    text: "Privacy"
                    font.pixelSize: 32
                    color: "#d7fff6"
                }

                Label {
                    text: "Telemetry is disabled. Loom Welcome does not contact a Loom server, and no account is required. Enabling an external application source is optional; applications from external sources have their own privacy policies."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

            }

            ColumnLayout {
                spacing: 14

                Label {
                    text: "Applications"
                    font.pixelSize: 32
                    color: "#d7fff6"
                }

                Label {
                    text: "System software is managed declaratively. Flatpak is the initial graphical application layer. Discover can manage Flatpak applications after you explicitly enable a remote. Steam is available through the gaming profile."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

                Label {
                    text: status
                    color: "#aee9dc"
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }

                Button {
                    text: "Enable Flathub for this user"
                    enabled: !backend.flathubEnabled
                    onClicked: confirm.visible = true
                }

                Button {
                    text: "Open Discover"
                    enabled: backend.flathubEnabled
                    onClicked: backend.openDiscover()
                }

            }

            ColumnLayout {
                spacing: 14

                Label {
                    text: "System recovery"
                    font.pixelSize: 32
                    color: "#d7fff6"
                }

                Label {
                    text: "Loom keeps NixOS system generations. You can choose a previous generation from the boot menu. Rollback restores system configuration, not personal files, and it is not a backup."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

                Label {
                    text: "Current Loom version: " + backend.version
                    color: "#aee9dc"
                }

            }

            ColumnLayout {
                spacing: 14

                Label {
                    text: "You are ready"
                    font.pixelSize: 32
                    color: "#d7fff6"
                }

                Label {
                    text: "Firefox, Discover, Dolphin, and System Settings are available from the application launcher. You can reopen Loom Welcome from the application menu at any time."
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                    color: "#c8d4e3"
                }

                CheckBox {
                    id: showAgain

                    text: "Show Welcome again at next login"
                    checked: false
                }

                Button {
                    text: "Finish"
                    onClicked: {
                        backend.finish(showAgain.checked);
                        close();
                    }
                }

            }

        }

        RowLayout {
            Layout.fillWidth: true

            Button {
                text: "Back"
                enabled: page > 0
                onClicked: page--
            }

            Item {
                Layout.fillWidth: true
            }

            Label {
                text: (page + 1) + " / 5"
                color: "#c8d4e3"
            }

            Button {
                text: page === 4 ? "Finish" : "Next"
                onClicked: {
                    if (page === 4) {
                        backend.finish(false);
                        close();
                    } else {
                        page++;
                    }
                }
            }

        }

    }

    Dialog {
        id: confirm

        title: "Enable Flathub for your user account"
        modal: true
        standardButtons: Dialog.Ok | Dialog.Cancel
        onAccepted: status = backend.enableFlathub()

        contentItem: Label {
            width: 420
            wrapMode: Text.WordWrap
            text: "This adds the official Flathub application repository. It does not install any applications and does not change the Loom system configuration."
        }

    }

    header: ToolBar {

        contentItem: Label {
            text: "  LOOM  ·  " + backend.version
            color: "#d7fff6"
            font.bold: true
            verticalAlignment: Text.AlignVCenter
        }

    }

}
