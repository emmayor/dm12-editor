# Filters and amplifier

## VCF, the low-pass filter

An analog filter designed for this synth. It passes low frequencies and cuts the harmonics above
the cut-off, switchable between **2 poles (12 dB per octave)** and **4 poles (24 dB per octave)**.
There is one filter per voice.

![filter] Cut-off, resonance and the two slopes. Four poles remove more above the cut-off and sound deeper; two sound brighter and more natural.

| Control | Range | Default |
|---|---|---|
| FREQ | 50 Hz to 20 kHz | 20 kHz (open) |
| RES | 0 to 100% | 0 |
| ENV | 0 to 100% | 0 |
| INVERT | On, Off: turns the VCF envelope upside down | |
| LFO | 0 to 100% | 0 |
| KYBD | 0 to 100% | 0 |
| 2-POLE | On (2 pole), Off (4 pole) | Off |

**Resonance** emphasizes the frequencies around the cut-off. When high, the filter
**self-oscillates**. Its pitch tracking stays accurate, so it can be played as a third, fully
polyphonic oscillator. This relies on the VCF calibration.

**ENV:** use lower amounts with normal polarity and higher ones when inverted. If the filter is
already wide open, a positive envelope or LFO cannot raise the cut-off further.

**KYBD:** notes above middle C open the filter more, notes below close it, keeping the tone even
across the keyboard.

### VCF EDIT menu

| Item | Meaning | Default |
|---|---|---|
| BASS-BOOST | The same switch as BOOST under the HPF | Off |
| VELOCITY-SENS | 0 to 255: how much velocity raises the envelope's effect | 128 |
| P.BEND-FREQ | 0 to 255: how much the pitch wheel moves the cut-off | 128 |
| LFO-SELECT | LFO 1 or LFO 2 for the LFO fader. LFO 2 leaves LFO 1 free for pitch | LFO 2 |
| AFT-LFO-DEPTH | 0 to 255: aftertouch adds LFO depth | 0 |
| MW-LFO-DEPTH | 0 to 255: the mod wheel adds LFO depth | 0 |
| LPF-TYPE | 2-POLE or 4-POLE, as the panel switch | 4-POLE |

> **Shortcut:** hold **VCF EDIT** and move the VCF LFO fader to choose LFO 1 or 2.

## HPF, the high-pass filter

One filter on the **sum of all voices**, after the VCA. It cuts below its frequency at 6 dB per
octave. Use it to remove subsonics, shape the tone, or sweep it. It is a modulation destination.

| Control | Range | Default |
|---|---|---|
| FREQ | 20 Hz to 2 kHz | 20 Hz (open) |
| BOOST | On, Off | Off |

![hpfwaves] Raising the high-pass removes the fundamental: saw and square turn into spikes.

**BOOST** is an analog shelving circuit that lifts the bass around 100 Hz, with DC blocking, for
more depth and body. Its curve is drawn on the PROG page only if the HPF fader was moved last.

![boost] The bass boost.

## VCA, the amplifier

It has two stages:

1. A **stereo VCA in each voice**, driven by the VCA envelope, pan spread, velocity and the matrix
   pan destination.
2. A **common VCA** that compensates level between programs. The **LEVEL** control sets it, from
   -12 to +6 dB (default 0 dB).

### VCA EDIT menu

| Item | Range | Default |
|---|---|---|
| ENVELOPE-DEPTH | 0 to 255: how much the VCA envelope shapes the voice | 255 |
| VELOCITY-SENS | 0 to 255: harder playing is louder | 128 |
| PAN-SPREAD | -128 to +127: voices across the stereo image | 0 |
| VCA-MODE | BALLSY, or TRANSPARENT with reduced VCA level | |

![panspread] With positive spread the voices run left to right, with negative right to left. The middle voices stay nearer the centre.
