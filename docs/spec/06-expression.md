# 06 · Expression

**Scope:** attachments vs events, articulations, dynamics, hairpins, slurs, ornaments, grace notes, text, pedal, ottava. **Needs:** 03.

## Attachments and events

Expression has two forms. Common articulations are single symbols right after the note. Everything else is a backslash command.

- **Attachment:** a command, slur mark or text written directly after an item, with no space. It belongs to that item: `c4\trill`, `c4\p`, `c4^"dolce"`.
- **Event:** the same thing written as its own token, after a space. It sits at that point in the bar and takes no time: `\p c4 d4`.

For dynamics, pedal and text, both forms mean the same thing; tools SHOULD write attachments. Ornaments (below) MUST be attachments.

Performance commands that colour one note or item also work as events, holding the next sounding item in the voice: `\ghost c4`, `\pm c4`, `\vel40 c4`, `\pick.down c4`, `\ring c4`, `\chunk [c4,e4,g4]`. Written on one chord member they affect only that note: `[c4\ghost,e4,g4\pm]`.

## Articulation symbols

| Symbol | Meaning | Example |
| --- | --- | --- |
| `'` | Staccato | `c4'` |
| `''` | Staccatissimo | `c4''` |
| `>` | Accent | `c4>` |
| `^` | Marcato | `c4^` |
| `=` | Tenuto | `c4=` |
| `='` | Portato | `c4='` |

Symbols combine in any order: `c4>'` is an accented staccato. Their lengths combine by taking the shortest gate among them, so order never changes the result: `c4'=` and `c4='` are both a 50% staccato. Tenuto (`=`) alone gives the full length; with a shorter articulation present, the shorter gate wins.

## Dynamics and hairpins

```
| \p c4 d4 \< e4 f4 | g4@2 \! \ff a4 b4 |
```

- Levels: `\pppp \ppp \pp \p \mp \mf \f \ff \fff \ffff`.
- Sudden accents: `\sf \sfz \sffz \fp \sfp \rf \rfz \fz`.
- Hairpins: `\<` crescendo and `\>` diminuendo start at that point; `\!` ends them. A new dynamic also ends an open hairpin. A hairpin left open at the end of the piece is an error (`RSN-E306`).
- Text forms: `\cresc`, `\dim`, `\decresc` draw a dashed line until `\!`.
- In MIDI, note velocity follows the levels and hairpins above, and CC 11 (expression) is written alongside velocity for any part that has dynamics: at each dynamic, and sampled every beat inside a hairpin along the same curve.
- `\velN` (values clamp to 1-127) sets one note's base velocity absolutely, as an attachment (`c4\vel40`) or an event for the next sounding item. For that note it replaces the dynamic level; ghost, chunk and dead multipliers and accent, marcato and pick adjustments still apply on top. It does not change the dynamic level of following notes. On a chord member it colours only that note.

## Slurs and phrasing

- `(` before a note and `)` after a note make a slur: `| (c4 d4 e4) f4 |`. Written next to the note, with no space.
- `\(` and `\)` make a phrasing slur, which may contain ordinary slurs.
- Slurs may cross bar lines and MUST close in the same voice (`RSN-E305`).
- `\gliss` attached to a note draws a glissando to the next note: `c4\gliss g4`. In MIDI playback it is a pitch-bend ramp over the note's share (see "Ornament and glissando playback" below).
- In MIDI a slurred note plays legato with a small overlap: it sounds 5% of its length past the next onset, unless an articulation, `\pm` or a dead note shortens it.

## Ornaments and note marks

| Command | Meaning |
| --- | --- |
| `\fermata`, `\fermata.short`, `\fermata.long` | Fermata (also on rests and bar lines) |
| `\trill`, `\trill#`, `\trillb`, `\trilln` | Trill, with optional accidental on the auxiliary note |
| `\mordent`, `\prall`, `\turn`, `\invturn` | Mordent, inverted mordent, turn, inverted turn |
| `\trem:16`, `\trem:32` | Single-note tremolo: repeats at that denominator across the share |
| `\trem2:16` | Two-note tremolo: alternates this note or chord with the next one across both shares |
| `\arpeggio`, `\arpeggio.up`, `\arpeggio.down` | Rolled chord, low to high / high to low |
| `\strum`, `\strum.down`, `\strum.up` | Strummed chord with a velocity gradient, low to high / high to low |
| `\rasgueado`, `\rasgueado:N` | Strummed chord repeated N times (default 3) inside its share |

| `\1` to `\5` | Fingering |
| `\s1` to `\s12` | String number |
| `\up`, `\down` | Up-bow, down-bow |
| `\harm`, `\harm2`, `\harm3`, `\harm4`, `\open`, `\stopped` | Harmonic (bare `\harm` = partial 2), open string, stopped note |
| `\x`, `\diamond`, `\slash` | Notehead shapes |
| `\pick.down`, `\pick.up` | Pick direction: in MIDI a down-pick plays +5 velocity, an up-pick -5 |
| `\chunk` | Muted chunk: the chord plays like dead notes (velocity x0.4, quarter gate) in MIDI |

A fermata holds its item. In MIDI the tempo dips for exactly the item's share and then returns: x1.5 for `\fermata` and `\fermata.short`, x2 for `\fermata.long`. Ticks, bar lengths and the bars-played count do not change; only the seconds grow. Overlapping fermatas take the largest factor. Written as an event it holds the next item in the voice; to hold a bar line, attach it to the last note or rest of the bar.

### Ornament and glissando playback

A converter that plays MIDI realizes ornaments by subdividing the note's own share; no time is taken from neighbouring notes:

- `\trill`: main and upper auxiliary alternate at 32nds from the onset. The auxiliary is the next diatonic step, in the key signature (a bar accidental already written for that pitch carries over it); `\trill#`, `\trillb` and `\trilln` force the auxiliary's accidental, for that auxiliary note only — following notes are unaffected. On a note of a half note or longer, the final quarter note's worth is a turn termination: upper, main, lower, main.
- `\mordent` (main, upper, main) and `\prall` (main, lower, main) are played in 32nds at the start of the share; the main pitch then sustains.
- `\turn` and `\invturn` are played as upper-main-lower-main (inverted: lower-main-upper-main), at 32nds. When another note follows in the same bar and voice, the turn sits at the end of this note's share, leading into that note; otherwise (last note in the bar, or a rest follows) it wraps the start of its own note.
- Ornaments apply to single notes only — not to chords or drum notes — and are suppressed on a note tied into from the previous note (it is a continuation). Subdivisions take no lyric syllable. On a tab staff the auxiliary is one fret up or down on the same string.
- `\gliss` is a pitch-bend ramp from the note to the next note in the same voice, reaching that pitch at the end of the share; it is clamped to the bend range of 14 and does nothing when no next note follows in the voice.

## Grace notes

Grace notes come right before their main note and sound by stealing time from the front of the main note's share; the main note is delayed by the steal and still ends where it would have ended. Several graces before one note share a total steal of at most three quarters of the share. Grace notes take no lyric slot.

- `\grace[d4 e4] f4`: grace notes, beamed. Total steal: one quarter of the main share.
- `\acc[d4] c4`: acciaccatura, slashed. Total steal: one eighth of the main share.
- `\app[d4] c4`: appoggiatura. Total steal: one half of the main share.

Inside the brackets, rhythm follows the normal rules; each note defaults to a sixteenth, so `\grace[d4 e4]` is two sixteenths and `\grace[d4:8]` one eighth. Within the stolen span the written proportions are kept.


## Text, tempo, pedal and ottava

| Command | Meaning |
| --- | --- |
| `^"dolce"`, `_"pizz."` | Text above or below the staff |
| `\tempo 80`, `\tempo q=80 "Andante"` | Tempo change |
| `\rit:60`, `\rall`, `\accel:160`, `\atempo` | Gradual tempo changes, and return (see below) |
| `\ped`, `\pedup`, `\pedchange` | Sustain pedal down, up, change |
| `\una`, `\tre` | Soft pedal on, off |
| `\8va`, `\8vb`, `\15ma`, `\15mb`, `\loco` | Ottava lines and their end |
| `\clef bass`, `\key D`, `\time 3/4`, `\len 5/4` | Changes within the bar (see 04, 07) |
| `\break`, `\pagebreak` | Layout hints |

A tempo curve starts at its command and runs until the next `\tempo`, `\atempo`, another curve, or the end of the piece. `\rit:N`, `\rall:N` and `\accel:N` aim at N bpm (1-2000, quarter-note beats). A bare `\rit` or `\rall` aims at the next `\tempo` that ends the curve if there is one, otherwise at 75% of the starting tempo; a bare `\accel` aims at the next `\tempo`, otherwise at 125%. `\atempo` ends a curve and restores the tempo from before it. In MIDI the change is stepped once per beat, linear in bpm, and notation ticks do not change.
