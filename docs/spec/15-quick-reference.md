# 15 · Quick reference

**Scope:** every token on one page, with the tab that defines it. **Needs:** nothing; load this alone for writing simple files.

| Write | Means | Tab |
| --- | --- | --- |
| `rsn 1.0` | Version line, always first | 02 |
| `key G  time 3/4  tempo 90` | Header directives | 02 |
| `c4 d4 e4 f4 g4 a4 b4` | Notes, each with its octave number | 03 |
| `#` `b` `##` `bb` `n` | Sharp, flat, double sharp, double flat, natural | 03 |
| `f#?4` | Cautionary accidental | 03 |
| `c4` `f#3` `bb5` | Every note has its octave number; `c4` is middle C | 03 |
| `c4<+50>` | Microtone in cents | 03 |
| `r` `R` `R*8` `s` | Rest, whole-bar rest, 8 bars’ rest, spacer | 03 |
| `\| c4 d4 e4 f4 \|` | A bar split into equal shares | 04 |
| `[e4 f4]` | Group: two notes in one share | 04 |
| `@2` `@3/2` | Weight: take more shares | 04 |
| `_` | Hold: add a share to the previous item | 04 |
| `c4!3` `c4*3` | Three items; three notes in one share | 04 |
| `:4` `:8.` | Absolute duration | 04 |
| `3:2[c4 d4 e4]` | Tuplet with explicit label | 04 |
| `c4~` | Tie | 04 |
| `[c4,e4,g4]` | Chord | 05 |
| `[a4 b4, c4@2]` | Two voices in one item | 05 |
| `pno.rh:` `pno.rh.v2:` | Staff line, second voice | 05 |
| `'` `''` `>` `^` `=` `='` | Staccato, staccatissimo, accent, marcato, tenuto, portato | 06 |
| `\p` `\ff` `\<` `\>` `\!` | Dynamics, crescendo, diminuendo, end hairpin | 06 |
| `\vel40` `\ghost` `\pm` | Absolute velocity (1-127); ghost note; palm mute | 06 |
| `\rit:60` `\accel` `\atempo` | Tempo curve to a target bpm; return to tempo | 06 |
| `\fermata.long` | Fermata hold (MIDI tempo dip x2; plain/short x1.5) | 06 |
| `(c4 d4)` `\(c4 d4\)` | Slur, phrasing slur | 06 |
| `\trill` `\gliss` `\fermata` `\arpeggio` | Ornaments, glissando, attached | 06 |
| `\arpeggio.down` `\strum.up` `\strum.down` | Rolled / strummed chord, direction | 06 |
| `\rasgueado` `\rasgueado:3` | Strummed chord repeated in its share | 06 |
| `c4\trem:16` `c4\trem2:16 g4` | Tremolo, single-note / two-note | 06 |
| `\grace[d4] c4` `\acc[d4] c4` `\app[d4] c4` | Grace notes stealing 1/4 / 1/8 / 1/2 of the main share | 06 |
| `c4^"dolce"` `_"pizz."` | Text above, below | 06 |
| `\|:` `:\|` `\|1` `:\|2` `\|]` | Repeats, voltas, final bar | 07 |
| `\segno` `\coda` `\dc.alfine` | Navigation | 07 |
| `ly:` `ch:` `fb:` | Lyrics, chord symbols, figured bass | 08 |
| `6.3` `3.5h` `3.5/` | Tab: string 6 fret 3, hammer-on, slide | 09 |
| `6.3\ring` | Tab: let ring (full gate) | 09 |
| `2.8\bend1` `2.8\vib` `2.8\harm2` | Tab: bend, vibrato, harmonic partial 2 | 09 |
| `\chunk` `\ring` `\pick.down` | Muted chunk chord; let ring; pick direction | 09 (06 for pick) |
| `bd sn hh` | Drum kit names | 09 |
| `sn\flam` `sn\drag` `sn\roll` `sn\buzz` | Drum rudiments and press roll | 09 |

| `let riff = ...` `$riff^5` | Define and use a motif, transposed | 10 |
| `//` `/* */` | Comments | 02 |
