# Arpeggiator

Switch it on with **ON/OFF** and hold one or more notes; it stops when all keys are released. The
switch affects only the arpeggiator, not the control sequencer.

![arpmodes] The order the held notes are played in.

## Panel controls

| Control | Range | Default |
|---|---|---|
| RATE | 20 to 275 BPM, the master tempo | 120 |
| GATE TIME | 0 (no note) to 255 (full step) | 128 (half a step) |
| TAP/HOLD: tap | The tempo is the average of the last 5 taps | |
| TAP/HOLD: hold over 1 second | Latches HOLD on or off | Off |

The master BPM also drives the sequencer and anything synchronized to it: LFOs and some effect
times. With an external clock, TAP/HOLD flashes at its rate.

With HOLD on, the arpeggio continues after you let go. While keys are still down you can add notes;
after releasing all, the next key starts a new chord. HOLD also works with the arpeggiator off,
keeping notes in their sustain stage so both hands are free for sound design.

## ARPEGGIATOR menu

Press **EDIT** in the ARP/SEQ section. Pressing it again steps through Arpeggiator, Control
Sequencer and Arp Settings.

| Item | Options | Default |
|---|---|---|
| KEY SYNC | On: starts with the first key. Off: follows the running clock | Off |
| OCT | 1 to 6 octaves | 2 |
| MODE | 11 modes, below | UP |
| HOLD | The same as the panel's HOLD | Off |
| CLOCK DIVIDER | 1/2 to 1/48 | 1/16 |
| RATE | As the RATE fader | 120 |
| SWING | 50 (straight) to 75%; 66% gives triplet feel | 50% |
| PATTERN | None, Preset 1-32, User 1-32 | None |

In a GATE mode of the sustain input, clock divider, rate and swing read **(Gate)**: the gate signal
drives the notes instead.

### Modes

| Mode | Order |
|---|---|
| UP | Lowest to highest, repeated |
| DOWN | Highest to lowest, repeated |
| UP-DOWN | Up then down, without repeating the end notes |
| UP-INV | Up, then up again with the chord inverted |
| DOWN-INV | Down, then down in the 2nd inversion, an octave lower |
| UP-DN-INV | Up, up in the 1st inversion, down in the 2nd, down in the 1st |
| UP-ALT | Lowest, highest, next lowest, next highest... |
| DOWN-ALT | Highest, lowest, next highest, next lowest... |
| RAND | At random |
| AS PLAYED | In the order you pressed the keys |
| CHORD | All notes together on every step |

### Swing

![swing] Every other step is delayed.

## Patterns

A pattern sets the **velocity** and **gate time** of each step, over up to 32 steps, and loops while
the arpeggiator plays. A pattern length different from the number of notes makes the accents drift
across the arpeggio.

There are 32 **preset** patterns (view only) and 32 **user** patterns. Select the PATTERN line and
press **+/YES** to open the editor.

| Switch | Function in the pattern editor |
|---|---|
| -/NO, +/YES | Choose the pattern |
| Rotary knob | Choose the step |
| BANK/UP, BANK/DOWN, DATA ENTRY | Change the value |
| PROG (VEL) | Edit velocity, shown as bar height |
| FX (GATE) | Edit gate time, shown as bar width |
| GLOBAL (LEN) | Edit length, 1 to 32 |
| COMPARE (COMP) | Compare with the saved pattern (user patterns, once edited) |
| WRITE (SAVE/IMPORT) | Save to a user slot, or import any pattern into it |

+++ Duplicating and tying steps
- **Duplicate:** select the step, hold **PROG** (VEL turns into DUP), turn to the target, release.
- **Tie:** select the step, hold **FX** and turn the knob clockwise; TIE appears. Turn further to tie
  more steps, anticlockwise to remove.
- A * after the name means unsaved changes. Importing also has to be saved.
+++

The GATE TIME fader scales the pattern's gates: at maximum they are as written, at the middle half
as long.

## Arp settings (clock)

| Item | Options | Default |
|---|---|---|
| CLOCK | Internal, MIDI (Auto), USB (Auto) | MIDI (Auto) |
| TRANSMIT-CLK | Send MIDI clock (with Internal) | |
| ARP-TO-MIDI | Send the arpeggiator's notes out, to record them | Off |
| ARP-PARAMS | PROGRAM: stored with each program. GLOBAL: kept when you change program | |

The Auto modes fall back to the internal clock when no clock arrives. With an external clock,
-/NO and +/YES on ARP RATE nudge the sync point to make up for latency.

> Take care not to loop ARP-TO-MIDI output back into the synth through your DAW.
