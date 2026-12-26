# Modulation matrix

Modulation means one signal (the **source**) controlling a property of another (the
**destination**). An LFO moving the filter cut-off does what your hand could, but leaves it free,
and also allows synchronization, speeds beyond any hand, exact or deliberately inexact movement,
and several destinations at once.

The matrix has **eight busses**, each with a source, a destination and a depth, and is stored with
the program.

![matrix] A bus: source, depth, destination.

## Editing

Press **MOD** (below the DATA ENTRY fader). BANK/UP, BANK/DOWN, -/NO and +/YES move; the knob or
DATA ENTRY change the source, destination or depth.

## Things you can do

- Several sources on one destination.
- A source on a parameter that affects another modulation, such as LFO rate.
- A source on the **depth** of another bus (Mod 1 to 8 Depth).

## Sources

| Source | Meaning |
|---|---|
| Pitch Bend, Mod Wheel | The wheels |
| Foot Ctrl, Breath Ctrl, Expression | Pedals and controllers |
| Pressure | Aftertouch |
| LFO 1, LFO 2 | Bipolar |
| LFO 1 Uni, LFO 2 Uni | Unipolar |
| LFO 1 Fade, LFO 2 Fade | The LFO's delay fade envelope |
| Env 1, 2, 3 | VCA, VCF and MOD envelopes |
| Note Number, Note Velocity, Note Off Vel | From the key played |
| Ctrl Seq | Control sequencer |
| Voice Num, Uni Voice | Number of the voice, or of the voice within a unison note |
| CC X, Y, Z | Continuous controllers 115, 116 and 117 |

## Destinations

+++ LFOs, oscillators and portamento
LFO 1 and 2: rate, delay, slew rate and shape. OSC 1+2 pitch and fine; OSC 1 pitch and fine; OSC 2
pitch and fine. OSC 1 pitch mod depth, PWM depth, OSC 2 tone mod depth, OSC 2 pitch mod depth.
Portamento time.
+++

+++ Filters and amplifier
VCF cut-off, resonance, envelope depth and LFO depth. HPF frequency. VCA gain of all voices (VCA
All) or only the sounding ones (VCA Active), VCA envelope depth, pan spread and voice pan.
+++

+++ Envelopes
All envelope rates, attacks, decays, sustains or releases. All rates or all curves of one envelope.
For each envelope: attack, decay, sustain and release, and the curve of each.
+++

+++ Everything else
OSC 2 level, noise level, unison detune, oscillator drift, parameter drift, drift rate,
arpeggiator gate, sequencer slew, the depth of busses 1 to 8, the twelve parameters of each effect
slot, and the level of each slot.
+++

> Destinations that reach something common to all voices (OSC 2 level, noise, HPF, unison detune,
> drift, arpeggiator gate, sequencer slew, effects) cannot differ from voice to voice.

## Examples

> **Vibrato on the mod wheel:** LFO 1 to OSC 1+2 pitch, depth 0; then Mod Wheel to that bus's depth.

> **Brighter with velocity:** Note Velocity to VCF Freq, positive.

> **Width:** Voice Num to Pan.
