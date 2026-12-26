# Appendix: poly chords

The poly chord wizard has four categories (**CAT**), each with several types (**TYPE**), and three
modifiers (**MOD**). Stepping past the last type of a category moves on to the next one.

The keyboards show the standard notes of each chord on a root of C. The wizard may voice them
differently: press **VIEW** to see the notes it stored.

## Major

@ Ma: major | C E G
@ Ma7: major seventh | C E G B
@ Ma9: major ninth | C E G B D
@ Add9: added ninth | C E G D
@ SuS4: suspended fourth | C F G
@ 6: sixth | C E G A
@ 6/9: six nine | C E G A D

## Minor

@ Mi: minor | C Eb G
@ Mi7: minor seventh | C Eb G Bb
@ Mi9: minor ninth | C Eb G Bb D
@ Mi6: minor sixth | C Eb G A
@ Mi6/9: minor six nine | C Eb G A D
@ Mi11: minor eleventh | C Eb G Bb D F
@ Mi7b5: half diminished | C Eb Gb Bb
@ MiMaj7: minor, major seventh | C Eb G B

## Dominant

@ 7: seventh | C E G Bb
@ 9: ninth | C E G Bb D
@ 7SuS4: seventh suspended | C F G Bb
@ 9SuS4: ninth suspended | C F G Bb D
@ 11: eleventh | C E G Bb D F
@ 13: thirteenth | C E G Bb D A
@ 7#5: seventh, sharp five | C E G# Bb
@ 9#5: ninth, sharp five | C E G# Bb D
@ 7b5: seventh, flat five | C E Gb Bb
@ 7#9: seventh, sharp nine | C E G Bb D#
@ 7b5b9: flat five, flat nine | C E Gb Bb Db
@ #9#5: sharp nine, sharp five | C E G# Bb D#

## Diminished and augmented

@ DIM: diminished triad | C Eb Gb
@ Au9: augmented ninth | C E G# Bb D
@ Dim7: diminished seventh | C Eb Gb A

## Modifiers

**OFF** leaves the chord as it is. Each modifier adds notes in a chosen octave, -1 by default.

| MOD | Adds |
|---|---|
| BASS | The chosen number of bass notes (1 or 2...) |
| SPREAD | Any note you choose, whether or not it is in the chord |
| SPREAD2 | A chosen note of the chord |

Examples on an F major chord, one added note in each, an octave down. The added key is blue.

@ OFF | F A C
@ BASS, 1 note | +F2 F3 A C
@ SPREAD, a C | +C2 F3 A C
@ SPREAD2, note 2 | +A2 F3 A C

The number of SPREAD2 choices depends on how many notes the type has.
