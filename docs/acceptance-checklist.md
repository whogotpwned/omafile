# Acceptance checklist

Everything in omafile was developed and exercised under Xvfb in a container.
This list covers what could **not** be verified there: real Hyprland / Wayland,
real hardware, the Omarchy shell. Work through it once on an Omarchy machine
before tagging a release; tick the boxes, note what misbehaves.

Run with tracing while testing, it prints every action and any panic:

```sh
OMAFILE_TRACE=1 omafile 2>&1 | tee /tmp/omafile.log
```

Report a failing item with the item number, what you did, what happened, and
the tail of that log.

## 0. Install

- [ ] 0.1 `./install.sh --all` builds and finishes without errors; the list of optional tools looks right.
- [ ] 0.2 omafile is in the launcher (Super+Space) with its icon and a translated name.
- [ ] 0.3 `Super+Shift+F` opens omafile; `Super+Alt+Shift+F` opens it in the terminal's folder.
- [ ] 0.4 `xdg-open ~/Downloads` opens omafile (default app for folders).
- [ ] 0.5 `makepkg -si` from `packaging/aur/omafile` (after a tag exists) builds and installs.

## 1. Look and feel on Hyprland

- [ ] 1.1 Colours, accent and icon theme match the current Omarchy theme.
- [ ] 1.2 `omarchy theme set <other>` re-skins the open window within a second; a light theme switches to light mode.
- [ ] 1.3 Window corners, borders and gaps look right when tiled, floating and fullscreen.
- [ ] 1.4 Panel animations are smooth (terminal panel `Ctrl+\``, split `F6`, folder crossfade); with "reduce motion" they stop.
- [ ] 1.5 Text is sharp on a HiDPI / fractional-scale monitor; thumbnails are not blurry.
- [ ] 1.6 `omafile --toggle` (bind it) shows and hides a drop-down window on the special workspace.

## 2. Keyboard and pointer

- [ ] 2.1 `F1` lists the bindings; spot-check ten of them, including `Ctrl+K`, `F3`, `F6`, `Ctrl+L`, `Space`.
- [ ] 2.2 No omafile shortcut collides with an Omarchy / Hyprland binding you use (note collisions).
- [ ] 2.3 Vim keys (Preferences › Keys): `h j k l`, `gg`, `G`, `/`, `:` work in the list and never in text fields or the terminal panel.
- [ ] 2.4 Touchpad: two-finger swipe left / right goes back / forward; pinch zooms the grid; scrolling is kinetic.
- [ ] 2.5 Right-click menus open at the pointer and close on Escape.

## 3. Drag and drop (not testable under Xvfb)

- [ ] 3.1 Drag files between two tabs, between the two sides of the split, and onto a sidebar place.
- [ ] 3.2 Drag from omafile into another app (browser upload, terminal, editor) and from another app into omafile.
- [ ] 3.3 Hover a folder, a tab and a breadcrumb while dragging: they spring open after a moment.
- [ ] 3.4 Dragging several items shows the count badge; the list auto-scrolls near its edges.
- [ ] 3.5 Shelf (`Ctrl+Shift+S`): drop files onto it from two folders, drag them all out into a third. With the windowrules from `data/hyprland-bindings.conf` it floats and stays on top.

## 4. Devices

- [ ] 4.1 Plug in a USB stick: it appears under Devices, mounts on its own, a toast offers *Open*.
- [ ] 4.2 Click the eject button: toast says it can be unplugged; the entry disappears when you pull it.
- [ ] 4.3 Pull a stick **without** ejecting while a tab is inside: the tab goes home, no crash.
- [ ] 4.4 With auto-mount switched off (Preferences): the stick shows a + and mounts on click.
- [ ] 4.5 SD card / external disk / Android phone (MTP) behave the same.

## 5. iPhone and iPad

Needs `sudo pacman -S gvfs-afc libimobiledevice`, optionally `libheif`.

- [ ] 5.1 USB: plug in, unlock, tap *Trust*: the phone appears under *iPhone & iPad*; DCIM is browsable.
- [ ] 5.2 *Import Photos*: files land in `~/Pictures/iPhone/YYYY-MM`, HEIC became JPEG, a second run imports nothing new; undo removes them.
- [ ] 5.3 `omafile --import-photos` and the bar-menu row do the same.
- [ ] 5.4 LocalSend app on the phone, Encryption off: the phone appears in the sidebar within ~10 s, and this computer appears in the app.
- [ ] 5.5 Drop three files on the phone in the sidebar: they arrive in the Files app.
- [ ] 5.6 Send photos from the phone: the Accept dialog appears, files land in `~/Downloads`, *Show* reveals them.
- [ ] 5.7 With Encryption **on** in the app: omafile shows "encryption on (cannot send)" instead of failing silently.
- [ ] 5.8 *Share on Local Network*: scan the QR code with the camera; the page opens in Safari, a download works, *Choose files* uploads photos into the folder on show.
- [ ] 5.9 The firewall (ufw is on in Omarchy) lets port 53317 TCP/UDP and the share port through, or note the rule you needed.

## 6. Bar widget (Omarchy shell)

- [ ] 6.1 `omarchy plugin add https://github.com/whogotpwned/omafile.git --enable` adds the button; `omarchy plugin validate .` passes.
- [ ] 6.2 Left click opens / focuses omafile; right click shows the places menu in the system language.
- [ ] 6.3 A running copy shows the busy marker; an unlocked vault shows *Lock all encrypted folders*; a connected phone shows *Import photos from iPhone*.

## 7. Files and previews with real data

- [ ] 7.1 Open `~` and a folder with 10,000+ files: rows appear at once, scrolling stays smooth.
- [ ] 7.2 A photo folder in grid view: thumbnails fill in from the visible rows first; a second visit is instant (disk cache).
- [ ] 7.3 Preview / Quick Look: a long PDF (page turning), an MP3 and an H.264 video (needs `gst-libav`), a GIF (animated), an EPUB (cover, chapters).
- [ ] 7.4 Copy a multi-GB file to a USB stick: progress banner, title percentage, cancel works and leaves no partial file.
- [ ] 7.5 Trash, restore, undo (`Ctrl+Z`) and redo across a copy, a move, a rename and a tag.
- [ ] 7.6 Terminal panel follows the folder, uses your shell and theme, activates a Python venv.
- [ ] 7.7 Git: badges in a repository, stage by clicking a badge, commit dialog, branch switch.
- [ ] 7.8 Encrypted folder: create, lock, unlock, change password (`gocryptfs` installed).

## 8. Remote

- [ ] 8.1 A host from `~/.ssh/config` connects from the sidebar; browsing, copy in both directions.
- [ ] 8.2 Suspend the laptop or drop Wi-Fi with an SFTP tab open: on return the tab reconnects or offers *Retry*.

## 9. Language

- [ ] 9.1 With Omarchy set to German (Setup › Language): menus, dialogs, toasts and the bar widget are German; nothing obvious is left in English.
- [ ] 9.2 `OMAFILE_LANG=fr omafile` switches a single run.

## 10. Optional tools

- [ ] 10.1 Calibre installed: context menu › eBook › Convert to produces a file next to the original.
- [ ] 10.2 Folder rules on `~/Downloads`: a new PDF moves on its own a few seconds after the download finishes (not while the browser still writes it).
- [ ] 10.3 Disk usage map, Find Duplicates on a real project tree: finish in reasonable time, trash from within works.

## 11. Now Playing

- [ ] 11.1 Play a YouTube video in the browser: the equalizer button appears in the header, the mini player in the sidebar shows title and cover; pause / next from omafile reach the browser.
- [ ] 11.2 `F8`: the full view slides in; the spectrum moves with the actual sound (bass on the left); with the music paused it settles.
- [ ] 11.3 Spotify or mpv next to the browser: the chooser at the top switches between them; seeking, volume, shuffle and repeat work where the player supports them.
- [ ] 11.4 Quit the player: mini player and header button disappear, the view says *Nothing is playing*.
- [ ] 11.5 `pavucontrol` › Recording shows omafile only while the Now Playing view is open.

## 12. Vaults

- [ ] 12.1 Sidebar › Add Vault… › Create New…: after name and password the master key is shown once, the vault appears under Vaults and opens.
- [ ] 12.2 Lock it with the button in its row, click it again: the padlock page appears; a wrong password shakes the padlock, the right one opens it and shows the files.
- [ ] 12.3 A vault on a USB stick: unplugged, its page says *Not found*; plugged in again it unlocks as usual.
- [ ] 12.4 Reboot with a vault unlocked: it is locked afterwards (nothing is mounted automatically, no password is stored).
- [ ] 12.5 Grid and list in a mixed folder (photos, PDFs, eBooks, archives): every icon and thumbnail has the same size.

## 13. Vault export, servers, feeds

- [ ] 13.1 Export a vault, copy the `.gocryptfs.tar` to another machine (or delete the vault), import it: it opens with the same password and holds the same files.
- [ ] 13.2 Connect to a real server with a password and *Remember the password*: the view splits, a second connect after restarting omafile does not ask. `seahorse` shows the entry; *Remove* in the sidebar deletes it.
- [ ] 13.3 Copy a folder up and a file down with the header arrows and by dragging between the panes.
- [ ] 13.4 Add three real feeds (one by giving only the site's address): unread counts appear, articles read well, *Open in Browser* opens the default browser.
- [ ] 13.5 Go offline: feeds already fetched can still be read.

## 14. System integration

- [ ] 14.1 Download a file in the browser and choose *Show in folder*: omafile comes to the front with the file selected (with omafile running, and after *Make Default* also when it was closed).
- [ ] 14.2 Preferences › Default file manager › *Make Default*, then `xdg-open ~/Documents`: omafile opens. *Undo* gives folders back to the previous file manager.
- [ ] 14.3 Copy something large and run `systemd-inhibit --list`: omafile is listed with "Copying files"; it disappears when the copy is done. The laptop does not suspend during the copy.

## 15. Earlier versions (needs Btrfs, cannot be tested in a container)

- [ ] 15.1 In your home folder press `Ctrl+Alt+H`: the dialog offers to turn versions on and shows the commands. Run them; `sudo` asks once; `snapper list-configs` shows `home`, `systemctl list-timers` shows `snapper-timeline.timer`.
- [ ] 15.2 Edit a text file, press *Snapshot Now*, edit it again: `Ctrl+Alt+H` on the file lists the earlier state; *Compare* shows the difference; *Restore a Copy* puts it next to the file; *Restore* replaces it and the replaced file is in the trash.
- [ ] 15.3 Delete a file, open the folder's versions: it is listed under *Deleted from this folder* and *Restore* brings it back.
- [ ] 15.4 A day later: several hourly snapshots exist, `snapper -c home list` shows old ones being pruned; `sudo btrfs filesystem du -s /home/.snapshots` stays reasonable.
- [ ] 15.5 On a folder outside Btrfs (a FAT USB stick): the toast says versions need Btrfs.

## 16. Backup

- [ ] 16.1 Sidebar › Backup › *Choose…* an external disk: the first backup of the home folder runs with *Back Up Now*; progress shows in the page and in the sidebar row; the drive holds `omafile-<host>-<user>/.snapshots/1/snapshot/home/...`.
- [ ] 16.2 Change a file, back up again: the second run copies only that file; `du -sh` of the drive hardly grows; both versions are in *Earlier Versions* of the file.
- [ ] 16.3 `systemctl --user list-timers` shows `omafile-backup.timer`; close omafile, wait for the timer (or `systemctl --user start omafile-backup.service`): a new backup appears.
- [ ] 16.4 Unplug the drive: the page says *Not connected*; a scheduled run does not fail. Plug it in with omafile open: within a minute or two a due backup starts by itself.
- [ ] 16.5 Start a large backup and press *Stop* (or pull the drive): the next run continues instead of starting over.
- [ ] 16.6 An exFAT stick as destination: the page warns that every backup is a full copy; the backup itself works.
- [ ] 16.7 The laptop does not suspend while a backup runs (`systemd-inhibit --list` shows omafile with "Backing up").
- [ ] 16.8 *Every day* at an hour that has just passed: within ten minutes the timer starts a backup (omafile closed). Set the hour to one later today: nothing runs before it; `systemctl --user cat omafile-backup.timer` shows `OnCalendar=*:0/10`.
- [ ] 16.9 *Only on mains power*, laptop unplugged, a backup due: none starts and the page says it waits for mains power; plug in: it starts within ten minutes. *Back Up Now* works on battery.
- [ ] 16.10 *Tell me when a backup has finished*: a mako notification appears after a run; a failed run (pull the drive) is reported also with the switch off.
- [ ] 16.11 The newest backup folder on the drive holds `packages.txt` and `packages-aur.txt`; `pacman -S --needed - < packages.txt` (as root) offers nothing new on the same system.
- [ ] 16.12 *Keep backups › For a month* with older backups on the drive: after the next run they are gone, the newest three stay. A nearly full stick with *Make room* on: the oldest backups go before the run.
- [ ] 16.13 On Omarchy the page ends with *Omarchy looks after the system* and a plausible time for the last system snapshot (compare `sudo snapper -c root list`). `omarchy-snapshot create` and an `omarchy-update` behave as before; `/.snapshots` and `~/.snapshots` do not appear inside a backup.
- [ ] 16.14 Choosing a folder under `/` on the system disk (for instance `/var/backups`) as destination shows the warning that snapshots are taken of this place.

## 17. Skins

- [ ] 17.1 Sidebar › Skins: the first card is *Follow Omarchy* with the name of the theme that is on, and it carries the ring and the tick. Every theme of `omarchy-theme-list` has a card.
- [ ] 17.2 Click another card: omafile changes colours (light or dark too) at once, in every open omafile window. The terminal, the bar, Hyprland's borders and the wallpaper do **not** change; `cat ~/.local/state/omarchy/current/theme.name` still names the old theme.
- [ ] 17.3 Close omafile and start it again: it still wears the skin. `~/.config/omafile/omafile.conf` holds `skin = <name>`.
- [ ] 17.4 With a skin on, change the Omarchy theme from Omarchy's menu: the desktop changes, omafile keeps its skin. The *Follow Omarchy* card now shows the new theme's name.
- [ ] 17.5 Click *Follow Omarchy*: omafile wears the desktop's theme again and changes with it.
- [ ] 17.6 Right click a picture › Create Skin from Picture…: the preview shows the picture's colours; Dark / Light and the accent dots change it; *Save and Use* puts it on omafile only. The folder is in `~/.config/omafile/skins/`, not in `~/.config/omarchy/themes/`, and Omarchy's theme menu does not list it.
- [ ] 17.7 `Ctrl+Z` right after saving, or right click › Move to Trash on an own skin that is not on: the folder is in the trash. An Omarchy theme's card has no such entry.
- [ ] 17.8 Delete the folder of the skin that is on (in a terminal) and start omafile: it follows Omarchy again, without an error.

## 18. Captures (needs Omarchy)

- [ ] 18.1 `Print`, select an area: within a second the screenshot pops into Sidebar › Captures under *Today* with the accent ring.
- [ ] 18.2 Drag a card into a browser upload field, a chat and a Nautilus/omafile window: the file arrives.
- [ ] 18.3 *Copy* on a screenshot, paste into a chat (picture) and into a folder (file).
- [ ] 18.4 *Draw on it* opens Omasnap's editor with the screenshot (Satty on Omarchy before 4); after saving, the card shows the drawing.
- [ ] 18.5 `Alt+Print`, record a few seconds, stop: the recording appears with its length; resting the pointer on it flips through the stills; *Save as GIF* writes a GIF beside it.
- [ ] 18.6 With `OMASNAP_SCREENSHOT_DIR` set to another folder, new screenshots are found there.
- [ ] 18.7 Bar button, right click › *Copy the newest capture*: a notification, and paste works. `omafile --captures` opens the page.

## 19. First start

- [ ] 19.1 On a machine (or user) where omafile never ran: after `install.sh` / the package, the first window shows the tour; the application icon is on the first stop.
- [ ] 19.2 *Skip the Tour* closes it; starting omafile again shows no tour. `~/.config/omafile/omafile.conf` holds `tour = seen`.
- [ ] 19.3 Upgrading an existing installation to this version: no tour appears.
- [ ] 19.4 The first start is not a window (bar button › *Copy the newest capture*, or a browser's *Show in folder*): the tour comes with the first window that opens afterwards.
- [ ] 19.5 Swiping on a touchpad moves between the stops; with animations off (`gsettings set org.gnome.desktop.interface enable-animations false`) the stops change without motion.

## 20. Radio (needs sound and the internet)

- [ ] 20.1 `Ctrl+Alt+O`: the page shows *Electronic* and *Tech and hacking news*. A click on *SomaFM Groove Salad*: music within a few seconds, the bar at the top names the song, the card has the accent ring.
- [ ] 20.2 `F8`: Now Playing shows the station's cover, the song and *omafile Radio*; the equalizer moves. The mini player in the sidebar shows the same.
- [ ] 20.3 The keyboard's play / pause key pauses and resumes; the next-track key changes to the next station. Omarchy's audio panel shows the radio as the playing source.
- [ ] 20.4 A click on *Darknet Diaries*: the newest episode plays; the progress bar in Now Playing can be dragged; *Next* plays the episode before it.
- [ ] 20.5 *Add Station* with the address of another stream (for example a `.pls` from a station's website): it appears under *My stations* and plays. With a podcast's feed address and no name: the name comes from the feed, the card says *Podcast*.
- [ ] 20.6 Remove a built-in station, then the undo arrow at the top: it is back.
- [ ] 20.7 Close the window while a station plays: the music goes on, the media keys still work. Open omafile again: the Radio page shows what plays. *Stop* ends it, and no `mpv` process is left (`pgrep -a mpv`).
- [ ] 20.8 With the network cable out, a click on a station: after a moment a notification says the address does not answer; nothing hangs.
- [ ] 20.9 Bar button, right click › *Radio* opens the page.

## 21. Updates (needs the internet)

- [ ] 21.1 With an omafile older than the one on GitHub: a few seconds after the first window, the notification *omafile X is available* appears and stays. Starting omafile again the same day shows no second notification.
- [ ] 21.2 Menu › Update omafile…: the dialog names both versions and what will run (`cd … && git pull --ff-only && ./install.sh` after `install.sh`).
- [ ] 21.3 *Update Now*: the window shows *Fetching*, then *Building <crate>* with the output running through, then *omafile is updated*. This takes a few minutes; omafile stays usable meanwhile.
- [ ] 21.4 *Restart omafile*: the window closes and comes back as the new version with the same tabs; *Help › About* shows the new number. Only one omafile is running (`pgrep -c omafile`).
- [ ] 21.5 Menu › Update omafile… again: *omafile X is the newest version*; *Update Anyway* runs the same steps once more.
- [ ] 21.6 Without `cargo` on the PATH (rename it for the test): the update stops, the window says it did not go through and shows the line about cargo; omafile is unchanged. *Run in a Terminal* opens a terminal with the same steps.
- [ ] 21.7 Close the update window while it builds: the build goes on, and a notification with *Restart* appears when it is done.
- [ ] 21.8 *Skip This Version*: no notification for that version on the following days; Update omafile… still offers it.
- [ ] 21.9 Preferences › Updates off: no request is made at start (`~/.local/state/omafile/update` keeps its old `checked` time). Update omafile… still works.
- [ ] 21.10 Without a network: no notification, no error at start; Update omafile… says it could not ask; `omafile --check-update` exits with 1.
- [ ] 21.11 Installed as a package: *Update Now* opens a terminal with `yay -S <package>`.

## 22. Playing files (on a stock Omarchy, without the GStreamer plugins)

- [ ] 22.1 Click the play badge on an MP3, a FLAC, an Ogg and an M4A: each plays within a second or two, and **no preview opens**. The mini player appears in the sidebar.
- [ ] 22.2 `F8`: Now Playing shows the cover from the file (or `cover.jpg` beside it), title, artist and album from the tags; pause, seeking and the media keys work.
- [ ] 22.3 A second click on the badge of the song that plays pauses it; a third goes on. A click on another song's badge switches to it. Browsing to another folder does not stop it.
- [ ] 22.4 Click the play badge on an MP4: mpv opens in its own window and plays; no preview opens.
- [ ] 22.5 `Space` on a song: Quick Look opens and it plays; the button pauses, dragging the bar seeks, the time counts. `←`/`→` play the neighbours. `Esc` closes the preview and the music stops.
- [ ] 22.6 Start a song with the badge, then `Space` on the same song and `Esc`: it keeps playing (the preview did not start it).
- [ ] 22.7 Double click (or `Enter`) on a song, a video, a picture, a PDF and a text file: each opens in its default application at once, without a chooser dialog.
- [ ] 22.8 Every FLAC, M4A, Opus and WAV file in the music folder shows the play badge, in the list and in the grid.
- [ ] 22.9 `Space` on a file opens the preview; `Space` again closes it. Ten times in a row, also quickly, on a picture, a song and a PDF: it always ends the way the count says, and nothing happens to a file behind it.
- [ ] 22.10 The mouse's thumb buttons go back and forward through the folders; on the Radio page, back returns to the files.

## 23. Drives (needs a USB stick you can erase)

- [ ] 23.1 Plug in a stick: right click it in the sidebar › *Properties*: device, size, used and free, file system, label, USB, removable are right (compare `lsblk -f`).
- [ ] 23.2 *Format…*: choose exFAT and a name, switch *Erase everything on it* on, *Format*: the polkit dialog asks for the password; afterwards the stick mounts again empty with the new name (`lsblk -f`). Without the switch the *Format* button stays off.
- [ ] 23.3 Right click the root partition in the sidebar (if listed) › *Format…*: refused with the message about the system disk. A whole disk with partitions is refused too.
- [ ] 23.4 Backup › *Leave out hidden folders and files* on, then *Back Up Now*: the backup has no `.config`, `.cache`, `.local` at the top of the home, but `Projects/.git` inside a project is there.
- [ ] 23.5 Preferences › Animations off: folders and panels appear without fades; on again, they fade.
- [ ] 23.6 Play a song or the radio, close every omafile window: the sound stops and no `mpv` is left (`pgrep mpv`).
- [ ] 23.7 `./uninstall.sh` on a machine where Nautilus (or another file manager) was the default before `install.sh`: `xdg-mime query default inode/directory` names it again.

## 24. Issues 8 to 10

- [ ] 24.1 Backup page with several backups on the drive: *Delete Older Backups…* › *Keep the newest three* removes the rest; the free space of the drive grows (`df`). The trash button on one row removes that one.
- [ ] 24.2 With Bitwarden's SSH agent on and no `SSH_AUTH_SOCK` in the shell omafile was started from: *Connect to Server…* to a host whose key is in Bitwarden opens it (Bitwarden asks to approve). Preferences › Servers shows the socket in the field's tooltip.
- [ ] 24.3 A host in a file pulled in by `Include` in `~/.ssh/config` (also one with `ProxyCommand cloudflared access ssh`): it is listed under Servers in the sidebar and connects.
- [ ] 24.4 Quick Look on a PDF of fifty pages: the arrow turns pages without a pause after the first, the label shows `n / 50 …` while a page is made, ↑ ↓ pressed quickly end on the right page.
- [ ] 24.5 On a machine without omafile: `omarchy plugin add … --enable`, click the bar button: Omarchy's floating terminal builds and installs omafile; afterwards the button opens the file manager and *Install omafile* is gone from its menu.
