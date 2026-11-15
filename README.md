`omarchy` `omarchy-plugin` `hyprland` `wayland` `linux` `file-manager` `gtk4` `libadwaita` `rust` `sftp` `scp` `quickshell` `tags` `thumbnails` `pdf-preview` `git` `gocryptfs` `encryption` `command-palette` `vte` `terminal` `python` `venv` `arch-linux`

<div align="center">

<img src="data/icons/io.github.whogotpwned.Omafile.svg" width="128" height="128" alt="omafile icon">

# omafile

**The file manager that feels like part of Omarchy.**

GTK 4 · libadwaita · Rust · theme-aware · Finder views · terminal inside · git inside · Python inside

[![Version](https://img.shields.io/badge/version-0.34.1-f7768e)](CHANGELOG.md)
[![CI](https://github.com/whogotpwned/omafile/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/whogotpwned/omafile/actions/workflows/ci.yml)
[![Omarchy plugin](https://img.shields.io/badge/Omarchy-shell%20plugin-7aa2f7)](#bar-button)
[![GTK 4 + libadwaita](https://img.shields.io/badge/GTK%204-libadwaita-9ece6a)](#how-it-follows-omarchy)
[![Rust](https://img.shields.io/badge/Rust-2021-e0af68)](Cargo.toml)
[![Arch package](https://img.shields.io/badge/Arch-PKGBUILD-ad8ee6)](PKGBUILD)
[![Tests](https://img.shields.io/badge/tests-125%20passing-73daca)](#development)
[![License: MIT](https://img.shields.io/badge/License-MIT-565f89)](LICENSE)

<img src="docs/screenshot-hero.png" alt="Two omafile windows in Tokyo Night. Front left: grid view with thumbnails for photos, a GIF, a video, eBook covers, a PDF and a song, the preview pane, an unlocked and a locked vault and an iPhone in the sidebar and the mini player at its bottom. Right: the Now Playing view with cover, live spectrum and transport controls." width="900">

<sub>Two omafile windows, captured separately and arranged on a wallpaper. More in motion: <a href="docs/nowplaying.gif">Now Playing as a GIF</a>.</sub>

</div>

omafile is a native file manager for [Omarchy](https://omarchy.org) and an
Omarchy shell plugin that puts it on the bar. Colours, accent, light or dark
mode and the icon theme come from the active Omarchy theme and follow along
live when you switch. Below the files sits your shell, next to them your git
status, and every panel moves the way Hyprland moves.

```sh
git clone https://github.com/whogotpwned/omafile && cd omafile
sudo pacman -S --needed rust vte4            # the two things stock Omarchy lacks
./install.sh --all                           # binary, launcher, default app, Super+Shift+F
omarchy plugin add https://github.com/whogotpwned/omafile.git --enable   # bar button (optional)
```

<div align="center">

[Highlights](#highlights) · [Features](#features) · [Shortcuts](#keyboard-shortcuts) · [Command line](#command-line-and-launchers) · [Install](#install) · [Bar button](#bar-button) · [Omarchy](#how-it-follows-omarchy) · [Publishing](#publishing-as-an-omarchy-plugin) · [Development](#development) · [Changelog](CHANGELOG.md)

</div>

---

## Highlights

<table>
<tr>
<td width="33%"><img src="docs/screenshot-terminal.png" alt="terminal panel"><br><b>Terminal panel</b><br><sub>Your shell under the files, follows every folder, activates Python venvs. <code>Ctrl+`</code></sub></td>
<td width="33%"><img src="docs/screenshot-git-commit.png" alt="git commit"><br><b>Git without a terminal</b><br><sub>Badges, click to stage, commit dialog, branch switcher, coloured diffs.</sub></td>
<td width="33%"><img src="docs/screenshot-palette.png" alt="command palette"><br><b>Command palette</b><br><sub>Every action, folder, project command and bulk rename behind <code>Ctrl+K</code>.</sub></td>
</tr>
<tr>
<td><img src="docs/screenshot-thumbs.png" alt="thumbnails"><br><b>Previews in the icon</b><br><sub>Text pages, PDF pages, video frames, cover art. Space opens Quick Look and plays music.</sub></td>
<td><img src="docs/screenshot-permissions.png" alt="permissions"><br><b>Permissions in plain words</b><br><sub>“Owner can read and write…”, check boxes, octal, owner and group. Undoable.</sub></td>
<td><img src="docs/screenshot-vault.png" alt="encrypted folder"><br><b>Encrypted folders</b><br><sub>gocryptfs vaults you can sync anywhere and unlock with a password.</sub></td>
</tr>
<tr>
<td><img src="docs/screenshot-columns.png" alt="column view"><br><b>Finder views</b><br><sub>Miller columns, gallery with filmstrip, groups by kind / date / size / tag, <code>Ctrl+scroll</code> zoom.</sub></td>
<td><img src="docs/screenshot-bindings.png" alt="bindings overlay"><br><b>Every binding, searchable</b><br><sub><code>Ctrl+?</code> lists all shortcuts, gestures and menu entries, generated from the real table; <code>F1</code> is Help with all features and the version.</sub></td>
<td><img src="docs/screenshot-venv-reqs.png" alt="python requirements"><br><b>Python aware</b><br><sub>venv badge, requirements ✓/✗ against the venv, create / install / freeze from the menu.</sub></td>
</tr>
</table>

---

## Features

### Browse and preview

| | |
|---|---|
| ![list](docs/screenshot-list.png) | **List and grid views** with sortable columns, rubber-band and multi-selection, live reload when a folder changes. **Hidden files** toggle with the eye button or `Ctrl+H`; hidden items are dimmed, italic and greyed, the status line counts them while hidden. **Zoom** the grid with `Ctrl+Plus` / `Ctrl+Minus` / `Ctrl+scroll`, `Ctrl+0` resets. Every icon and thumbnail sits in a tile of the same size: photos, videos and album art fill it, pages and book covers are shown whole on a faint card, so rows and columns line up whatever the folder holds. ![grid](docs/screenshot-grid.png) |
| ![columns](docs/screenshot-columns.png) | **Column view** (`Ctrl+3`), Finder's Miller columns: every folder on the way from home is a column, the last one is the live folder, a selected file opens a preview column at the end. `←` and `→` move between columns, `Enter` opens. |
| ![gallery](docs/screenshot-gallery.png) | **Gallery view** (`Ctrl+4`): a large preview with a filmstrip of thumbnails underneath, metadata beneath the picture. The header button cycles list → grid → columns → gallery. |
| ![groups](docs/screenshot-groups.png) | **Groups** (menu › Group By): sections by kind (Folders, Images, PDF documents, eBooks, Documents, Code and config, Music, Videos, Archives), by date (Today, Yesterday, Previous 7 days…), by size or by tag, each with its count; the choice is remembered. |
| ![thumbnails](docs/screenshot-thumbs.png) | **Previews in the icon**, like Finder and Explorer: text and source files show a page with their first lines, images and SVGs their picture, PDFs their first page, videos a frame (`ffmpegthumbnailer`, else `ffmpeg`), music its cover art, theme folders their `preview.png`. Everything decodes off the main thread and is cached; credential files are never rendered. |
| ![play badge](docs/screenshot-play-badge.png) | **Play in place**: songs and videos carry a round play badge over their icon. **A click on it just plays**: no preview opens. A song plays through omafile's `mpv` player (the one the radio uses) and shows in the sidebar's mini player and in *Now Playing* (`F8`) **with the cover from the file** (the picture inside it, else a `cover.jpg` / `folder.jpg` beside it), its title, artist and album from the tags; a second click on the badge pauses it, and it keeps playing while you browse on. A video opens in the video player's own window. `Space` opens Quick Look as before: there the song plays with its cover, a play button, a position bar to drag and the time, `←`/`→` walk the album, and closing the preview ends what it started. Every format mpv plays works (MP3, FLAC, Ogg, Opus, M4A, WAV, …), whatever GStreamer plugins are installed. Without `mpv`, GTK's own player plays inside the preview, as far as its plugins go. |
| ![quick look](docs/screenshot-quicklook.png) | **Quick Look** (`Space`), as on macOS: a large preview without opening the file. **GIFs and animated WebP play** (a click on the picture pauses; icons in the list stay still), PDFs with page count and **page turning** (`↑`/`↓`, the wheel, or the ‹ › buttons under the page), images, text, folders with item count, git diffs for changed files. `←`/`→` move through the folder, `Space` or `Esc` closes. The **preview pane** (`F3`) is the persistent sidebar version of the same thing; there `Alt+PgUp` / `Alt+PgDn` turn the pages. PDF pages are kept once rendered and the next page is rendered ahead, so turning pages is instant; a page that is still being made shows as the old one dimmed with `3 / 12 …`. |
| ![streaming](docs/screenshot-streaming.png) | **Smooth under load**: folders stream in while they are still being listed (a 30k-file folder shows its first rows at once), skeleton rows stand in for slow listings, and a real crossfade carries you from folder to folder. Thumbnails go through the freedesktop cache in `~/.cache/thumbnails` (shared with Nautilus and Loupe), the rows on screen decode first and recycled cells are skipped. Local subfolders are prefetched, the gallery decodes its neighbours ahead, remote listings are cached and a dropped SFTP share is remounted and retried on its own. |
| ![view memory](docs/screenshot-view-memory.png) | **Remembered per folder**: list or grid, sort order, grouping and icon size come back when you return to a folder (`~/.config/omafile/views`, Preferences › *Remember view per folder*). **Touchpad**: two-finger swipe goes back and forward, pinch zooms the grid, kinetic scrolling everywhere. **Drag & drop**: the list auto-scrolls near its edges, tabs and breadcrumbs are spring-loaded and accept drops, several items drag as a stack with a count badge. Toasts of the same kind merge instead of stacking, errors carry a *Retry* button, the window title shows the transfer percentage, and every animation obeys the system's reduced-motion setting. |
| ![shelf](docs/screenshot-shelf.png) | **Shelf** (`Ctrl+Shift+S`, context menu › *Add to Shelf*, or drop files onto it): a small floating window that collects files from any folder, like Dropover or Yoink. Drag them out together, or *Copy Here* / *Move Here* into the folder omafile shows. The shelf survives a restart (`~/.local/state/omafile/shelf`). `Ctrl+Shift+B` shows or hides it; a Hyprland `windowrule = float, title:^(Shelf)$` keeps it floating. |
| ![treemap](docs/screenshot-treemap.png) | **Disk usage map** (`Ctrl+Alt+U`, menu, or the context menu of a folder): the folder as a squarified treemap, two levels deep, sizes in every box. Click zooms into a folder, `Backspace` goes up, double click opens it in omafile, right click offers *Open*, *Reveal* and *Move to Trash* (undoable). Scanning runs off the main thread and can be cancelled by closing the dialog. |
| ![rules](docs/screenshot-rules.png) | **Folder rules** (`Ctrl+Alt+R`), Hazel style: for the folder on show, "name matches *.pdf, older than 7 days → move to ~/Documents/Invoices", "*.iso → red tag", "*.tmp → trash", "screenshots → sort into YYYY-MM folders", or "run a command with $FILE". Each rule has a switch; *Run Now* applies them at once. Rules run when omafile starts and a few seconds after something lands in a watched folder; moves, copies, tags and trashing go into the undo journal. Stored in `~/.config/omafile/rules`. |
| ![duplicates](docs/screenshot-duplicates.png) | **Find duplicates** (`Ctrl+Alt+F`): files below the folder with the same size and SHA-256, grouped with the wasted space. One copy per group stays unticked (*keep the oldest / newest / shortest path*), *Move Ticked to Trash* removes the rest in one undoable step. Only size collisions are hashed, so large trees scan quickly. |
| ![devices](docs/screenshot-devices.png) | **Plug it in, it is there**: USB sticks, SD cards, external disks and iPhones appear under *Devices* the moment they are plugged in, are mounted on their own (Preferences › *Mount drives and phones when plugged in*) and get a toast with *Open*. A drive that is not mounted yet shows a + and mounts on click. The eject button on the row (or the context menu) ejects removable media so it is safe to pull; unplugging removes the entry, moves tabs that were inside back home and says so in a toast. Through GVFS, so SMB, SFTP and MTP mounts behave the same. |
| ![nearby](docs/screenshot-nearby.png) | **iPhone & iPad, three ways.** **Nearby** (`Ctrl+Alt+P`): omafile speaks the LocalSend protocol, so with the free LocalSend app on the phone (Settings › Encryption off) the iPhone appears under *iPhone & iPad* in the sidebar; drop files on it to send them, and files sent from the phone arrive after an *Accept* prompt in `~/Downloads` (or any folder you pick), with a *Show* button on the toast. **USB**: with `gvfs-afc` the phone mounts like a drive; *Import Photos* copies the camera roll into `Pictures/iPhone/YYYY-MM`, converts HEIC to JPEG (libheif or ImageMagick), skips what was imported before, undoable; also `omafile --import-photos` and the bar menu. **No app at all**: *Share on Local Network* now serves a phone-friendly page with the selection to download **and** a drop zone / picker that sends photos straight into the folder on show; scan the QR code with the camera. Omarchy's firewall lets only port 53317 in (it is opened for LocalSend), so omafile listens there and serves the share page on the same port under a private path; nothing has to be opened by hand. |
| ![ebooks](docs/screenshot-ebook.png) | **eBooks**: EPUB, comic archives (CBZ / CBR) and FictionBook show their **cover** in list, grid and preview, the preview and Properties list title, author, series, publisher, year, language, ISBN and chapter count, and the page turner pages from the cover into the **chapters** (text) or comic pages (`↑` `↓` in Quick Look). Context menu › *eBook*: *Open in Reader* (foliate, Calibre viewer, KOReader, Okular), *Rename from Metadata* (`Author - Title (Series 1).epub`, undoable), *Send to eReader* (Kindle `documents/`, Kobo, Tolino, PocketBook… when plugged in) and *Convert to* EPUB / MOBI / AZW3 / PDF with Calibre's `ebook-convert`. Covers go through the shared thumbnail cache; everything is read with `bsdtar`, no Calibre needed for reading. |
| ![now playing](docs/screenshot-nowplaying.png) | **Now Playing** (`F8`): whatever plays on this computer, be it a YouTube tab in the browser, Spotify or mpv (anything that speaks MPRIS), shows up in omafile. While a player exists, a small **live equalizer** sits in the header and a **mini player** at the bottom of the sidebar (cover, title, its own equalizer, previous / play-pause / next, progress). Everything moves: the mini player slides up and glows once when music starts, the cover cross-fades between tracks and nods with the bass, buttons bounce, and both slide away when the player quits. `F8` or a click slides in the **full view**: the cover with a halo that breathes with the bass over a backdrop in the cover's colours, a 44-band **spectrum** with falling peaks and a reflection, seek bar, shuffle, repeat, volume, a chooser when several players run and a button that brings the player to the front. Keys there: `Space` play / pause, `←` `→` seek, `↑` `↓` volume, `N` / `P` next / previous, `Esc` back to the files. The spectrum follows the real sound through `parec` / `pw-record` (only while the view is open, nothing is stored) and falls back to a generated animation; both can be switched off in Preferences › Now Playing. ![mini player](docs/screenshot-nowplaying-mini.png) ![in motion](docs/nowplaying.gif) |
| ![radio](docs/screenshot-radio.png) | **Radio** (`Ctrl+Alt+O`, sidebar › *Radio*): **internet radio and podcasts** where the files are. Ten stations of electronic music (SomaFM: Groove Salad, DEF CON Radio, Space Station Soma, Drone Zone, cliqhop and more) and eight **tech and hacking news** podcasts (Security Now, Darknet Diaries, Risky Business, SANS Internet Stormcast, Hacker Public Radio, Changelog News, Logbuch:Netzpolitik, Chaosradio) are there from the start. **Add Station** takes any address: a stream, a `.pls` / `.m3u` playlist, or a podcast's feed; omafile asks the address what it is and finds the name by itself. Stations can be changed, removed and sorted into genres of your own; the built-in ones come back with one click. A click on a card plays; a stream shows the song it names, a podcast plays its newest episode and *Next* walks back through the older ones. **It plays in the player that is already there**: the radio announces itself as a media player (MPRIS), so it shows in *Now Playing* (`F8`) with its cover and the equalizer, in the sidebar's mini player, on the media keys and in every bar widget that shows what plays. It plays on while you browse; *Stop* (on the page, in the palette, or the sidebar entry's menu) ends it, and so does **closing the last omafile window**: what omafile started, omafile ends. Playback is done by `mpv`, which Omarchy ships. `omafile --radio` opens the page; the bar button's menu has the entry too. |
| ![pdf pages](docs/screenshot-pdf-pages.png) | **Multi-page documents**: a `‹ 2 / 3 ›` turner appears under the page in the preview pane and in Quick Look. Pages render on demand through poppler at the pane's resolution, so flipping through a long PDF never blocks the list. |
| ![tabs](docs/screenshot-tabs.png) | **Tabs** (`Ctrl+T`), **split view** (`F6`) with two sets of tabs and their own histories, drag files across sides or between a local and a remote tab. **Sessions** bring tabs, split, open terminal panels and window size back on the next start. |
| ![path completion](docs/screenshot-complete.png) | **Editable path bar** (`Ctrl+L`): the breadcrumb becomes a text field with the cursor at the end, folders complete as you type (`Tab` accepts, `↑`/`↓` pick, `Enter` opens). `~`, relative paths, `sftp://` and `user@host` all work. |
| ![search](docs/screenshot-search.png) | **Recursive search** (`Ctrl+Shift+F`): `fd` streams matches while it walks, results arrive in batches, the previous search is killed as you type on, and the final list is ranked. About 40 ms for a short query on a 5,300-file tree. **Smart folders** (`Ctrl+Alt+S`) save a search with glob and age as a sidebar entry. |
| ![content search](docs/screenshot-content-search.png) | **Full-text search**: the second toggle in the search bar hands the query to `ripgrep`, so you find the files that *contain* the words, streamed the same way (`.git` skipped, 8 MB per file cap). |
| ![code preview](docs/screenshot-code-preview.png) | **Quick Look renderers**: source code with syntax highlighting (`bat`), Markdown with headings, lists, links and code, CSV / TSV as an aligned table, JSON formatted by `jq`, font files as a specimen (ImageMagick). Plain text stays plain. |
| ![media facts](docs/screenshot-media-facts.png) | **Metadata where you look**: images show dimensions, format, camera, date taken and exposure (EXIF); audio and video show codec, sample rate, channels, resolution, frame rate, bitrate and tags, in the preview, Quick Look and the *Media* group of Properties. |
| ![backup](docs/screenshot-backup.png) | **Backup to another drive** (`Ctrl+Alt+K`), Time Machine style. The sidebar has a **Backup** row that always says when the last backup ran (*Backup · 2 h ago*), shows the percentage while one runs and turns into a warning when backups are overdue or failed. The page behind it shows the status with the clock and its arrow (it turns while a backup runs), the **drive** with its free space, the **recent backups** with what each one copied, and the settings: which folders (your home folder by default), what to leave out (caches, the trash and build folders by default; your own names and folders), and **how backups are made**: hourly, daily, weekly or only by hand, at which **time of day** and on which day, **only on mains power**, **how long backups are kept** (a month to a year, or as long as there is room), whether the oldest make room when the drive runs full, and a notification when one has finished. Every backup is a **complete folder tree** you can open and copy from; files that did not change are hard links to the backup before and take no space. Old backups thin out by themselves: all of the last day, one a day for a month, one a week beyond. A **systemd user timer** asks every ten minutes whether a backup is due, also when omafile is closed; one that could not run (computer off, drive away, on battery) is made up for as soon as it can (omafile recognises the drive by its file system, wherever it gets mounted). An interrupted backup is continued, not started over. *Earlier Versions* reads the backups too, so a file can be restored from the drive with the same dialog. The page warns when the destination is on the same disk as your files, and when it is formatted as FAT / exFAT (no hard links: every backup is a full copy). No rsync, no extra tool: the copying is built in. **Next to Omarchy, not across it:** Omarchy snapshots the *system* before every update (snapper, root only, a handful, on the same disk) and leaves `/home` alone on purpose; this backup is the other half, your own files on another drive with a history. Snapshot folders are never copied, omafile never calls snapper or touches Omarchy's snapshots, and the page says who looks after what and when the last system snapshot was made. Beside each backup lie `packages.txt` and `packages-aur.txt`: fresh Omarchy install + home folder from the backup + `sudo pacman -S --needed - < packages.txt` and the computer is back. ![running](docs/screenshot-backup-running.png) ![settings](docs/screenshot-backup-settings.png) Every backup in the list has a trash button; *Delete Older Backups…* above the list keeps only the newest one or three, or clears the drive, when it has run full. |
| ![earlier versions](docs/screenshot-versions.png) | **Earlier versions** (`Ctrl+Alt+H`): Omarchy snapshots the system with snapper so an update can be rolled back, and leaves `/home` alone on purpose. omafile fills that gap the other way round: with **hourly Btrfs snapshots of your home folder**, every file keeps its history, and single files are copied back out of a snapshot; nothing is ever rolled back. For a file the dialog lists its distinct earlier states (told apart by size and date, however many snapshots hold them) with *Compare* against the current one, *Restore a Copy* (placed next to it with the date in its name) and *Restore* (in place; what was there goes to the trash). For a folder it lists the snapshots to look into (read-only) or compare with now, and everything that was **deleted from the folder** with a *Restore* button each. *Snapshot Now* takes one before a risky change. Turning it on is one dialog: it explains what happens, shows the exact commands (a snapper configuration for the subvolume, an hourly timeline pruned automatically, read access for your user) and runs them in a terminal, where `sudo` asks for your password once. Works wherever snapper keeps snapshots, not only for `/home`. ![deleted files](docs/screenshot-versions-folder.png) |
| ![show in folder](docs/screenshot-show-in-folder.png) | **The system's file manager**: omafile answers `org.freedesktop.FileManager1`, the D-Bus interface behind *Show in folder* in browsers, download managers and editors: the folder opens in a new tab with the file selected (or its properties, when the program asks for those). Preferences › Default file manager › *Make Default* also opens folders from other programs in omafile and writes a small D-Bus service file into your own data directory, so that *Show in folder* starts omafile when it is not running; *Undo* puts the previous file manager back. While files are being copied or moved omafile holds a **sleep and idle inhibitor** with systemd-logind (hypridle honours it), so a long transfer is not cut short by suspend. |
| ![help](docs/screenshot-help.png) | **Help** (`F1`): one dialog with three pages and one search field. **Features** is a tour of what omafile can do, grouped by area; every entry says how to reach it (its shortcut or the menu it lives in) and, where nothing can go wrong, has an *Open* button that takes you there. **Shortcuts** is the full list of bindings. **About** shows the **version**, what is new in it (taken from the changelog built into the program), which optional tools were found on this computer with a tick or a cross, and where settings, state and caches are kept. The version is also in the corner of the dialog and in `omafile --version`. ![about](docs/screenshot-help-about.png) |
| ![bindings](docs/screenshot-bindings.png) | **All bindings in one place** (`Ctrl+?`, or the *Shortcuts* page of Help): a searchable overlay of every shortcut, gesture and menu entry with keycaps, starting with the Hyprland key that opens omafile. Generated from the accelerator table, kept complete by a test, printable with `omafile --print-bindings`. |

| ![captures](docs/screenshot-captures.png) | **Captures** (`Ctrl+Alt+G`, sidebar › *Captures*): the **screenshots and screen recordings Omarchy makes**, as a film strip by day (*Today*, *Yesterday*, …). omafile reads the folders Omarchy writes to (`~/Pictures/Screenshots` or `OMASNAP_SCREENSHOT_DIR` on Omarchy 4, the Pictures folder itself and `OMARCHY_SCREENSHOT_DIR` on older releases; `OMARCHY_SCREENRECORD_DIR` or Videos for recordings) and watches them: **a new capture pops in by itself**. Every card can be **dragged straight into another program** (a chat, a mail, a document). The buttons that appear under the pointer: **Copy** (a screenshot goes to the clipboard as a picture *and* as a file), **Draw on it** (Omasnap, Omarchy 4's own screenshot editor; on older releases Satty, started exactly the way Omarchy's screenshot script started it, or `OMARCHY_SCREENSHOT_EDITOR`), **Save as GIF** for a recording, **Share** on the local network, **Trash** (with Undo). A recording **flips through its stills** while the pointer rests on it and shows its length. Right click adds Open, Trim…, Create Theme from Picture…, Add to Shelf and Show in Folder. `omafile --copy-capture` puts the newest capture on the clipboard (for a key binding or the bar button). Taking the captures stays Omarchy's job: `Print` and `Alt+Print` as before. |

### Files and operations

| | |
|---|---|
| ![conflict](docs/screenshot-conflict.png) | **One queue for everything**: paste, drop, Copy To, Move To and dual-pane commands share a queue with a progress banner and *Cancel*. An existing target asks *Replace*, *Skip*, *Keep Both* or *Cancel*, with sizes and dates and *apply to all*. Folders copy file by file so cancelling and progress work for them too. |
| ![undo](docs/screenshot-undo.png) | **Undo and redo** (`Ctrl+Z`, `Ctrl+Shift+Z`) for move, copy, paste, rename, batch rename, duplicate, new items, trash, tags, permissions, ownership, image conversions and templates. Every toast carries an Undo button. |
| ![rename](docs/screenshot-rename.png) | **Rename in place** (`F2`) with the stem preselected, `Shift+F2` for the dialog. **Batch rename** on a multi-selection: `[name]`, `[ext]`, `[N]` / `[N:3]`, `[date]`, `[exif]`, `[artist]` `[title]` `[album]` `[track]`, plain or regex find/replace with `$1`, live preview and conflict detection. |
| ![bulk](docs/screenshot-bulk.png) | **Bulk commands in the palette**: `rename *.jpeg *.jpg`, `rename IMG_* holiday-*`, `chmod +x`, `touch a b`, `mkdir docs` typed into `Ctrl+K`. The row previews the effect, `Enter` runs it, `*` captures and reinserts, all undoable. |
| ![dual pane](docs/screenshot-dual-pane.png) | **Dual-pane commands**: in split view `Shift+F5` copies and `Shift+F6` moves the selection to the other side, Midnight Commander style. |
| ![compare](docs/screenshot-compare-dirs.png) | **Compare** (`Ctrl+Alt+D`): two files give a coloured unified diff, two folders a report of only-left, only-right and different. One item on each side of the split works too. |
| ![trash](docs/screenshot-trash.png) | **Trash with memory**: columns for deletion date and original location, `Ctrl+Shift+R` restores. The sidebar entry shows count and size, Preferences can delete items older than N days, and a drive below 5 % or 2 GB free gets a warning. |
| ![sizes](docs/screenshot-sizes.png) | **Folder sizes** (`Ctrl+Shift+U`) measured in the background and sorted by disk usage; Properties calculates a folder's size too. |
| ![archive](docs/screenshot-archive.png) | **Archives in place**: `Enter` on a `.zip` / `.tar.*` browses inside it through GVFS, *Extract Here* and *Compress…* stay in the menu. |
| ![image tools](docs/screenshot-image-resize.png) | **Image tools**: rotate, convert to PNG / JPEG / WebP, resize by width, height or percent, set as Omarchy wallpaper. New files are written next to the original and can be undone. |
| ![checksum](docs/screenshot-checksum.png) | **Checksums**: SHA-256 in Properties with a copy button; *Verify Checksum* compares against a `.sha256` / `SHA256SUMS` sidecar or a hash on the clipboard and says ✓ or ✗. |
| ![permissions](docs/screenshot-permissions.png) | **Permissions and ownership in plain words**: Properties explains who may read, write and run, shows `rw-r--r--` and `644`, and lets you change it with check boxes, an octal field, special-bit switches, a group picker and (as root) an owner picker. Folders get *Apply to Enclosed Files*. |
| ![multi properties](docs/screenshot-multi-properties.png) | **Properties for several items**: count, folders and files, total size (folders measured), kinds and shared tags, as "Get Info" on a multi-selection. |
| ![open with](docs/screenshot-open-with.png) | **Always Open With…**: pick an application for this file type and make it the default, applications that claim the type first. **Make Alias** creates a symbolic link next to the original, **Show Original** jumps to a link's target. **New Folder with Selection** (`Ctrl+Shift+M`) wraps the selected items into a new folder. |
| ![pdf tools](docs/screenshot-pdf-tools.png) | **PDF quick actions**: images → PDF, merge selected PDFs, split into pages, extract a page range (poppler, ImageMagick). **Video / Audio**: trim without re-encoding, make a GIF of the first ten seconds, extract the audio track, convert to MP3 / Opus / FLAC (ffmpeg). All outputs are new files, undo trashes them. |
| ![spring](docs/screenshot-spring.png) | **Spring-loaded folders**: hover a folder (or a sidebar place) while dragging and it opens after a moment, so a drop can go several levels deep in one move. **macOS keys** in Preferences: `Enter` renames, `Ctrl+O` / `Ctrl+↓` opens, `Ctrl+↑` goes up. |
| ![vim keys](docs/screenshot-vim-keys.png) | **Vim keys** (Preferences › Keys): `h` parent, `l` open, `j` / `k` move, `gg` / `G` first and last, `/` filter, `:` palette, `dd` trash, `yy` / `p` / `x` copy, paste, cut, `u` undo. One master switch, one switch per group, so `hjkl` can stay on while `dd` stays off. They act only while the file list has focus; text fields and the terminal never see them. |
| ![templates](docs/screenshot-templates.png) | **New from Template**: `~/Templates` entries plus built-in scaffolds for a Rust crate, a Python project, an Omarchy shell plugin, a Hyprland snippet and a static web page. |

### Developer

| | |
|---|---|
| ![terminal](docs/screenshot-terminal.png) | **Terminal panel** (`` Ctrl+` `` or `F7`): your login shell in a VTE terminal docked under the files. It opens in the folder you look at and follows along; with fish, zsh or an OSC 7 bash prompt a `cd` in the terminal moves the file view too. Same colour mapping Omarchy applies to Alacritty, `Ctrl+Shift+C`/`V`, one terminal per tab. |
| ![git](docs/screenshot-git.png) | **Git awareness**: status badges per row (`M` `?` `A` `D` `!`), folders inherit the strongest state, status line with `repo on branch · 1 modified · 2 untracked` and a branch button. |
| ![git commit](docs/screenshot-git-commit.png) | **Git without a terminal**: click a badge to stage or unstage, *Git › Stage / Unstage / Discard Changes…*, *Commit…* (`Ctrl+Alt+C`) with summary and body, branch switcher (`Ctrl+Alt+B`) that creates branches too. Errors arrive as one-line toasts. |
| ![diff](docs/screenshot-diff.png) | **Diff preview**: changed files show their coloured `git diff` in the preview pane and Quick Look, index diff appended, `+`/`−` count underneath. |
| ![palette](docs/screenshot-palette.png) | **Command palette** (`Ctrl+K`): fuzzy search over actions with their shortcuts, places, bookmarks, recent folders, SSH hosts, notes, templates and the project commands of the current folder. `> cargo test` runs anything in a terminal. |
| ![project](docs/screenshot-project.png) | **Project actions** for Cargo, npm, Python, Go, PKGBUILD, compose, Make / just, Omarchy plugins and git checkouts, plus your own from `.omafile.toml`. *Open in Editor* (`Ctrl+E`) uses `omarchy-launch-editor`. |
| ![venv](docs/screenshot-venv-terminal.png) | **Python virtual environments**: `.venv` / `venv` / `env` are recognised by `pyvenv.cfg` and show a flask badge with Python version, package count and tool (uv, virtualenv, venv); the status line summarises them. The terminal panel activates the venv when you enter the project and deactivates when you leave (`Ctrl+Alt+V` by hand, switchable in Preferences). |
| ![requirements](docs/screenshot-venv-reqs.png) | **Requirements at a glance**: `requirements.txt` and `pyproject.toml` list every requirement with ✓ version or ✗ missing against the venv. *Python* menu: Create venv (`uv venv`, else `python -m venv`), Install Requirements, Freeze, REPL, Add to .gitignore, Recreate; *Run in venv* on `.py` files. Moving a venv warns that it must be recreated. |
| ![containers](docs/screenshot-containers.png) | **Container volumes**: Docker and podman volumes whose mount point you can read appear under *Containers* (rootless podman always; Docker's live under `/var/lib/docker`, root-only). |

### Security and privacy

| | |
|---|---|
| ![vault](docs/screenshot-vault.png) | **Encrypted folders** with gocryptfs: *New Encrypted Folder…* creates `Name.gocryptfs` (ciphertext) next to `Name` (plaintext while unlocked). Unlock, lock, change password from the context menu; the password only travels through a pipe; the master key is shown once. The `.gocryptfs` folder is the thing to back up or sync. Details [below](#encrypted-folders-in-detail). |
| ![vault page](docs/screenshot-vault-locked.png) | **Vaults in the sidebar**: any number of encrypted folders, each with its own master password, listed under *Vaults*. *Add Vault…* creates a new one (name, place, password; `~/Vaults` unless you choose another folder, a USB stick works too) or lists one that exists already. A click on a locked vault puts a **large padlock** where the files would be and asks for the master password: a wrong one makes it shake its head, the right one swings the shackle open and the files appear. Unlocked vaults show a green open padlock and a button that locks them again; tabs inside step out first. Right click: change password, show the encrypted data, remove from the sidebar (the data stays). Files cannot be dropped on a locked vault. **Take it along**: *Export…* writes the vault into one file, `Name.gocryptfs.tar`; nothing is decrypted on the way, so the file is protected by the same master password. On the other computer *Add Vault… › Import from File…* (or *Import as Vault…* on the file) unpacks it into `~/Vaults` and shows its padlock. No password or key is stored, only the list of folders. ![unlocking](docs/vault.gif) |
| ![secrets](docs/screenshot-secrets.png) | **Secrets protection**: `.env`, `id_rsa`, `*.pem`, `*.key`, `*.p12`, `*.kdbx`, `credentials.json`, `.netrc`, `.npmrc`, `kubeconfig`, … get a key badge, a masked preview and a confirmation before they are copied. `.env.example` and `*.pub` are exempt. |
| ![share](docs/screenshot-share.png) | **Share** on your terms: *Copy scp Command*, or *Share on Local Network…* serves exactly the selection over HTTP from a scratch folder of links with a QR code, until you close the dialog. |

### Organise

| | |
|---|---|
| ![tags](docs/screenshot-tags.png) | **Tags**, Finder style: seven colours (`Ctrl+Alt+1…7`, `Ctrl+Alt+0` removes), dots in list and grid, each colour in use becomes a sidebar listing. Stored as GIO metadata plus an index, follow renames and moves. |
| ![notes](docs/screenshot-notes.png) | **Notes on files** (`Ctrl+Alt+M`): the same metadata field Nautilus uses, a speech-bubble badge with tooltip, searchable in the palette, which jumps to the file. |
| ![icon chooser](docs/screenshot-icon.png) | **Custom icons** per folder or file (`Ctrl+Alt+I`) from the icon theme or your own image; Nautilus shows the same icon. |
| ![smart](docs/screenshot-smart.png) | **Smart folders**: saved searches with name, root, glob and age under *Smart Folders* in the sidebar, newest matches first. |
| ![session](docs/screenshot-session.png) | **Sessions**: tabs, split, terminal panels and window size return on the next start (`omafile` without arguments). Off in Preferences if you prefer a clean window. |

### Omarchy and remote

| | |
|---|---|
| ![drive](docs/screenshot-drive.png) | **Drives**: right click a drive in the sidebar › **Properties** shows what `lsblk` knows: device, disk, make and model, how it is attached (USB, NVMe, SD slot; removable or not), size, used and free, file system, label, UUID and mount point. **Format…** erases a USB stick or card and writes a new file system (ext4, Btrfs, exFAT, FAT32, NTFS, XFS: whichever `mkfs` tools are installed) with a name of your choice. It goes through `udisksctl`, the daemon that mounts drives for the desktop, so the system asks for your password through Omarchy's polkit agent; omafile never runs `mkfs` itself, refuses the disk the system runs from, and formats partitions, never a whole disk that has some. |
| ![themes](docs/screenshot-themes.png) | **Omarchy theme folders**: in the file view, folders that hold an Omarchy theme show their `preview.png` as thumbnail, *Apply Omarchy Theme* (`omarchy-theme-set`), *Set as Wallpaper* (`omarchy-theme-bg-set`), *Export Omarchy Theme…* to `~/Downloads/<name>.tar.gz` and *Install as Omarchy Theme* from such an archive. |
| ![skins](docs/screenshot-skins.png) | **Skins** (`Ctrl+Alt+A`, sidebar › *Skins*): **a look of its own for omafile**. By default omafile wears the Omarchy theme that is on and changes with it; that is the first card, *Follow Omarchy*. Every other card is a skin: each theme Omarchy ships or you have installed, and the skins you made yourself, with its picture and its colours. **One click and omafile wears it. Only omafile**: the desktop, the terminal, the bar and every other program keep the theme Omarchy has on, and no Omarchy command is run. The choice is kept (`skin` in the preferences) and holds in every window; a click on *Follow Omarchy* goes back. Right click: Use This Skin, Open Folder, Move to Trash (your own skins). ![skin from picture](docs/screenshot-skin-from-picture.png) **A skin from any picture** (*New from Picture…*, or *Create Skin from Picture…* in a picture's context menu and the command palette): omafile takes the colours out of the picture, the tone of its dark or light areas for background and text, its vivid colours as **accents to choose from**, and the remaining colours so that they keep their meaning (red stays red) but lean towards the picture's shades. Every colour is shifted in lightness until it is readable on the background. A **small preview** shows the result live; **Dark / Light** switches the whole scheme. *Save* writes `~/.config/omafile/skins/<name>` with a `colors.toml`, the picture and a preview; *Save and Use* puts it on at once. `Ctrl+Z` removes the skin again. The folder has the format of an Omarchy theme, so a skin you like can be copied to `~/.config/omarchy/themes` and turned on there with Omarchy's own menu, if you ever want the whole desktop in it; omafile does not do that for you. |
| ![light](docs/screenshot-light.png) | **Theme following**: the same build after `omarchy theme set "Catppuccin Latte"`, light window and blue folders without a restart. |
| ![sftp](docs/screenshot-sftp.png) | **SFTP / SCP**: hosts from `~/.ssh/config` in the sidebar, *Connect to Server…* for `user@host[:port]/path`, native credential prompts, mounted servers under *Devices*. Copy, paste, drag and drop, rename and preview work on remote files like on local ones. **Keys from an agent**: before a connection omafile looks for the SSH agent that holds your keys when the environment names none that works (Bitwarden's `~/.bitwarden-ssh-agent.sock`, 1Password's, the system's) and makes it known to itself and to the desktop's services, so a key held by Bitwarden opens a server here as in a terminal; *Preferences › Servers* takes another socket. `~/.ssh/config` is read as ssh reads it, **`Include` files too**, so hosts that go through a tunnel (`ProxyCommand cloudflared access ssh …`) are listed and connected the same way, by ssh itself. If a server still asks for a key, put `IdentityAgent ~/.bitwarden-ssh-agent.sock` under its `Host` in `~/.ssh/config`: that holds for every program. |
| ![two panes](docs/screenshot-scp.png) | **Servers the WinSCP way**: connecting splits the view, **local on the left, the server on the right**. Two arrows in the header copy or move the selection across (they point at the other pane; `Shift+F5` / `Shift+F6`), dragging works too, conflicts ask as usual. *Connect to Server…* takes a name and a password: **saved connections** appear under *Remote* in the sidebar (right click: Connect, Open in New Tab, Edit…, Remove). The **password goes to the system keyring** (the Secret Service, e.g. GNOME Keyring, encrypted with your login) through GVFS, never into omafile's own files; the next connect does not ask, and *Remove* deletes it from the keyring again. SSH keys work without any of that. An alias from `~/.ssh/config` may be followed by a path (`web/srv/www`). The two-pane behaviour can be switched off in Preferences › Servers. |
| ![feeds](docs/screenshot-feeds.png) | **Feeds** (`Ctrl+Alt+W`): RSS and Atom news to read where the files are. *Add Feed…* in the sidebar takes the address of a feed or simply of a site (omafile follows the page's feed link). Each feed shows its number of unread articles; *All Articles* merges them by date. The reader has the list on the left and the article on the right: lead picture, headings, emphasis, lists, quotes, code and links survive, scripts and trackers do not (no web engine is involved). `↑` `↓` or `J` `K` step through, `O` opens the page in the browser, `M` marks unread, `R` fetches, `Space` scrolls, `Esc` returns to the files. Feeds are fetched with `curl` (http and https only) shortly after start and twice an hour, kept on disk for offline reading. |
| ![preferences](docs/screenshot-prefs.png) | **Preferences** (`Ctrl+,`): icon theme override, thumbnails, default view, hidden files, session restore, archives in place, venv activation, trash auto-empty. |

Also: *Copy To…* / *Move To…* with a folder picker, *Duplicate* (`Ctrl+Shift+D`), bookmarks shared with the GTK file chooser (`Ctrl+D`), *Recent*, drag and drop onto sidebar places, cut/copy/paste shared with other apps, *Open With…*, copy path, open a terminal window here, and `omafile --toggle` for a Hyprland drop-down window.

<details>
<summary>More screenshots</summary>

Context menu · Connect to Server · custom folder icon · vault menu · a tag listing · Quick Look playing music · compare two files · Python menu

![context menu](docs/screenshot-menu.png)
![connect dialog](docs/screenshot-connect.png)
![custom icon](docs/screenshot-icon-applied.png)
![vault menu](docs/screenshot-vault-menu.png)
![tag listing](docs/screenshot-tagview.png)
![music quick look](docs/screenshot-music-quicklook.png)
![compare files](docs/screenshot-compare-files.png)
![venv preview](docs/screenshot-venv-preview.png)

</details>

### Motion

Panels move the way the rest of Omarchy moves instead of snapping: the terminal panel slides up and down, the split view slides its divider in from the right, a new folder cross-fades over the old one (the previous view is frozen and fades out), slow listings show pulsing skeleton rows, thumbnails cross-fade over their icon, hover and selection colours ease. libadwaita animations with an ease-out-quint curve over about 260 ms; `gtk-enable-animations` (reduce motion) switches every effect off at once.

---

## First start

![tour](docs/screenshot-tour.png)

The first window after installing omafile opens with a **tour**: seven short stops (the keyboard, the views, what it shares with Omarchy, backups and vaults, devices and servers, where everything else is), each with the shortcuts that belong to it. `→` / `Enter` go on, `←` goes back, **Skip the Tour** or `Esc` ends it at any point. It is shown **once**, and only on a fresh installation: an upgrade does not bring it up, and neither does a second start. *Help (`F1`) › About › Take the Tour* and the command palette (*Take the Tour*) open it again whenever you like. To see it again as on the first day, set `tour = pending` in `~/.config/omafile/omafile.conf`.

## Updates

![update](docs/screenshot-update.png)

**Menu › Update omafile…** is the one place to press: omafile asks GitHub which version is the newest, and *Update Now* **fetches the newest source, builds it and installs it, right in omafile**. A window shows every step and the full output; when it is done, *Restart omafile* starts the new version, with your tabs back where they were. If something goes wrong the lines say why, omafile keeps running as it is, and *Run in a Terminal* repeats the same steps where you can step in. When you already have the newest version, *Update Anyway* fetches the latest state all the same, since a fix can arrive without a new number. The same button is in *Preferences › Updates* and in the command palette.

omafile also **tells you when a newer version exists**. A few seconds after the first window opens, and at most once a day, it asks; when there is one, a notification stays at the bottom until you answer it, and *Update…* leads to the same dialog.

| Installed | What counts as newest | What *Update Now* does |
|---|---|---|
| with `./install.sh` from a checkout | the version on the `main` branch (what `git pull` brings) | in omafile: `cd <checkout> && git pull --ff-only && ./install.sh` |
| as a package (`omafile`, `omafile-bin` from the AUR) | the latest tagged release | in a terminal, because the package manager asks for your password: `yay -S <package>` (or `paru`) |
| some other way | the version on `main` | in omafile: clones the source into `~/.local/share/omafile/src` and installs from there |

Building takes a few minutes and needs what building omafile always needs (`rust`, the GTK headers). omafile **never updates without that click**. *Skip This Version* silences one version; the next one is announced again. *Later* brings the notification back the next day.

The daily question is one request for a small public file (`manifest.json` of this repository, or GitHub's answer about the latest release). It carries nothing about you, your files or how you use omafile; GitHub sees what it sees of any download, the address it comes from. **Preferences › Updates** turns it off. *Check for Updates* in the palette (`Ctrl+K`) and in *Help › About* only asks, and `omafile --check-update` does that in a terminal or a script (exit code 0: up to date, 10: a newer version exists, 1: could not ask).

## Keyboard shortcuts

`Ctrl+?` opens the full, searchable list inside omafile (it is the *Shortcuts* page of Help, `F1`). `omafile --print-bindings` prints it for scripts. The essentials:

| Keys | Action |
|---|---|
| `Alt+←` `Alt+→` `Alt+↑` `Backspace` | Back, forward, parent |
| `F9`, the button left of the path | Fold the sidebar away and back (remembered) |
| Mouse back / forward buttons | Back and forward, as in a browser |
| `Ctrl+L` | Edit the path; `Tab` completes folders |
| `Ctrl+F` / `Ctrl+Shift+F` | Filter this folder / search subfolders |
| `Ctrl+K` | Command palette (actions, folders, `> command`, bulk `rename` / `chmod` / `touch` / `mkdir`) |
| `Ctrl+T` `Ctrl+W` `Ctrl+Tab` `Ctrl+Enter` | New, close, next tab, open folder in new tab |
| `F3` `F6` `F9` | Preview pane, split view, sidebar |
| `` Ctrl+` `` / `F7` | Terminal panel |
| `Ctrl+1` `Ctrl+2` `Ctrl+3` `Ctrl+4` | List, grid, columns, gallery |
| `Ctrl+Plus` `Ctrl+Minus` `Ctrl+0` | Grid icon size (also Ctrl+scroll) |
| `Ctrl+H` | Hidden files |
| `Space` | Quick Look (plays music); `←` `→` walk the folder, `↑` `↓` turn PDF pages |
| `Alt+PgUp` / `Alt+PgDn` | Previous / next PDF page in the preview pane (also the wheel over the page) |
| `Enter` `Ctrl+Shift+O` `F4` `Ctrl+E` | Open, open with…, terminal here, open in editor |
| `Ctrl+Shift+N` `Ctrl+Alt+N` `Ctrl+Shift+M` | New folder, new file, new folder with selection |
| `F2` / `Shift+F2` | Rename in place / dialog; batch rename with several selected |
| `Ctrl+C` `Ctrl+X` `Ctrl+V` `Ctrl+Shift+C` `Ctrl+Shift+D` | Copy, cut, paste, copy path, duplicate |
| `Shift+F5` / `Shift+F6` | Copy / move to the other pane of the split |
| `Delete` `Shift+Delete` `Ctrl+Shift+R` | Trash, delete permanently, restore |
| `Ctrl+Z` `Ctrl+Shift+Z` | Undo, redo |
| `Ctrl+Shift+U` / `Ctrl+Alt+U` | Folder sizes / disk usage map |
| `Ctrl+Alt+F` `Ctrl+Alt+R` | Find duplicates, folder rules |
| `Ctrl+Shift+S` / `Ctrl+Shift+B` | Add the selection to the shelf / show or hide the shelf |
| `Ctrl+Alt+P` | Nearby devices (LocalSend): send the selection to a phone, receive settings |
| `Ctrl+Alt+W` | Feeds: read the news (in the reader: `J` `K`, `O`, `M`, `R`, `Space`, `Esc`) |
| `Ctrl+Alt+H` | Earlier versions of the selection or the folder (Btrfs snapshots) |
| `Ctrl+Alt+K` | Backup: status, the last backups, drive, schedule and settings |
| `Ctrl+Alt+A` | Skins: a look of its own for omafile, also from a picture; the desktop keeps its theme |
| `Ctrl+Alt+G` | Captures: screenshots and screen recordings by day |
| `Ctrl+Alt+O` | Radio: internet radio and podcasts (plays in Now Playing and on the media keys) |
| `F8` | Now Playing: full media view (in it: `Space`, `←` `→`, `↑` `↓`, `N` / `P`, `Esc`) |
| `Ctrl+Alt+C` / `Ctrl+Alt+B` | Git commit / switch branch (click a badge to stage) |
| `Ctrl+Alt+D` `Ctrl+Alt+M` `Ctrl+Alt+S` `Ctrl+Alt+V` | Compare, note, save smart folder, activate venv |
| `Ctrl+Alt+1…7` / `Ctrl+Alt+0` `Ctrl+Alt+I` | Tags, remove tag, change icon |
| `Ctrl+D` `Ctrl+Shift+K` `Ctrl+I` | Bookmark, connect to server, properties |
| `Ctrl+,` `F1` `Ctrl+?` `Ctrl+Q` | Preferences, help (features, version), all bindings, quit |
| `h` `j` `k` `l` `gg` `G` `/` `:` `dd` `yy` `p` `x` `u` | **Vim keys**, off by default: Preferences › Keys turns them on, group by group |

Every shortcut is exercised by an automated run under Xvfb (`OMAFILE_TRACE=1` logs each action). Shortcuts that also mean something in a text field act on the text while a field has focus and on files otherwise.

## Command line and launchers

```
omafile [FOLDER…]        open folders (one window each); without arguments the last session is restored
omafile --toggle         Hyprland: show or hide a drop-down omafile on the special workspace "files"
omafile --print-recent   recent folders, newest first, one path per line
omafile --print-bindings every binding: keys, action, group (tab separated)
omafile --lock-all       unmount every unlocked gocryptfs folder (what the bar button's "Lock all" runs)
omafile --theme-from-picture <picture> [--name <name>] [--dark | --light]
                         make a skin for omafile out of a picture (saved in ~/.config/omafile/skins)
omafile --captures       open omafile on the screenshots and screen recordings
omafile --radio          open omafile on the radio stations
omafile --copy-capture   put the newest screenshot or recording on the clipboard (wl-copy)
omafile --check-update   ask whether a newer omafile exists and print the command that updates it
omafile --backup         back up now to the drive chosen under Backup (what the timer runs; add --scheduled to do it only when one is due)
omafile --version
```

The drop-down works like a scratchpad terminal: bind `omafile --toggle` and the same window slides in and out on every workspace. A folder's context menu also offers *Open in New Workspace* under Hyprland.

```lua
-- ~/.config/hypr/bindings.lua
o.rebind("SUPER + SHIFT + F", "File manager", { launch = "omafile --toggle" })
o.rebind("SUPER + SHIFT + R", "Recent folders", { launch = "omafile-recent" })
```

```bash
#!/bin/bash
# omafile-recent: pick a recent folder with Walker and open it
dir=$(omafile --print-recent | sed "s|^$HOME|~|" | walker --dmenu -p "Recent folders") || exit 0
exec uwsm-app -- omafile "${dir/#\~/$HOME}"
```

---

## Install

### Quick start

```sh
sudo pacman -S --needed rust vte4          # build + terminal panel (required)
sudo pacman -S --needed gocryptfs uv       # encrypted folders, fast Python venvs (optional)
git clone https://github.com/whogotpwned/omafile && cd omafile
./install.sh --all
```

`install.sh --all` builds a release binary into `~/.local/bin`, installs the desktop entry (launcher and *Open With* target), makes omafile the default application for folders and binds the file manager shortcut. On current Omarchy it appends to `~/.config/hypr/bindings.lua`:

```lua
o.rebind("SUPER + SHIFT + F", "File manager", { launch = "omafile" })
o.rebind("SUPER + ALT + SHIFT + F", "File manager (cwd)", "setsid uwsm-app -- omafile \"$(omarchy-cmd-terminal-cwd)\"")
```

Older releases get the same lines in `bindings.conf`. `--default` or `--bind` for only one of the two, nothing for just the binary.

**Packages.** Tagged releases carry a prebuilt tarball on the [Releases](https://github.com/whogotpwned/omafile/releases) page, and two AUR packages are prepared in `packaging/aur/`: `omafile-bin` (that tarball) and `omafile` (builds from the tag). Once they are published, `yay -S omafile-bin` is the whole installation; until then `makepkg -si` in the repository root does the same from source (pacman installs `vte4` for you), remove with `sudo pacman -Rns omafile`. How a release is cut: [docs/RELEASING.md](docs/RELEASING.md).

### Uninstall

```sh
./uninstall.sh            # binary, desktop entry, shortcuts, default-app setting
./uninstall.sh --purge    # also ~/.config/omafile (preferences, tags, notes, smart folders)
# uninstall.sh hands folders back to the file manager that had them before (install.sh notes it; Nautilus otherwise)
omarchy plugin remove whogotpwned.omafile   # the bar button, if you added it
```

`uninstall.sh` reverses `install.sh` step by step: folders go back to Nautilus if omafile was the default, only the binding lines `install.sh` appended are removed.

### Requirements: what Omarchy brings, what you add

omafile is built for a stock Omarchy install and uses what is already there. Only the Rust toolchain (to build), the VTE library (terminal panel) and gocryptfs (encrypted folders) are not part of it; `uv` makes the Python features faster.

<details>
<summary>Every component in detail</summary>

"Stock Omarchy" means the package is in Omarchy's own package list or pulled in by one that is (Nautilus, Evince, pacman):

| Component | Used for | Stock Omarchy | If it is missing |
|---|---|---|---|
| `rust` (cargo) | building omafile, `makepkg` | no | `sudo pacman -S --needed rust`; only needed to build |
| `gtk4`, `libadwaita` | the whole UI | yes (Nautilus) | `sudo pacman -S --needed gtk4 libadwaita` |
| `vte4` | terminal panel | **no** | `sudo pacman -S --needed vte4`; required, the binary links against it |
| `gvfs` (+ `gvfs-smb`, `gvfs-nfs`, `gvfs-mtp`) | trash, drives, SFTP, archives in place | yes | `sudo pacman -S --needed gvfs` |
| `mpv` | radio and podcasts | yes | `sudo pacman -S --needed mpv`; the Radio page says so |
| `gocryptfs` (+ `fuse3`) | encrypted folders | **no** | `sudo pacman -S --needed gocryptfs`; the vault entries say so |
| `git` | status badges, branch line, git actions | yes | badges stay off |
| `fd` | fast recursive search | yes | slower GIO walk |
| `poppler` (`pdftoppm`, `pdfinfo`) | PDF thumbnails and previews | yes (Evince) | generic PDF icon |
| `ffmpegthumbnailer`, `ffmpeg` | video thumbnails, audio cover art, audio tags in batch rename | yes | generic icons |
| `gstreamer` + `gst-plugins-good` (`gst-plugins-bad`, `gst-libav`) | videos playing *inside* the preview; songs where there is no `mpv` | **no** (Omarchy ships `mpv` instead) | songs play through `mpv` anyway; a video opens in mpv's own window. `sudo pacman -S --needed gst-plugins-good gst-libav` for videos inside the preview |
| `libarchive` (`bsdtar`) | extract, compress, theme export | yes (pacman) | the archive entries do nothing |
| `diffutils` | Compare | yes (base) | Compare reports it |
| `ripgrep` | full-text search | yes | the content toggle is hidden |
| `bat` | syntax highlighting in previews | yes | code shows as plain text |
| `jq` | JSON formatting in previews, `plugin/validate.sh` | yes | JSON shows as plain text |
| `gvfs-afc`, `libimobiledevice` | iPhone / iPad over USB (sidebar entry, photo import) | no | only wireless via LocalSend or the share page |
| `snapper` on Btrfs | earlier versions of files | yes (Omarchy uses it for system snapshots) | the dialog says what is missing; other file systems have no versions |
| `gnome-keyring` (or another Secret Service) | remembering server passwords | optional | the password is asked on every connect; SSH keys are not affected |
| `curl` | fetching news feeds | yes (base) | feeds cannot be fetched |
| `libheif` (`heif-convert`) or ImageMagick | HEIC → JPEG when importing photos | ImageMagick yes | HEIC files are imported as they are |
| `libpulse` (`parec`) or `pipewire` (`pw-record`) | Now Playing: spectrum that follows the real sound | yes | a generated animation runs instead; the controls work regardless |
| `poppler` (`pdfunite`, `pdfseparate`) | PDF merge / split / extract | yes | the PDF menu reports it |
| `util-linux` (`script`) | master key display for new vaults | yes (base) | vault created without the key shown |
| `imagemagick` | Image › rotate, convert, resize; EXIF dates | yes | the Image menu says so |
| `qrencode` | QR code in *Share on Local Network* | yes | link only |
| `python` | *Share on Local Network*, `python -m venv` fallback | yes | sharing unavailable |
| `ffmpeg` | trim, GIF, audio extraction and conversion | yes | the Video / Audio menus report it |
| `uv` | Python › Create venv, Install, Freeze | no (`sudo pacman -S uv`) | stock venv and pip commands |
| `docker` or `podman` | container volumes in the sidebar | docker: yes | *Containers* stays hidden |
| `sha256sum` (coreutils) | checksums | yes | SHA-256 rows stay empty |
| `hyprctl` | `--toggle`, Open in New Workspace | yes | those entries are hidden |
| `xdg-desktop-portal-hyprland`, `xdg-desktop-portal-gtk` | Open With…, file dialogs | yes | GTK's own dialogs |
| a terminal: `$TERMINAL`, else `xdg-terminal-exec`, foot, alacritty, kitty, ghostty | terminal windows, project commands | yes | set `TERMINAL` |
| `omarchy-launch-editor` | Open in Editor | yes | `$VISUAL` / `$EDITOR` in a terminal |
| `uwsm` | launching windows as session apps | yes | commands run directly |
| Yaru icon themes, hicolor | file icons matching the theme, omafile's own icon | yes | Adwaita icons |
| Omarchy shell (`omarchy-shell`, Omarchy 4+) | the bar button plugin | yes on current Omarchy | older Waybar releases cannot load shell plugins; the file manager itself still works |

`install.sh` checks the build requirements before compiling and lists any optional tool it cannot find.

</details>

---

## Bar button

The repository doubles as an Omarchy shell plugin: `manifest.json` at the root, the widget in `plugin/BarWidget.qml`.

```sh
omarchy plugin add https://github.com/whogotpwned/omafile.git --enable   # asks for the section
omarchy bar move whogotpwned.omafile --section right        # left | centerBegin | center | centerEnd | right | tray
omarchy bar set  whogotpwned.omafile path ~/Projects        # folder opened on click
omarchy bar set  whogotpwned.omafile icon "󰉋"               # any Nerd Font glyph
```

| Click | Action |
|---|---|
| Left | Raises the open omafile window (`omarchy-launch-or-focus`), otherwise opens the configured folder |
| Right | Places menu: Home, Downloads, Documents, Pictures, Projects, Trash, the folder of the active terminal, new window, *Lock all encrypted folders* while any is unlocked |
| Middle | Opens the folder of the active terminal (like Omarchy's own "File manager (cwd)" binding) |

The button shows `⇅` while a copy or move runs and a lock glyph while encrypted folders are unlocked: omafile writes `~/.local/state/omafile/status` and the widget watches it with Quickshell's `FileView`. The glyph is drawn with the bar's font like the first-party widgets, the popup uses the shell's `PopupCard` with rows styled from the shell's `Style` and `Color`, so colours and radius follow the theme. (The rows are the widget's own: the shell's `PopupMenuRow` is newer than Omarchy 4.5, and a component a release does not know keeps a widget from loading.) Drag and drop in the bar and *Appearance › Menu Bar* work too. `omarchy plugin remove whogotpwned.omafile` disables the widget, drops it from the layout and deletes the checkout.

---

## How it follows Omarchy

- **Palette.** The current theme's `colors.toml` in `~/.local/state/omarchy/current/theme` (Omarchy 4; `~/.config/omarchy/current/theme` on older releases): `mode`, `accent`, `background`, `foreground`, `selection`, `muted`, the named colours `red` … `cyan` and their bright forms are mapped onto libadwaita's named colours and omafile's own styles. Themes that only define `color0` … `color15`, as releases before 4 did, are read the same way; a legacy `alacritty.toml` too.
- **Mode.** `mode = "light"` in `colors.toml`, the legacy `light.mode` marker, or background luminance for custom themes.
- **Icons.** The theme's `icons.theme` names the icon set (Yaru variants); omafile applies it itself, Preferences can override it.
- **Live.** A `GFileMonitor` on the `current` directory catches the swap `omarchy-theme-set` performs and re-skins open windows.
- **Skins.** A skin changes omafile and nothing else: it is read from a folder with a `colors.toml` (an Omarchy theme, or one of omafile's own in `~/.config/omafile/skins`) and applied inside omafile's own windows. Omarchy's theme, its backgrounds and its theme commands are not touched. Only the explicit entries in a theme folder's context menu (*Apply Omarchy Theme*, *Set as Wallpaper*) call `omarchy-theme-set` / `omarchy-theme-bg-set`, and they say so.
- **Captures.** Screenshots are taken and drawn on with Omarchy's tools; omafile never does that work a second time.
- **Radio.** Stations are played by the `mpv` Omarchy ships, started without a window and without its scripts; omafile presents it on MPRIS as one player (`org.mpris.MediaPlayer2.omafile`), which is what Omarchy's media keys and its shell's media service control.
- **Launching.** Windows through `uwsm-app`, terminals through `uwsm app -- $TERMINAL`, files with their default application, started directly as Nautilus does (the desktop's chooser only for *Open With…* or when no application is set for the type), the editor through `omarchy-launch-editor`.
- **Language.** `~/.config/omarchy/language` (*Setup › Language*) picks the UI language of the app and the bar widget; see [Languages](#languages).
- **Shell plugin.** Built like the first-party `omarchy.menu` widget: `BarIconButton` in a `BarWidget`, `bar.run` for commands, `whogotpwned.*` namespace, `schemaVersion: 1`, `bar-widget` kind, `defaultSection`. `omarchy plugin validate .` passes.

### Publishing as an Omarchy plugin

Omarchy plugins are git repositories; there is no package to build. Users install, update and remove the bar button with the normal commands:

```sh
omarchy plugin add https://github.com/whogotpwned/omafile.git --enable
omarchy plugin list | update whogotpwned.omafile | disable … | enable … --section right | remove …
```

`add` clones into `~/.config/omarchy/plugins/whogotpwned.omafile`, validates like the shell does, refuses duplicate ids, executes nothing from the repository and never asks for sudo. That is why the file manager itself is not installed by it: a plugin is what the shell loads, and the shell builds nothing. **The bar button does the rest**: while `omafile` is not installed, a click on it (or *Install omafile* in its menu) opens Omarchy's floating terminal and runs `./install.sh` from the plugin's own checkout, which builds the file manager and puts it in `~/.local/bin`. Updates then come through *Menu › Update omafile…*, which pulls and builds in that same checkout. Removing the plugin never touches the installed file manager and the other way round.

#### What is still open before publishing

Status as of 0.34.1. Everything a machine can check is done and stays checked by CI on every push: the manifest passes the shell's rules, the widget is linted against Omarchy 4.5 and the development branch, the package builds with `makepkg` on Arch, the repository is public under the MIT licence. What is left needs a real Omarchy desktop or one of the maintainer's accounts. None of it needs a secret in this repository: no token, key or password belongs in a file, a commit or an issue here.

| # | Step | State | Who and how |
|---|---|---|---|
| 1 | **Try it on a real Omarchy.** Install the binary (`./install.sh --all`) and the bar button (`omarchy plugin add https://github.com/whogotpwned/omafile.git --enable`), run `omarchy plugin validate .` in the checkout, and work through [docs/acceptance-checklist.md](docs/acceptance-checklist.md). The bar button in particular has only ever been checked against the shell's source, never run inside the shell. | open | The maintainer, on an Omarchy machine. What fails becomes an issue. |
| 2 | **Add GitHub topics** so the repository can be found: `omarchy`, `omarchy-plugin`, `file-manager`, `hyprland`, `gtk4`. There are none yet. | open | The maintainer: the gear next to *About* on the repository page. |
| 3 | **Cut the first tagged release.** There is no tag yet, so the *Releases* page is empty and `omafile-bin` has nothing to download. `git tag v0.34.1 && git push origin v0.34.1` starts the Release workflow, which builds the tarball on Arch and publishes the GitHub Release with the changelog entry as its notes. It uses the repository's own token; nothing has to be configured. This workflow has not run yet, so watch its first run. | open | The maintainer. Pushing a tag publishes, so it is a deliberate step and not part of any script. |
| 4 | **Publish to the AUR**, after step 3: `packaging/aur/update.sh` fills in the checksums of the release, commit that, then `packaging/aur/publish.sh` pushes `omafile` and `omafile-bin`. | open | The maintainer: it needs an AUR account with an SSH **public** key added under *My Account*. The private key stays on the maintainer's machine and out of this repository. |
| 5 | **List it on the marketplace**, after step 3: submit the repository at [plugins.omarchy.org](https://plugins.omarchy.org), which is where Omarchy's manual sends plugin authors. The texts for the form are prepared in [docs/marketplace-submission.md](docs/marketplace-submission.md). That page could not be opened from the machine this was written on, so compare the form's fields with the prepared ones. | open | The maintainer: the submission is made in the author's name. |
| 6 | **After publishing**: `omarchy plugin update` moves users to the tip of `main`, so `main` has to stay releasable; the weekly *Omarchy compatibility* workflow reports when a new Omarchy no longer fits; later versions repeat steps 3 to 5 (the marketplace has a form for new versions). The working branch `claude/relaxed-bohr-btoomh` can be deleted once `main` is what people install. | later | The maintainer. |

<details>
<summary>Release checklist and the rules the shell enforces</summary>

1. `scripts/bump-version.sh X.Y.Z` sets the version in `Cargo.toml`, the PKGBUILDs, `manifest.json` and the README, and opens a changelog entry.
2. `cargo test`, `cargo clippy`, `python scripts/check-i18n.py`, `scripts/selftest.sh`, `scripts/check-omarchy.py <omarchy checkout>`, `omarchy plugin validate .` (mirrored in `plugin/validate.sh` for machines without Omarchy). CI runs the same on every push.
3. Commit, tag `vX.Y.Z`, push: the Release workflow builds the tarball and publishes the GitHub Release; `packaging/aur/update.sh` and `publish.sh` update the AUR. Details in [docs/RELEASING.md](docs/RELEASING.md); the real-machine pass is [docs/acceptance-checklist.md](docs/acceptance-checklist.md). `omarchy plugin update` fast-forwards users to the default branch, so keep it releasable.
4. Submit the repository at [plugins.omarchy.org](https://plugins.omarchy.org). GitHub topics: `omarchy`, `omarchy-plugin`, `file-manager`, `hyprland`, `gtk4`.

| Rule | Here |
|---|---|
| Git repo with `manifest.json` at the root | yes |
| `schemaVersion` exactly `1`; `id`, `name`, `version`, `kinds`, `entryPoints` present | yes |
| `id` is `[A-Za-z0-9][A-Za-z0-9._-]*`, not `omarchy.*`, never changes | `whogotpwned.omafile` |
| Every kind has its entry point, relative path, no `..`, file exists | `plugin/BarWidget.qml` |
| `barWidget.defaultSection` ∈ left, centerBegin, center, centerEnd, tray, right | `left` |
| No symlinks anywhere | none |
| Theme colours via `qs.Commons`, UI via `qs.Ui` | `BarIconButton`, `PopupCard`, `Style`, `Color` |
| No install hooks, no sudo | the widget runs `omafile` and `omarchy-launch-or-focus` only |

</details>

---

## Encrypted folders in detail

- **Format.** gocryptfs: AES-256-GCM per file, encrypted file names (EME), scrypt-derived keys. `Name.gocryptfs` holds only ciphertext plus `gocryptfs.conf` (the wrapped master key).
- **Vaults in the sidebar.** The list is `~/.config/omafile/vaults`, one ciphertext folder per line; it holds no password and no key. Every vault made with omafile is added to it, others through *Add Vault… › Add Existing…* or *Show in Sidebar under Vaults* in the context menu. Unlocking through the padlock page, the context menu or `gocryptfs` on the command line all end in the same mount, and the sidebar follows.
- **Migration and backup.** *Export…* (sidebar, padlock page or context menu) packs a vault into one file, `Name.gocryptfs.tar`: a plain tar archive of the ciphertext folder, so it is protected by the same master password and nothing has to be decrypted for it. *Import from File…* unpacks it into `~/Vaults` (a number is added when the name is taken) and lists it in the sidebar; without omafile, `tar -xf Name.gocryptfs.tar && mkdir Name && gocryptfs Name.gocryptfs Name` does the same. The folder itself can also be copied or synced with any tool (rsync, USB, cloud folder, `scp`). Changing the password rewraps the master key, so copies and exports made before still open with the old one.
- **Handling.** Unlocking mounts for your user only (FUSE, no root). Lock from the menu or the bar button, or it stays unlocked until logout. The password is piped to gocryptfs, never written to disk or a command line.
- **Scope.** Local file systems only.

## Languages

<p align="center"><img src="docs/screenshot-lang-de.png" alt="omafile in German" width="720"></p>

omafile speaks the language Omarchy is set to. *Setup › Language* writes a registry code to `~/.config/omarchy/language`; omafile reads it at start and translates every menu, dialog, toast and the shortcuts overlay. Without Omarchy it falls back to `LC_ALL` / `LC_MESSAGES` / `LANG` (`de_DE.UTF-8` → `de`, `pt_BR.UTF-8` → `pt-BR`). `OMAFILE_LANG=fr omafile` forces a language for one run.

| Code | Language | Catalog |
|---|---|---|
| `en` | English | source strings |
| `de` | Deutsch | complete |
| `es` | Español | complete |
| `fr` | Français | complete |
| `it` | Italiano | complete |
| `pt`, `pt-BR` | Português | complete |
| `nl` | Nederlands | complete |

<details><summary>More screenshots</summary>
<p><img src="docs/screenshot-lang-de-bindings.png" alt="bindings overlay in German" width="720"><br><img src="docs/screenshot-lang-de-permissions.png" alt="permissions in German" width="720"><br><img src="docs/screenshot-lang-fr.png" alt="properties in French" width="720"></p>
</details>

Catalogs are flat JSON files in `data/i18n/<code>.json`, keyed by the English string, compiled into the binary. A regional code layers on its base language (`pt-BR` reads `pt.json`, then `pt-BR.json`), and any string missing from a catalog stays English, so a partial translation is never a broken one. Dates, numbers and sizes follow the system locale through GTK.

**Your own language or wording.** Drop `~/.config/omafile/i18n/<code>.json` next to the config; it overrides the built-in catalog key by key. To start a new language, copy `data/i18n/en.json`, translate the values and open a pull request. Placeholders in braces (`{n}`, `{name}`) stay as they are. The bar widget has its own small catalogs in `plugin/i18n/` and follows the same Omarchy setting through the shell's `Commons.Translations`; the desktop entry carries translated names, so the app menu shows *Dateien*, *Fichiers*, … as well.

---

## Configuration files

| File | Content |
|---|---|
| `~/.config/omafile/omafile.conf` | Preferences (`icon-theme`, `thumbnails`, `view`, `grid-size`, `group`, `show-hidden`, `restore-session`, `browse-archives`, `venv-auto-activate`, `mac-keys`, `vim-keys`, `vim-keys-off`, `remember-views`, `nearby-enabled`, `nearby-folder`, `nearby-accept-all`, `iphone-folder`, `iphone-convert-heic`, `auto-mount`, `trash-auto-days`, `check-updates`, `skin`, `animations`, `ssh-agent-socket`) |
| `~/.config/omafile/skins/<name>/` | Your own skins: `colors.toml`, the picture it was made from, a preview (the format of an Omarchy theme) |
| `~/.config/omafile/radio` | Radio stations, `kind<TAB>genre<TAB>name<TAB>address` per line (`live` or `podcast`); absent until the list is changed, then the built-in stations are in it too |
| `~/.local/state/omafile/update` | Update check: when GitHub was asked last, the newest version it named, a version you chose to skip |
| `~/.local/share/omafile/source` | Written by `install.sh`: the checkout omafile was built from, for the update command |
| `~/.config/omafile/tags` | Colour tags, `uri<TAB>colour` per line (also stored as GIO metadata) |
| `~/.config/omafile/notes` | Notes index (also stored as `metadata::annotation`) |
| `~/.config/omafile/smart-folders` | Smart folders: name, root, query, max age, glob |
| `~/.config/omafile/rules` | Folder rules: folder, glob, older-than-days, action, argument, enabled |
| `~/.config/omafile/views` | Remembered view per folder: uri, view, sort, order, group, grid |
| `~/.config/omafile/vaults` | Vaults listed in the sidebar: one encrypted folder (`Name.gocryptfs`) per line, no secrets |
| `~/.local/share/dbus-1/services/org.freedesktop.FileManager1.service` | Written by *Make Default*: lets D-Bus start omafile for *Show in folder*; removed by *Undo* |
| `~/.config/omafile/backup` | Backup: drive (path and file system id), folders, exclusions, schedule, time of day and weekday, mains-only, how long to keep, making room, notification, package lists. Status and the list of runs are in `~/.local/state/omafile/backup-status` and `backup-log`; the timer is `~/.config/systemd/user/omafile-backup.timer` |
| `~/.config/omafile/connections` | Saved server connections: name and address per line; passwords are in the system keyring, not here |
| `~/.config/omafile/feeds` | News feeds: title and address per line (articles are cached under `~/.cache/omafile/feeds`, read marks in `~/.local/state/omafile/feeds-read`) |
| `~/.cache/thumbnails/` | freedesktop thumbnail cache, shared with other apps |
| `~/.local/state/omafile/shelf` | Files currently on the shelf, one URI per line |
| `~/.local/state/omafile/iphone-imported` | Photos already imported from a device (name and size) |
| `~/.config/omafile/i18n/<code>.json` | Your own translations, override the built-in catalog key by key |
| `~/.local/state/omafile/session` | Last window layout |
| `~/.local/state/omafile/recent` | Recent folders for `--print-recent` |
| `~/.local/state/omafile/status` | `busy` / `vaults` / `iphone` / `nearby` for the bar widget |
| `.omafile.toml` in a project | Team actions for the *Project* menu and the palette |

```toml
# .omafile.toml
[[action]]
name = "Deploy to staging"
command = "./deploy.sh staging"
```

Commands run through `bash -lc` in the project folder inside a terminal window and wait for Enter before closing. Delete `~/.config/omafile` to go back to defaults for everything.

---

## Development

Current version: **0.34.1** (see [CHANGELOG.md](CHANGELOG.md)). The number lives in `Cargo.toml`, `PKGBUILD` and `manifest.json`; `plugin/validate.sh` checks the three agree with the newest changelog entry and the README badge.

```sh
cargo run -- ~/Projects
cargo test          # 125 tests: parsers, undo ops, git, bulk rename, venv detection, LAN share, bindings completeness
cargo clippy
scripts/selftest.sh                          # omafile runs every one of its commands against itself
scripts/check-omarchy.py ~/src/omarchy       # every assumption about Omarchy, against Omarchy's source
```

### How it is tested

Three layers, all of them in CI on Arch, on every push:

- **Unit tests** (`cargo test`) for what can be decided without a window: parsers, the backup engine on real folders, colours from pictures, theme files, capture names, schedules, the undo journal, and many more.
- **The self-test** (`scripts/selftest.sh`): with `OMAFILE_SELFTEST=1` omafile walks through **every action its window has** (about 120 of them; the ones that start other programs or leave the sandbox are left out and named in `src/selftest.rs`), five times over: with nothing selected, a text file, a picture, a folder, and a file called `R&D <draft> 100%.txt`. After each one it closes what opened and goes on. The run fails on a crash, a GTK critical, a text that broke as markup, or a dialog that does not fit its window; CI runs it in English at the usual size and in German at 760 × 460, the size of a tile on a busy workspace.
- **The Omarchy check** (`scripts/check-omarchy.py <checkout>`): every assumption omafile makes about Omarchy, tested against Omarchy's own source: each command it runs exists; folders, file names and hotkeys are where it expects them; **every theme Omarchy ships** reads the same in omafile as in its `colors.toml`; a theme written by omafile holds every key of a shipped one and **every colour each of Omarchy's templates asks for**; the bar button uses only components that shell has (with `qmllint` when installed). CI runs it against Omarchy's **latest release** (must pass) and its development branch (a warning), and a weekly job runs both without any change here, so a change in Omarchy is noticed before it reaches a desktop. Nothing from Omarchy is executed; its files are only read.

What none of this can replace is a real Omarchy session: [docs/acceptance-checklist.md](docs/acceptance-checklist.md) lists what to try by hand.

<details>
<summary>Module map</summary>

| Module | Role |
|---|---|
| `window` | shell: sidebar, header, path bar, tabs, split view, preview, mounting, menus |
| `pane` | one tab: views, filter, recursive search, selection, drag and drop, terminal panel |
| `actions` | window actions, accelerators, clipboard, dialogs, properties |
| `bindings` | the bindings table, the searchable overlay, `--print-bindings` |
| `theme` / `motion` | Omarchy palette → CSS, icon theme, live reload; slide and fade animations |
| `item` / `ops` / `transfer` / `undo` | file model, async GIO operations, copy/move queue with conflicts and progress, undo journal |
| `preview` / `quicklook` / `thumbs` / `render` | preview pane, Quick Look, thumbnail cache; Markdown / CSV / JSON / bat / font renderers and media metadata |
| `views` / `groups` | column and gallery views; group keys for sections |
| `finder` / `mediatools` | New Folder with Selection, aliases, Always Open With, multi-item Properties; PDF, video and audio quick actions |
| `search` / `smart` / `completion` / `palette` | fd / GIO search, smart folders, path completion, command palette |
| `git` / `gitui` | status for badges and the status line; stage, commit, branch dialogs |
| `projects` / `templates` / `pyenv` / `pyui` | project detection and actions, templates, Python venvs |
| `termpanel` | embedded VTE terminal that follows the folder and activates venvs |
| `crypt` / `vaultui` | gocryptfs vaults and their dialogs |
| `perms` / `checksum` / `notes` / `tags` | permissions editor, SHA-256, notes, colour tags |
| `features` / `bulk` / `compare` / `imagetools` / `share` | dual pane, bulk commands, compare, image tools, scp and LAN share |
| `remote` / `containers` / `omarchy` / `hypr` | ssh hosts and bookmarks, container volumes, theme folders and Omarchy commands, Hyprland toggle |
| `session` / `status` / `trashauto` / `prefs` / `extras` | session file, bar status, trash automation, preferences, icon chooser, batch rename |
| `plugin/` | the Omarchy shell bar widget |

</details>

## License

MIT
