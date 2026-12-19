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
