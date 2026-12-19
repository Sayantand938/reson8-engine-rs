# RSN 1.0 — Readable Sheet Notation Specification

Dec 19, 2026 · @Sayantan Das · Revision 2

## Abstract and design goals

RSN (Readable Sheet Notation, `.rsn`) is a plain-text music notation written bar by bar, the way sheet music is written by hand. Each bar is one cycle: the items in it share the bar’s length, so simple rhythms need no durations. Rhythm syntax follows Strudel’s mini-notation, expression follows LilyPond, and staves are stacked line over line, bar under bar.

### Design goals

1. **Readable at a glance.** A musician reads an RSN file almost as fast as the printed page.
2. **Bar-first.** The bar is the unit of writing, checking and alignment.
3. **Rhythm by division.** Time is split, not summed: four notes in a 4/4 bar are quarters. Absolute durations remain available.
4. **One meaning per token.** Every symbol has a single meaning in a given line type, so a parser needs no guessing.
5. **Complete.** Parts, voices, dynamics, articulations, ornaments, repeats, lyrics, chord symbols, tablature, percussion and microtones all have defined syntax.
6. **Exact.** All time values are rational numbers; nothing is rounded.
7. **Lossless** conversion to and from MusicXML 4.0 for every feature here.
8. **Diff-friendly.** Changing one bar changes one small span of text.

### Position among existing formats

| Format | Writing model | Rhythm | Scope |
| --- | --- | --- | --- |
| RSN | Bar by bar, staves aligned | Division of the bar, or absolute | Full score |
| ABC | Stream of notes | Absolute lengths | Mainly melody and folk |
| LilyPond | Stream of notes per voice | Absolute lengths | Full score, engraving-focused |
| MusicXML | Machine interchange (XML) | Absolute divisions | Full score, verbose |
| Strudel mini-notation | Cycles | Division of the cycle | Live-coded patterns, no notation |

All formats except MusicXML are plain text.

### Conventions

- MUST, SHOULD and MAY follow RFC 2119 and RFC 8174.
- Code is shown in monospace. Examples use 4/4 unless stated. Every note carries its octave number (`c4` is middle C); there is no relative or default octave.
- “Item” means anything that takes time in a bar: a note, rest, chord or group.

## Index of tabs

Each tab is self-contained: it opens with its scope and the tabs it depends on. An agent should load this tab first, then only the tabs its task needs.

| Tab | Covers | Load when the task involves | Needs |
| --- | --- | --- | --- |
| 01 Overview and index | Goals, conventions, this index | Always, first | — |
| 02 File structure | Version line, frontmatter, lexical rules, directives, defaults | Writing or parsing any file header | — |
| 03 Pitch | Notes, accidentals, key rules, octaves, microtones, rests | Any melody or harmony | 02 |
| 04 Rhythm | Bars as cycles, weights, holds, absolute values, ties, tuplets, bar checking, swing | Any note timing | 03 |
| 05 Score layout | Chords, voices, parts, staves, labelled lines, systems | More than one staff or voice | 04 |
| 06 Expression | Articulations, dynamics, slurs, ornaments, grace notes, text, pedal, ottava | Performance markings | 03 |
| 07 Structure | Bar lines, repeats, voltas, segno, coda, D.C., D.S., marks, key and time changes | Repeats, form, playback order | 05 |
| 08 Lyrics and chords | `ly:`, `ch:`, `fb:` lines | Songs, lead sheets, continuo | 04, 05 |
| 09 Tab and percussion | Tab staves and techniques, drum kits | Guitar, bass or drums | 04, 05 |
| 10 Reuse and advanced | Motifs, includes, cross-staff, beams, cues, divisi, polymeter | Long or professional scores | 05 |
| 11 Validation | Message format, all error and warning codes | Building a validator, fixing errors | — |
| 12 Grammar | Normative EBNF, tie-break rules | Building a parser | — |
| 13 Examples | Five complete valid files | Few-shot examples for generation | — |
| 14 Conversion | MusicXML, MIDI, ABC mapping; conformance; extensions; versioning | Converters, tool claims | — |
| 15 Quick reference | Every token in one table | Writing simple files with minimal context | — |
| 16 Changelog | Changes from the first draft | Reviewing what changed | — |
| 17 AI cheat sheet | Rules, every token, templates, condensed grammar, common mistakes, self-check | Writing RSN with an AI model; load it alone | — |

### Suggested loads by task

- **Write a simple melody:** 17 alone. Add 13 for more examples.
- **Write a piano or band score:** 01, 03, 04, 05, 06, 07.
- **Write a song or lead sheet:** 01, 03, 04, 08.
- **Build a parser:** 01, 02, 12, 11, then 03 to 10 for meaning.
- **Build a MusicXML converter:** 01, 04, 05, 14.
- **Fix a validation error:** 11, then the tab its code points to.

Tab numbers are stable. Cross-references always use the number, for example “see 04”, so they survive renaming.

---

## 02 · File structure and header

**Scope:** version line, frontmatter, lexical rules, directives and defaults. **Needs:** nothing else.

### Layout of a file

An RSN file is UTF-8 text with the extension `.rsn` and the proposed media type `text/vnd.rsn`. It has four parts in order: a version line, optional YAML frontmatter, header directives and declarations, and the score body. Frontmatter describes the piece; directives describe the music.

```
rsn 1.0
---
title: Twinkle Twinkle
composer: Traditional
tags: [nursery, melody]
---
key C  time 4/4  tempo 100

| c4 c4 g4 g4 | a4 a4 g4@2 |
```

### Frontmatter

Frontmatter is an optional YAML 1.2 block between two `---` lines, directly after the version line.

| Field | Type | Example |
| --- | --- | --- |
| `title`, `subtitle` | string | `title: Little Waltz` |
| `composer`, `lyricist`, `arranger` | string or list | `composer: [Jane Doe, Ravi Rao]` |
| `copyright`, `license` | string | `license: CC-BY-4.0` |
| `source`, `notes` | string | `source: Collected 1952, Kerala` |
| `year` | string | `year: "1824"` |
| `language` | BCP 47 tag, for lyrics | `language: hi` |
| `tags` | list of strings | `tags: [waltz, piano]` |
| `x-<vendor>` | any | `x-acme: {layout: compact}` |

- Frontmatter MUST NOT hold musical settings (`key`, `time`, `tempo`, parts, staves). These can change mid-piece, so they stay in RSN syntax.
- Tools MUST read scalar values as strings unless the table gives another type. Writers SHOULD quote values that look like numbers, dates or booleans.
- Unknown fields MUST be kept when the file is re-saved.
- Files without frontmatter MAY use one-line directives (`title "..."`, `composer "..."`). If both forms set a field, frontmatter wins and tools SHOULD warn (`RSN-W301`, see 11).

### Lexical rules

- **Version line.** The first non-blank, non-comment line MUST be `rsn <major>.<minor>`.
- **Comments.** `//` runs to the end of the line. `/* ... */` is a block comment and does not nest. Comment markers inside strings are text.
- **Whitespace.** Spaces and tabs separate tokens. Newlines end lines; a blank line ends a system (see 05).
- **Line continuation.** A music line MAY continue on the next line if that line has no label and starts with a bar line. Both lines count as one for bar counting.
- **Case.** Note names, commands and keywords are lowercase. Uppercase is reserved for keys (`G`, `Em`), chord symbols and `R` (whole-bar rest).
- **Strings.** Double quotes, with `\"` for a quote and `\\` for a backslash.

### Directives

A directive is a keyword and its value; several MAY share a line. Between bars it takes effect from the next bar. Inside a bar it is written with a backslash (`\key D`) and takes effect at that point (see 07).

| Directive | Example | Meaning |
| --- | --- | --- |
| `title`, `subtitle` | `title "Sonata"` | Score titles |
| `composer`, `lyricist`, `arranger` | `composer "J. Doe"` | Credits |
| `copyright`, `source`, `notes` | `copyright "CC BY 4.0"` | Rights and free text |
| `key` | `key G`, `key Em`, `key D dorian`, `key none`, `key [f# c# g#]` | Key signature and mode; brackets give a custom signature |
| `time` | `time 4/4`, `time C`, `time C\|`, `time 3+2+2/8`, `time none` | Time signature, additive or free (see 04) |
| `tempo` | `tempo 100`, `tempo q.=60 "Allegro"` | Beats per minute; beat is `q` unless `w`, `h`, `e`, `s` or a dotted form is given |
| `pickup` | `pickup 1/4` | Length of the opening anacrusis bar |
| `beams` | `beams 3+3+2` | Beam grouping in eighths, overriding the default |
| `transpose` | `transpose -2` | Written-to-sounding shift in semitones |
| `feel` | `feel swing8 2:1`, `feel straight` | Playback feel |
| `mark` | `mark A`, `mark auto` | Rehearsal mark before the next bar |
| `section` | `section "Chorus"` | Named section, not printed |

Defaults: `key C`, `time 4/4`, `tempo 120`, `feel straight`. There is no octave setting: every note states its own octave (see 03).

---

## 03 · Pitch

**Scope:** note tokens, accidentals, key and bar accidental rules, octaves, microtones, rests. **Needs:** 02 for `key`.

### Anatomy of a note

A note is its letter and its octave number, with optional parts in a fixed order and no spaces:

```
note = letter [accidental] ["?"] octave [cents] (duration | weight) [repeat] [tie] [articulations] [attachments]

f#5:8.~>\trill
│ │ │ │└ attachment: trill (06)
│ │ │ └ articulation: accent (06)
│ │ └ tie (04)
│ └ duration: dotted eighth (04)
└ F sharp, octave 5
```

An item has a duration or a weight, never both (`RSN-E103`, see 11).

### Letters and accidentals

- Letters: `c d e f g a b`.
- Accidentals: `#` sharp, `b` flat, `##` double sharp, `bb` double flat, `n` natural.
- A `?` after the accidental makes it cautionary, printed in parentheses: `f#?4`, `bn?4`.
- Spelling is kept exactly: `f#4` and `gb4` sound the same but stay different notes on the page.
- After a letter, `b` is always a flat. So `bb4` is B flat and `bbb4` is B double flat.

### Key signature and bar accidentals

RSN reads like the printed page:

1. A plain letter takes the key signature. In `key D`, `f4` sounds as F sharp.
2. An explicit accidental applies to that letter, in that octave and on that staff, until the bar ends.
3. `n` cancels it, or cancels the key signature for that letter.
4. An accidental on a tied note carries across the bar line only for the tied-into note.
5. Voices on one staff share these accidentals in time order: an accidental or a `\key` changes the notes that sound after it, whichever voice they are in. Notes at the same moment are read in voice order.

Players MUST apply these rules. Converters MUST write explicit accidentals where the target format needs them.

### Octaves

Every note carries its octave number, in scientific pitch notation: `c4` is middle C (MIDI note 60) and `a4` is 440 Hz. The octave changes between B and C, so `b3` is the B just below middle C and `c5` is the C an octave above it.

| Written | Pitch | MIDI note |
| --- | --- | --- |
| `c4` | Middle C | 60 |
| `a4` | A 440 Hz | 69 |
| `b3` | B below middle C | 59 |
| `f#2` | F sharp, two octaves down | 42 |
| `bb5` | B flat, an octave up | 82 |

- The number follows the accidental and any `?`, and comes before cents: `f#3`, `bb2`, `c##5`, `f#?4`, `e4<-14>`.
- A note without an octave number is an error (`RSN-E308`). There is no default octave and no octave arithmetic, so every note can be read on its own, by people and by programs.
- Some programs number octaves differently: Yamaha keyboards and FL Studio call middle C “C3”, and others call it “C5”. RSN always writes MIDI note 60 as `c4`.

### Microtones

Cents in angle brackets follow the octave: `c4<+50>` is a quarter tone sharp, `e4<-14>` is 14 cents flat. Cents are added to the spelled pitch. Engraving uses the nearest quarter-tone or arrow symbol; playback uses the exact value, by pitch bend after an RPN statement of a +-2-semitone bend range (14). Cents beyond +-200 are clamped to the range (`RSN-W304`). Pitch bend is channel-wide, so overlapping notes on one part share a single bend at a time (14).

### Rests and spacers

| Token | Meaning |
| --- | --- |
| `r` | Rest |
| `R` | Whole-bar rest, centred in the bar |
| `R*8` | Eight bars of rest, counting as 8 bars (see 05) |
| `s` | Spacer: takes time, prints nothing |

Rests take durations and weights like notes: `r@2`, `r:8`.

---

## 04 · Rhythm

**Scope:** the bar-as-cycle model, weights, holds, repeats, absolute values, ties, tuplets, bar checking, swing. **Needs:** 03 for note tokens.

### Bars as cycles

Every bar is one cycle whose length is the time signature. Its items split that length by weight, so rhythm is written by division. A converter turns each share into notated values afterwards.

### The six rules

1. **Even split.** Items share the bar equally. `| c4 d4 e4 f4 |` in 4/4 is four quarters; in 6/8, `| c4 d4 |` is two dotted quarters.
2. **Groups.** `[ ... ]` is one item; its contents split that item’s share. `| c4 d4 [e4 f4] g4 |` makes e and f eighths. Groups nest.
3. **Weight.** `@w` gives an item w shares instead of 1. `w` is a whole number, a decimal or a fraction: `@2`, `@1.5`, `@3/2`. Decimals are read as exact fractions (`1.5` = 3/2).
4. **Hold.** `_` adds one share to the item before it: `c4 _ e4 f4` equals `c4@2 e4 f4`. A `_` that starts a bar extends the last item of the previous bar and ties it over.
5. **Repeat.** `c4!3` is three items (`c4 c4 c4`). `c4*3` is three notes squeezed into one item’s share. Both work on groups and chords.
6. **Absolute values.** `:1 :2 :4 :8 :16 :32 :64`, with dots (`:4.`, `:8..`), fix an item’s length. Absolute items take their time first; the remaining time is split among weighted items.

### Worked examples (4/4)

| RSN | Result |
| --- | --- |
| `\| c4 d4 e4 f4 \|` | Four quarters |
| `\| c4@2 d4 e4 \|` | Half, quarter, quarter |
| `\| c4@3 d4 \|` | Dotted half, quarter |
| `\| [c4@3 d4]@2 e4 f4 \|` | Dotted quarter, eighth, quarter, quarter |
| `\| c4:4. d4:8 e4 \|` | Dotted quarter, eighth, half (e takes the rest) |
| `\| c4 [d4 e4 f4] g4 a4 \|` | Second beat is an eighth-note triplet |
| `\| [c4 d4 e4]@2 f4 g4 \|` | Quarter-note triplet over two beats |
| `\| c4*4 d4 e4 f4 \|` | Four sixteenths, then three quarters |
| `\| r c4 r c4 \|` | Off-beat quarters |
| `\| [c4,e4,g4]@4 \|` | Whole-note chord |

### Ties

`~` directly after a note, chord or group is a tie. It ties to the next note of the same pitch in the same voice, across bar lines too: `| c4 d4 e4 f4~ | f4 g4 a4 b4 |`.

- After a chord, every note of the chord is tied: `[c4,e4,g4]~`. To tie only some, mark them inside: `[c4~,e4,g4]`.
- After a group, only the group’s last item is tied: `[e4 f4]~` ties f.
- `~` is only ever a tie. A tie with no matching next note is an error (`RSN-E105`).

### Tuplets

When a share cannot be written with plain or dotted values, the converter writes a tuplet: three items in one beat become a triplet. To set the bracket’s label, prefix the group with its ratio: `3:2[c4 d4 e4]`, `5:4[c4 d4 e4 f4 g4]`. The ratio only labels the bracket; timing still comes from the share.

### From shares to notation

A converter MUST split each share into notated values that respect the beat structure of the time signature, tying across beat boundaries where convention requires. All arithmetic MUST use exact fractions. For MIDI, the recommended resolution is 960 ticks per quarter note.

### Bar checking

- A bar with at least one weighted item always fills exactly.
- Absolute values that exceed the bar are an error (`RSN-E101`). Absolute values that fall short with no weighted item to fill the rest are an error (`RSN-E102`).
- Exempt: `R`, `R*n`, the pickup bar, and the final bar when a pickup is set, which MAY be short by up to the pickup’s length.

### Free time

With `time none`, a bar has the length of its absolute values. A bar that uses weights in free time MUST state its length first with `\len 5/4` (`RSN-E106`).

### Swing and feel

`feel swing8` changes playback only; notation stays straight. Any denominator works (`swing4`, `swing8`, `swing16`, `swing32`), with an optional ratio such as `swing8 2:1`. `feel straight` turns it off. The inline event `\feel swing8` (or `\feel straight`) changes the feel from its own point in the bar onward, and the new feel stays in effect for later bars until changed again.

---

## 05 · Chords, voices and score layout

**Scope:** chords, in-bar voices, part and staff declarations, labelled lines, systems, bar-number checks. **Needs:** 04.

### Hierarchy

A score holds parts (instruments). A part holds one or more staves. A staff holds one or more voices. Lines of music are stacked into systems so that bar n of every line sounds at the same time.

### Chords

Commas inside brackets stack notes: `[c4,e4,g4]` is a C major chord taking one share. Duration, weight, tie and attachments written after the closing bracket apply to the whole chord: `[c4,e4,g4]@2~\arpeggio`. A chord note may carry its own accidental, tie or fingering: `[c4~,e4\3,g4]`.

### Voices inside one bar

If any comma-separated layer holds more than one item, the layers are voices, not chord notes: `| [e4 f4 g4 a4, c4@4] |` puts a moving upper voice over a held whole note.

- Each layer splits the item’s share on its own.
- Stems point up in the first layer and down in the second.
- A layer with one item next to a multi-item layer is still a voice: `[e4 f4, c4]` is two voices.

For whole bars in a second voice, a `.v2` line (below) is easier to read.

### Declaring parts and staves

```
part pno "Piano" instrument=piano group=brace
staff pno.rh clef=treble
staff pno.lh clef=bass

part vln "Violin" short="Vln." instrument=violin
```

- `part <id> "<name>"` with optional `short=`, `instrument=` (General MIDI name or number 1–128), `transpose=` and `group=` (`brace`, `bracket`, or a group id shared by several parts).
- `staff <part>.<id>` with optional `clef=`, `lines=` (default 5), `key=`, `time=`.
- A part with no `staff` line gets one staff whose id is the part id.
- A file with no `part` lines has one implicit part and staff; its music lines need no label.
- Declarations MUST come before the first system that uses them (`RSN-E401`).

Clefs: `treble`, `bass`, `alto`, `tenor`, `soprano`, `mezzo`, `baritone`, `treble8vb`, `treble8va`, `bass8vb`, `perc`, `tab`.

With an octave clef (`treble8vb`, `treble8va`, `bass8vb`), notes are written at sounding pitch, as in MusicXML; the clef only changes how they are drawn. `transpose=` is for instruments whose written pitch differs from sounding pitch by another interval.

### Labelled lines

Each line starts with its label and a colon.

| Label | Line |
| --- | --- |
| `pno.rh:` | Staff, voice 1 |
| `pno.rh.v2:` | Same staff, voice 2 (`.v3`, `.v4` likewise) |
| `pno.rh.ly:`, `pno.rh.ly2:` | Lyrics, verse 1 and 2 (see 08) |
| `pno.rh.ch:` | Chord symbols (see 08) |
| `pno.lh.fb:` | Figured bass (see 08) |
| `vln:` | A part with one staff |
| `ly:`, `ch:` | Lyrics or chords in a file with one staff |

### Systems

Consecutive lines with no blank line between them form one system:

```
vln:       | g4@2 a4 b4     | c5@4         |
pno.rh:    | [g4,b4,d5]@4   | [c4,e4,g4]@4 |
pno.lh:    | g2@2 d3        | c3@4         |
pno.lh.v2: | s@4            | g2@4         |
```

1. Every line in a system MUST have the same number of bars (`RSN-E201`). `R*n` and motifs count as the bars they stand for.
2. Bar n of each line sounds at the same time as bar n of every other line.
3. Bar lines, and therefore repeats and voltas, MUST agree across the music lines of a system (`RSN-E202`). Lyric, chord and figured-bass lines MAY use plain bar lines; they follow their staff.
4. A staff not written in a system rests for its bars (a full-bar rest each).
5. Alignment spaces have no meaning; editors SHOULD align bars automatically.
6. Systems in the file are not printed lines; layout is left to the engraver unless `\break` or `\pagebreak` appears.

### Bar-number checks

A line MAY start with the number of its first bar: `pno.rh: 17| ...`. A mismatch with the counted number is a warning (`RSN-W202`). Bars are counted from 1; a pickup bar is bar 0.

### Polymeter

A staff may set its own time signature: `staff dr time=7/8`. Systems still align by bar index, and each staff’s bars are split by its own signature. When bar lengths differ, playback follows each staff’s own bar length, and an engraver MUST print the staves without shared bar lines.

---

## 06 · Expression

**Scope:** attachments vs events, articulations, dynamics, hairpins, slurs, ornaments, grace notes, text, pedal, ottava. **Needs:** 03.

### Attachments and events

Expression has two forms. Common articulations are single symbols right after the note. Everything else is a backslash command.

- **Attachment:** a command, slur mark or text written directly after an item, with no space. It belongs to that item: `c4\trill`, `c4\p`, `c4^"dolce"`.
- **Event:** the same thing written as its own token, after a space. It sits at that point in the bar and takes no time: `\p c4 d4`.

For dynamics, pedal and text, both forms mean the same thing; tools SHOULD write attachments. Ornaments (below) MUST be attachments.

Performance commands that colour one note or item also work as events, holding the next sounding item in the voice: `\ghost c4`, `\pm c4`, `\vel40 c4`, `\pick.down c4`, `\ring c4`, `\chunk [c4,e4,g4]`. Written on one chord member they affect only that note: `[c4\ghost,e4,g4\pm]`.

### Articulation symbols

| Symbol | Meaning | Example |
| --- | --- | --- |
| `'` | Staccato | `c4'` |
| `''` | Staccatissimo | `c4''` |
| `>` | Accent | `c4>` |
| `^` | Marcato | `c4^` |
| `=` | Tenuto | `c4=` |
| `='` | Portato | `c4='` |

Symbols combine in any order: `c4>'` is an accented staccato. Their lengths combine by taking the shortest gate among them, so order never changes the result: `c4'=` and `c4='` are both a 50% staccato. Tenuto (`=`) alone gives the full length; with a shorter articulation present, the shorter gate wins.

### Dynamics and hairpins

```
| \p c4 d4 \< e4 f4 | g4@2 \! \ff a4 b4 |
```

- Levels: `\pppp \ppp \pp \p \mp \mf \f \ff \fff \ffff`.
- Sudden accents: `\sf \sfz \sffz \fp \sfp \rf \rfz \fz`.
- Hairpins: `\<` crescendo and `\>` diminuendo start at that point; `\!` ends them. A new dynamic also ends an open hairpin. A hairpin left open at the end of the piece is an error (`RSN-E306`).
- Text forms: `\cresc`, `\dim`, `\decresc` draw a dashed line until `\!`.
- In MIDI, note velocity follows the levels and hairpins above, and CC 11 (expression) is written alongside velocity for any part that has dynamics: at each dynamic, and sampled every beat inside a hairpin along the same curve.
- `\velN` (values clamp to 1-127) sets one note's base velocity absolutely, as an attachment (`c4\vel40`) or an event for the next sounding item. For that note it replaces the dynamic level; ghost, chunk and dead multipliers and accent, marcato and pick adjustments still apply on top. It does not change the dynamic level of following notes. On a chord member it colours only that note.

### Slurs and phrasing

- `(` before a note and `)` after a note make a slur: `| (c4 d4 e4) f4 |`. Written next to the note, with no space.
- `\(` and `\)` make a phrasing slur, which may contain ordinary slurs.
- Slurs may cross bar lines and MUST close in the same voice (`RSN-E305`).
- `\gliss` attached to a note draws a glissando to the next note: `c4\gliss g4`. In MIDI playback it is a pitch-bend ramp over the note's share (see "Ornament and glissando playback" below).
- In MIDI a slurred note plays legato with a small overlap: it sounds 5% of its length past the next onset, unless an articulation, `\pm` or a dead note shortens it.

### Ornaments and note marks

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

### Grace notes

Grace notes come right before their main note and sound by stealing time from the front of the main note's share; the main note is delayed by the steal and still ends where it would have ended. Several graces before one note share a total steal of at most three quarters of the share. Grace notes take no lyric slot.

- `\grace[d4 e4] f4`: grace notes, beamed. Total steal: one quarter of the main share.
- `\acc[d4] c4`: acciaccatura, slashed. Total steal: one eighth of the main share.
- `\app[d4] c4`: appoggiatura. Total steal: one half of the main share.

Inside the brackets, rhythm follows the normal rules; each note defaults to a sixteenth, so `\grace[d4 e4]` is two sixteenths and `\grace[d4:8]` one eighth. Within the stolen span the written proportions are kept.


### Text, tempo, pedal and ottava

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

---

## 07 · Structure and navigation

**Scope:** bar line tokens, repeats, voltas, segno and coda, D.C. and D.S., rehearsal marks, key, time and tempo changes. **Needs:** 05 for systems.

### Bar lines

Bar lines carry the form of the piece. Each token below is one bar line, written with no spaces inside it.

| Token | Meaning |
| --- | --- |
| `\|` | Normal bar line |
| `\|\|` | Double bar line |
| `\|]` | Final bar line |
| `\|:` | Start repeat |
| `:\|` | End repeat, play twice |
| `:\|x3` | End repeat, play three times |
| `:\|:` | End one repeat and start the next |
| `\|1`, `\|2`, `\|1,3` | Start of a volta (first, second, first-and-third ending) |
| `:\|2` | End repeat, then start volta 2 (shorthand for `:\|` followed by `\|2`) |
| `\|\|2`, `\|]2` | Double or final bar line, then start a volta |

**Dashed lines.** `\dashed` inside a bar prints a dashed bar line at that point. It is an event, not a bar line, so it does not start a new bar.

### Repeats and endings

```
|: c4 d4 e4 f4 | g4 a4 b4 c5 |1 d5 c5 b4 a4 :|2 c5@4 |]
```

Playback: bars 1, 2, 3, then back to the start, then bars 1, 2, 4.

- A volta runs until the next repeat sign, volta, double bar line or final bar line.
- An end repeat with no start repeat returns to the start of the piece, or to the last double bar line.
- Every pass number from 1 to the repeat count MUST appear in exactly one volta (`RSN-E203`).

### Navigation

Navigation marks are events in a bar, so playback order can always be computed from the text.

| Event | Printed as | Playback |
| --- | --- | --- |
| `\segno` | Segno sign | Target for D.S. |
| `\coda` | Coda sign | Target for To Coda |
| `\tocoda` | To Coda | Jump to `\coda` on the final pass |
| `\fine` | Fine | End here on the final pass |
| `\dc`, `\dc.alfine`, `\dc.alcoda` | D.C., D.C. al Fine, D.C. al Coda | Return to the start |
| `\ds`, `\ds.alfine`, `\ds.alcoda` | D.S. and its variants | Return to `\segno` |

- Repeats are not taken again after a D.C. or D.S. jump. Add `.repeats` (`\dc.alfine.repeats`) to take them.
- A jump is taken at the end of the bar that holds it.
- `\ds` without a `\segno`, or `\tocoda` without a `\coda`, is an error (`RSN-E204`).

### Rehearsal marks and sections

- `mark A` on its own line prints a rehearsal mark before the next bar. `mark auto` letters marks in order: A, B, ... Z, AA.
- `section "Chorus"` names a section without printing anything; editors MAY use it for navigation.

### Changes of key, time and tempo

| Written | Applies to | From |
| --- | --- | --- |
| `key`, `time`, `tempo` between bars | Every staff | The next bar |
| `\key`, `\time`, `\clef` inside a bar | That staff only | That point |
| `\tempo` inside a bar | The whole score | That point |

A key change prints cancelling naturals; `key D cancel=false` suppresses them.

---

## 08 · Lyrics, chord symbols and figured bass

**Scope:** `ly:`, `ch:` and `fb:` lines and how they align with notes. **Needs:** 04, 05.

### Shared rules

Lyric, chord-symbol and figured-bass lines sit in a system under or over their staff and align bar for bar with it. Their tokens have their own meaning: a letter here is never a note. They MAY use plain bar lines even where the music has repeats.

### Lyrics

A lyric line is labelled `<staff>.ly:`, or `ly:` in a single-staff file. Further verses use `ly2:`, `ly3:`.

```
    | c4 c4 g4 g4       | a4 a4 g4@2   |
ly:  | Twin-kle twin-kle | lit-tle star |
ly2: | Up a-bove the     | world so high |
```

| Symbol | Meaning |
| --- | --- |
| space | Next word on the next note |
| `-` inside a word | Next syllable on the next note; a hyphen is printed |
| `_` | Hold the previous syllable over one more note (melisma, extender line printed) |
| `*` | Skip a note: no syllable under it |
| `~` between syllables | Two syllables under one note (elision): `the~ar-` |
| `"..."` | Quoted text with spaces or symbols, kept as one syllable |

- Syllables match notes in order. Rests, spacers, grace notes and tied-into notes are skipped. A syllable written with a leading + (for example +la) goes on the next note even if that note is tied-into, for music that sets a new syllable on a held note. To print a literal +, quote the syllable.
- Notes under a slur still take one syllable each unless `_` holds the syllable.
- Each lyric bar SHOULD hold as many syllables, holds and skips as its bar has notes. A mismatch is a warning (`RSN-W201`).
- Verses for a repeated passage go in `ly:` for the first pass and `ly2:` for the second.

### Chord symbols

A `ch:` line (or `<staff>.ch:`) places chord symbols above a staff. It uses the rhythm rules of 04, so `| C G7 |` puts C on beat 1 and G7 on beat 3. `_` holds a chord and `N.C.` means no chord.

```
ch: | C _ F G7 | C@4 |
```

Chord grammar: root, optional accidental, quality, extensions, optional bass.

- Root: `A` to `G`, then `#` or `b`.
- Qualities: none (major), `m`, `dim`, `aug`, `sus2`, `sus4`, `maj7`, `m7`, `7`, `m7b5`, `dim7`, `mmaj7`, `6`, `m6`, `5`.
- Extensions and alterations, in any order: `9`, `11`, `13`, `b5`, `#5`, `b9`, `#9`, `#11`, `b13`, `add9`, `add11`, `no3`, `no5`. Wrap several in parentheses for printing: `C7(b9,#11)`.
- Bass: `C/E`, `Am7/G`.
- Unknown symbols are kept as text and warned (`RSN-W203`).
- A numeric quality may be followed by `sus`, `sus2` or `sus4` and further extensions, as in `E7sus4`, `C7sus4add9` or `Csus4`.

### Figured bass

An `fb:` line under a bass staff uses the same rhythm rules as chord symbols. Figures stack with `/`, top figure first; an accidental follows its number, and a lone accidental applies to the third.

```
bass:    | c3 g2 a2 e2 |
bass.fb: | 5/3 6 6/4 # |
```

`_` continues the previous figure with an extender line. Unknown figures are kept as text and warned (`RSN-W203`).

## Chord and figure rhythm (W306)

If every item in a `ch:` or `fb:` bar carries an explicit duration or weight (`:n`, `@w`, or an `!n` repeat; `*n` squeezes into one share), the lengths are added in quarter-note beats (`:4` is one beat, `@2` is two beats, a leading `_` extends the previous bar and is not counted, and empty or held bars are not checked). If the sum differs from the bar's meter for the staff the line belongs to, the converter warns (`RSN-W306`). It is a warning, not an error, because chord and figure lines are annotations checked like lyrics (`RSN-W201`): a wrong annotation rhythm must not block the sounding music. If any item in the bar has no explicit duration or weight, no absolute rhythm is expected for that bar and nothing is summed or checked.

---

## 09 · Tablature and percussion

**Scope:** tab staves, `string.fret` notes and techniques, percussion staves and kits. **Needs:** 04, 05.

### Tablature staves

A tab staff uses `clef=tab` and a tuning, lowest string first:

```
staff gtr.tab clef=tab tuning=e2,a2,d3,g3,b3,e4 capo=0
```

The number of strings comes from the tuning. Common tunings MAY be named: `tuning=guitar`, `tuning=bass4`, `tuning=dropd`.

### Tab notes

In a tab line a note is `string.fret`, with string 1 the highest: `6.3` is the third fret of the low E string. `x` as the fret is a dead note: `6.x`. Chords use brackets: `[6.3,5.2,1.3]`. All rhythm (04) and expression (06) rules apply.

### Techniques

A connecting technique is a single letter or symbol right after the fret. It links the note to the next note on the same string.

| Technique | Syntax | Notes |
| --- | --- | --- |
| Hammer-on | `3.5h 3.7` |  |
| Pull-off | `3.7p 3.5` |  |
| Slide | `3.5/ 3.7`, `3.7/ 3.5` | Direction comes from the two frets |
| Bend | `2.8\bend1`, `2.8\bend1/2`, `2.8\bend0.5`, `2.8\bend-1` | Amount in whole tones; fractions, decimals and negatives are allowed |
| Pre-bend, release | `2.8\prebend1`, `\release` | The note starts already bent; `\release` ramps the bend back to zero (below) |
| Vibrato | `\vib` | Pitch-bend vibrato (below) |
| Scoop, fall | `2.8\scoop`, `2.8\fall` | Rise into the note from below; drop at the end of the note |
| Palm mute, let ring | `\pm`, `\ring` | `\ring` sounds the note to the end of its share (full gate, 14) |
| Harmonic | `\harm`, `\harm2`, `\harm3`, `\harm4` | The sounded pitch is the named partial; bare `\harm` is partial 2 (the octave) |
| Tap | `1.12\tap` | Accented legato attack |
Playback of tab techniques (MIDI):

- `\bendN` ramps the bend from 0 to its amount over the first half of the note and holds it; the bend resets at the note's end. Amounts beyond +-2 semitones are clamped (`RSN-W304`, see 14).
- `\prebendN` attacks with the bend already applied and holds it. `\release` written on the same note ramps it back to zero over the last quarter; written on (or before) the next note on the same string, it starts that note at the held bend and ramps to zero over its first half. A `\release` with no held pre-bend does nothing.
- `\scoop` starts 2 semitones flat and rises to pitch over the first quarter; `\fall` holds pitch, then falls 2 semitones over the last quarter. `\vib` is a +-50-cent pitch-bend vibrato with a period of 240 ticks (a sixteenth at 960 PPQ), starting after the shorter of a quarter of the note and an eighth.
- Hammer-on and pull-off do not re-attack the target note: there is no new note-on, and the pitch shifts by pitch bend at the target instead, so chains (`3.5h 3.7p 3.5/ 3.7`) bend at each step. The slide `/` is a pitch-bend ramp from the note to the next note on the same string over the note's share.
- A bend written on a chord plays one shared envelope for the chord (pitch bend is channel-wide, see 14).

### Pairing tab with standard notation

`staff gtr.tab clef=tab of=gtr.std` makes the tab follow the standard staff `gtr.std`. The tab is generated from it, choosing the lowest playable position, and a `gtr.tab:` line holds only overrides. In an override line, `s@n` leaves the generated tab unchanged for that time.

### Percussion staves

A percussion staff uses `clef=perc` and a kit. On a percussion staff, kit names replace pitches; note letters are not recognised. Everything else works the same.

```
staff dr clef=perc kit=gm
dr: | [hh*2!4, bd sn bd sn] |
```

This bar is eight hi-hat eighths over a kick and snare backbeat: `hh*2` is two hits in one share, and `!4` repeats it four times.

| Name | Instrument | Name | Instrument |
| --- | --- | --- | --- |
| `bd` | Bass drum | `cr` | Crash cymbal |
| `sn` | Snare | `rd` | Ride cymbal |
| `ss` | Side stick | `rb` | Ride bell |
| `hh` | Closed hi-hat | `ht`, `mt`, `lt` | High, mid, low tom |
| `hho` | Open hi-hat | `ft` | Floor tom |
| `hhp` | Pedal hi-hat | `cb`, `cl`, `tb` | Cowbell, clap, tambourine |

- Each name maps to its General MIDI drum note and a standard staff position.
- `\ghost`, `\pm`, `\velN` and `>` work on drum notes. Rudiments (all stealing from the front of the note's share, main hit delayed, end unchanged): `\flam` one grace hit at 70% velocity stealing 1/32 (at most a quarter of the share); `\drag` two grace hits at 60% and 80% stealing 1/16 together (at most a quarter); `\roll` seven accelerating hits with a crescendo; `\buzz` constant 32nd repeats (a press roll). See 14.
- Custom kits: `kit tk=c5 ag=d5` adds names on a perc staff, each with the staff position and MIDI note of that pitch. Names are 1 to 4 lowercase letters and MUST NOT be `r`, `s` or `R`.

---

## 10 · Reuse and advanced notation

**Scope:** motifs, includes, cross-staff notes, stems and beams, cue notes, divisi, polymeter. **Needs:** 05.

### Motifs

`let` defines a named phrase; `$name` inserts it. A motif expands exactly as if its text were typed in place.

```
let riff = | c3 [r c3] g3 [e3 f3~] | f3@2 a3 c4 |

bass: | $riff | $riff | g3@2 f3@2 | c3@4 |
```

- A motif written with bar lines is whole bars. `$riff` counts as the bars it holds (here 2) for bar checking and system alignment.
- A motif written without bar lines is part of a bar and acts as one group: `let fill = [d4 e4 f4 g4]`, used as `| c4@3 $fill |`.
- `$riff^5` transposes by 5 semitones; `$riff^P4` by a perfect fourth, keeping correct spelling. Intervals: `m2 M2 m3 M3 P4 A4 d5 P5 m6 M6 m7 M7 P8`, with `-` for down: `$riff^-M2`.
- Motifs MAY use other motifs. A motif that uses itself, directly or not, is an error (`RSN-E402`).
- Motif names are identifiers and are global to the file and its includes. A second `let` with the same name is an error (`RSN-E403`).

### Includes

`include "movement2.rsn"` inserts another file at that point. Paths are relative to the including file. An included file has no version line or frontmatter; its parts and motifs join the including file’s. Circular includes are an error (`RSN-E404`).

### Cross-staff notes, stems and beams

| Syntax | Meaning |
| --- | --- |
| `\staff pno.lh` ... `\staff pno.rh` | Following notes in this voice are drawn on the other staff |
| `\stemup`, `\stemdown`, `\stemauto` | Stem direction from this point |
| `{c4 d4 e4 f4}` | Force these notes into one beam group (no effect on rhythm) |
| `c4\nobeam` | Break the beam at this note |

### Cue notes

`\cue[e4 f4 g4 a4]` writes small notes that take time but do not sound. A `^"Fl."` text names the source instrument. Rhythm inside follows 04.

### Divisi

- Short passages: voices on one staff with `^"div."` and `^"unis."` text.
- Long passages: a temporary staff, `staff vln.div clef=treble from=17 to=24`, shown only between those bars.

### Polymeter

Polymeter is defined in 05 with the system rules it depends on.

---

## 11 · Validation and errors

**Scope:** message format and every error and warning code. **Needs:** nothing; codes point to the tab that defines the rule.

### Message format

Tools SHOULD report problems in one form, so messages read the same in every tool and can be parsed by agents:

```
<file>:<line>:<column> <severity> RSN-<code>: <message>

waltz.rsn:12:18 error RSN-E101: bar 7 overflows by 1/8 (absolute values total 9/8 in 4/4)
waltz.rsn:15:1 warning RSN-W201: lyric bar 3 has 5 syllables for 4 notes
```

- Lines and columns count from 1; columns count Unicode code points.
- Severity is `error` or `warning`. A file with any error is invalid; warnings never make it invalid.
- Tools MAY also output JSON objects with the keys `file`, `line`, `column`, `severity`, `code`, `message`.

### Errors

| Code | Meaning | Rule in |
| --- | --- | --- |
| `E101` | Absolute values exceed the bar length | 04 |
| `E102` | Absolute values fall short and no weighted item fills the bar | 04 |
| `E103` | Item has both a duration and a weight | 03 |
| `E104` | Weight is zero or negative | 04 |
| `E105` | Tie has no following note of the same pitch in any pass through the piece | 04 |
| `E106` | Weights used in free time without `\len` | 04 |
| `E201` | Lines in a system have different bar counts | 05 |
| `E202` | Bar lines or repeats disagree across a system | 05 |
| `E203` | Volta pass numbers missing or repeated | 07 |
| `E204` | `\ds` without `\segno`, or `\tocoda` without `\coda` | 07 |
| `E301` | Unknown token | 12 |
| `E302` | Unknown command (not `\x-` vendor) | 06 |
| `E303` | Malformed note, chord or group | 03, 12 |
| `E304` | Unterminated string or block comment | 02 |
| `E305` | Slur not closed in the same voice, or closed without being opened | 06 |
| `E306` | Hairpin left open at the end | 06 |
| `E307` | Tab technique with no next note on the same string | 09 |
| `E308` | Note without an octave number (write c4, not c) | 03 |
| `E401` | Label or staff used before it is declared, declared twice, or given a reserved id | 05, 12 |
| `E402` | Motif refers to itself | 10 |
| `E403` | Motif defined twice | 10 |
| `E404` | Circular include, or included file not found | 10 |
| `E405` | Unknown major version | 14 |
| `E406` | Musical setting in frontmatter | 02 |

### Warnings

| Code | Meaning | Rule in |
| --- | --- | --- |
| `W201` | Lyric bar does not match its notes | 08 |
| `W202` | Bar-number check does not match | 05 |
| `W203` | Unknown chord symbol or figure, kept as text | 08 |
| `W204` | Lyric, chord or figured-bass line with no music line or staff to align to | 08 |
| `W301` | Field set in both frontmatter and a directive | 02 |
| `W302` | Redundant accidental | 03 |
| `W303` | Reserved and unused (element above a tool’s conformance level; held for a future conformance-level tool, never emitted) | 14 |
| `W304` | Value the tool cannot use as written, such as an unknown instrument; a substitute is used | 14 |
| `W305` | Inline `\time` on one staff leaves parallel staves with different meters in the same bar | 05 |
| `W306` | Chord or figure bar whose explicit durations/weights do not sum to the meter | 08 |

`W303` is reserved and unused, and `rsn midi` never emits it: warning on every unplayed element would make valid spec examples warn, so the code is held rather than assigned. `rsn midi` emits every other code above: it reads every element of all three levels, and `docs/usage-manual.md` lists the ones it reads but does not play. It reports `W302` only when the same accidental is already written earlier in the bar, not when it repeats the key signature.

Code ranges: `E1xx` rhythm, `E2xx` systems and form, `E3xx` tokens and syntax, `E4xx` declarations, motifs and files, `W2xx` alignment, `W3xx` style and tooling. New codes are only ever added, never reused.

---

## 12 · Formal grammar

**Scope:** the normative EBNF for all line types and the tie-breaking rules. **Needs:** nothing for syntax; meaning lives in 02 to 10.

### Notation

The grammar is ISO 14977 EBNF and is normative for syntax. Meaning (key signatures, bar arithmetic) is defined in 02 to 10. Whitespace (`ws`) is allowed between elements unless noted. Inside a note, chord suffix, group suffix or bar line token, no whitespace is allowed.

### File and header

```
file          = { blank } , version_line , [ frontmatter ] , { block } ;
version_line  = "rsn" , ws , digits , "." , digits , nl ;
frontmatter   = "---" , nl , yaml_text , "---" , nl ;          (* YAML 1.2 *)
block         = directive_line | decl_line | let_line | include_line | system | blank ;
blank         = [ ws ] , nl ;

directive_line= directive , { ws , directive } , nl ;
directive     = keyword , ws , value , { ws , option } ;
keyword       = "title" | "subtitle" | "composer" | "lyricist" | "arranger"
              | "copyright" | "source" | "notes" | "key" | "time" | "tempo"
              | "pickup" | "beams" | "transpose"
              | "feel" | "mark" | "section" | "kit" | vendor_word ;
value         = word | string | custom_key ;
custom_key    = "[" , key_note , { ws , key_note } , "]" ;
key_note      = letter , accidental ;                (* no octave: f# means every F *)
decl_line     = ( "part" , ws , ident , [ ws , string ]
              | "staff" , ws , staff_id ) , { ws , option } , nl ;
option        = ident , "=" , ( word | string | word , "," , word , { "," , word } ) ;
let_line      = "let" , ws , ident , ws , "=" , ws , ( bar_seq | bar_body ) , nl ;
include_line  = "include" , ws , string , nl ;
vendor_word   = "x-" , ident , { "." , ident } ;
```

### Systems and lines

```
system        = line_entry , { line_entry } ;           (* ends at a blank line *)
line_entry    = music_line | text_line ;
music_line    = [ staff_label , ":" ] , [ digits ] , bar_seq , nl , { bar_seq , nl } ;
                (* later bar_seq lines are continuations: no label *)
bar_seq       = barline , { bar_body , barline } ;
staff_label   = staff_id , [ ".v" , digits ] ;
staff_id      = ident , [ "." , ident ] ;

text_line     = text_label , ":" , barline , { text_body , barline } , nl ;
text_label    = [ staff_id , "." ] , ( "ly" , [ digits ] | "ch" | "fb" ) ;
text_body     = lyric_body | chord_body | figure_body ;  (* chosen by the label *)

barline       = "|:" | ":|:"
              | ":|" , [ "x" , digits | volta_nums ]
              | ( "||" | "|]" | "|" ) , [ volta_nums ] ;
volta_nums    = digits , { "," , digits } ;
```

### Bar contents

```
bar_body      = { element } ;
element       = item | event | beam_group | motif_ref ;
beam_group    = "{" , bar_body , "}" ;
motif_ref     = "$" , ident , [ "^" , [ "-" ] , ( digits | interval ) ] ;
interval      = ( "m" | "M" | "P" | "A" | "d" ) , digits ;

item          = { slur_open } , core , item_suffix ;
core          = note | rest | chord | group | cue | multirest | "_" ;
slur_open     = "(" | "\(" ;
multirest     = "R" , [ "*" , digits ] ;
rest          = "r" | "s" ;
cue           = "\cue" , "[" , bar_body , "]" ;

note          = pitch_name | drum_name | string_fret ;
pitch_name    = letter , [ accidental ] , [ "?" ] , octave , [ cents ] ;   (* octave is required *)
letter        = "a" | "b" | "c" | "d" | "e" | "f" | "g" ;
accidental    = "##" | "#" | "bb" | "b" | "n" ;
octave        = digits ;                              (* scientific: c4 = middle C *)
cents         = "<" , ( "+" | "-" ) , digits , ">" ;
drum_name     = lower , { lower } ;                     (* names of the active kit *)
string_fret   = digits , "." , ( digits | "x" ) , [ "h" | "p" | "/" ] ;

chord         = "[" , layer , "," , layer , { "," , layer } , "]" ;
group         = [ digits , ":" , digits ] , "[" , layer , "]" ;
layer         = bar_body ;

item_suffix   = [ duration | weight ] , [ repeat ] , [ "~" ] ,
                { articulation } , { attachment } ;
duration      = ":" , ( "1" | "2" | "4" | "8" | "16" | "32" | "64" ) , { "." } ;
weight        = "@" , number ;
number        = digits , [ ( "." | "/" ) , digits ] ;
repeat        = ( "!" | "*" ) , digits ;
articulation  = "''" | "'" | "='" | "=" | ">" | "^" ;
attachment    = command | text | ")" | "\)" ;

event         = command | text | arg_command | grace , ws , item ;
command       = "\" , ( cmd_word , { "." , cmd_word } | "<" | ">" | "!" ) ;
cmd_word      = alnum , { alnum | "#" | "_" | ":" | "/" } ;
arg_command   = "\" , ( "key" | "time" | "tempo" | "clef" | "len" | "staff" | "feel" ) ,
                ws , value , { ws , value } ;
grace         = "\" , ( "grace" | "acc" | "app" ) , "[" , bar_body , "]" ;
text          = ( "^" | "_" ) , string ;
```

### Lyric, chord and figure lines

```
lyric_body    = { syllables | "_" | "*" } ;
syllables     = syllable , { ( "-" | "~" ) , syllable } , [ "-" ] ;
                (* a trailing "-" continues the word into the next bar *)
syllable      = [ "+" ] , ( lyric_chars | string ) ;   (* "+": also on a tied-into note *)

chord_body    = { ( chord_symbol | "N.C." ) , [ duration | weight ] | "_" } ;
chord_symbol  = root , [ quality ] , { extension } ,
                [ "(" , extension , { "," , extension } , ")" ] , [ "/" , root ] ;
root          = ( "A" | "B" | "C" | "D" | "E" | "F" | "G" ) , [ "#" | "b" ] ;
quality       = "mmaj7" | "maj7" | "m7b5" | "m7" | "m6" | "m" | "dim7" | "dim"
              | "aug" | "sus2" | "sus4" | "7" | "6" | "5" ;
extension     = [ "#" | "b" | "add" | "no" ] , digits ;

figure_body   = { figure , [ duration | weight ] | "_" } ;
figure        = fig , { "/" , fig } ;
fig           = [ fig_acc ] , digits , [ fig_acc ] | fig_acc ;
fig_acc       = "#" | "b" | "n" ;
```

### Lexical

```
ident         = alpha , { alpha | digit | "_" | "-" } ;
word          = ( alnum | sym ) , { alnum | sym } ;      (* any run of non-space, non-quote characters *)
string        = '"' , { char - ( '"' | "\" ) | '\"' | '\\' } , '"' ;
digits        = digit , { digit } ;
comment       = "//" , { char } , nl | "/*" , { char } , "*/" ;  (* removed before parsing *)
```

### Resolving ambiguity

1. **Longest match.** Tokens are read greedily: `''` before `'`, `##` before `#`, `:|:` before `:|`, `mmaj7` before `m`.
2. **Flats.** `b` right after a letter is a flat; a `b` that starts a token is the note B.
3. **Staff type.** On a `perc` staff, tokens are kit names, never note letters. On a `tab` staff, `digits.digits` is a string and fret.
4. **Attach vs event.** A backslash command, text, `)` or `\)` directly after an item attaches to it. After whitespace it is an event. `(` and `\(` directly before an item open a slur on it.
5. **`^` and `_`.** Followed by `"`, they start text. Directly after a motif reference, `^` is a transposition. Directly after an item, `^` is marcato. A `_` standing alone is a hold.
6. **Chord or voices.** In `[a, b]`, if every layer has one item it is a chord; otherwise each layer is a voice.
7. **`~`.** Directly after an item it is a tie. In a lyric line it joins syllables. It has no other meaning.
8. **Reserved names.** `ly`, `ly<n>`, `ch`, `fb` and `v<n>` MUST NOT be part or staff ids, and `r`, `s` MUST NOT be kit names.

---

## 13 · Full examples

**Scope:** five complete, valid RSN files. **Needs:** nothing; useful as few-shot input.

Each example is a complete file that is valid under this revision, with no errors or warnings.

### 1. Melody with lyrics and chord symbols

```
rsn 1.0
title "Twinkle Twinkle Little Star"
composer "Traditional"
key C  time 4/4  tempo 100

ch: | C@4               | F _ C _      | F _ C _       | G _ C _      |
    | c4 c4 g4 g4       | a4 a4 g4@2   | f4 f4 e4 e4   | d4 d4 c4@2   |]
ly: | Twin-kle twin-kle | lit-tle star | How I won-der | what you are |
```

The file has one staff, so the melody line needs no label. Every bar splits evenly, so no note needs a duration.

### 2. Absolute values, dynamics and voltas

```
rsn 1.0
title "Ode to Joy"
composer "Ludwig van Beethoven"
key C  time 4/4  tempo 112

|: \mf e4 e4 f4 g4 | g4 f4 e4 d4 | c4 c4 d4 e4 |1 e4:4. d4:8 d4@2 :|2 d4:4. c4:8 c4@2 |]
```

The dotted rhythm uses absolute values; `d4@2` takes the remaining half of the bar. `:|2` ends the repeat and opens the second ending in one token.

### 3. Piano score: two staves, slurs and pedal

```
rsn 1.0
---
title: Little Waltz
composer: RSN Examples
tags: [waltz, piano]
---
key C  time 3/4  tempo 108

part pno "Piano" instrument=piano group=brace
staff pno.rh clef=treble
staff pno.lh clef=bass

pno.rh: |: \p (e5 g5 c6       | b5@2 a5)               | \< (g5 [f5 e5] d5       | c5@3) \!     :|
pno.lh: |: \ped c3 [e3,g3]!2  | \pedchange g3 [d3,f3]!2 | \pedchange c3 [e3,g3]!2 | c3@3 \pedup :|
```

The right hand has a two-bar slur and an eighth-note pair in bar 3. The left hand plays a waltz bass: one note, then the same chord twice (`!2`). Both lines have four bars and matching repeat signs.

### 4. Band score: bass, chord symbols and drums

```
rsn 1.0
title "Groove in C"
time 4/4  tempo 96  feel swing8

part bass "Bass" instrument=electric-bass-finger
staff bass clef=bass
part dr "Drums"
staff dr clef=perc kit=gm

mark A
bass.ch: | C@4                   | F@4                   | G _ F _                    | C@4                              |
bass:    | c2 [r c2] g2 [e2 f2~] | f2@2 a2 c3            | g2@2 f2@2                  | c2@4                             |]
dr:      | [hh*2!4, bd sn bd sn] | [hh*2!4, bd sn bd sn] | [hh*2!4, bd sn [bd bd] sn] | [cr hh*2 hh*2 hh*2, bd sn bd sn] |]
```

The bass ties its last eighth in bar 1 into bar 2. The drums layer hi-hats over kick and snare, with a double kick in bar 3 and a crash on the final downbeat.

### 5. Guitar: standard staff with generated tab

```
rsn 1.0
title "Riff Study"
key Em  time 4/4  tempo 90

part gtr "Guitar" instrument=acoustic-guitar-steel
staff gtr.std clef=treble8vb
staff gtr.tab clef=tab tuning=guitar of=gtr.std

gtr.std: | e3 [g3 a3] b3 [a3 g3] | e3@2 [d3 e3] g3  |]
gtr.tab: | s@4                   | s@2 [4.0h 4.2] s |]
```

The tab is generated from the standard staff. The second bar overrides one beat to show a hammer-on from the open D string.

---

## 14 · Conversion, conformance and extension

**Scope:** mapping to MusicXML, MIDI and ABC, conformance levels, vendor extensions, versioning. **Needs:** nothing.

### Mapping to other formats

Every RSN 1.0 feature has a MusicXML 4.0 equivalent, so RSN to MusicXML and back MUST be lossless for those features. MIDI and ABC conversions keep what those formats can hold.

| RSN | MusicXML 4.0 | MIDI | ABC |
| --- | --- | --- | --- |
| `title`, `composer` | `<work-title>`, `<creator type="composer">` | Track name, text meta | `T:`, `C:` |
| `key`, `time`, `tempo` | `<key>`, `<time>`, `<sound tempo>` | Key, time, tempo meta events | `K:`, `M:`, `Q:` |
| Bar | `<measure>` | Bar positions from time signature | `\|` |
| Share or `:dur` | `<duration>`, `<type>`, `<dot>`, `<time-modification>` | Note on/off at 960 PPQ | Note length |
| `~` tie | `<tie>`, `<tied>` | One sustained note | `-` |
| `[c4,e4,g4]` | `<chord/>` | Simultaneous notes | `[ceg]` |
| Staff, `.v2` voice | `<staff>`, `<voice>` | Channel or track | `V:` |
| `part` | `<score-part>` | Track and program change | `V:` with `name=` |
| Dynamics, hairpins | `<dynamics>`, `<wedge>` | Velocity plus CC 11 expression | `!p!`, `!<(!` |
| Articulations | `<articulations>` | Length and velocity | `.`, `!>!` |
| `( )` slur | `<slur>` | Legato overlap (+5%) | `( )` |
| `\rit:60`, `\accel`, `\atempo`; `\fermata.long` | `<direction>`, fermata | Stepped tempo events; fermata = tempo dip over the item's share | None |
| Repeats, voltas | `<repeat>`, `<ending>` | Expanded in time | `\|:`, `:\|`, `[1` |
| D.C., D.S., coda | `<sound dacapo>`, `<segno>`, `<coda>` | Expanded in time | `!D.C.!`, `!segno!` |
| Lyrics | `<lyric>`, `<syllabic>` | Lyric meta events | `w:` |
| Chord symbols | `<harmony>` | Optional backing track | `"C"` |
| Figured bass | `<figured-bass>` | None | None |
| Tab `string.fret` | `<string>`, `<fret>` | Pitch from tuning | None |
| Percussion names | `<unpitched>`, `<instrument>` | Channel 10 notes | `%%MIDI drum` (partial) |
| Microtones | `<alter>` with decimals | Pitch bend | None |
| Ornaments, glissando | `<trill>`, `<turn>` | Subdivided notes in the note's share (06) | `!trill!` |
| Tab bends, slides, vibrato | `<bend>` | Pitch bend, +-2 semitones (09) | None |
| Harmonic partials | `<harmonics>` | Sounded pitch at the partial (06, 09) | None |
| Motifs, includes | Expanded | Expanded | Expanded |

### Timing gestures in MIDI

Timing gestures are attachments; a bare event form does nothing. All of this is exact and deterministic: no randomness anywhere.

- **Grace notes** (`\grace`, `\acc`, `\app`): sound in the front of the main note's share, stealing 1/4, 1/8 or 1/2 of that share in total (capped at 3/4 for several graces). The main note starts after the steal and ends unchanged. Grace notes take no lyric slot.
- **Arpeggio and strum stagger:** successive notes start 30 ms apart, an absolute time independent of tempo (converted through the current tempo), capped so the last note starts no later than halfway through the share; every note still ends at the share end. `\arpeggio` / `\arpeggio.up` / `\strum` / `\strum.down` go low to high, `\arpeggio.down` / `\strum.up` high to low. A strum also drops velocity by 4 points per successive string, so the first-heard string is loudest; an arpeggio keeps one velocity.
- **Tremolo:** `\trem:N` repeats the note or chord at denominator N across its share, each repeat gated normally; only the last repeat carries a tie. `\trem2:N` on a note or chord alternates it with the following note or chord across both shares combined; the following item then does not sound separately. Repeats after the first take no lyric slot.
- **Rasgueado:** `\rasgueado:N` (default 3, 1 to 16) repeats a down-strum of the chord N times within the share, 30 ms per string in each repeat; velocity drops 4 points per string and 8% per repeat.
- **Drum rudiments and repeats:** `\flam` is one grace hit at 70% velocity stealing 1/32 (at most a quarter of the share); `\drag` is two hits at 60% and 80% stealing 1/16 together (at most a quarter). `\roll` is seven accelerating hits weighted 4, 4, 2, 2, 1, 1, 1 with velocity rising from 70% to 115%. `\buzz` is constant 32nd repeats (at least two), velocity unchanged. Only the final hit carries a tie.
- **Let ring:** `\ring` uses gate 1.0: the note sounds to the end of its share, with no gap before the next note.

Pitch bend in MIDI playback is stated once per bending track with the RPN sequence CC 101 = 0, CC 100 = 1, CC 6 = 2 (a +-2-semitone range) and is reset at each note's end. Pitch bend is channel-wide: a part has one channel, so bends, glissandi, slides and vibrato on overlapping notes of one part share a single bend at a time, and a bend on a chord is played as one envelope. Bends are clamped to +-2 semitones (`RSN-W304`).

## Import rules

- **From MusicXML:** write a bar with weights when every value in it is a whole multiple of the smallest; otherwise use absolute values.
- **From MIDI:** quantize first and record the grid in a `notes` directive, for example `notes "Quantized to 1/16"`.
- **Motifs** are not recovered on import; tools MAY detect repeated bars and offer them.

### Conformance levels

| Level | Must support | Typical tools |
| --- | --- | --- |
| Core | 02, 03, 04, bar lines, repeats and voltas from 07 | Practice apps, simple players, tune archives |
| Standard | Core, plus 05, 06, the rest of 07, 08, 10 | Notation editors, publishers’ converters |
| Full | Standard, plus 09, microtones, ottava, pedal, custom keys, feel | Engraving and DAW integration |

- A tool MUST state its level.
- A tool that meets an element above its level MUST keep it unchanged when re-saving and SHOULD warn (`RSN-W303`).

### Extensions

- Vendor commands start with `\x-` and a vendor name: `\x-acme.reverb 30`. Tools that do not know one MUST keep it and ignore it.
- Vendor directives and options use the same prefix: `x-acme.layout compact`, `staff pno.rh x-acme.color=blue`.
- Vendor frontmatter fields use `x-<vendor>` (see 02).

### Versioning

- Minor versions (1.1, 1.2) only add features; a 1.0 file stays valid and means the same.
- A major version may change meaning. Tools MUST refuse a major version they do not know (`RSN-E405`) and SHOULD read a newer minor version, warning on unknown tokens.

### Adoption path

A specification alone does not make a standard. In order, RSN needs:

1. An open-source reference parser and validator that emits the codes in 11.
2. A conformance test suite: RSN files with their expected MusicXML and expected errors.
3. Two-way MusicXML and MIDI converters.
4. Editor support: syntax highlighting, live preview, automatic bar alignment.
5. An open change process, such as a public repository with numbered proposals.

---

## 15 · Quick reference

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

---

## 16 · Changelog

**Scope:** what this revision changed from the first draft. **Needs:** nothing.

Revision 2 keeps the version number 1.0 because no file has been published under the first draft. Changes that alter meaning are marked **breaking**.

| Area | Change | Tab |
| --- | --- | --- |
| Structure | Spec split into 16 self-contained tabs, each with scope and dependencies, plus an index for selective loading | 01 |
| Rests | **Breaking.** `~` is no longer a rest; it only means tie (and elision in lyrics). Use `r` | 03, 04 |
| Accidentals | **Breaking.** Cautionary accidental is `f#?4`, not `(f#)`, which clashed with slur `(` | 03 |
| Accidentals | **Breaking.** `x` removed as double sharp; it clashed with dead notes and `\x`. Use `##` | 03 |
| Octaves | **Breaking.** Every note carries its octave number (`c4` is middle C). Relative and fixed octave modes, the + and - marks, the `octave` and `pitchmode` directives and staff `octave=` are removed; a missing number is `RSN-E308` | 03 |
| Rhythm | An item takes a duration or a weight, not both (`E103`) | 03, 04 |
| Ties | Tie after a group ties its last item; after a chord, every note | 04 |
| Bar checking | Final bar may be short when a pickup is set | 04 |
| Free time | `time none` bars defined; `\len` added | 04 |
| Voices | Chord vs voices decided by layer size, stated explicitly | 05 |
| Systems | Staves absent from a system rest; `R*n` and motifs count as their bars | 05 |
| Clefs | Octave clefs use sounding pitch, as in MusicXML | 05 |
| Polymeter | Moved next to the system rules | 05 |
| Expression | Attachment vs event defined for text, slurs and dynamics; ornaments must attach | 06 |
| Bar lines | Combined tokens `:\|2`, `\|\|2`, `\|]2` added | 07 |
| Bar lines | **Breaking.** Dashed bar `.\|` replaced by the event `\dashed` | 07 |
| Navigation | Jump timing and missing-target errors defined | 07 |
| Lyrics | Trailing hyphen continues a word into the next bar | 08 |
| Chord symbols | `b5`, `#5`, `add11`, `no5` and parenthesised alterations added | 08 |
| Tablature | **Breaking.** One slide token `/`; direction from the frets. Named tunings and `\tap` added | 09 |
| Percussion | Kit names replace note letters on perc staves; reserved names listed | 09 |
| Motifs | Interval names, recursion and duplicate errors defined | 10 |
| Validation | Full error and warning code list with JSON output option | 11 |
| Grammar | Rewritten: lyric, chord and figure lines wired in; commands may start with digits (`\8va`); octave rule fixed; tab techniques, beam groups, motif references and continuation lines added | 12 |
| Examples | Group tie fixed in the band score; guitar tab example added; all examples written with octave numbers; three octave errors that relative mode had hidden (in examples 1 and 4 and the lyric example) are gone | 13 |
| Media type | `text/x-rsn` changed to `text/vnd.rsn`, since `x-` types are deprecated (RFC 6648) | 02 |
| Validation | Codes `W204` and `W304` added; `E105`, `E305`, `E401` and `W203` described more exactly | 11 |
| Accidentals | Order of accidentals shared by voices on one staff stated | 03 |
| Lyrics | A leading + puts a syllable on a tied-into note (+la), so ABC lyrics convert without loss | 08, 12 |
| Tools | Rust port, 2026-12-19: the `rsn` binary is the implementation (`midi`, `abc`, `ly`, `pdf`, `audio`, `transcribe`, `pipeline`); chord realization is the `--realize-chords` CLI option, not notation | 11, 14, 17 |
| Tools | The former Python implementation is retired and archived as a git bundle (`archive/rsn-python-legacy.bundle`); dated 2026-12-19, its per-tool commands must not be followed — use the Rust `rsn` subcommands (see `docs/usage-manual.md`) | 16 |

---

## 17 · AI cheat sheet

**Scope:** everything needed to write valid RSN files, in one tab. **Needs:** nothing; load it alone for most writing tasks, and the full rules are in 02 to 12.

### The rules that matter most

1. The first line is always `rsn 1.0`.
2. **Every note has an octave number:** `c4` is middle C (MIDI 60), `a4` is 440 Hz. The octave changes between B and C: `b3` sits just below `c4`. A bare `c` is an error.
3. Music is written **bar by bar**. A line is `| bar | bar | bar |`, and every line starts and ends with a bar line.
4. **A bar is divided, not summed.** The items in a bar share its length equally, so `| c4 d4 e4 f4 |` in 4/4 is four quarter notes.
5. Use `@n` to give an item n shares, or `:4`, `:8.` for exact note values. Never put both on one item.
6. Lines with no blank line between them form a **system**. They MUST have the same number of bars and the same bar lines (repeats included).
7. A blank line ends a system.
8. After writing, run `rsn midi file.rsn --check` and fix every error it reports.

### File skeleton

```rsn
rsn 1.0
title "Song Title"
composer "Name"
key G  time 3/4  tempo 96

| g4 a4 b4 | c5@2 b4 | a4 g4 f#4 | g4@3 |]
```

The optional YAML frontmatter goes between `---` lines straight after `rsn 1.0` (`title:`, `composer:`, `tags:`). Keep `key`, `time`, `tempo`, parts and staves out of it (`RSN-E406`).

### Header directives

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

### Notes, rests, chords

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

### Rhythm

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

### Suffix order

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

### Expression (written straight after the note, no space)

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

### Bar lines, repeats, navigation

| Write | Meaning |
| --- | --- |
| `\|` `\|\|` `\|]` | Bar line, double bar line, final bar line |
| `\|:` `:\|` `:\|:` `:\|x3` | Start repeat, end repeat, both, play three times |
| `\|1` `:\|2` `\|1,2` | First ending, end repeat plus second ending, shared ending |
| `\segno` `\coda` `\tocoda` `\fine` | Navigation marks (events in a bar) |
| `\dc` `\dc.alfine` `\ds.alcoda` | Jumps, taken at the end of their bar |

Every pass number must appear in exactly one ending: `|1 ... :|2 ...` is fine, but `|1 ... :|3 ...` is an error.

### Parts, staves, voices, lines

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

### Lyrics and chord symbols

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

### Drums and guitar tab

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

### Reuse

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

### Condensed grammar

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

### Common mistakes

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

### Self-check before you answer

1. Every note token has a number (`c4`, never `c`).
2. Every bar adds up: equal shares, weights, or exact values that fill the time signature.
3. All lines of a system have the same number of bars and the same bar lines.
4. Every slur `(` has a `)`, every hairpin `\<` or `\>` has a `\!` or a following dynamic, and every tie `~` leads to the same pitch.
5. Run `rsn midi song.rsn --check`. Each error names the file, line, column and code, so fix that spot and run it again.
