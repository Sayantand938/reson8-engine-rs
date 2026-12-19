# 05 · Chords, voices and score layout

**Scope:** chords, in-bar voices, part and staff declarations, labelled lines, systems, bar-number checks. **Needs:** 04.

## Hierarchy

A score holds parts (instruments). A part holds one or more staves. A staff holds one or more voices. Lines of music are stacked into systems so that bar n of every line sounds at the same time.

## Chords

Commas inside brackets stack notes: `[c4,e4,g4]` is a C major chord taking one share. Duration, weight, tie and attachments written after the closing bracket apply to the whole chord: `[c4,e4,g4]@2~\arpeggio`. A chord note may carry its own accidental, tie or fingering: `[c4~,e4\3,g4]`.

## Voices inside one bar

If any comma-separated layer holds more than one item, the layers are voices, not chord notes: `| [e4 f4 g4 a4, c4@4] |` puts a moving upper voice over a held whole note.

- Each layer splits the item’s share on its own.
- Stems point up in the first layer and down in the second.
- A layer with one item next to a multi-item layer is still a voice: `[e4 f4, c4]` is two voices.

For whole bars in a second voice, a `.v2` line (below) is easier to read.

## Declaring parts and staves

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

## Labelled lines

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

## Systems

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

## Bar-number checks

A line MAY start with the number of its first bar: `pno.rh: 17| ...`. A mismatch with the counted number is a warning (`RSN-W202`). Bars are counted from 1; a pickup bar is bar 0.

## Polymeter

A staff may set its own time signature: `staff dr time=7/8`. Systems still align by bar index, and each staff’s bars are split by its own signature. When bar lengths differ, playback follows each staff’s own bar length, and an engraver MUST print the staves without shared bar lines.
