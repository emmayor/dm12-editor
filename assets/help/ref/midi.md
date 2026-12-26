# MIDI implementation

Channels 1 to 16, notes C0 to C8. Note on and off velocity, channel aftertouch, pitch bend,
program change, bank select, NRPN, MIDI clock and Device Inquiry are supported. Polyphonic (key)
aftertouch is not listed as transmitted or received in this version of the manual's chart.

**Bank select:** CC 32 (LSB) 0 to 7 selects banks A to H.

## Continuous controllers

+++ Performance and channel messages
| CC | Function |
|---|---|
| 0, 32 | Bank select MSB, LSB |
| 1 | Modulation wheel |
| 2 | Breath controller |
| 4 | Foot controller |
| 5 | Portamento time |
| 6, 38 | Data entry MSB, LSB |
| 7 | Channel volume |
| 8 | Balance |
| 10 | Pan |
| 11 | Expression |
| 64 | Sustain pedal |
| 96, 97 | Data increment, decrement |
| 98, 99 | NRPN LSB, MSB |
| 100, 101 | RPN LSB, MSB |
| 115, 116, 117 | 3D controller X, Y, Z |
| 120 | All sound off |
| 121 | Reset all controllers |
| 122 | Local control on/off |
| 123 | All notes off |
| 124, 125 | Omni off, on |
| 126, 127 | Poly off, on |
+++

+++ Panel parameters
| CC | Parameter | CC | Parameter |
|---|---|---|---|
| 12 | Arp rate | 26 | OSC 2 level |
| 13 | Arp gate time | 27 | Noise level |
| 16 | LFO 1 rate | 28 | Unison detune |
| 17 | LFO 1 delay | 29 | VCF frequency |
| 18 | LFO 2 rate | 30 | VCF resonance |
| 19 | LFO 2 delay | 31 | VCF envelope |
| 20 | OSC 1 pitch mod | 33 | VCF LFO |
| 21 | OSC 1 PWM | 34 | VCF keyboard |
| 23 | OSC 2 pitch mod | 35 | HPF frequency |
| 24 | OSC 2 tone mod | 36 | VCA level |
| 25 | OSC 2 pitch | | |
+++

+++ Envelopes and curves
| Envelope | Attack | Decay | Sustain | Release | Curves (A, D, S, R) |
|---|---|---|---|---|---|
| VCA | 37 | 39 | 40 | 41 | 50 to 53 |
| VCF | 42 | 43 | 44 | 45 | 54 to 57 |
| MOD | 46 | 47 | 48 | 49 | 58 to 61 |
+++

+++ Effects
| CC | Function |
|---|---|
| 62, 63, 65 to 74 | Slot 1, parameters 1 to 12 |
| 75 to 86 | Slot 2, parameters 1 to 12 |
| 87 to 95, 102 to 104 | Slot 3, parameters 1 to 12 |
| 105 to 108 | Effect type of slots 1 to 4 |
| 109 to 112 | Gain of slots 1 to 4 |
| 113 | Analog thru |
| 114 | Effects mode |
+++

> CCs cannot reach every parameter, and carry only 128 steps. **NRPN** covers the whole program in
> finer resolution, which is why this app uses it.
