# Signal path and voices

The DeepMind is a **12-voice** synthesizer with analog oscillators and filters, digital control and
a digital effects section. Each voice is a complete little synth; the effects are shared.

![path] One voice, then the shared effects. Dashed lines are control signals.

## Per voice

| Stage | Role |
|---|---|
| OSC 1 | Sawtooth and square (pulse) waves, together or alone |
| OSC 2 | A second square wave with its own pitch, level and tone modulation |
| Noise | Pink noise, for breath, wind and percussion |
| VCF | Resonant low-pass filter, 12 or 24 dB per octave |
| VCA | Shapes the loudness with its envelope |
| Envelopes | Three: VCA, VCF and MOD (free for anything) |
| LFOs | Two, independent in every voice |

## Shared

After the voices are mixed come the **high-pass filter** and **bass boost**, then the four effect
slots. Because effects are shared, a modulation that differs per voice (velocity, say) cannot act
differently on each note inside an effect.

## Voices are precious

Unison and stacked modes spend several voices on one note. With Unison-4, only three notes can
sound at once. Long release times also keep voices busy after you let go.

> **Example: how many notes?** Unison-2 gives 6 notes, Unison-3 gives 4, Unison-12 gives 1.
