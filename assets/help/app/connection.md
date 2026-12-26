# How it talks to the synth

Everything travels as MIDI, over the USB cable. The app keeps a background thread for MIDI, so the
window never freezes while waiting for the synth.

![dataflow] What goes each way.

## Three places a sound can be

| Place | Where it is | Changes when |
|---|---|---|
| Edit buffer | The synth's working memory: what you hear | You turn a control, on the synth or here |
| Stored preset | One of the 1024 slots inside the synth | You write it (Save, Save To, Manager) |
| The app's copy | A file on your computer | A scan, a save, or a preset read back |

## Messages used

| Message | Used for |
|---|---|
| Identity request | Finding the synth and its device ID when connecting |
| SysEx program dump | Reading and writing stored presets, one program is 245 bytes |
| SysEx edit buffer dump | Loading a whole sound without touching the stored presets |
| NRPN | Changing one parameter; the synth also reports knob moves this way |
| Bank select + program change | Loading a stored preset, as from the synth's panel |

## Staying in step

- After loading a preset, the app **reads the edit buffer back** and checks its name. If the synth
  did not change, you are told to set program change to **RX** or **RX-TX**.
- Changing an effect type makes the synth load new effect values, so the app reads them back a
  moment later.
- Knob moves on the synth show on screen only if USB control is set to **NRPN** (Settings).
- A MIDI controller that moves a knob also triggers a read-back once it stops.
- If the cable is pulled, the app retries every few seconds and reconnects by itself.

> **Note:** another program that holds the MIDI port (a DAW, the Behringer app) can stop this one
> from connecting. Close it, or give only one of them the port.

## Firmware differences

The manual is older than the firmware. On firmware 1.1.2 programs are 245 bytes, the modulation
sources and destinations are numbered differently, the control sequencer has its own clock list,
and its length is stored as steps minus 2. The app follows the hardware. Tested with a
DeepMind 12D; the keyboard models are untested.
