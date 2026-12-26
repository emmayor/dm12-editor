# Chord and poly chord

## Chord

One key plays a whole chord, transposed from its root to every key you play.

![chord] The stored shape follows the key you press.

1. Press **CHORD**. The screen shows **ARMED**.
2. Play the chord. Add notes as long as at least one is still held. Release all keys.
3. Press any key to play the chord from that note.

| Soft switch | Action |
|---|---|
| REC | Delete the chord and record a new one |
| DEL | Delete the chord |
| EXIT | Back to PROG; chord mode stays on |

Press CHORD again to leave chord mode. A chord has up to **12 notes**. Only the trigger notes are
sent over MIDI.

## Poly chord

Several chords, each assigned to its **own trigger key**, stored in **4 banks (A to D)**. You can
play other keys at the same time, within the 12 voices, but one trigger at a time.

**Change bank:** hold POLY CHORD and press the switch below the bank you want, or use -/NO, +/YES or
the knob.

### The screen

- Top: the whole MIDI range, with brackets around the two octaves shown below.
- Lower: two octaves around the last key, with its name.
- **T** marks trigger keys, **N** the notes of the selected chord, **E** a trigger set from an
  external keyboard.
- -/NO, +/YES and the knob jump from trigger to trigger; DATA ENTRY scrolls without jumping.

### Recording by hand

1. Press **POLY CHORD** (steady).
2. Choose a bank with **BNK UP**.
3. Press **REC**. **ARMED** shows and the switch double-flashes.
4. Play the chord (**LEARNING**), up to 12 notes, and release.
5. At **PRESS TRIGGER**, press the key that should play it.

> **Careful:** pressing an existing trigger replaces its chord without warning.

The status line reads CUSTOM, the chord type if recognized, and the notes.

### Creating with the wizard

1. Press **POLY CHORD**, then **WIZARD** (the GLOBAL switch).
2. At **PRESS ROOT NOTE**, hold a note. The chord sounds as you change its options.
3. Set **CAT**, **TYPE** and **MOD** with BANK/UP, BANK/DOWN (lines) and -/NO, +/YES, the knob or
   DATA ENTRY (values). Play another note to change the root.
4. Press **CREATE**, then the trigger key.

> **Shortcut:** in poly chord mode, hold a note and turn the knob to jump straight into the wizard.

| Soft switch | Action |
|---|---|
| REC | Record another chord |
| DEL | Delete the current trigger |
| VIEW | Details of the chord. Custom chords cannot be edited |
| EDIT, SAVE | Change a wizard chord, save to the same or a new trigger |

Press POLY CHORD again to turn the feature off. Banks are backed up through **SysEx EXPORT**. The
chord types and modifiers are listed in the appendix **Poly chords**.
