# Sequencer, arpeggiator and chords

## Sequencer page

The 32 steps of the control sequencer: a modulation source, not a note sequencer. Drag the bars to
set each step, above or below zero. Click or drag the **]** in the step ruler to set the length.
To hear it, route **Ctrl Seq** to a destination on the Modulation page.

## Arpeggiator page

Settings at the top, and below them the velocity and gate pattern. You can load one of the synth's
user patterns, edit it, and write it back after confirming. Edits to the pattern in use are sent
as you make them.

To see the arpeggiator's notes light up on the on-screen keyboard, turn on **ARP-TO-MIDI** in the
synth's arpeggiator settings.

## Chords page

Edits the synth's own **CHORD** memory (one chord that follows every key) and the current **POLY
CHORD** bank (a chord for each trigger key).

- Click keys or choose a shape, then send it to the synth.
- Turn CHORD or POLY CHORD on with the synth's buttons. The synth does not report them, so set
  **Keyboard shows** to the matching choice to see the chord notes light up.
- The synth calls middle C **C3**.

> **Note:** the manual does not describe the memory layout. It was worked out on firmware that
> reports chord protocol version 7; other versions are left alone.
