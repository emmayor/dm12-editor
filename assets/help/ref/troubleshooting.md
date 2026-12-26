# Troubleshooting and service

## Powering up and down

**Up:** connect everything, keep external devices off, set VOLUME to 0, switch on at the rear, wait
for the PROG page, then switch on the other devices and raise the volume.

**Down:** turn down and switch off the audio devices first.

## Problems

| Symptom | Check |
|---|---|
| No sound | Cables, volume, the keyboard's connection and MIDI settings. Load the default program: if it sounds, look for the setting that silences your program |
| No response to keys or controls | MIDI connections and settings; KEY RANGE in the chain parameters |
| A program sounds different | Use COMPARE to match the faders; check the mod wheel's position |
| No MIDI out | Cables, and the MIDI, USB or Wi-Fi settings |
| Arpeggiator or sequencer not running | The clock source |
| Hum or buzz | A ground loop: power all devices from the same ground, use a DI box, or the opto-isolated DIN MIDI ports |
| Erratic behaviour | A MIDI loop feeding data back |
| Out of tune | TRANSPOSE and GLOBAL-TUNE; then calibrate the voices |
| Resonance does not track notes | Calibrate the voices |

## Bootloader menu

> **Factory and service use.** Improper use may damage the instrument. Back up your programs and
> patterns first.

With the synth off, hold **PROG** and **WRITE**, switch on, then release.

| Option | Does |
|---|---|
| 1. Format WiFi Flash | Factory use only |
| 2. MIDI Update | Factory use only |
| 3. Reset Cal Data | Resets the calibration |
| 4. Reset Chords | Clears the chord memory |
| 5. Reset PolyChords | Clears the poly chord memory |
| 6. Reset Globals | Resets the global settings |
| 7. Reset ALL | All of the above formatting and resets |
| 8. EXIT | Back to normal operation |

Select with BANK/UP, BANK/DOWN and press +/YES.
