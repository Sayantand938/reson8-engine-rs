# 10 · Reuse and advanced notation

**Scope:** motifs, includes, cross-staff notes, stems and beams, cue notes, divisi, polymeter. **Needs:** 05.

## Motifs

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

## Includes

`include "movement2.rsn"` inserts another file at that point. Paths are relative to the including file. An included file has no version line or frontmatter; its parts and motifs join the including file’s. Circular includes are an error (`RSN-E404`).

## Cross-staff notes, stems and beams

| Syntax | Meaning |
| --- | --- |
| `\staff pno.lh` ... `\staff pno.rh` | Following notes in this voice are drawn on the other staff |
| `\stemup`, `\stemdown`, `\stemauto` | Stem direction from this point |
| `{c4 d4 e4 f4}` | Force these notes into one beam group (no effect on rhythm) |
| `c4\nobeam` | Break the beam at this note |

## Cue notes

`\cue[e4 f4 g4 a4]` writes small notes that take time but do not sound. A `^"Fl."` text names the source instrument. Rhythm inside follows 04.

## Divisi

- Short passages: voices on one staff with `^"div."` and `^"unis."` text.
- Long passages: a temporary staff, `staff vln.div clef=treble from=17 to=24`, shown only between those bars.

## Polymeter

Polymeter is defined in 05 with the system rules it depends on.
