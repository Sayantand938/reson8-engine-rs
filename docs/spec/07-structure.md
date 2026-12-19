# 07 · Structure and navigation

**Scope:** bar line tokens, repeats, voltas, segno and coda, D.C. and D.S., rehearsal marks, key, time and tempo changes. **Needs:** 05 for systems.

## Bar lines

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

## Repeats and endings

```
|: c4 d4 e4 f4 | g4 a4 b4 c5 |1 d5 c5 b4 a4 :|2 c5@4 |]
```

Playback: bars 1, 2, 3, then back to the start, then bars 1, 2, 4.

- A volta runs until the next repeat sign, volta, double bar line or final bar line.
- An end repeat with no start repeat returns to the start of the piece, or to the last double bar line.
- Every pass number from 1 to the repeat count MUST appear in exactly one volta (`RSN-E203`).

## Navigation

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

## Rehearsal marks and sections

- `mark A` on its own line prints a rehearsal mark before the next bar. `mark auto` letters marks in order: A, B, ... Z, AA.
- `section "Chorus"` names a section without printing anything; editors MAY use it for navigation.

## Changes of key, time and tempo

| Written | Applies to | From |
| --- | --- | --- |
| `key`, `time`, `tempo` between bars | Every staff | The next bar |
| `\key`, `\time`, `\clef` inside a bar | That staff only | That point |
| `\tempo` inside a bar | The whole score | That point |

A key change prints cancelling naturals; `key D cancel=false` suppresses them.
