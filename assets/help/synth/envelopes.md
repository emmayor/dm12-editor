# Envelopes

There are three envelope generators per voice, each with four stages: **Attack, Decay, Sustain,
Release**.

- **VCA** shapes the level of each note.
- **VCF** moves the filter cut-off.
- **MOD** is free for any matrix destination.

![envelope] Attack, decay and release are times; sustain is a level.

| Stage | VCA | VCF | MOD |
|---|---|---|---|
| Attack | Time from silence to full level | Time for the filter to open from FREQ to the ENV amount | Time to reach the peak |
| Decay | Time to fall to the sustain level | Time to move to the sustain frequency | Time to fall to the sustain value |
| Sustain | Level while the key is held | Cut-off while the key is held | Value while the key is held |
| Release | Time to silence after release | Time for the filter to close | Time to return to zero |

## Editing

Press **VCA**, **VCF** or **MOD** to choose which envelope the four faders edit; its menu opens.
Move with BANK/UP, BANK/DOWN and -/NO, +/YES, and change values with the knob, DATA ENTRY or the A,
D, S, R faders.

## Trigger modes

| Mode | The envelope starts |
|---|---|
| Key | On each key press |
| LFO-1, LFO-2 | At the start of each LFO cycle |
| Loop | Again as soon as its release ends |
| Seq | On every control sequencer step |

In the looping modes the sustain stage is skipped: release follows as soon as sustain is reached.

## Curves

**CURVES** switches the faders from the stages to the **shape** of each stage. Choose VCA, VCF or
MOD, press CURVES, move the faders, and press it again to return.

![curves] A curve value of 128 is straight; 0 and 255 bend opposite ways.

| Fader | Controls |
|---|---|
| A | Curve of the attack |
| D | Curve of the decay |
| S | Slope of the sustain: it can fall, stay flat or rise |
| R | Curve of the release |

The retrigger behaviour (Mono, Retrigger, Legato, One-shot) is **ENV-TRIGGER** in the voice
parameters.

> **Three starting points**
> Pluck: A 0, D short, S 0, R short. Pad: A long, D long, S high, R long. Organ: A 0, D 0,
> S full, R 0.
