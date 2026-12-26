# Polyphony, unison and portamento

Twelve voices. The **POLY** section covers three menus: press **POLY EDIT** once for voice, twice
for pitch, three times for poly chain.

## Unison detune

The fader spreads up to **+/- 50 cents** across the voices of a unison note. With OSC KEY-DN-RESET
on, all oscillators start together and the drift between them is much clearer.

![unison] An even number of voices surrounds the played pitch; an odd number puts one voice on it.

## Voice parameters

| Item | Options | Default |
|---|---|---|
| POLYPHONY | See below | Poly |
| UNISON DETUNE | 0 to +/- 50 cents | 0 |
| PRIORITY | Lowest, Highest, Last | Last |
| ENV-TRIGGER | Mono, Retrigger, Legato, One-shot | Mono |
| OSC-DRIFT | 0 to 255: slow random detuning of both oscillators | 0 |
| PARAM-DRIFT | 0 to 255: random drift of other parameters | 0 |
| DRIFT-RATE | 0 to 255: from 25-50 ms to 2.5-5 s per drift | 0 |

### Polyphony

| Mode | Voices per note | Notes |
|---|---|---|
| Poly | 1 | 12 |
| Poly-6, Poly-8 | 1 | 6, 8 |
| Unison-2, 3, 4, 6, 12 | 2, 3, 4, 6, 12 | 6, 4, 3, 2, 1 |
| Mono | The same single voice | 1 |
| Mono-2, 3, 4, 6 | The same 2 to 6 voices, spread as in unison | 1 |

### Priority

- **Lowest:** a lower new note takes the voice of the highest one.
- **Highest:** a higher new note takes the voice of the lowest one.
- **Last:** the new note takes the voice of the note played least recently.

PRIORITY is not offered in poly chain mode, where extra notes go to the next unit.

### Envelope trigger

- **Mono:** the attack starts from the envelope's current level.
- **Retrigger:** reset to zero, then attack.
- **Legato:** no new attack until all notes are released.
- **One-shot:** reset, attack, decay, then straight to release with no sustain.

### Drift

Both drifts recreate the instability of vintage analog synths, with an independent random generator
in every voice. PARAM-DRIFT acts on: OSC 1 pitch mod and PWM, OSC 2 pitch mod and tone mod, VCF
frequency, resonance, envelope and LFO depth, and VCA envelope depth.

## Pitch parameters

| Item | Range | Default |
|---|---|---|
| TRANSPOSE | -48 to +48 semitones | 0 |
| PORTA-TIME | 0 (off) to 255 (10 s), as the PORTAMENTO knob | 0 |
| PORTA-MODE | 14 modes, below | |
| PORTA-OSC-BAL | -128 to +127 | 0 |
| P.BEND RANGE+ | -24 to +24 semitones | +2 |
| P.BEND RANGE- | -24 to +24 semitones | -2 |
| GLOBAL-TUNE | -128 to +127 | 0 |

> **Out of tune?** Check that TRANSPOSE and GLOBAL-TUNE are at 0.

### Portamento modes

| Mode | Glide | Only when notes overlap | Shape |
|---|---|---|---|
| Normal | Fixed time | No | Linear |
| Fingered | Fixed time | Yes | Linear |
| Fix-Rate | Fixed rate: far notes take longer | No | Linear |
| Fix-Fing | Fixed rate | Yes | Linear |
| Exp | Fixed rate | No | Exponential |
| Exp-Fing | Fixed rate | Yes | Exponential |
| Fixed +2, -2 | Starts 2 semitones above or below | No | Exponential |
| Fixed +5, -5 | Starts 5 semitones above or below | No | Exponential |
| Fixed +12, -12 | Starts an octave above or below | No | Exponential |
| Fixed +24, -24 | Starts two octaves above or below | No | Exponential |

![porta] Gliding from one note to the next.

**PORTA-OSC-BAL:** positive values shorten OSC 1's glide, none at +127; negative values shorten
OSC 2's, none at -127.

## Poly chain and keyboard split

Several DeepMinds (12D, 12 or 6) can be joined to add voices or split a keyboard. It works over
**5-pin MIDI only**, not USB or Wi-Fi.

| Item | Meaning |
|---|---|
| POLY-CHAIN | On: extra notes pass to the next unit |
| PROGRAM LINK | The next units follow the first one's program |
| KEY RANGE | On: this unit plays only a range of keys (split) |
| RANGE-LOWER, RANGE-UPPER | The range. Hold POLY EDIT and press a key to set it |

+++ Setting up a poly chain
1. MIDI OUT of unit 1 to MIDI IN of unit 2, and so on. A unit with a keyboard goes first.
2. Same firmware and same DEVICE ID on all units.
3. Each unit's RX channel equal to the previous unit's TX channel; MIDI-CTRL **NRPN** recommended.
4. POLY-CHAIN on for every unit but the last. PROGRAM LINK on for those that should pass the
   program on.
5. Mix the audio outputs of all units in a mixer.

With PROGRAM LINK on, the first unit sends its edit buffer by SysEx; the others show the name with
a *. Their bank and number do not change. With MIDI-CTRL on NRPN, every edit follows; on CC, only
fader moves; on Off, nothing.
+++

+++ Setting up a keyboard split
1. MIDI OUT of unit 1 to MIDI IN of unit 2; for a third unit, MIDI **THRU** of unit 2 to its input.
2. Same firmware and DEVICE ID, the same RX and TX channel on all, MIDI-CTRL **CC** (with NRPN,
   setting one unit's range changes the other's).
3. Optionally let unit 1 send the clock (ARP SETTINGS: INTERNAL, TRANSMIT-CLK on) and set unit 2
   to MIDI (Auto).
4. POLY-CHAIN **off** and KEY RANGE **on** for each unit.
5. Set each unit's range, as in this example.

![split] Each unit plays its own program on its side of the split.
+++
