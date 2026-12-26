# LFOs

The two LFOs are identical. They create control signals: vibrato (pitch), tremolo (level), filter
ripple (cut-off) and much more. Both are matrix sources, can trigger envelopes, and can reach audio
frequencies.

## Faders

| Control | Range | Default |
|---|---|---|
| RATE | 0.041 Hz (24.1 s) to 65.4 Hz (15.3 ms) | 0 |
| DELAY TIME | 0 to 6.59 s | 0 |

Through the matrix destination **LFO Rate** the speed can go up to **1280 Hz**. With the note number
as source this gives cross-modulation effects.

The delay is in two parts: about **40%** of the time gives no output, the other **60%** fades in.

![lfodelay] Delay, then fade.

The LEDs show the shape in use, and glow with the waveform's level.

## LFO EDIT menu

Press **LFO EDIT**. It flashes; BANK/UP, BANK/DOWN move; PROG leaves.

| Item | Meaning | Default |
|---|---|---|
| SHAPE | See below | Triangle |
| RATE | As the fader | 0 |
| KEY SYNC | On: restart at each note (the delay too). Off: run freely | Off |
| ARP SYNC | On: lock to the master BPM; RATE becomes CLOCK-DIVIDE | Off |
| SLEW-RATE | 0 to 255: smooths the waveform's transitions | 0 |
| PHASE | How the voices' LFOs relate: POLY, MONO or SPREAD | POLY |

![lfoshapes] Sine, triangle, square, ramp up, ramp down, sample and hold, sample and glide.

> **Shortcut:** hold **LFO EDIT** and move the RATE fader to change the shape.

## Phase

Every voice has its own LFOs.

- **POLY:** each voice runs independently.
- **MONO:** all voices share one.
- **SPREAD 1 to 254 degrees:** each voice is shifted by that amount from the one before. At 90
  degrees, four unison voices sit at 0, 90, 180 and 270.

![phasespread] Four voices with a phase spread.

## Clock divisions with ARP SYNC

| Value | Length | Value | Length |
|---|---|---|---|
| 4, 3, 2, 1 | Four to one notes | 1/12 | Eighth note triplet |
| 1/2 | Half | 1/16 | Sixteenth |
| 3/8 | Dotted quarter | 3/64 | Dotted thirty-second |
| 1/3 | Half note triplet | 1/24 | Sixteenth triplet |
| 1/4 | Quarter | 1/32 | Thirty-second |
| 3/16 | Dotted eighth | 3/128 | Dotted sixty-fourth |
| 1/6 | Quarter triplet | 1/48 | Thirty-second triplet |
| 1/8 | Eighth | 1/64 | Sixty-fourth |
| 3/32 | Dotted sixteenth | | |

See the appendix **Sync timing** for the lengths drawn.
