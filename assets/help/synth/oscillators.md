# Oscillators and noise

The oscillators are fully analog in their signal path, with **digitally controlled pitch** for
accurate and stable tuning over the whole keyboard.

- **OSC 1** generates a sawtooth and a square wave, usable separately or together, with pitch
  modulation of both and pulse width modulation of the square.
- **OSC 2** generates a square wave, with pitch offset, its own level, pitch modulation and tone
  modulation.
- **Noise** is pink, with a low-frequency roll-off designed for this synth.

## Waveforms

![waves] The harmonics make the character.

- **Sawtooth:** rasping, buzzy and hard. It holds the fundamental and **every** harmonic, the nth
  at 1/n of the level. The classic start for basses, strings, brass and pads.
- **Square:** hollow. It holds only the **odd** harmonics, the nth at 1/n. Traditionally a
  clarinet; now also thin, nasal or cavernous sounds.
- **Noise:** equal energy in each octave, a rushing sound like a waterfall. For snares, breath and
  atmospheres.

## Faders and switches

| Control | Range | Default |
|---|---|---|
| OSC 1 pitch mod | 0.00 cents to 36 semitones, finer at the low end | 0 |
| OSC 1 PWM | 50.0% (square) to 99.0% (short pulse); as a depth, 0 to +/- 49% | 50% |
| Sawtooth, square | On, Off | Both on |
| OSC 2 pitch mod | 0.00 cents to 36 semitones, finer at the low end | 0 |
| OSC 2 tone mod | 50% to 100%; as a depth, 0 to +/- 49% | 50% |
| OSC 2 pitch | -12 to +12 semitones from OSC 1, in cents close to the centre | 0 |
| OSC 2 level | Off, -48 to 0 dB | Off |
| Noise level | Off, -48.1 to 0 dB | Off |
| Sync | On, Off | Off |

Detuning the two oscillators by a little makes a bigger, thicker sound without a noticeable change
of pitch. Larger intervals, such as a fifth, a seventh or an octave, add harmony or weight.

## Pulse width

![pwm] A pulse of width 1/n has no nth harmonics: at 33% the 3rd, 6th and 9th are missing.

With **PWM source** on **Manual** the fader sets the width, the share of the cycle that is high.
With an LFO or envelope as source, the fader sets how far the width moves. PWM does not affect the
sawtooth. It gives phasing movement, as in string sounds and drones; very high values at very low
pitches turn into clicks and thumps.

## Tone modulation

![tonemod] The tone modulation splits each half of the cycle with a pulse, widening as you raise it.

At 100% the interruption takes 60% of each half cycle. The harmonics change considerably, often
with a metallic quality: a double phasing effect, or complex string sounds.

## Sync

With **Sync** on, every new cycle of OSC 1 restarts OSC 2 wherever it is. Both then repeat at
OSC 1's frequency, and OSC 2's own pitch changes the **timbre**.

![sync-low] 1. OSC 2 lower than OSC 1: it is restarted before finishing a cycle.

![sync-high] 2. OSC 2 higher than OSC 1: it is restarted during a later cycle.

![sync-half] 3. OSC 2 below half of OSC 1: it never reaches its negative half, so it gives no output.

## OSC EDIT menus

Press **OSC EDIT** once for OSC 1, again for OSC 2.

### Common to both

| Item | Options | Default |
|---|---|---|
| RANGE | 16' (lowest C = 16.35 Hz), 8' (32.7 Hz), 4' (65.4 Hz) | 8' |
| P.MOD-SRC | LFO-1, LFO-2, ENV-1, ENV-2, ENV-3, LFO-1 (Uni), LFO-2 (Uni) | LFO-1 |
| AFT>P.MOD | 0 to 255: extra pitch modulation from aftertouch | 0 |
| WHEEL>P.MOD | 0 to 255: extra pitch modulation from the mod wheel | 0 |

A **bipolar** LFO swings the pitch both ways. A **Uni** LFO or an envelope only raises it, so the
played note stays the reference.

### OSC 1 only

| Item | Options | Default |
|---|---|---|
| PWM-SRC | MANUAL, LFO-1, LFO-2, ENV-1, ENV-2, ENV-3 | MANUAL |
| P.MOD MODE | OSC1+2, OSC1: which oscillators OSC 1's pitch mod fader moves | |
| KEY-DN-RESET | On, Off: restart the waveform on each key press | Off |

Moving both oscillators is useful for vibrato and similar effects on the whole note.

### OSC 2 only

| Item | Options |
|---|---|
| T.MOD-SRC | MANUAL, LFO-1, LFO-2, ENV-1, ENV-2, ENV-3 |

> **Shortcut:** hold **OSC EDIT** and move a PITCH MOD fader, PWM or TONE MOD to change that
> fader's source.

## Examples

> **Classic sync lead**
> 1. Saw on, OSC 2 level up, **Sync** on.
> 2. OSC 2 pitch up several semitones.
> 3. Choose ENV-3 as OSC 2's P.MOD-SRC and raise its pitch mod: the tone sweeps with each note.

> **PWM string pad**
> Square only, PWM-SRC LFO-1, a slow LFO 1, moderate depth, then add chorus.
