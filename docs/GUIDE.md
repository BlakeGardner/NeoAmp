# NeoAmp user guide

Everything NeoAmp does, and where it behaves differently on Linux, Windows
and macOS. [SHORTCUTS.md](SHORTCUTS.md) lists every key, and
[SETTINGS.md](SETTINGS.md) every setting it saves and every [environment
variable](SETTINGS.md#environment-variables) it reads. Building NeoAmp, and how
it works inside, are in [DEVELOPMENT.md](DEVELOPMENT.md), and making skins
with SVG pictures in [SVG_SKINS.md](SVG_SKINS.md).

- [Installing](#installing)
- [Opening music](#opening-music)
- [Controls](#controls)
- [Windows, docking and zoom](#windows-docking-and-zoom)
- [Windowshade](#windowshade)
- [Menus](#menus)
- [Playlist](#playlist)
- [Internet radio](#internet-radio)
- [File info](#file-info)
- [Playback](#playback)
- [Media keys and "now playing"](#media-keys-and-now-playing)
- [MilkDrop](#milkdrop)
- [Skin Museum](#skin-museum)
- [SVG skins](#svg-skins)
- [Skin fonts and pointers](#skin-fonts-and-pointers)
- [Saved settings](#saved-settings)
- [Limitations](#limitations)

## Installing

Each [GitHub release](https://github.com/BlakeGardner/NeoAmp/releases) has
NeoAmp built for Linux (x86-64) as an archive holding the program and the
README, and as a Flatpak bundle (see [Flatpak](#flatpak)); for macOS (Apple
silicon and Intel) as an app on a disk image (see [macOS](#macos)); and for
Windows (x86-64) as an installer, or as a zip of the program and the README
to run without installing (see [Windows](#windows)). NeoAmp's own skin and
Winamp's base skin are built into the program, so nothing else needs
installing alongside it.

- **Linux** needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12 and anything
  later) and ALSA's library, `libasound2`, which desktop systems already have.
- **Windows** needs Windows 10 or 11 and nothing else; the C runtime is built
  in.

To build NeoAmp yourself, see [DEVELOPMENT.md](DEVELOPMENT.md).

### Flatpak

Each release also has NeoAmp as a Flatpak bundle for Linux (x86-64),
`neoamp-v<version>-linux-x86_64.flatpak`. Install it with:

```bash
flatpak install --user neoamp-v0.3.0-linux-x86_64.flatpak
```

It runs on the Freedesktop 26.08 runtime, which Flatpak fetches from
Flathub. Add Flathub first if the system does not have it:

```bash
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
```

NeoAmp then shows in the desktop's applications, with its icon, and the file
manager offers it for audio files and playlists. A later release's bundle
installs over it. From a terminal:

```bash
flatpak run io.github.BlakeGardner.NeoAmp
```

Inside Flatpak's sandbox NeoAmp works as it does otherwise (media keys, the
output device list, handing files to the running NeoAmp, the built-in fonts),
with these differences:

- **X11 only.** Docking needs X11, so the Flatpak runs on X11, or XWayland on
  a Wayland desktop. `NEOAMP_BACKEND=wayland` does nothing there, and a
  desktop without XWayland cannot run it.
- **Files.** NeoAmp can read files anywhere on the computer, outside system
  folders, but writes only into its own folder (below). It writes a playlist
  elsewhere through the file chooser, which hands it that one file, so a
  playlist saved from the Flatpak names its entries by their full paths
  rather than relative to the playlist.
- **Settings** are kept in `~/.var/app/io.github.BlakeGardner.NeoAmp/config/neoamp/`
  instead of `~/.config/neoamp/` (see [SETTINGS.md](SETTINGS.md)). A Flatpak
  NeoAmp and one installed otherwise keep separate settings, skins and
  presets, and each runs a copy of its own.

### macOS

Each release has NeoAmp for macOS as a disk image holding `NeoAmp.app`, one
for each kind of Mac (Apple menu > About This Mac says which, under Chip or
Processor):

- **Apple silicon** (M1 and later), with macOS 11 (Big Sur) or newer:
  `neoamp-v<version>-macos-arm64.dmg`
- **Intel**, with macOS 10.12.2 (Sierra) or newer:
  `neoamp-v<version>-macos-x86_64.dmg`

On an Intel Mac with macOS 10.12 or 10.12.1, install Sierra's later updates
first. NeoAmp draws its windows with Metal, which Macs have from 2012 on: on
an older Mac, even one that runs Sierra or High Sierra, NeoAmp quits as it
starts.

Open the disk image and drag NeoAmp onto the Applications folder beside it.
It then opens from Launchpad, Spotlight or the Applications folder, with its
icon in the Dock. A later release's app replaces it the same way.

The app is signed with NeoAmp's Apple Developer ID and notarized by Apple, so
the first time it opens macOS only asks whether to open an app downloaded
from the internet.

The app works as NeoAmp does otherwise, with these differences:

- **Files from the Finder.** The Finder offers NeoAmp under Open With for
  audio files and playlists, and opens skins in it, and files and folders
  dropped onto its Dock icon play (see
  [From the file manager](#from-the-file-manager)).
- **Permission prompts.** macOS asks once before NeoAmp reads files on the
  Desktop, in Documents or Downloads, or on a removable or network drive, and
  before it first connects to a server on the local network.
- **The command line.** The program inside the app takes the same options as
  `neoamp` (see [The command line](#the-command-line)):

```bash
/Applications/NeoAmp.app/Contents/MacOS/NeoAmp ~/Music/some-album
```

### Windows

Each release has NeoAmp for 64-bit Windows 10 and 11 (Windows 11 on Arm runs
it too), two ways:

- `neoamp-v<version>-windows-x86_64-setup.exe`, an installer;
- `neoamp-v<version>-windows-x86_64.zip`, the program and the README, to
  unzip anywhere and run without installing. Its settings are still kept in
  `%APPDATA%\NeoAmp\`.

Neither is signed with a code-signing certificate, so the first time the
installer (or `neoamp.exe` from the zip) runs, Microsoft Defender SmartScreen
says "Windows protected your PC". Click **More info**, then **Run anyway**.
The browser may first warn that the file is not commonly downloaded; choose to
keep it.

The installer asks whether to install for you alone, which needs no
administrator and puts NeoAmp in `%LOCALAPPDATA%\Programs\NeoAmp\`, or for
everyone using the computer, in `C:\Program Files\NeoAmp\`. It then:

- adds NeoAmp to the Start menu, and to the desktop if asked;
- lists NeoAmp under Open with, and in Settings > Apps > Default apps, for
  audio files, playlists and classic skins (`.wsz`), and opens them on a
  double-click where no other program does already (see
  [From the file manager](#from-the-file-manager));
- adds **Play in NeoAmp** and **Enqueue in NeoAmp** to folders' right-click
  menus, and **Enqueue in NeoAmp** to audio files' and playlists', unless that
  box is unticked;
- adds NeoAmp to Settings > Apps > Installed apps, to uninstall it from.

A later release's installer installs over it, closing NeoAmp if it is
running. Uninstalling removes NeoAmp from Open with, Default apps and the
right-click menus, and stops it opening files on a double-click, except where
another program has taken a kind of file over since, which keeps it. A
default chosen in Windows' own settings is Windows' to keep: it asks again
the next time such a file is opened. Uninstalling leaves the settings, skins
and presets in `%APPDATA%\NeoAmp\`; delete that folder to remove them too.

NeoAmp works on Windows as it does otherwise, with these differences:

- **Files opened together.** Explorer starts `neoamp.exe` once for each of
  them, up to 100, and the running NeoAmp gathers them into one playlist (see
  [NeoAmp already running](#neoamp-already-running)).
- **The command line.** `neoamp.exe` is a windowed program, so it opens no
  console window, and a terminal neither waits for it nor shows what it
  writes. `--help`, and any error that stops it starting, show in a message
  box instead. Its log goes where Command Prompt redirects it,
  `neoamp.exe 2> neoamp.log`. It takes the same options as on other platforms
  (see [The command line](#the-command-line)):

```bat
"%LOCALAPPDATA%\Programs\NeoAmp\neoamp.exe" "%USERPROFILE%\Music\some-album"
```

## Opening music

Drop files, folders or playlists onto any window to add them to the
playlist; they start playing if nothing is. Eject, **L**, a file given on
the command line, or one opened from the file manager replaces the playlist
instead, as Winamp's "Open file(s)" did. Without any, the playlist from last
time comes back.

### Opening files

Eject (in the main window, or the small one in the playlist's bottom bar),
**L** or Play File... in the main menu opens the platform's own file dialog.
Pick one file or several (or a playlist file): as with Winamp's "Open
file(s)", they replace the playlist and the first one plays. **Shift+L** or
Play Folder... picks a folder instead, whose playable files (sorted by name,
subfolders included) replace the playlist in the same way. The playlist's
ADD menu adds files or a folder to the end of the playlist instead, without
interrupting what is playing, and its LIST OPTS menu loads and saves playlist
files (see [Playlist](#playlist)). Cancelling changes nothing. The windows
keep drawing while the dialog is open. The same dialogs open skins and
equalizer presets from the menus, starting in NeoAmp's skins and presets
folders.

The dialog starts on "All supported types" and also offers each format (MP3,
MP1 and MP2, AAC, MPEG-4 audio, WAV, AIFF, FLAC, Ogg Vorbis) and playlists
one at a time. MPEG-4 audio covers `.m4a`, `.m4b` and `.mp4`, so a folder
added to the playlist brings its `.mp4` videos too, and plays their sound,
as Winamp did. Saving a playlist offers M3U8, M3U and
PLS, and starts on `Playlist.m3u8`. The platforms differ a little:

- **Windows:** the standard Open dialog, with the file types in its drop-down.
- **macOS:** an open panel that slides down from the main window as a sheet.
  macOS panels have no file type drop-down, so it always shows every
  supported type.
- **Linux:** the desktop's own file chooser, reached through the XDG desktop
  portal (GNOME, KDE, COSMIC and most other desktops run one). Some choosers
  match file types case-sensitively, so both `*.mp3` and `*.MP3` are listed;
  a mixed-case name such as `song.Mp3` may be hidden there. Without a portal,
  `zenity` is used instead if it is installed. With neither, eject does
  nothing and NeoAmp logs why.

Saving goes by the extension of the name given: `.pls` writes PLS, anything
else extended M3U. A name without an extension gets `.m3u8`, since not every
platform's save dialog adds the chosen type's extension.

### The command line

Play files, whole folders or playlist files (folders add their MP3, MP2,
AAC, M4A, WAV, AIFF, FLAC and Ogg Vorbis files, sorted by name; `.m3u`,
`.m3u8` and `.pls` files add their entries); they replace the saved playlist
and the first one starts playing:

```bash
neoamp ~/Music/some-album
```

Stream URLs work the same way (see [Internet radio](#internet-radio)):

```bash
neoamp http://radio.example:8000/listen.pls
```

A classic skin (`.wsz`) given this way is worn at once. It is copied into the
skins folder and stays until another one replaces it; **<NeoAmp Skin>** in
the Skins menu (**Alt+S**) goes back to NeoAmp's own skin. Dropping a `.wsz`
onto a window does the same.

```bash
neoamp ~/Downloads/Classic.wsz
```

With NeoAmp already running, this plays the album in it; `--enqueue` adds it to
the end of its playlist instead:

```bash
neoamp --enqueue ~/Music/another-album
```

Pick the zoom yourself instead of letting the screen size decide (see
[Zoom](#zoom)):

```bash
neoamp --scale 2
```

`neoamp --help` lists every option. The Flatpak, the macOS app and the
Windows program take the same options (see [Installing](#installing)).

### From the file manager

The Flatpak, the macOS app and the Windows installer make NeoAmp known to the
file manager for audio files (MP3, MP2, AAC, M4A and M4B, WAV, AIFF, FLAC,
Ogg Vorbis, and MP1 on Windows), playlists (M3U, M3U8, PLS) and, on macOS and
Windows, classic skins (`.wsz`). Opened in NeoAmp, by a double-click or with
Open With, audio files and playlists replace the playlist and play, as on
the command line, and a skin is worn. MP4 files are not offered, being
mostly films.

NeoAmp opens a kind of file on a double-click only where no other program
does already, as for skins on a computer without Winamp. Where another
program opens them, it stays the default until you choose NeoAmp:

- **Windows:** right-click a file, choose Open with > Choose another app,
  pick NeoAmp and choose to always use it; or go to Settings > Apps >
  Default apps, then NeoAmp, to choose it for each type. Windows may also ask the
  next time such a file is opened. **Play in NeoAmp** and **Enqueue in
  NeoAmp** on folders' right-click menu, and **Enqueue in NeoAmp** on audio
  files' and playlists', work whichever program opens them (on Windows 11
  they are under Show more options); Enqueue adds to the end of the playlist
  without interrupting what plays.
- **macOS:** select a file, choose File > Get Info, pick NeoAmp under "Open
  with" and click Change All. Files and folders dropped onto NeoAmp's Dock
  icon play too; the Finder never opens folders in NeoAmp otherwise.
- **Linux:** the Flatpak's desktop file lists the audio and playlist types,
  so the file manager offers NeoAmp under Open With, and its Open With dialog
  can make NeoAmp the default. The Linux archive holds only the program, so
  the file manager does not know about it.

### NeoAmp already running

Only one NeoAmp runs at a time, as with Winamp: a file opened from the file
manager, or `neoamp song.mp3` in a terminal, while NeoAmp runs goes to the
running copy, where it replaces the playlist and plays, and the new start
ends. With `--enqueue` (Winamp's `/ADD`) the files join the end of the
playlist instead, without interrupting what plays, for an "Add to NeoAmp"
action in a file manager. A skin is shown, and starting NeoAmp again with
nothing to open brings the running one to the front. NeoAmps with different
config folders (`NEOAMP_CONFIG_DIR`) run side by side. If the running copy
does not answer within five seconds, the new one starts anyway. File names
travel byte for byte, so names that are not valid Unicode arrive intact.

Files that arrive close together are opened together: NeoAmp waits until
0.4 seconds pass with nothing more, then plays them as one playlist. Windows'
Explorer starts a copy of NeoAmp for each file of a selection, and they hand
their files over in no particular order, so files from several copies are
put in the order of their paths, ignoring case. A copy arriving within a
second after that, later than the rest, adds its file to the end instead of
replacing them.

## Controls

| Action | Mouse | Keyboard |
| --- | --- | --- |
| Previous / Play / Pause / Stop / Next | transport buttons | Z X C V B |
| Play/pause, next, previous, stop from anywhere | the system's "now playing" display | the keyboard's media keys |
| Fade out, then stop | Shift-click Stop; Playback > Stop w/ fadeout | Shift+V |
| Open files (they replace the playlist) | either eject button | L |
| Open a folder (it replaces the playlist) | Play Folder... in the main menu | Shift+L |
| Open a URL: internet radio, or a file on the web (it replaces the playlist) | Play URL... in the main menu | Ctrl+L |
| Play a playlist entry | double-click it | Enter (playlist) |
| Jump to file (search the playlist) | Playback > Jump to file... | J |
| File info (tags and details) | the `I` in the clutter bar; MISC > FILE INFO (selected entry) | Alt+3 (in the playlist: the selected entry) |
| Select playlist entries | click, Shift-click, Ctrl-click (Cmd on macOS); SEL menu | Up / Down / PgUp / PgDn / Home / End, with Shift to extend; Ctrl+A all, Ctrl+I invert (playlist) |
| Move the selected entries | drag them | Alt+Up / Alt+Down (playlist) |
| Remove entries | REM menu | Delete: selected, Ctrl+Delete: crop, Alt+Delete: dead files (playlist) |
| Sort, reverse, randomize | MISC > SORT LIST | Ctrl+Shift+1 / 2 / 3: by title / file name / path, Ctrl+R, Ctrl+Shift+R (playlist) |
| Add files, a folder or a URL to the playlist | ADD menu | |
| New, load and save playlist files | LIST OPTS menu | Ctrl+N / Ctrl+O / Ctrl+S (playlist) |
| Scroll the playlist | the scroll bar, its arrows, or the mouse wheel | |
| Shuffle / Repeat | toggle buttons | S / R |
| Elapsed vs. remaining time | click the time display | Ctrl+T |
| Equalizer / Playlist windows | EQ / PL buttons, window close buttons | Alt+G / Alt+E |
| MilkDrop's window | MilkDrop in the main menu, its close button | Ctrl+Shift+K |
| Next / previous MilkDrop preset, or cut to the next at once | MilkDrop's menu (right-click it) | Space / Backspace / H (MilkDrop) |
| Choose a MilkDrop preset | Presets in MilkDrop's menu | L (MilkDrop) |
| MilkDrop's presets in random order; keep the preset | MilkDrop's menu | R / Scroll Lock (MilkDrop) |
| Fill the screen with MilkDrop | double-click the picture | Alt+Enter, Esc to leave (MilkDrop) |
| Windowshade (collapse a window to a bar, or open it out) | the shade button beside a window's close button, or double-click its title bar | Ctrl+W: the main window, or the playlist (playlist) |
| Main menu | the options button at the left of the title bar, or right-click | Alt+F |
| Options menu | the `O` in the clutter bar | |
| Output device | Options > Output Device | |
| Check for a new release at startup, or not | Options > Check for Updates at Startup | |
| Always on top | the `A` in the clutter bar | Ctrl+A (but in the playlist, select all) |
| Double size (doubles the zoom) | the `D` in the clutter bar | Ctrl+D |
| Zoom in / out / back to default | Options > Zoom | Ctrl+= / Ctrl+- / Ctrl+0 |
| Volume, balance, EQ bands and preamp | drag the sliders (the marquee shows the value); the wheel over the main window sets the volume | Up / Down: volume (outside the playlist) |
| Seek | drag the position bar; it seeks when you let go | Left / Right: 5 seconds |
| Equalizer on / off | the ON button | |
| EQ presets, and auto-load presets with AUTO on | the PRESETS button | |
| Visualizer mode (analyzer, scope, off) | click the visualizer | |
| Visualizer styles and falloff | the `V` in the clutter bar, or right-click the visualizer | |
| Skins | Skins in the main menu | Alt+S |
| Find, try on and install skins from the Winamp Skin Museum | Skins > Skin Museum... | |
| Move a window (docked ones follow the main window) | drag its title bar | |
| Resize the playlist | drag the grip in its bottom-right corner (in its windowshade bar, the grip beside the shade button changes the width) | |
| Resize MilkDrop | drag the grip in its bottom-right corner | |
| Playlist menus | hold ADD / REM / SEL / MISC / LIST OPTS, let go over an item | |

Keys marked "(playlist)" work while the playlist window has the focus, and
those marked "(MilkDrop)" while MilkDrop's does.
[SHORTCUTS.md](SHORTCUTS.md) lists every key, including those of the menus
and the dialogs.

On macOS, Cmd takes Ctrl's place in every shortcut above (Cmd+A, Cmd+Shift+1,
...) and Option is Alt; the menus show them as ⌘A, ⇧⌘1, ⌥E. There are three
differences on macOS:

- macOS keeps Cmd+Shift+3 for screenshots, so sorting the playlist by path is
  only in the MISC > SORT LIST menu there.
- Delete is the forward-delete key (fn+Delete on a laptop keyboard). The key
  labelled "delete" on a Mac is Backspace, which removes nothing (but goes
  back a preset in MilkDrop).
- Mac keyboards have no Scroll Lock: F14 locks MilkDrop's preset instead.

Cmd+W shades a window, as Ctrl+W does in Winamp, rather than closing it as in
most Mac apps. The media keys are F7 to F9 on a Mac keyboard, which has no
Stop key.

## Windows, docking and zoom

Each NeoAmp window is its own borderless OS window. Grab a title bar to
drag one away; the main window carries whatever is docked to it, while the
equalizer, playlist and MilkDrop leave on their own. Windows snap to each
other's edges and to the screen edges when they come within 10 pixels, like
the original. Resizing the playlist or MilkDrop from its grip leaves the
other windows where
they are, even ones docked to it, as Webamp does (how Winamp itself behaved
here is undocumented). Shading a window (see [Windowshade](#windowshade)) is
different: the windows docked below it move up or down with its bottom edge.

Docking needs to read and set window positions, which Wayland forbids, so
NeoAmp prefers the X11 backend (XWayland on a Wayland desktop) whenever
`DISPLAY` is set. Some compositors, COSMIC among them, also ignore moves of
managed X11 windows; NeoAmp notices this at startup and recreates its
windows as override-redirect windows, which are always placed exactly where
asked. Such windows have no taskbar entry, stay above other windows (like
Winamp's "always on top") and take keyboard focus when clicked.

- `NEOAMP_BACKEND=x11|wayland` forces a backend. On pure Wayland, title-bar
  drags are handed to the compositor and nothing snaps.
- `NEOAMP_UNMANAGED=1|0` forces or forbids override-redirect windows instead
  of probing.

[Environment variables](SETTINGS.md#environment-variables) in SETTINGS.md
describes these and the others NeoAmp reads.

**The window title.** The main window's title names the current track, as
Winamp's did in the taskbar: "3. Artist - Title - NeoAmp", with "[Paused]"
or "[Stopped]" added unless it plays, and just "NeoAmp" with an empty
playlist. The taskbar, the window switcher and the like show it; with
override-redirect windows (above) there is no taskbar entry to show it in.

### Zoom

Classic skins were drawn for one screen pixel per skin pixel on 800x600 and
1024x768 screens, which looks tiny on a modern monitor. The windows are zoomed
in half steps from 1x to 3x:

- **Default:** chosen from the height of the screen (in the desktop's logical
  pixels). 1080 lines stay at 1x, 1440 get 1.5x, 2160 get 2x. On a 27"
  1440p monitor, 1.5x is about the physical size Winamp had on a 15" CRT.
- **Ctrl+=** / **Ctrl+-** step the zoom, **Ctrl+0** goes back to the default,
  and `--scale 1|1.5|2|2.5|3` overrides it at startup. A zoom picked either
  way is remembered. At the default none is, so the next start picks one for
  whatever screen it finds.
- **Double size** (`D` in the clutter bar, Ctrl+D) doubles whatever the zoom
  is, as in Winamp, so 1.5x becomes 3x.
- The desktop's own scale factor applies on top, so a 200% desktop shows a 1x
  zoom at 2x.

NeoAmp draws each skin pixel as a block of as many screen pixels as the scale
calls for, rounded up to a whole number: 2x2 at 1.5x, 3x3 at 2.5x. At
whole-number scales every skin pixel is an exact square of screen pixels. At
scales in between, the graphics card shrinks the image to fit by averaging, so
every row and column keeps the same width; plain nearest-neighbour would make
some a pixel wider than others, which garbles the bitmap fonts. Beyond 8x
(3x zoom, double size and a desktop scale above 133%), NeoAmp draws 8x8 blocks
and the graphics card enlarges them the rest of the way, keeping each skin
pixel's colour flat.

The skin's bitmaps are enlarged pixel for pixel and keep their classic look
(a skin that brings its pictures as SVG is drawn sharp throughout; see [SVG
skins](#svg-skins)), but the playlist text is drawn as sharply as the screen
allows, and window shapes whose `region.txt` has slanted edges get smooth
outlines (most skins build their shapes from rectangles, which look the same).
Windows are sized to whole screen pixels and the image is stretched to fill
them exactly, so docked windows meet without gaps.

## Windowshade

Each window can collapse to a bar 14 pixels high, as in Winamp: click the
shade button beside its close button, or double-click its title bar. In the
bar, the same button or a double-click anywhere that is not a control opens
it out again. **Ctrl+W** shades the main window, or the playlist while it has
the focus. The equalizer has no key, as in Winamp.

- **Main window:** the options, minimize and close buttons, a small
  visualizer (click it to change the mode, right-click for its menu), the
  time (click it for elapsed or remaining), previous, play, pause, stop, next
  and eject, and a position bar that seeks when let go. The time and the
  position bar are blank while stopped, and the time blinks while paused.
- **Equalizer:** the volume and balance sliders.
- **Playlist:** the current entry's number, title and length; a title too
  long for the bar ends in "…". The grip at its right changes only the width,
  in the same 25-pixel steps, and the playlist opens out to the height it had.

Windows docked below a window follow its bottom edge as it is shaded or
opened out, so a stack of windows stays a stack, as in Webamp. A closed
window that was docked below reopens docked to the bar. Which windows are
shaded is saved with the other settings.

The bars come from the skin's `titlebar.bmp`, `eq_ex.bmp` and `pledit.bmp`.
A skin's `region.txt` can shape the main window's bar (`[WindowShade]`) and
the equalizer's (`[EqualizerWS]`); `[Normal]` and `[Equalizer]` apply only to
the full windows. A skin without `eq_ex.bmp` gets the Winamp base skin's
equalizer bar, but keeps its own shade button when pressed in the full window,
as Webamp does, since the base skin's would not match.

Where the platforms differ: on pure Wayland, which lets no application move
its windows, the windows docked below stay where they are and nothing
follows. On macOS, ⌘W shades a window rather than closing it.

## Menus

Winamp 2.x used the system's own menus, so NeoAmp draws its menus the way
Windows 2000 did, grey and bevelled, whatever skin is loaded:

- **Main menu**: the options button at the left of the main title bar,
  **Alt+F**, or a right-click on any window. It plays a file, a folder or a
  URL (see [Internet radio](#internet-radio)),
  shows or hides the equalizer and playlist, and holds the Skins, Options,
  Playback and Visualization submenus, and Exit.
- **Options**: the `O` in the clutter bar (also in the main menu). Time
  elapsed or remaining, always on top, double size, the zoom, repeat and
  shuffle, the output device (see [Output device](#output-device)), and
  whether NeoAmp checks for a new release at startup (see
  [New releases](#new-releases)).
- **Visualization**: the `V` in the clutter bar, or a right-click on the
  visualizer. The mode, and Winamp's analyzer and oscilloscope styles and
  falloff speeds.
- **EQ presets**: the equalizer's PRESETS button. Winamp's built-in presets,
  your own, `.eqf` files, auto-load presets and Reset (see
  [Saved settings](#saved-settings)).
- **Skins**: **Alt+S** (also in the main menu). NeoAmp's own skin, the
  default, and Winamp's base skin, both built in; the skins in NeoAmp's skins
  folder; Open Skin... for any other; and Skin Museum... to find more (see
  [Skin Museum](#skin-museum)).
- **Sort** and **Remove misc**: the playlist's MISC > SORT LIST and
  REM > MISC REM (see [Playlist](#playlist)).

The Playback submenu also holds Stop w/ fadeout (**Shift+V**) and Jump to
file... (**J**).

The `A` in the clutter bar toggles always on top, and stays down while it is
on, as `D` does for double size. The `I` opens the File info dialog (see
[File info](#file-info)).

Menus open where Windows opened them: dropping down from the button that opens
them, or at the pointer for a right-click, turned the other way at the screen's
edge. Submenus open when the pointer rests on their item for a moment, or at
once on a click. The keyboard works as in Windows: the arrow keys move and open
and close submenus, Enter chooses, Escape closes, and a letter picks the item
it is underlined in (underlines appear once a key has been used). A click
anywhere else, or switching to another application, closes the menu. Menus grow
with the zoom, as Windows' grow with the desktop's scale, but not with double
size, which Winamp's never did; their text is drawn at that size, so it stays
sharp.

The text is Liberation Sans, built into NeoAmp (see
[Skin fonts and pointers](#skin-fonts-and-pointers)), on every system, in place
of Windows 2000's menu font, Tahoma, which most Linux systems lack.

The menus list each item's keyboard shortcut the way the platform writes them:
"Ctrl+Shift+1" on Windows and Linux, "⇧⌘1" on macOS. Liberation Sans has no ⌘,
⌥ or ⇧, so those come from DejaVu Sans, also built in.

Each open menu is a small window of its own, since a menu reaches past the
NeoAmp window it opens from. Where the platforms differ:

- **X11** (including XWayland): menus are override-redirect windows, as other
  toolkits' menus are, so they land exactly where they are put. COSMIC's
  compositor redraws override-redirect XWayland windows only about once a
  second, so there the highlight may lag behind the pointer; this has not
  been tried on COSMIC yet.
- **Windows and macOS:** menus are borderless windows kept above the others;
  on Windows they stay off the taskbar. Neither has been tried yet.
- **Pure Wayland** lets no window choose its position, so menus open wherever
  the compositor puts them.

## Playlist

The playlist editor works as Winamp 2.x's did.

**Selecting.** A click selects one entry, Shift-click selects everything from
the last entry clicked, and Ctrl-click (Cmd-click on macOS, where Ctrl-click
means right-click) adds or removes one entry. A double-click or Enter plays
an entry. The keyboard moves a cursor through the list: Up, Down, Page Up,
Page Down, Home and End, with Shift to select as it goes. These keys work
while the playlist window has the focus; in the other windows Up and Down
still set the volume.

**Moving.** Drag selected entries to move them together; dragging past the
top or bottom of the list scrolls it. Alt+Up and Alt+Down move the selection
one place. The mouse wheel scrolls the list (over the main window it sets the
volume).

**The bottom buttons.** ADD, REM, SEL, MISC and LIST OPTS each show a menu
drawn from the skin while held; let go over an item to choose it. Each menu's
bottom item sits over its button, so a plain click chooses that one, as in
Winamp: ADD adds files, REM removes the selection, SEL selects everything,
MISC does nothing (it is Winamp's misc options) and LIST OPTS loads a list.

| Menu | Items |
| --- | --- |
| ADD | URL (see [Internet radio](#internet-radio)), folder, files |
| REM | misc (opens a menu with Remove all dead files), all, crop, selected |
| SEL | invert, none, all |
| MISC | sort (opens a menu: by title, file name, or path; reverse; randomize), file info (for the first selected entry, see [File info](#file-info)) and misc options (does nothing yet) |
| LIST OPTS | new (empties the list), save, load |

**Removing the track that plays.** As in Winamp, it plays on; when it ends,
the entry that followed it plays next (or playback stops if it was the last
and repeat is off).

**Shuffle.** With shuffle on, every entry plays once, in random order, before
any plays again. At the end of that round playback stops unless repeat is on,
in which case a new round starts. Next always moves on; Previous goes back
through the entries in the order they played.

**Tags.** As files are added, their tags ("Artist - Title") and lengths are
read in the background and fill in the playlist. A file with both an ID3v2
and an ID3v1 tag is titled by the ID3v2 tag, which as well as being newer
and fuller is the only one that holds text outside ISO-8859-1; ID3v1 fills
in tags ID3v2 lacks. Old tags that store GBK or Big5 (Chinese) or UTF-8
bytes where ISO-8859-1 is declared are decoded as what they really are, so
titles such as `Áº¾²Èã - ÄþÏÄ` show as `梁静茹 - 宁夏`.

**Playlist files.** NeoAmp reads and writes extended M3U (`.m3u`, `.m3u8`) and
Winamp's PLS (`.pls`), from LIST OPTS, the file dialogs, the command line and
drag and drop. Loading one from LIST OPTS or the eject dialog replaces the
playlist and plays it; dropping one adds its entries. Entries whose length the
file gives keep its title and length; the others have their tags read. Since
playlists often come from Windows:

- Lines may end in `\r\n` or `\n`.
- Text that is not UTF-8 is read as GBK or Big5 when it looks like Chinese
  text, and as Windows-1252 otherwise, the codepage Winamp wrote on Western
  systems. Titles saved as mojibake by older versions are repaired too. On
  Linux, a non-UTF-8 name is first tried as the file
  system's own bytes, then as GBK, Big5 or Windows-1252.
- Relative paths are taken from the playlist's folder. Off Windows, a
  relative path with backslashes and no forward slashes (`Rock\01.mp3`) has
  them turned into separators. `.` and `..` are resolved by name, as Winamp
  did, without following symbolic links. Absolute Windows paths (`C:\...`)
  only work on Windows.
- `file://` URLs are read. A `file://server/share/...` URL names a network
  share, which only Windows can open; elsewhere it is skipped. `http://` and
  `https://` URLs are internet radio streams (see
  [Internet radio](#internet-radio)), and are saved as they were written.
  Other kinds of URL (`rtsp://`, `mms://`) are skipped and logged.

Saved lists are UTF-8 whatever their extension, with `\r\n` line ends for PLS
and `\n` for M3U. Files inside the playlist's folder (or below it) are written
relative to it, so the folder can move as a whole; other files are written
with their full paths.

**Jump to file.** **J** (in any window, or Playback > Jump to file...) opens a
dialog drawn like Windows 2000's, as Winamp's was: type, and the list narrows
to the entries whose title or file name (for a stream, its URL) holds every
word typed, ignoring case.
Up, Down, Page Up and Page Down move the highlight, Enter, the Jump button or a
double-click plays it, and Escape or Close closes the dialog. Left, Right,
Home and End move the caret in the search box; Ctrl+V (Cmd+V on macOS) pastes,
and Ctrl+A selects all of it, so that typing replaces it. The dialog is an
ordinary window with the system's own title bar,
so the window manager places and moves it; it is drawn like the menus, at
the same size, in the same font.

## Internet radio

NeoAmp plays SHOUTcast and Icecast stations, as Winamp did, and files on the
web.

**Opening a stream.** **Ctrl+L** (Cmd+L on macOS) or Play URL... in the main
menu opens a dialog drawn like Windows 2000's: paste or type the address and
press Enter or Open. The stream replaces the playlist and plays, as with
Winamp's Open URL. The playlist's ADD > URL opens the same dialog as Add URL,
which adds the address to the end of the playlist instead. When the clipboard
holds a web address, the dialog starts with it, selected, so that Enter opens
it and typing replaces it; Ctrl+V pastes and Ctrl+A selects the whole
address. An address without `http://` gets it (`radio.example:8000`), and a
file path or `file://` URL opens that file. Stream URLs also work on the
command line and in `.m3u`, `.m3u8` and `.pls` playlist files, and are saved
as they were written.

**Station playlists.** Stations usually link a playlist (`listen.pls`,
`stream.m3u`) rather than the stream itself. NeoAmp reads it when the entry
plays, and plays the first stream in it that answers; SHOUTcast's playlists
list several servers for one station, so the others are fallbacks. The entry
stays one entry, the playlist's address, so the station's servers are looked
up afresh each time it plays. A playlist is recognised by its media type, or
else by `.pls`, `.m3u` or `.m3u8` at the end of its address.

**What it shows.** While a stream connects the scrolling title says
`[Connecting]`, then `[Buffering: 45%]` until a couple of seconds of audio
have arrived, and the small light left of the play indicator is lit (the
skin's "working" light, which Winamp lit while buffering). Then the entry
takes the name the station gives itself, unless a playlist file named it
already, and the scrolling title and the window title show the song the
station says is playing (its SHOUTcast/Icecast metadata), or the station's
name when it names none. The song changes as its audio reaches the speakers.
Whenever the scrolling title changes (a new song or a new status, or for a
file a new track) it starts again from its first character, as Winamp's did.
The time counts up from the start; the position bar has no thumb and the
arrow keys do not seek, since a stream has no length. The bitrate and sample
rate show as for files. Equalizer auto-load presets go by file name, so a
stream has none.

**Dropouts.** If the connection drops, or nothing arrives for 15 seconds,
NeoAmp connects again, showing `[Reconnecting]`. It tries three more times,
after 1, 2 and 4 seconds; if those fail too, it moves on to the next entry,
as for a file that cannot be played. A connection that lasted half a minute
counts as good, so a station that drops now and then is followed for as long
as it plays. If the audio runs out while the connection is slow, the title
shows `[Buffering: ...]` again until a couple of seconds are back. A paused
stream keeps what arrives, up to about half a minute at 128 kbit/s; if the
station drops the connection meanwhile, NeoAmp reconnects when play resumes,
skipping ahead to what the station plays by then.

**Formats.** Streams are decoded like files, so MP3, AAC, Ogg Vorbis (whose
song titles come in each song's own tags, as Icecast sends them), FLAC and WAV
play. HE-AAC ("AAC+"), common at low bitrates, plays only as its AAC core: at
half the sample rate and without its high frequencies, since symphonia has no
decoder for the rest. Opus streams and HLS (`.m3u8` playlists of short
segments, which many broadcasters' own web players use) do not play; NeoAmp
logs why and moves on. A file on the web plays to its end, without seeking.

**Certificates.** HTTPS stations are checked against Mozilla's root
certificates, built into NeoAmp, so every platform checks them the same way.
A certificate that only the system trusts, such as one from a company's own
authority, is refused.

Everything here works the same on Linux, Windows and macOS. Only the
clipboard differs: on Linux it is X11's, which XWayland shares with Wayland
applications, so under pure Wayland with no XWayland the dialog cannot
paste. Internet radio has been tried on Linux only.

## File info

The `I` in the clutter bar, **Alt+3** or the playlist's MISC > FILE INFO
opens a dialog drawn like Windows 2000's, as Winamp's was, about one file:
the current track, or from the playlist (MISC > FILE INFO, or Alt+3 while the
playlist has the focus) the first selected entry. It shows the file's path,
its tags (title, artist, album, year, track, genre and comment) and what it
holds (format, codec, length, average bitrate, sample rate, channels, bits
per sample for PCM and lossless audio, and its size). Winamp's dialog could
also edit the tags; NeoAmp's only shows them, in read-only boxes, and never
writes to music files. Enter, Escape, Space or Close closes it; asking for
another file while it is open shows that one instead.

The file is read on a thread of its own, so the dialog opens at once and
fills in a moment later; a file that cannot be read says why. For an internet
stream it shows the address, and while the stream plays, what its station
says: the song (as the title), the genre, its description (as the comment),
its name and web site, and the stream's format, bitrate, sample rate and
channels. It follows the stream as the songs change. Tags come from
whatever the file holds (ID3v1 and ID3v2, APE, Vorbis comments, FLAC, MP4 and
RIFF INFO tags); a file with both an ID3v1 and an ID3v2 tag is shown by the
ID3v2 tag, and ID3v1 fills in any it lacks. GBK and Big5 bytes in
ISO-8859-1 fields are decoded as Chinese, as in the playlist. A Vorbis
DESCRIPTION counts as the comment. Like the Jump to file dialog, it is an ordinary window with the
system's title bar, drawn
in the menus' font, and it has no clipboard: its text cannot be selected or
copied.

## Playback

NeoAmp plays MP3, MP1 and MP2, AAC, AAC and Apple Lossless in MP4 (M4A),
WAV, AIFF, FLAC and Ogg Vorbis. The transport buttons, position bar, volume,
balance and ten-band equalizer all act on the audio, and the visualizer shows
what is actually playing. Audio is resampled to the sound card's rate inside
NeoAmp, so a 44.1 kHz file plays correctly on a 48 kHz device even where the
system mixer would not convert it.

### Gapless playback

Tracks follow one another without a gap, as with Winamp's gapless output
plugins. While a file plays, NeoAmp gets the file that comes next ready (the
next entry, the next one shuffle has already picked, or the first again with
repeat on) and queues its audio straight after; as its first sample plays,
the time display starts again from zero and the playlist moves on. MP3s with
an encoder's gapless header (LAME's) and Ogg Vorbis files lose their encoder
padding, so an album that was cut into tracks plays seamlessly. A seek, or a
change of device, just before the end goes back to the file still playing.
Internet streams, and a file that follows one, start the usual way, as does
the next track during a fade-out (which stops at the end of the track). A
file shorter than half a second ends the usual way too, with a short gap.

### Output device

Options > Output Device lists the system's default and every output device
by name; the choice is saved. Where the platforms differ:

- **Windows and macOS:** the list is the system's own (WASAPI, CoreAudio).
  On the system's default, NeoAmp follows the system when it switches outputs
  (Windows 10's automatic stream routing, macOS's default output unit), say
  when headphones are plugged in.
- **Linux:** the list is the sound server's outputs, Bluetooth ones included,
  through its PulseAudio interface, which PipeWire offers too. Where no sound
  server runs, it lists ALSA's hardware devices (`plughw:`, one per device).
  The system's default stays ALSA's `default` device, which the sound server
  routes to the desktop's chosen output.

When a chosen device goes away (headphones switched off, a USB DAC
unplugged), playback moves to the system's default, and back to the chosen
device when it returns; NeoAmp looks for it every two seconds. A device that
fails, or none at all, is opened again as soon as one can be. Either way the
track goes on from where it was: the decoder starts again at that point, at
the new device's rate.

### Stop with fadeout

Shift+V, Shift-click on Stop, or Playback > Stop w/ fadeout lowers the volume
evenly to nothing over 3 seconds, then stops, as Winamp's Shift+V did (how
long Winamp's own fade took is not documented; 3 seconds is NeoAmp's choice).
The volume slider stays where it is. Playing, pausing, stopping or changing
track cancels the fade, and a track that ends while fading stops there rather
than starting the next (if the next was already queued to follow without a
gap, the fade carries on over it and stops when it is done). The output
glides from one volume to the next over each block of audio it plays, so the
fade, like dragging the volume slider, never clicks.

## Media keys and "now playing"

NeoAmp joins the system's media controls: the keyboard's media keys
(play/pause, next, previous, stop) control it whichever window has the focus,
and the system's "now playing" display shows the track's title, artist,
album and length, from its tags, and offers the same buttons and seeking. An
internet stream shows the song its station names, with the station as the
artist. Play/pause never starts a playing track over, as Winamp's Play button
(X) does.

- **Linux:** MPRIS over D-Bus, which GNOME, KDE, COSMIC and most desktops use
  for their media keys and media widgets. The volume can be set from there
  too. Without a D-Bus session (a bare console, say), NeoAmp runs without
  media controls. Each NeoAmp has its own MPRIS name,
  `org.mpris.MediaPlayer2.neoamp.instance<process id>`.
- **Windows:** the System Media Transport Controls, the media overlay that
  the volume keys bring up, tied to the main window.
- **macOS:** Now Playing in Control Center, and the media keys (F7 to F9).

## MilkDrop

MilkDrop is the visualizer that came with Winamp: presets of equations and
pixel shaders that warp each frame into the next in time with the music.
NeoAmp runs MilkDrop 2's presets itself, with no plug-in, in a window framed
by the skin's generic window (`gen.bmp`), as Webamp does.

**Opening it.** Press Ctrl+Shift+K, or choose MilkDrop in the main menu. The
window first opens docked to the right of the main window, as tall as the
main window and equalizer together. It docks and snaps like the other
windows, resizes from the grip in its bottom-right corner in Winamp's 25 by
29 pixel steps, and reopens where and as big as it was; it has no
windowshade mode. Double-click the picture, or press Alt+Enter, to fill the
screen with it; Esc or another double-click puts the window back.

**Presets.** A preset runs for 16 seconds plus up to 10 more chosen at random,
then blends into the next over 2.7 seconds, as in MilkDrop. Presets come in
random order; R switches to the order they are listed in, and back. Space
blends into the next preset, H cuts to it at once, Backspace goes back
through the presets shown before (in random order) or to the one listed
before, and Scroll Lock keeps the preset showing until you change it.
Right-click the picture for MilkDrop's menu, whose Presets submenu (also L)
lists every preset: the built-in ones in a submenu for each of the
collection's categories (Dancer, Drawing, Fractal, Geometric, Hypnotic,
Particles, Reaction, Sparkle, Supernova and Waveform), and yours under Your
presets. The preset showing is marked, and so is the submenu it is in. The
preset showing, the order and the time between presets are remembered (see
[SETTINGS.md](SETTINGS.md)).

NeoAmp has 98 presets built in, picked from projectM's "cream of the crop"
collection; [milkdrop/README.md](../milkdrop/README.md) says who made each.
None of them needs pictures of its own. Your own `.milk` files go in the
MilkDrop folder in the settings folder (`milkdrop/`, `MilkDrop\` on Windows
and macOS; see [Saved settings](#saved-settings)), or in folders inside it;
NeoAmp makes the folder when MilkDrop's window first opens, and lists what is
in it after the built-in presets each time the window opens. More than 40 of
your presets are grouped under Your presets by their first letter. The
pictures presets use (`sampler_worms`, or a random one for `sampler_rand00`
and the like) are looked for there too, by name, as JPEG, PNG, BMP or TGA
files: projectM's texture pack can be unpacked into the folder as it is. A
missing picture shows noise instead.

MilkDrop hears the music after the equalizer but before the volume and
balance, so it keeps moving with the volume down.

Where the platforms differ:

- **Drawing** uses the GPU through wgpu: Vulkan or OpenGL on Linux, Direct3D
  12 or Vulkan on Windows, Metal on macOS. Only Linux (X11) has been tried.
- **Filling the screen:** where NeoAmp's windows bypass the window manager
  (override-redirect, see [Windows, docking and zoom](#windows-docking-and-zoom)),
  NeoAmp moves and sizes the window over the screen itself, since nothing
  else would. Elsewhere it asks the system for a borderless fullscreen
  window.
- **COSMIC** redraws override-redirect XWayland windows only about once a
  second (see [Menus](#menus)), which MilkDrop shows most. Starting NeoAmp
  with `NEOAMP_UNMANAGED=0` gives it ordinary windows that animate smoothly,
  but COSMIC then places them itself, so they do not dock.
- **macOS:** Mac keyboards have no Scroll Lock. F14, where Apple's full-size
  keyboards have Scroll Lock, locks the preset instead, as does Lock preset
  in MilkDrop's menu.

## Skin Museum

**Skins > Skin Museum...** browses the [Winamp Skin
Museum](https://skins.webamp.org/), an archive of over 100,000 classic skins,
from inside NeoAmp. It needs an internet connection.

- **The list** starts in the museum's own order, the one its front page
  shows, with the best-known skins first. More arrive, 50 at a time, as you
  scroll towards the end. Skins the museum has flagged as not safe for work
  are left out.
- **Search:** type in the search box, and once you pause the list shows the
  skins whose names match, best match first, from all of the museum's skins.
  Most of those have never been reviewed by the museum, so a search can turn
  up a skin nobody has checked. Enter searches at once; an empty box goes back
  to the museum's list.
- **Trying a skin on:** click a skin, or move to it with the arrow keys, and
  half a second later NeoAmp's own windows wear it, so you see it with your
  playlist and at your zoom; the line under the list says which skin is on.
  Nothing is kept yet: **Close** (or Escape) puts back the skin you had.
- **Install** (or Enter) keeps the skin being tried on: it is copied into the
  skins folder under the museum's file name (`Bento_Classified.wsz`, say) and
  becomes the chosen skin, remembered like any other. The dialog stays open
  for more.
- The dialog opens beside NeoAmp's windows, on their right, or on their left
  where there is no room, so they stay in view. Pure Wayland does not let
  NeoAmp place windows, so there the desktop puts it.
- **Without a connection**, or if the museum changes the way it answers, the
  list says it can't reach the museum, and the rest of NeoAmp carries on.
- **The credit** above the buttons says the skins are hosted and provided by
  the Winamp Skin Museum; click its name to open
  [skins.webamp.org](https://skins.webamp.org/) in your browser. On Linux
  the link goes through the desktop portal (`xdg-desktop-portal`), which
  desktops and the Flatpak provide; without one, nothing opens and the log
  says why.

The skins fetched are kept, so they come at once next time, in a cache
folder that holds at most 100 MB; past that, the files used longest ago are
deleted. Deleting the folder is always safe:

| Platform | Folder |
| --- | --- |
| Linux | `~/.cache/neoamp/museum/` (or `$XDG_CACHE_HOME/neoamp/museum/`) |
| Linux, the Flatpak | `~/.var/app/io.github.BlakeGardner.NeoAmp/cache/neoamp/museum/` |
| Windows | `%LOCALAPPDATA%\NeoAmp\cache\museum\` |
| macOS | `~/Library/Caches/NeoAmp/museum/` |

With `NEOAMP_CONFIG_DIR` set, it is `cache/museum` inside that folder
instead. The list and the searches are kept only while NeoAmp runs.

The museum is a volunteer project. NeoAmp asks it for 50 skins at a time,
fetches a skin only once you rest on it, and keeps what it fetched.

## SVG skins

A skin can carry any of its pictures as SVG as well as, or instead of, a
bitmap: `cbuttons.svg` beside `cbuttons.bmp`, say. NeoAmp draws each picture
from its SVG when the skin has one, so it stays sharp at every zoom, and from
the bitmap otherwise. Winamp and Webamp ignore the SVG files, so such a skin
still works there. NeoAmp's own skin, the one it starts with, is drawn
entirely as SVG. [SVG_SKINS.md](SVG_SKINS.md) describes the format for skin
makers.

## Skin fonts and pointers

**The playlist's font** is the one the skin's `pledit.txt` names (`Font=`),
as in Winamp, at the size Winamp used, or rather a free font that stands in
for it. NeoAmp has its fonts built in and reads none from the system, so the
playlist, the menus and the dialogs look the same on Linux, Windows and macOS
whatever fonts each has installed. It draws all its text itself, not through
the system, so the same font gives the same pixels everywhere. Microsoft's
own fonts cannot be built in: their licence does not allow it.

| The skin names | NeoAmp uses |
| --- | --- |
| Arial (nearly every skin), Helvetica | Liberation Sans, made to their measurements |
| Courier New, Courier, Andale Mono | Liberation Mono, made to their measurements |
| Lucida Console, Lucida Sans Typewriter, Fixed | Liberation Mono, within a pixel in 50 characters of Lucida Console |
| Times New Roman, Times | Liberation Serif, made to their measurements |
| Tahoma, MS Sans Serif, Microsoft Sans Serif | Wine's Tahoma |
| Verdana, Lucida Sans, Lucida Sans Unicode | DejaVu Sans, close in look and width |
| Any other font | Liberation Sans |

Family names are matched ignoring case, as Windows matched them. A font made
to another's measurements takes the same room, letter for letter, and differs
only in the shapes of a few letters. Windows' bitmap fonts (`.fon`, such as
MS Sans Serif) get Liberation Sans too, as with Webamp's fallback to Arial.
Characters in Chinese, Japanese and Korean, which the Latin fonts above
lack, are drawn with the built-in Droid Sans Fallback in whichever skin font
is showing, in the playlist and in the menus and dialogs.

The fonts are in `fonts/`, which lists where each comes from and its licence
([fonts/README.md](../fonts/README.md)); they add 5.5 MB to the program.

**Mouse pointers.** Winamp skins can carry their own pointers as `.cur` files,
one for each part of the windows: `TITLEBAR.CUR` over the main title bar,
`VOLBAL.CUR` over the volume and balance sliders, `PSIZE.CUR` over the
playlist's grip, and so on through the 24 Winamp read (`NORMAL.CUR`,
`EQSLID.CUR`, `PTBAR.CUR`, ...). NeoAmp shows them where Winamp did, following
Webamp's map of them and Winamp's Skinner's Atlas. A skin without one of them
borrows the Winamp base skin's, as with its bitmaps (NeoAmp's own skin has
none of its own, so it shows the base skin's); the Winamp 2.91 base skin has
eight (`CLOSE`, `EQSLID`, `EQTITLE`, `MAINMENU`, `POSBAR`, `PSIZE`,
`TITLEBAR` and `VOLBAL`). Where neither has one, the system's arrow shows, or
over the playlist's grip a resize arrow. While a slider, a window or the grip
is dragged, the pointer stays as it was when the drag began, as Windows kept
it.

- A `.cur` file holding an animated cursor (`.ani`), which Winamp allowed,
  shows its first frame, still.
- Pixels that invert the screen behind them, which only Windows cursors can
  have, are left transparent.
- On a desktop scaled up (200%, say), Windows, X11 and Wayland would draw a
  skin's pointer at its own pixel size, smaller than the system's; NeoAmp
  enlarges it by the nearest whole number. macOS enlarges it itself.

## New releases

Once a day, at startup, NeoAmp asks GitHub whether a newer version has been
released. When one has, a dialog says which:

- **Download** (or Enter) opens the release's page in the browser, with its
  downloads and what is new in it. NeoAmp never downloads or installs
  anything itself.
- **Skip This Version** tells of that release no more, only of a later one.
- **Later** (or Escape, or closing the dialog) tells of it again after the
  next day's check.

The check runs in the background and never holds NeoAmp up. Without a
network, or when GitHub's answer cannot be read, it says nothing, and the
next start tries again. A release is told of once it has a download for
this system and processor (an Intel or an Apple silicon Mac, say), which is
attached a while after the release is published.

The check is one request to `api.github.com`, which says only that it comes
from NeoAmp and which version; like any web request, it shows GitHub the
computer's IP address. To turn it off, untick Options > Check for Updates at
Startup, or set `check = false` under `[updates]` in `settings.toml` (see
[SETTINGS.md](SETTINGS.md#updates-checking-for-a-new-release)).

## Saved settings

NeoAmp starts the way it was left: volume, balance, the equalizer, shuffle,
repeat, the time display, the visualizer and its options, which windows are
open, where and which are shaded, the sizes of the playlist and MilkDrop,
MilkDrop's preset and the order of its presets, the skin, the zoom, double
size and always on top, whether to check for new releases, and the playlist
with its current entry. The
playlist comes back stopped, as in Winamp. NeoAmp saves within a couple of
seconds of a change and again on exit, so a crash loses little.

Two files share one folder, with the skins and presets the menus list:

| Platform | Folder |
| --- | --- |
| Linux | `~/.config/neoamp/` (or `$XDG_CONFIG_HOME/neoamp/`) |
| Windows | `%APPDATA%\NeoAmp\` |
| macOS | `~/Library/Application Support/NeoAmp/` |

- `settings.toml` holds the settings. Edit it while NeoAmp is closed, since a
  running NeoAmp rewrites it (without comments). A missing key keeps its
  default, and an unusable value (a volume out of range, a zoom between the
  steps) is brought into range or falls back on its own. A file that cannot
  be read as settings is renamed `settings.toml.bad`, and NeoAmp starts with
  the defaults.
- `playlist.m3u8` is the playlist as an extended M3U file, which other players
  can open too. The titles and lengths of its entries are read again from
  their files at startup, so a tag edited since shows up, and a title saved
  by an older version that read its tags wrongly is corrected. Streams are
  kept as their URLs, titled with their station's name, and are not read at
  startup.
- `skins/` (`Skins\` on Windows and macOS) holds the skins the Skins menu
  lists. A skin opened from anywhere else, dropped onto a window or given on
  the command line is copied in, so it stays listed.
- `presets/` (`Presets\`) holds equalizer presets saved from EQ presets >
  Save > Preset..., as Winamp `.eqf` files, and lists them under Load.
- `autoload.eqf` holds the auto-load presets: equalizer settings kept for one
  file name each (EQ presets > Save > Auto-load preset). With AUTO on, a
  file's preset loads as it starts.
- `milkdrop/` (`MilkDrop\`) holds your MilkDrop presets and the pictures they
  use (see [MilkDrop](#milkdrop)).

[SETTINGS.md](SETTINGS.md) describes every setting: what it controls, the
values it takes and its default.

`NEOAMP_CONFIG_DIR=<folder>` keeps all of it somewhere else (see
[Environment variables](SETTINGS.md#environment-variables)). Files, a skin or
`--scale` given on the command line take precedence over what was saved and
are remembered in turn, so files replace the saved playlist (`--enqueue` adds
them to it instead). The output device chosen in the Options menu is
remembered too; one that is not connected when NeoAmp starts stays chosen,
and plays once it is.

The positions of the equalizer, playlist and MilkDrop are kept relative to
the main window, so docked windows stay docked, and they are converted when
the zoom or the desktop's scale has changed since. Closing one of them also
remembers where it was, and it reopens there, as in Winamp; MilkDrop closed
while it fills the screen reopens where its window was. A window whose title bar would land
off every screen (a monitor unplugged since, say) is placed the default way
instead. Each file is written beside the old one under a temporary name and
then renamed over it, so a crash during a save leaves the old file whole.

Where the platforms differ:

- **Pure Wayland:** window positions can be neither read nor set, so they are
  not saved. Whatever an X11 session saved stays for the next one.
- **Minimized windows** have no position worth keeping (Windows reports one far
  off the screen), so the last one from before is kept.
- **File names that are not valid Unicode**, which Linux allows, are written
  to the playlist as raw bytes and come back exactly. A skin at such a path is
  not remembered, because TOML holds only Unicode text. On Windows, the rare
  path that is not valid Unicode (an unpaired surrogate) is written with
  replacement characters, and that entry will not play after a restart.

## Limitations

- Classic 2.x skins (`.wsz`) only. Modern `.wal` skins are a different format.
- The minibrowser window and a Preferences dialog (Winamp's Ctrl+P) are not
  implemented. The menus leave out what NeoAmp cannot do yet
  (Preferences and the like) rather than grey it.
- The File info dialog shows tags but cannot edit them.
- The Skin Museum lists skins by their file names only, without the museum's
  other details, and only in the museum's own order or by search.
- Internet radio plays HE-AAC ("AAC+") streams only as their AAC core,
  without their high frequencies, and does not play Opus or HLS streams (see
  [Internet radio](#internet-radio)). There is no directory of stations, no
  recording of streams, and no seeking in a stream or a file on the web.
- The playlist's MISC OPTIONS item does nothing, and there is no right-click
  menu for the playlist's entries (a right-click there opens the main menu).
- The dialogs' edit boxes paste (Ctrl+V) and select all (Ctrl+A), but cannot
  copy, or select part of their text. The Jump to file dialog keeps its
  highlight by position, not by entry, if the playlist changes while it is
  open.
- Gapless playback leaves out streams and files shorter than half a second
  (see [Gapless playback](#gapless-playback)).
- Explorer opens at most 100 files together in NeoAmp. The Linux Flatpak is
  not offered for skins, which have no standard file type there.
- The "now playing" display shows no cover art.
- MilkDrop shows no song titles or other text over the picture, and has no
  preset editor, mash-ups or desktop mode. A few presets' shaders (5 of the
  15,895 in projectM's "cream of the crop" collection) cannot be translated,
  and those presets draw with MilkDrop's plain shaders instead.
- Output devices, media controls and handing files to the running NeoAmp
  have been tried on Linux only. On Windows and macOS they follow what cpal
  and souvlaki document.
- The playlist shows a skin's font only where NeoAmp has a stand-in for it
  built in; any other font gives way to Liberation Sans (see
  [Skin fonts and pointers](#skin-fonts-and-pointers)). Skins' animated
  pointers stand still.
