import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui

// Omafile bar button, built like the first-party widgets: a BarIconButton in
// a BarWidget, colours and font from the bar, commands run through bar.run,
// and a PopupCard with menu rows for the right-click menu. The row is defined
// here (MenuRow) rather than taken from the shell: the shell's own
// PopupMenuRow came after Omarchy 4.5, and a type a release does not know
// keeps the whole widget from loading.
//
// Settings live inline on the shell.json layout entry:
//   omarchy bar set whogotpwned.omafile path ~/Projects   folder for a left click
//   omarchy bar set whogotpwned.omafile icon "󰉋"           glyph in the bar (Nerd Font)
BarWidget {
  id: root
  moduleName: "whogotpwned.omafile"

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  property bool menuOpen: false

  // Strings follow the Omarchy language (~/.config/omarchy/language); the
  // catalogs live in plugin/i18n/<code>.json, English is the fallback.
  Commons.Translations { id: i18n; directory: Qt.resolvedUrl("i18n") }
  readonly property string folder: setting("path", "~")
  readonly property string windowClass: "io.github.whogotpwned.Omafile"

  // omafile writes ~/.local/state/omafile/status ("busy=0|1", "vaults=N") while
  // it runs; the bar shows a small marker for a running copy and for unlocked
  // encrypted folders.
  property bool busy: false
  property int vaults: 0
  property int iphones: 0
  property int nearby: 0
  // Whether the file manager itself is installed. The plugin is only the bar button: the
  // shell clones the repository and runs nothing from it, so the binary is built with
  // install.sh. Until that happened, the button offers to do it, from this very checkout.
  property bool installed: true
  readonly property string checkout: {
    var url = String(Qt.resolvedUrl(".."))
    return url.indexOf("file://") === 0 ? url.substring(7).replace(/\/$/, "") : url
  }
  Process {
    id: installedCheck
    command: ["sh", "-c", "command -v omafile >/dev/null 2>&1 && echo yes || echo no"]
    running: true
    stdout: StdioCollector {
      waitForEnd: true
      onStreamFinished: root.installed = String(text).trim() === "yes"
    }
  }
  // Looked at again now and then while it is missing, so the button changes by itself
  // once install.sh is through.
  Timer {
    interval: 8000
    repeat: true
    running: !root.installed
    onTriggered: installedCheck.running = true
  }
  function installOmafile() {
    if (!root.bar) return
    root.bar.run("omarchy-launch-floating-terminal-with-presentation bash -c 'cd \"" + root.checkout + "\" && ./install.sh'")
  }
  readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || (Quickshell.env("HOME") + "/.local/state")) + "/omafile"

  function readStatus(text) {
    var b = false, v = 0, ip = 0, nb = 0
    text.split("\n").forEach(function(line) {
      var kv = line.split("=")
      if (kv[0] === "busy") b = kv[1] === "1"
      if (kv[0] === "vaults") v = parseInt(kv[1]) || 0
      if (kv[0] === "iphone") ip = parseInt(kv[1]) || 0
      if (kv[0] === "nearby") nb = parseInt(kv[1]) || 0
    })
    busy = b
    vaults = v
    iphones = ip
    nearby = nb
  }

  FileView {
    id: statusFile
    path: root.stateDir + "/status"
    watchChanges: true
    printErrors: false
    onLoaded: root.readStatus(text())
    onFileChanged: reload()
    onLoadFailed: { root.busy = false; root.vaults = 0; root.iphones = 0; root.nearby = 0 }
  }

  // Required by PopupCard (owner.close) and by the shell's popout routing.
  function close() { menuOpen = false }
  function open() { menuOpen = true }
  readonly property bool opened: menuOpen

  function launch(target) {
    if (!root.bar) return
    root.bar.run("setsid uwsm-app -- omafile " + target)
  }

  // Left click: raise the window that is already open, otherwise start one; without
  // the file manager, build and install it first.
  function focusOrLaunch() {
    if (!root.bar) return
    if (!root.installed) { installOmafile(); return }
    root.bar.run("omarchy-launch-or-focus " + windowClass + " 'uwsm-app -- omafile " + folder + "'")
  }

  function lockAll() {
    if (!root.bar) return
    root.bar.run("omafile --lock-all")
  }

  readonly property var places: [
    { label: i18n.t("Home"), target: "~" },
    { label: i18n.t("Downloads"), target: "~/Downloads" },
    { label: i18n.t("Documents"), target: "~/Documents" },
    { label: i18n.t("Pictures"), target: "~/Pictures" },
    { label: i18n.t("Projects"), target: "~/Projects" },
    { label: i18n.t("Trash"), target: "trash:///" },
    { label: i18n.t("Folder of the active terminal"), target: "\"$(omarchy-cmd-terminal-cwd)\"" },
    { label: i18n.t("New window"), target: root.folder }
  ]

  // One row of the menu: a label that lights up under the pointer.
  component MenuRow: Rectangle {
    id: row
    property string text: ""
    signal triggered()

    width: parent ? parent.width : 0
    height: visible ? Style.spacing.popupRowHeight : 0
    radius: Style.cornerRadius
    color: rowMouse.containsMouse ? Style.hoverFill : "transparent"

    Text {
      anchors.verticalCenter: parent.verticalCenter
      anchors.left: parent.left
      anchors.leftMargin: Style.spacing.controlPaddingX
      textFormat: Text.PlainText
      text: row.text
      color: Commons.Color.popups.text
      font.family: Style.font.family
      font.pixelSize: Style.font.body
    }

    MouseArea {
      id: rowMouse
      anchors.fill: parent
      hoverEnabled: true
      cursorShape: Qt.PointingHandCursor
      onClicked: row.triggered()
    }
  }

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: setting("icon", "")
    active: root.menuOpen
    onPressed: function(mouseButton) {
      if (mouseButton === Qt.RightButton) {
        root.menuOpen = !root.menuOpen
      } else if (mouseButton === Qt.MiddleButton) {
        launch("\"$(omarchy-cmd-terminal-cwd)\"")
      } else {
        root.menuOpen = false
        focusOrLaunch()
      }
    }
  }

  PopupCard {
    id: menu
    anchorItem: root
    owner: root
    bar: root.bar
    open: root.menuOpen
    contentWidth: menu.fittedContentWidth(Style.space(260))
    contentHeight: menu.fittedContentHeight(column.implicitHeight)

    Column {
      id: column
      anchors.fill: parent
      spacing: Style.space(2)

      Text {
        text: i18n.t("Files")
        textFormat: Text.PlainText
        color: Commons.Color.popups.text
        font.family: Style.font.family
        font.pixelSize: Style.font.body
        font.bold: true
        bottomPadding: Style.space(4)
      }

      Repeater {
        model: root.places
        delegate: MenuRow {
          required property var modelData
          text: modelData.label
          onTriggered: {
            root.menuOpen = false
            root.launch(modelData.target)
          }
        }
      }

      MenuRow {
        visible: !root.installed
        text: i18n.t("Install omafile (build from this checkout)")
        onTriggered: {
          root.menuOpen = false
          root.installOmafile()
        }
      }

      MenuRow {
        text: i18n.t("Screenshots and recordings")
        onTriggered: {
          root.menuOpen = false
          root.bar.run("setsid uwsm-app -- omafile --captures")
        }
      }

      MenuRow {
        text: i18n.t("Radio")
        onTriggered: {
          root.menuOpen = false
          root.bar.run("setsid uwsm-app -- omafile --radio")
        }
      }

      MenuRow {
        text: i18n.t("Copy the newest capture")
        onTriggered: {
          root.menuOpen = false
          root.bar.run("omafile --copy-capture")
        }
      }

      MenuRow {
        visible: root.iphones > 0
        text: i18n.t("Import photos from iPhone")
        onTriggered: {
          root.menuOpen = false
          root.bar.run("setsid uwsm-app -- omafile --import-photos")
        }
      }

      MenuRow {
        visible: root.nearby > 0
        text: i18n.t("Nearby devices") + " (" + root.nearby + ")"
        onTriggered: {
          root.menuOpen = false
          root.bar.run("omarchy-launch-or-focus " + windowClass + " 'uwsm-app -- omafile'")
        }
      }

      MenuRow {
        visible: root.vaults > 0
        text: i18n.t("Lock all encrypted folders") + " (" + root.vaults + ")"
        onTriggered: {
          root.menuOpen = false
          root.lockAll()
        }
      }

      Text {
        visible: root.busy
        text: i18n.t("Copying…")
        textFormat: Text.PlainText
        color: Commons.Color.popups.text
        opacity: 0.7
        font.family: Style.font.family
        font.pixelSize: Style.font.caption
        topPadding: Style.space(4)
      }
    }
  }
}
