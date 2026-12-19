# 17 · AI cheat sheet

**Scope:** everything needed to write valid RSN files, in one tab. **Needs:** nothing; load it alone for most writing tasks, and the full rules are in 02 to 12.

## The rules that matter most

1. The first line is always `rsn 1.0`.
2. **Every note has an octave number:** `c4` is middle C (MIDI 60), `a4` is 440 Hz. The octave changes between B and C: `b3` sits just below `c4`. A bare `c` is an error.
3. Music is written **bar by bar**. A line is `| bar | bar | bar |`, and every line starts and ends with a bar line.
4. **A bar is divided, not summed.** The items in a bar share its length equally, so `| c4 d4 e4 f4 |` in 4/4 is four quarter notes.
5. Use `@n` to give an item n shares, or `:4`, `:8.` for exact note values. Never put both on one item.
6. Lines with no blank line between them form a **system**. They MUST have the same number of bars and the same bar lines (repeats included).
7. A blank line ends a system.
8. After writing, run `python rsn2midi.py file.rsn --check` and fix every error it reports.

## File skeleton

```rsn
rsn 1.0
title "Song Title"
composer "Name"
key G  time 3/4  tempo 96

| g4 a4 b4 | c5@2 b4 | a4 g4 f#4 | g4@3 |]
```

The optional YAML frontmatter goes between `---` lines straight after `rsn 1.0` (`title:`, `composer:`, `tags:`). Keep `key`, `time`, `tempo`, parts and staves out of it (`RSN-E406`).

## Header directives

| Directive | Examples |
| --- | --- |
| `key` | `key C`, `key F#m`, `key Bb`, `key D dorian`, `key none`, `key [f# c#]` |
| `time` | `time 4/4`, `time 6/8`, `time 3+2+2/8`, `time C`, `time none` (free; each bar needs `\len`) |
| `tempo` | `tempo 120` (quarter-note beats per minute), `tempo q.=60`, `tempo h=80 "Allegro"` |
| `pickup` | `pickup 1/4` (length of an opening bar shorter than the meter) |
| `transpose` | `transpose -2` (semitones, written to sounding) |
| `feel` | `feel swing8`, `feel swing16 3:1`, `feel straight`; inline event `\feel swing8` changes it mid-bar |
| `mark`, `section` | `mark A`, `section "Chorus"` |
| `title`, `composer` | `title "Sonata"`, `composer "J. Doe"` |

The defaults are `key C`, `time 4/4` and `tempo 120`. There is no octave setting.

## Notes, rests, chords

| Write | Meaning |
| --- | --- |
| `c4 d4 e4 f4 g4 a4 b4` | Notes with their octave numbers |
| `f#4` `bb3` `c##5` `ebb4` `fn4` | Sharp, flat, double sharp, double flat, natural |
| `f#?4` | Cautionary accidental (printed in parentheses) |
| `c4<+50>` | Microtone: 50 cents sharp |
| `r` | Rest (takes a share like a note) |
| `R` | Whole-bar rest (alone in the bar) |
| `R*8` | Eight bars of rest (alone in its bar; counts as 8 bars) |
| `s` | Invisible spacer (takes time, prints nothing) |
| `[c4,e4,g4]` | Chord: commas, no spaces needed, one share |
| `[e4 f4 g4 a4, c4@4]` | Two voices inside one bar (a layer with more than one item makes them voices) |

**Accidentals** follow the printed page. The key signature applies to plain letters, and an accidental lasts until the end of the bar for that letter and octave. `n` cancels it. A tied accidental also covers the note it is tied into: `| f#4@4~ | f4@4 |` is one long F sharp. Voices on one staff share accidentals in time order.

## Rhythm

| Write | Result in 4/4 |
| --- | --- |
| `\| c4 d4 e4 f4 \|` | Four quarters |
| `\| c4@2 d4 e4 \|` | Half, quarter, quarter (`@2` = two shares) |
| `\| c4@3 d4 \|` | Dotted half, quarter |
| `\| c4 d4 [e4 f4] g4 \|` | `[ ]` groups two eighths into one share |
| `\| c4 [d4 e4 f4] g4 a4 \|` | Eighth-note triplet on beat 2 |
| `\| c4:4. d4:8 e4:2 \|` | Exact values: dotted quarter, eighth, half |
| `\| c4:4. d4:8 e4 \|` | Mixed: e4 takes whatever time is left (a half) |
| `\| c4 _ e4 f4 \|` | `_` holds the previous item one more share (same as `c4@2 e4 f4`) |
| `\| c4!4 \|` | `!4` repeats the item four times (`c4 c4 c4 c4`) |
| `\| c4*4 d4 e4 f4 \|` | `*4` squeezes four notes into one share (sixteenths) |
| `\| [c4,e4,g4]@4 \|` | Whole-note chord |

- **Durations:** `:1 :2 :4 :8 :16 :32 :64`, with dots added after (`:4.`, `:8..`).
- **Weights:** whole numbers, decimals or fractions (`@2`, `@1.5`, `@3/2`).
- **Ties:** `~` right after the item. `| c4 d4 e4 f4~ | f4@4 |`. After a chord it ties every note; after a group, its last note.
- **Choosing a rhythm style:** if every item in a bar is equal, write no suffix. Otherwise exact values (`:4`, `:8`) are the safest to generate. If you use weights, make the shares add up to the beats you intend.
- **Short bars:** only the pickup bar and the final bar after a pickup may be shorter than the meter. For any other odd bar, write `\time 3/4` at its start, then `\time 4/4` at the start of the next bar.

## Suffix order

Everything after a note, chord or group is written with no spaces, in this order:

`note` → `:4` or `@2` → `!2` or `*2` → `~` → `' > ^ =` → `\commands` → `)`

| Write | Not | Why |
| --- | --- | --- |
| `c4:4~` | `c4~:4` | The duration comes before the tie |
| `c4@2!2` | `c4!2@2` | The weight comes before the repeat |
| `c4~'` | `c4'~` | The tie comes before the articulation |
| `c4'\p` | `c4\p'` | Articulations come before commands |
| `(c4 d4:4~>\p)` | `(c4 d4):4~>\p` | `)` comes last |

A suffix out of order is `RSN-E301` (unknown token), or `RSN-E302` (unknown command) when it runs into a command name.

## Expression (written straight after the note, no space)

| Write | Meaning |
| --- | --- |
| `c4'` `c4''` `c4>` `c4^` `c4=` `c4='` | Staccato, staccatissimo, accent, marcato, tenuto, portato |
| `c4\p` `c4\mf` `c4\ff` `c4\sfz` | Dynamics (`\pppp` to `\ffff`) |
| `c4\vel40` `\vel40 c4` | Absolute velocity for this/next note (1-127, beats the dynamic level) |
| `\ghost c4` `\pm c4` | Ghost / palm-mute events for the next note (attachments and chord members work too) |
| `c4\<` ... `g4\!` | Crescendo hairpin, then end it (`\>` for diminuendo) |
| `(c4 d4 e4)` | Slur: `(` touches the first note, `)` touches the last |
| `c4\trill` `c4\fermata` `c4\mordent` `[c4,e4,g4]\arpeggio` | Ornaments (fermata holds x1.5; `\fermata.long` x2) |
| `[c4,e4,g4]\arpeggio.down` `[c4,e4,g4]\strum.up` `[c4,e4,g4]\rasgueado:3` | Rolled / strummed chord gestures |
| `c4\trem:16` `c4\trem2:16 g4` | Tremolo: single-note / two-note (alternates across both shares) |
| `\grace[d4 e4] f4` `\acc[d4] c4` `\app[d4] c4` | Grace notes stealing 1/4 / 1/8 / 1/2 of the main note's share (event before the note) |

| `c4^"dolce"` `c4_"pizz."` | Text above or below |
| `\ped` `\pedup` `\pedchange` | Sustain pedal (events) |
| `\8va` ... `\loco` | Ottava |
| `\tempo 80` `\key D` `\time 3/4` | Changes inside a bar (write `\time 2/2`, never `C\|`, inside a bar) |
| `\rit` `\rit:60` `\accel:160` `\atempo` | Tempo curve (optional target bpm) and return to the saved tempo |

Ornaments, glissando, harmonics and tab bends are played in MIDI (06, 09, 14): a trill alternates main/auxiliary at 32nds inside its own note, a turn sits at the end of its note when another note follows, and bends/slides/vibrato use pitch bend within +-2 semitones (stated by RPN). `\harm2`, `\harm3`, `\harm4` sound the named partial. Hammer-on/pull-off do not re-attack. A command written after a space is an event at that point in the bar: `\p c4 d4`. Ornaments must touch their note: `c4\trill`, not `c4 \trill`.

**Meter and key changes with several staves.** `\time` and `\key` inside a bar change only the staff they are written on, from that point. `\time` goes before the first note of the bar. If one staff gets `\time 3/4` and the others do not, the staves drift apart and the converter warns (`RSN-W305`, at the `\time`). For a change that applies to everyone, write `time 3/4` (no backslash) on its own line between two systems. To change mid-system, repeat `\time 3/4` in the same bar of every staff. `\tempo` always applies to the whole score.

## Bar lines, repeats, navigation

| Write | Meaning |
| --- | --- |
| `\|` `\|\|` `\|]` | Bar line, double bar line, final bar line |
| `\|:` `:\|` `:\|:` `:\|x3` | Start repeat, end repeat, both, play three times |
| `\|1` `:\|2` `\|1,2` | First ending, end repeat plus second ending, shared ending |
| `\segno` `\coda` `\tocoda` `\fine` | Navigation marks (events in a bar) |
| `\dc` `\dc.alfine` `\ds.alcoda` | Jumps, taken at the end of their bar |

Every pass number must appear in exactly one ending: `|1 ... :|2 ...` is fine, but `|1 ... :|3 ...` is an error.

## Parts, staves, voices, lines

```rsn
rsn 1.0
key C  time 4/4

part pno "Piano" instrument=piano group=brace
staff pno.rh clef=treble
staff pno.lh clef=bass
part vln "Violin" instrument=violin

vln:       | g4@2 a4 b4   | c5@4         |
pno.rh:    | [e4,g4,c5]@4 | [f4,a4,c5]@4 |
pno.lh:    | c3@2 g2      | f2@4         |
pno.lh.v2: | s@4          | c3@4         |
```

- `part <id> "<Name>"` takes `instrument=` (a General MIDI name or a number 1–128), `transpose=` and `group=`.
- `staff <part>.<id>` takes `clef=`: `treble bass alto tenor treble8vb treble8va bass8vb perc tab`. An unknown option, clef or kit is an error.
- Declare each part and staff once.
- A part without `staff` lines has one staff with the part's id.
- A file with no `part` lines has one staff, and its lines need no label.
- Labels: `pno.rh:` (voice 1), `pno.rh.v2:` (voice 2), `pno.rh.ly:` (lyrics), `pno.rh.ch:` (chord symbols), `pno.lh.fb:` (figured bass).
- A staff missing from a system rests for those bars.
- **Line continuation:** an unlabelled line straight after a music line continues it. The two join end to end into one system; they are not two staves. A blank line ends the system.
  - `| c4@4 |` with `| d4@4 |` on the next line is the same as `| c4@4 | d4@4 |`.
  - In a score with parts, put a blank line between systems and repeat the labels. An unlabelled line there only lengthens the line above it, which usually gives `RSN-E201`.
- Octave clefs: notes are written at sounding pitch.
- Do not use `ly`, `ch`, `fb`, `v1`, `v2` ... as part ids.

## Lyrics and chord symbols

```rsn
rsn 1.0
key C  time 4/4

ch: | C@4               | F _ C _      |
    | c4 c4 g4 g4       | a4 a4 g4@2   |
ly: | Twin-kle twin-kle | lit-tle star |
```

- **Lyrics:**
  - Rhythm: one syllable per note, in order. Rests and notes tied over from the previous note get none.
  - Within words: `-` splits syllables, and a `-` at the end of a bar carries the word on.
  - Special marks: `_` holds a syllable over one more note, `*` skips a note, and `~` joins two syllables under one note.
  - A `+` before a syllable puts it on a tied-into note: `+la`.
  - Verse 2 goes on `ly2:`.
- **Chord symbols:** the line uses the rhythm rules: `| C G7 |` puts C on beat 1 and G7 on beat 3, `_` holds a chord, and `N.C.` means no chord.
  - Roots are uppercase: `C`, `F#m7`, `Bbmaj7`, `G7(b9)`, `C/E`, `Dsus4`, `Edim7`.

## Drums and guitar tab

```rsn
rsn 1.0
time 4/4  tempo 100

part dr "Drums"
staff dr clef=perc kit=gm
part gtr "Guitar" instrument=25
staff gtr.tab clef=tab tuning=guitar

dr:      | [hh*2!4, bd sn bd sn] | [cr hh*2 hh*2 hh*2, bd sn [bd bd] sn] |
gtr.tab: | 6.3 5.2 4.0 [3.0,2.0] | 3.5h 3.7 3.5/ 3.7                     |
```

- **Drum names:** `bd` kick, `sn` snare, `ss` side stick, `hh` closed hi-hat, `hho` open hi-hat, `hhp` pedal hi-hat, `cr` crash, `rd` ride, `rb` ride bell, `ht` `mt` `lt` toms, `ft` floor tom, `cb` cowbell, `cl` clap, `tb` tambourine. Use `\ghost` for ghost notes.
- **Drum rudiments:** `sn\flam` (one grace hit), `sn\drag` (two), `sn\roll` (accelerating hits), `sn\buzz` (constant 32nd press roll); grace hits steal from the front of the share and the main hit is delayed.
- **Tab:** `string.fret`, where string 1 is the highest. `x` as the fret is a dead note. After the fret, `h` is a hammer-on, `p` a pull-off and `/` a slide. `\ring` lets a note sound to the end of its share.
@@ENDPAIR
  - Tunings: `tuning=guitar`, `bass4`, `bass5`, `dropd`, `ukulele`, or a list of notes such as `tuning=e2,a2,d3,g3,b3,e4`.

## Reuse

```rsn
rsn 1.0
key C  time 4/4

part bass "Bass" instrument=33
staff bass clef=bass
let riff = | c3 [r c3] g3 [e3 f3~] | f3@2 a3 c4 |

bass: | $riff | $riff^5 | g3@2 f3@2 | c3@4 |]
```

- A motif with bar lines counts as its bars (here 2).
- `$riff^5` transposes up 5 semitones; `$riff^P4` transposes by an interval name.
- A motif without bar lines (`let fill = [d4 e4 f4 g4]`) is one group inside a bar.
- A reference takes no suffix: write `[$fill]@2`, not `$fill@2`. Inside quoted text and in lyric lines, `$` is plain text.
- `include "part2.rsn"` inserts another file.

## Condensed grammar

```
file       = "rsn 1.0" , [frontmatter] , { directive_line | part_line | staff_line | let_line | system | blank } ;
system     = line , { line } ;                       (* no blank line inside *)
line       = [ label , ":" ] , barline , bar , barline , { bar , barline } ;
label      = id [ "." id ] [ ".v" digits | ".ly" [digits] | ".ch" | ".fb" ] ;
barline    = "|" | "||" | "|]" | "|:" | ":|" [ "x" digits | volta ] | ":|:" | "|" volta | "||" volta ;
volta      = digits { "," digits } ;
bar        = { item | event | motif_ref } ;
motif_ref  = "$" , name , [ "^" , [ "-" ] , ( digits | interval ) ] ;   (* $riff, $riff^5, $riff^-M2; defined by let *)
interval   = "m2" | "M2" | "m3" | "M3" | "P4" | "A4" | "d5" | "P5" | "m6" | "M6" | "m7" | "M7" | "P8" ;
item       = { "(" } , core , [ duration | weight ] , [ repeat ] , [ "~" ] , { articulation } , { attachment } ;   (* in this order *)
core       = note | "r" | "s" | "R" [ "*" digits ] | "_" | chord | group | drum | tab ;
note       = letter , [ accidental ] , [ "?" ] , octave , [ "<" ("+"|"-") digits ">" ] ;
letter     = "a" | "b" | "c" | "d" | "e" | "f" | "g" ;
accidental = "##" | "#" | "bb" | "b" | "n" ;
octave     = digits ;                                 (* required; c4 = middle C *)
chord      = "[" , note , "," , note , { "," , note } , "]" ;   (* each part one note *)
group      = [ digits ":" digits ] , "[" , bar , { "," , bar } , "]" ;   (* several items per part = voices *)
duration   = ":" , ( "1" | "2" | "4" | "8" | "16" | "32" | "64" ) , { "." } ;
weight     = "@" , digits , [ ( "." | "/" ) , digits ] ;
repeat     = ( "!" | "*" ) , digits ;
articulation = "''" | "'" | "='" | "=" | ">" | "^" ;
attachment = "\" , command | ")" | ( "^" | "_" ) , string ;   (* no space before it *)
event      = "\" , command , [ args ] | "\grace[" bar "]" | "\acc[" bar "]" | ( "^" | "_" ) , string ;
tab        = digits , "." , ( digits | "x" ) , [ "h" | "p" | "/" ] ;   (* tab staves only *)
drum       = kit name ;                               (* perc staves only *)
```

The full normative grammar is `docs/spec/12-grammar.md`.

## Common mistakes

| Wrong | Error | Right |
| --- | --- | --- |
| `\| c d e f \|` | `RSN-E308` note needs an octave number | `\| c4 d4 e4 f4 \|` |
| `\| c4 d+ e4 f4 \|` | `RSN-E308` no `+` / `-` octave marks | `\| c4 d5 e4 f4 \|` |
| `\| c4:2 d4:2 e4:4 \|` | `RSN-E101` exact values overflow the bar | `\| c4:2 d4:4 e4:4 \|` |
| `\| c4:4 d4:4 \|` | `RSN-E102` bar too short, nothing fills it | `\| c4:4 d4:4 e4:2 \|` |
| `\| c4:4@2 d4 e4 \|` | `RSN-E103` both a duration and a weight | `\| c4@2 d4 e4 \|` |
| `\| c4 ~ d4 e4 \|` | `RSN-E301` `~` alone is not a rest | `\| c4 r d4 e4 \|` |
| `\| c4 d4) e4 f4 \|` | `RSN-E305` slur closed without opening | `\| (c4 d4) e4 f4 \|` |
| `\| (c4 d4 e4 f4 \|` | `RSN-E305` slur never closed | `\| (c4 d4 e4 f4) \|` |
| `\| c4~ d4 e4 f4 \|` | `RSN-E105` the next note is not the same pitch | `\| c4~ c4 e4 f4 \|` |
| `\| c4\< d4 e4 f4 \|` | `RSN-E306` hairpin never ended | `\| c4\< d4 e4 f4\! \|` |
| `\| c4~:4 d4:4 e4:2 \|` | `RSN-E301` suffixes out of order | `\| c4:4~ c4:4 e4:2 \|` |
| `\| c4 \nonsense d4 e4 \|` | `RSN-E302` unknown command | `\| c4\trill d4 e4 \|` |
| `\|: c4@4 \|1 d4@4 :\|3 e4@4 \|]` | `RSN-E203` ending 2 missing | `\|: c4@4 \|1 d4@4 :\|2 e4@4 \|]` |

These system mistakes need more than one line, so they have no single-bar example:

- **`RSN-E201`:** lines in one system have different bar counts. Count the bars, and pad with `R`.
- **`RSN-E202`:** one line has a repeat that another line lacks. Write the same bar lines on every line of the system.
- **`RSN-E401`:** a label uses a staff that was never declared. Declare `part` and `staff` before the music.

## Self-check before you answer

1. Every note token has a number (`c4`, never `c`).
2. Every bar adds up: equal shares, weights, or exact values that fill the time signature.
3. All lines of a system have the same number of bars and the same bar lines.
4. Every slur `(` has a `)`, every hairpin `\<` or `\>` has a `\!` or a following dynamic, and every tie `~` leads to the same pitch.
5. Run `python rsn2midi.py song.rsn --check`. Each error names the file, line, column and code, so fix that spot and run it again.
