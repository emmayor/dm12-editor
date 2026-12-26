<p align="center">
  <img src="assets/icon/icon.png" alt="DM12 Editor icon" width="128">
</p>

<h1 align="center">DM12 Editor</h1>

Version **0.1.0-alpha.4**

An unofficial editor and preset browser for the Behringer DeepMind 12, written in Rust + egui and
GPU rendered through wgpu. It is not made or endorsed by Behringer.

## Screenshots

**Synth**

![The Synth page: LFOs, oscillators, filter, amplifier, voice settings and envelopes](docs/screenshots/synth.png)

**Modulation**

![The Modulation page: sources wired to destinations on a patch board](docs/screenshots/modulation.png)

**Effect chain**

![The Effects page: four effects drawn in signal order](docs/screenshots/effects.png)

## Installing

Downloads are on the [releases page](https://github.com/emmayor/dm12-editor/releases). 0.1.0-alpha.4
has a Windows installer only; the latest Mac package is in 0.1.0-alpha.2 and the latest Linux one in
0.1.0-alpha.1.

### Windows

Run `DM12-Editor-<version>-setup.exe`. It installs for your user without administrator rights (you
can choose all users), adds a Start menu entry and an uninstaller, and needs 64-bit Windows 10 or
later. The installer is not code signed, so Windows SmartScreen may warn about it: **More info**,
then **Run anyway**.

### macOS (untested)

For Apple and Intel Macs with macOS 11 or later. Unzip `DM12-Editor-<version>-macos.zip` and drag
**DM12 Editor** to Applications. It is not signed with an Apple developer account, so macOS blocks
it the first time: try to open it, then allow it under **System Settings → Privacy & Security**.
macOS asks for microphone access when you turn on audio monitoring.

### Linux (untested)

For 64-bit x86, built on Ubuntu 22.04. Unpack `DM12-Editor-<version>-linux-x86_64.tar.gz` and run
`./install.sh` in the unpacked folder to install for your user (`./install.sh --remove` takes it
away), or run `./dm12-editor` from there.

Then run **DM12 Editor** with the synth on and connected over USB.

### Updates

Versions after 0.1.0-alpha.3 look for a newer release on GitHub when they start, and say so at the
top of the window. **Settings → Updates** checks on demand and turns the check at start off. An
installed Windows copy can **Download and install**: the download is checked against the hash GitHub
lists, then the app closes, updates and opens again. On macOS and Linux, **Release page** opens the
download. The check requests only the public list of releases.

## Where your data is

Everything is kept in one folder:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\DM12 Editor` (paste that into Explorer's address bar) |
| macOS | `~/Library/Application Support/DM12 Editor` |
| Linux | `~/.local/share/DM12 Editor`, or under `$XDG_DATA_HOME` if set |

In it:

| File | What it holds |
|---|---|
| `dm12-editor.json` | A copy of the synth's presets, local banks and favorites |
| `dm12-prefs.json` | Settings of the app: theme, fonts, MIDI controllers, audio devices |

Updating and uninstalling leave this folder alone. To back it up or move to another computer, copy
it.
Exported `.syx` files go wherever you save them.

Earlier builds kept these files beside the program. A file found there is copied into the data
folder at start if the folder does not have it yet; the original stays. To carry it over to an
installed copy, run the new program once from the folder that holds your old files.

## Status

This is an alpha: expect bugs, and keep a backup of your synth's presets.

Still pending:

- **Preset blending**, the Behringer app's Preset Blender, is not implemented yet.
- **Effect values need testing on the synth.** Delay time in SYNC mode is confirmed. The note
  lengths for speeds in Hz and for pitch delays are not, and the values shown for other effect
  parameters have not all been compared with the synth's screen.
- Also unchecked: how an LFO's Rate fader divides into note lengths with Arp sync on, the depth
  range drawn around a modulated control, the stereo meter with live audio, and keyboard lighting
  from ARP-TO-MIDI.

Tested with one DeepMind 12D (the desktop module) on firmware 1.1.2, on Windows 11. The keyboard
models, DeepMind 12 and 6, are untested.

The Mac and Linux builds pass the automated tests but **have not been run with a synth**, or their
windows tried on a real machine. Reports are welcome.

## Features the Behringer app does not have

Compared with the App Store description of Behringer's app, so a feature it has but does not
advertise may be listed here.

- **Browse by category.** Filter all 1024 presets by category or bank, combine categories, search by
  name, sort by slot, name or category, and step through a category from the bar above any page.
- **Modulation patch board.** Drag sources and destinations onto a board and wire them; wire
  thickness shows depth. The eight routings are also listed under the board.
- **Right-click modulation.** Route, set or remove modulation from the control itself, with the
  routing's color and range drawn on it.
- **Effect signal chain.** The four effects drawn as faceplates in signal order, swapped by dragging,
  with the move animated.
- **Note lengths on time controls.** Set effect times and speeds, and synced LFO rates, as note values.
- **Chords.** Edit the synth's CHORD memory and poly chord banks from the computer.
- **On-screen keyboard** with pitch and mod wheels, lighting the notes you play, the synth sends and
  the chord holds.
- **Play from other MIDI controllers**, moved to the synth's channel, with an input channel filter.
- **Audio monitoring** of the synth through the system's audio or, on Windows, ASIO, with a stereo level meter.
- **Local preset banks** on the computer, and an automatic copy of any preset this program overwrites.
- **Themes and fonts:** Black, White or Classic, and a font each for titles, interface and readouts.
- **Help on every control**, shown in the status bar.
- **Built-in guide.** A Help page explains the app, the synth's hardware and menus, its sound
  engine and all 35 effects, with diagrams, examples and reference tables. It works without the
  synth connected.

## Features shared with the Behringer app

- Editing of the LFOs, oscillators, VCF, VCA/HPF, voice and portamento, and envelopes with curves.
- Modulation matrix, effects with routing and mode, the 32-step control sequencer, and the
  arpeggiator with its patterns.
- Preset library: copy between synth and local banks, import and export `.syx`, favorites, rename,
  set category, save to any slot.
- Global settings: channels, keyboard, pedals, poly chain and VCA mode.

## Pages

| Page | What it does |
|---|---|
| Browser | Presets filtered by category or bank (the two buttons above the sidebar), name and favorite, listed by slot, name or category |
| Synth | LFOs, oscillators, VCF, VCA/HPF, voice and portamento, envelopes with curves |
| Modulation | The patch board and the eight routings |
| Effects | Routing, mode, and the four effect slots with their parameters |
| Sequencer | The 32-step control sequencer |
| Arpeggiator | Settings, velocity/gate pattern editing, load and save of user patterns |
| Chords | The CHORD memory and poly chord banks |
| Manager | Copy presets between synth banks and local banks, import and export `.syx` |
| Play | Play the synth from other MIDI controllers, and monitor an audio input |
| Settings | Channels, routing, keyboard, pedals, poly chain, VCA mode |
| Help | A guide to the app and the synth |

The bar above every page shows the current preset: rename it, set its category, favorite it,
**Save** it to its slot, **Save To** any other bank and slot, **Revert** it, or **Reset** to a default program. The arrows step to the previous or next preset **By bank** (the default, as on the synth) or **By category**; the box beside those buttons shows the current preset's bank or category; picking another loads its first preset. The browser's filters do not affect them.

Point at any control and the right end of the status bar says what it does.

With an LFO's Arp sync on, its Rate fader steps through note lengths (4 bars to 1/64). The fader's range is assumed to be split equally between them.

## Good to know

- Edits change the synth's edit buffer immediately. Nothing is stored until you press **Save**, confirm **Save To**, or
  copy onto a synth bank, and both ask first.
- A preset overwritten from this program is copied to a local bank named "Replaced presets".
- To see knob moves made on the synth, set USB control to **NRPN** (Settings).
- If presets do not change on the synth, set USB program change to **RX** or **RX-TX**.
- The first start reads all 1024 presets (about 45 seconds). Press **Rescan** after saving presets
  from the synth's own panel.
- Favorites are stored on this computer, separate from the synth's own.
- In the browser: Ctrl+click combines categories, arrows browse, Enter reloads, Ctrl+F searches,
  Ctrl+D or right-click marks a favorite.
- On faders: drag to change, Shift+drag for fine steps, double-click for the default.
- **Right-click a control** that the synth can modulate to route a source to it, set the depth or
  remove the routing. A modulated control is outlined in the routing's color, with bars or arcs for
  its range. Effect parameters the synth can't modulate (delay times, factors, most switches) say so, and
  are left out of the destination lists. The range assumes full depth covers the whole control, and isn't checked against the synth.
- **Modulation:** a patch board for the matrix. Drag sources and destinations out of the two side
  toolboxes, arrange them as you like and drag from one block's dot to another to wire them (up to
  8). Drag the knob on a wire to set its depth; the crosses remove a wire or a block. The list above a knob gives the routing another number
  (1 to 8), which is what the **Mod N Depth** destinations act on. Thicker
  wires are deeper, dashed ones negative. Each preset you load is arranged automatically (**Tidy
  up** does it again); block positions are not saved. The same eight routings are listed under the board in two columns.
- **Effect times and speeds** can follow the tempo: **SYNC** under a control switches between a
  time (or speed) and note lengths from 4 bars to 1/64. Tick **Notes and time on one knob** to
  have both on the knob, as on the synth.
- **Synth:** each LFO's **Phase** can be Poly, Mono (one LFO for all voices)
  or Spread; the Phase fader shows and sets the spread in degrees, and is disabled for Poly and Mono.
- **Effects:** *Signal chain* draws the four slots in signal order as faceplates; drag knobs and
  faders up or down, and swap two effects by dragging one by its
  six-dot handle onto the other, or with the arrows, which point to its neighbors on screen
  (level and modulation routings move with the effect). The moved faceplates slide into place. *Parameter list* shows the same settings as sliders and buttons. Tick
  **Group by type** at the top of an effect menu to list the effects by what they do.
- **Sequencer and arpeggiator:** click or drag the **]** in the step ruler to set where the pattern
  ends.

## The keyboard

The strip along the bottom plays the synth with the mouse, with pitch and mod wheels. A window wide enough, such as a
maximized one, shows every note; in a smaller one the arrows move it by an octave. Keys light up orange for your own playing and controllers, blue for notes the synth
sends, and green for chord notes. The keyboard icon at the right of the status bar hides or
shows it. To see the arpeggiator there, turn on **ARP-TO-MIDI** in the synth's arpeggiator menu.

## Chords

The **Chords** page edits the synth's own **CHORD** memory (one chord that follows every key) and the
poly chord bank chosen on the synth (a chord per trigger key). Click keys or pick a shape, then send
it to the synth. Turn CHORD or POLY CHORD on with the synth's buttons; the synth does not report
them, so choose the matching **Keyboard shows** option to see the chord notes. The synth calls
middle C **C3**.

The manual does not describe the memory layout. It was worked out on firmware that reports chord
protocol version 7, and other versions are left alone.

## Playing and monitoring

- On **Play**, tick any number of MIDI controllers. What they send is moved to the synth's channel,
  so their own channel setting does not matter. **Input channel** limits this to what arrives on one
  channel, or **Any**. SysEx and clock are not passed on.
- A controller in use by another program may not open.
- For audio, choose the input the synth is plugged into, an output, the two input channels, and tick
  **Monitor**.
- On Windows, devices marked **(ASIO)** use the manufacturer's driver: all its input channels and lower delay.
  For the lowest delay pick the same driver as input and output. Only one ASIO driver can run at a
  time, and another program may be unable to use it meanwhile.
- With Windows audio, if only one input channel is offered, set the recording device to 2 channels
  in the Windows sound settings, or use ASIO.
- These choices are remembered between runs.

## Building

### Windows

Run `.\build.cmd build --release` (the program is `target\release\dm12-browser.exe`). It needs the
Visual Studio C++ tools, LLVM in `C:\Program Files\LLVM`, and Steinberg's ASIO SDK in `asio_sdk`
(from <https://www.steinberg.net/asiosdk>); `build.cmd` sets these paths.
`.\installer\build-installer.cmd` builds the program and then the installer into `dist`; it needs
Inno Setup 6 (`winget install JRSoftware.InnoSetup`). The ASIO SDK has its own licence, proprietary
or GPLv3: read it before sharing the program.

### macOS and Linux

The **Build** workflow on GitHub Actions tests and packages both. Run it from the Actions tab; it
also runs for `v*` tags, and the packages are attached to the run.

To build by hand, install Rust, then run `sh packaging/macos/package.sh` on a Mac, or on Linux
`cargo build --release` and `sh packaging/linux/package.sh`. Linux needs the ALSA, udev, Wayland,
xkbcommon and XCB development packages listed in `.github/workflows/build.yml`.
## Not covered

Besides preset blending: the Behringer app's firmware updater and its overview page of every
parameter, the device ID, the firmware version display and the synth's screen settings. It
connects over USB or MIDI ports that the system lists; network MIDI is not handled.

## Notes on the protocol

Verified on firmware 1.1.2, where it differs from the manual: programs are 245 bytes, the mod
source and destination numbering is different, the control sequencer has its own clock list, and
its length is stored as steps minus 2.

## Licence

Copyright (C) 2026 Emmanuel Mayor. DM12 Editor is free software under the GNU General Public License,
version 3: you may use, change and share it under the terms in [LICENSE](LICENSE). It comes with no
warranty. The bundled fonts keep their own licences (`assets/fonts`).

Not made or endorsed by Behringer. ASIO is a trademark of Steinberg Media Technologies GmbH.
