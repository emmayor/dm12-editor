# Managing programs on the synth

The synth holds **1024 programs**: 8 banks (A to H) of 128. All can be overwritten. They are kept
in EEPROM and survive a power cycle.

## Selecting

| Method | How |
|---|---|
| Step | **-/NO**, **+/YES** for the previous or next program; **BANK/UP**, **BANK/DOWN** for banks |
| Browser | Hold **PROG** and turn the rotary knob (or press GLOBAL). Each program loads as you stop on it |
| Category | Hold **PROG**: -/NO, +/YES step within the category; BANK/UP, BANK/DOWN change category |
| MIDI | A program change message |

While PROG is held, a help box lists what else can be done.

## Categories

NONE, BASS, PAD, LEAD, MONO, POLY, STAB, SFX, ARP, SEQ, PERC, AMBIENT, MODULAR and USER-1 to
USER-4. The user categories appear in the list only once a program has been written to them.

## Favorites

| To | Press |
|---|---|
| Add the current program | Hold PROG and FX, press +/YES |
| Browse favorites | Hold PROG and FX, turn the knob |
| Remove the current one | Hold PROG and FX, press -/NO |
| Empty the whole list | Hold PROG and FX, press WRITE, then confirm with +/YES |

Removing a favorite never deletes the program itself.

## Shortcuts for a starting point

- **Default program:** hold **PROG** and press **COMPARE**.
- **Revert to panel:** hold **PROG** and press **WRITE**. Every parameter takes the position of its
  physical control. The sound usually changes a lot.

## Writing

1. Press **WRITE**. The WRITE PROGRAM menu opens.
2. Move between its three sections with **-/NO** and **+/YES**. The selected one is inverted.
3. Choose the **location** (bank and number).
4. Choose the **category**.
5. Under **TO BE REPLACED BY**, edit the name: -/NO and +/YES step through the characters;
   BANK/UP, BANK/DOWN, the knob or a fader change them. **FX** cycles lower case, upper case and
   numbers and symbols; **GLOBAL** deletes a character.
6. Press **WRITE** again. **PROG** cancels.

**COMPARE** in this menu plays the program that is about to be overwritten. If unsaved edits are
held in backup memory it first says **COMPARE: Clear Backup**; press once to clear, then listen.

To **rename** a program, write it to its own slot with a new name.

## Recovering unsaved edits

All changes are held in temporary editing memory and copied to backup memory. If you choose another
program without writing, a message offers **Press COMPARE to restore edits**. Then write it.

## COMPARE

COMPARE does two jobs: it switches between your edit and the stored program, and it shows where the
faders stand against the stored values. There are four pages (-/NO, +/YES, or move a fader):

| Page | Faders |
|---|---|
| 1 | Arpeggiator, sequencer and LFOs (the first bar stands for the portamento knob) |
| 2 | Oscillators |
| 3 | Unison, VCF, HPF and VCA |
| 4 | Envelopes |
