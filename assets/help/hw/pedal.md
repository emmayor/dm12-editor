# Global: pedals and panel

## Pedal settings

### Sustain input modes

| Mode | Behaviour |
|---|---|
| Norm-Open | Sustains while pressed; for a switch that closes when pressed (default) |
| Norm-Closed | The same, for a switch that opens when pressed |
| Tap N.O., Tap N.C. | Each press is a tap for the tempo |
| Arp+Gate | A gate signal steps the arpeggiator; the note lasts while the gate is high (+5 V) |
| Arp-Gate | The same; the note lasts while the gate is low (0 V) |
| Seq+Gate | The sequencer advances on each rising edge (0 to 5 V) |
| Seq-Gate | The sequencer advances on each falling edge (5 to 0 V) |
| Arp&Seq+Gate | Arp+Gate and Seq+Gate together |
| Arp&Seq-Gate | Arp-Gate and Seq-Gate together |

The gate signal must lie between 0 V and +5 V.

### Pedal/CV assignments

| Assignment | Drives |
|---|---|
| Foot Ctrl | The Foot Controller source of the modulation matrix (default) |
| Mod Wheel | The modulation wheel |
| Breath | The breath controller |
| Volume | Volume |
| Expression | Expression |
| Porta Time | Portamento time |
| Aftertouch | Aftertouch |

### Pedal mode

- **Sustain:** holds every note while the pedal is down.
- **Sostenuto:** holds only the notes that were down when the pedal was pressed, like the middle
  pedal of a piano.

## Panel settings

| Setting | Range | Meaning |
|---|---|---|
| CYCLE TO PROG | On, Off (default On) | The page cycle returns to the PROG page |
| REMEMBER PAGES | On, Off (default On) | Reopen each menu where you left it |
| BRIGHTNESS | 0 to 100 (default 100) | Display brightness |
| CONTRAST | 0 to 14 (default 10) | Compensates for viewing angle and light |
| PANEL-LOCAL | On, Off (default On) | Off: the faders, switches and portamento knob no longer affect the synth, but can control other gear |
| FADER MODE | Pass-thru, Jump (default Jump) | Pass-thru: a fader acts only once it passes the stored value. Jump: at once |
| INFO DIALOGS | Enable, Disable | The explanatory pop-ups |
