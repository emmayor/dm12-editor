# Control sequencer

Not a note sequencer: it produces a stepped **modulation signal**. Route **Ctrl Seq** to any
destination in the modulation matrix. It is stored with the program.

![sequencer] Step values, played at the clock division.

To learn it, pick a program that uses it (SEQ is inverted on the PROG page), press **MOD** to see
where it goes, then change steps while you play.

## CONTROL SEQUENCER menu

Press the ARP/SEQ **EDIT** switch twice.

| Item | Options | Default |
|---|---|---|
| ENABLE | On, Off | |
| CLOCK DIVIDER | 4, 3, 2, 1, 1/2 ... 1/64 | 1/16 |
| LENGTH | 2 to 32 steps | 6 |
| SWING | 50 to 75% | 50% |
| SLEW-RATE | 0 (instant steps) to 255 (full smoothing) | 0 |
| KEY/LOOP | Loop On, Key Sync On, Key&Loop On | |
| SEQUENCE | Opens the editor | |

| KEY/LOOP | Behaviour |
|---|---|
| Loop On | Loops, ignoring keys. Useful with the arpeggiator |
| Key Sync On | Restarts on each key press, and does not loop |
| Key&Loop On | Loops, and restarts on each key press |

## Sequence editor

| Switch | Function |
|---|---|
| Rotary knob | Choose the step |
| PROG (VALUE) | Edit values; change with BANK/UP, BANK/DOWN or DATA ENTRY |
| GLOBAL (LEN) | Edit the length |
| COMPARE (COMP) | Compare with the stored sequence |
| WRITE (SAVE) | Write the program |

To duplicate a step, hold PROG (VALUE turns into DUP), turn to the target and release.

> **Example: rhythmic filter:** Ctrl Seq to VCF Freq, length 8, divide 1/16, a little slew.
