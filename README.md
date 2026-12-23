# DM12 Editor

A DeepMind 12 editor and preset browser in Rust + egui, GPU rendered through wgpu. It covers the
Behringer app except the Preset Blender.

Run `DM12 Editor.exe` with the synth on and connected over USB.

## Pages

| Page | What it does |
|---|---|
| Browser | Presets filtered by category or bank (the two buttons above the sidebar), name and favorite, listed by slot, name or category |
| Synth | LFOs, oscillators, VCF, VCA/HPF, voice and portamento, envelopes with curves |
| Effects | Routing, mode, and the four effect slots with their parameters |
| Sequencer | The 32-step control sequencer |
| Arpeggiator | Settings, velocity/gate pattern editing, load and save of user patterns |
| Manager | Copy presets between synth banks and local banks, import and export `.syx` |
| Play | Play the synth from other MIDI controllers, and monitor an audio input |
| Settings | Channels, routing, keyboard, pedals, poly chain, VCA mode |

The bar above every page shows the current preset: rename it, set its category, favorite it,
**Save** it to its slot, **Save To** any other bank and slot, **Revert** it, or **Reset** to a default program. The arrows step to the previous or next preset **By bank** (the default, as on the synth) or **By category**; the box beside those buttons shows the current preset's bank or category; picking another loads its first preset. The browser's filters do not affect them.

Point at any control and the right end of the status bar says what it does.

With an LFO's Arp sync on, its Rate fader steps through note lengths (4 bars to 1/64). The fader's range is assumed to be split equally between them.

## Appearance

**Settings → This app** picks the color theme (Black, White, Classic) and a font each for titles, the interface and readouts. The fonts are built into the program; their files and licenses are in `assets/fonts`.

## Good to know

- Edits change the synth's edit buffer immediately. Nothing is stored until you press **Save**, confirm **Save To**, or
  copy onto a synth bank, and both ask first.
- A preset overwritten from this program is copied to a local bank named "Replaced presets".
- To see knob moves made on the synth, set USB control to **NRPN** (Settings).
- If presets do not change on the synth, set USB program change to **RX** or **RX-TX**.
- The first start reads all 1024 presets (about 45 seconds). Press **Rescan** after saving presets
  from the synth's own panel.
- Presets, local banks and favorites are kept in `dm12-editor.json` next to the program.
- Favorites are stored on this computer, separate from the synth's own.
- In the browser: Ctrl+click combines categories, arrows browse, Enter reloads, Ctrl+F searches,
  Ctrl+D or right-click marks a favorite.
- On faders: drag to change, Shift+drag for fine steps, double-click for the default.
- **Themes:** Settings → This app picks Black (the default), White, or Classic.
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
  or Spread; the Phase fader sets the spread.
- **Effects:** *Signal chain* draws the four slots in signal order as faceplates; drag knobs and
  faders up or down, and swap two effects by dragging one by its
  six-dot handle onto the other, or with the arrows, which point to its neighbors on screen
  (level and modulation routings move with the effect). The moved faceplates slide into place. *Parameter list* shows the same settings as plain sliders.
- **Sequencer and arpeggiator:** click or drag the **]** in the step ruler to set where the pattern
  ends.

## The keyboard

The strip along the bottom plays the synth with the mouse, with pitch and mod wheels. A window wide enough, such as a
maximized one, shows every note; in a smaller one the arrows move it by an octave. Keys light up orange for your own playing and controllers, blue for notes the synth
sends, and green for chord notes. To see the arpeggiator there, turn on **ARP-TO-MIDI** in the synth's arpeggiator menu.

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
- Devices marked **(ASIO)** use the manufacturer's driver: all its input channels and lower delay.
  For the lowest delay pick the same driver as input and output. Only one ASIO driver can run at a
  time, and another program may be unable to use it meanwhile.
- With Windows audio, if only one input channel is offered, set the recording device to 2 channels
  in the Windows sound settings, or use ASIO.
- These choices are kept in `dm12-prefs.json`.

## Building

Run `.\build.cmd build --release` (the program is `target\release\dm12-browser.exe`). It needs the
Visual Studio C++ tools, LLVM in `C:\Program Files\LLVM`, and Steinberg's ASIO SDK in `asio_sdk`
(from <https://www.steinberg.net/asiosdk>). `.cargo\config.toml` holds these paths, two of them
absolute, so update it if the project moves. The ASIO SDK has its own licence, proprietary or
GPLv3: read it before sharing the program.

## Not covered

Device ID, firmware version display, and the synth's screen settings.

## Notes on the protocol

Verified on firmware 1.1.2, where it differs from the manual: programs are 245 bytes, the mod
source and destination numbering is different, the control sequencer has its own clock list, and
its length is stored as steps minus 2.

Build: `cargo build --release`, then copy `target\release\dm12-browser.exe`.
