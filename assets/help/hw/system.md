# Global: system and calibration

## Versions

| Line | Firmware of |
|---|---|
| HOST-VER | The host |
| VOICE-VER | The voice board |
| DSP-VER | The effects processor |
| BOOT-VER | The bootloader |
| WIFI-VER | The Wi-Fi module |

## Fan speed

0 (off) to 255. There are two fans, one internal and one at the rear; at about 40 the internal fan
runs and the rear one is off. Do not turn them off if the room is hot.

## Voice calibration

The voices are calibrated at the factory. The filters are voltage controlled, so extreme
temperatures can move them, and you may want to recalibrate from time to time, after a firmware
upgrade, or when asked to by support. The oscillators are discrete analog circuits under digital
control and normally never need it.

| Routine | What it does |
|---|---|
| ALL | Runs every routine |
| VOICE CHECK | Functional tests of each voice |
| VCF | Tunes self-oscillation to 1 kHz to set the resonance, then checks 50 Hz, 220 Hz, 880 Hz and 10 kHz |
| VCF FINE | Scale and offset of all voices |
| OSC | Slope of the sawtooth in each octave, for even volume and pulse width |
| PW | Pulse width ratio |
| VCA | Bias voltage of the amplifiers |

Select the line and press **+/YES**. The run time is shown at the bottom. Waveforms are played, so
you may turn the volume down; **BANK/DOWN** mutes and **BANK/UP** unmutes. A summary follows, one
column per voice.

## Pedal calibration

1. Select **CALIBRATE PEDAL** and press **+/YES**.
2. With the pedal up, confirm with +/YES.
3. Press the pedal until the value stops rising, and confirm with +/YES.

**-/NO** cancels at any time without changing the stored data.

## Backup and restore

**BACKUP PROGRAMS** copies all banks from EEPROM to flash memory, **replacing the factory
programs**. Once a backup exists, **RESTORE-BANK-A** to **H** bring a bank back from it. Both ask
for confirmation.

> **Careful:** after your first backup the factory set is no longer what is stored in flash. Export
> it to your computer first if you want to keep it.
