# rsn2midi

Converts RSN 1.0 (Readable Sheet Notation) files to Standard MIDI Files. Pure Python 3.8+, no dependencies. `pip install .` in the repository also installs it as the `rsn2midi` command.

```
python rsn2midi.py song.rsn                 # writes song.mid
python rsn2midi.py song.rsn -o out.mid
python rsn2midi.py song.rsn --check         # validate only
python rsn2midi.py song.rsn --realize-chords  # plus a strummed Chords part per ch: part
```

As a library:

```python
from rsn2midi import Converter
data = Converter("song.rsn").convert()      # bytes of a type-1 MIDI file, 960 PPQ
```

## What is played

Pitches with key signatures and bar accidentals, octave-numbered notes (a note without a number is error RSN-E308), microtones (pitch bend), the full rhythm model (groups, weights, holds, `!`, `*`, absolute values, tuplets, ties), chords and voices, parts and staves (one track and channel per part, drums on channel 10), dynamics and hairpins (velocity and CC11 expression), articulations and slurs (note length and accent), sustain and soft pedal, ottava, transposition, key, time and tempo changes, fermata holds and rit./accel. tempo curves, pickup bars, free time, swing, polymeter, repeats, voltas, D.C., D.S., coda and fine, motifs, includes, tablature and percussion kits.

Read and checked but not played by default: lyrics (syllables are counted against the notes), chord symbols and figured bass (each symbol is checked), ornaments and grace notes. A tab staff with `of=` follows its standard staff, so only the standard staff sounds.

### Chord realization (`--realize-chords`)

Off by default (output is then unchanged). With `--realize-chords` (or `Converter(..., realize_chords=True)`), each part that has `ch:` lines gains a realized part `<part>-chords` named `Chords` (same program, one treble staff). Every chord-symbol segment becomes one strummed chord: segment lengths use the `ch:` share rules (weights, `:dur`, `!`/`*`, `_` holds, groups; the W203/W306 warnings are unchanged and unknown symbols are rests), bars without a `ch:` line are rests, and parts without `ch:` lines get no Chords part. Voicing is a pure function of the symbol: root pitch is the lowest MIDI note >= 43 with the root pitch class, chord tones are placed smallest-first above it (extensions such as `add9`/`add11` at their compound degree offset, e.g. `add9` = root+14), tones above 71 are dropped, and a `/bass` suffix is parsed but ignored (root position). Notes are staggered 30 ms per string low to high with velocity dropping 4 points per string over the source part's current dynamic, gated normally, with no ties across segments; realized notes take no lyric slots. The exact quality/alteration table is documented in the comment above `chord_pitches` in `rsn2midi.py`.

## Performance choices

| Item | Choice |
| --- | --- |
| Default velocity | 80 (`mf`); `p` = 48, `f` = 96, `ff` = 108 |
| Dynamics scope | The whole part, so a piano `\p` covers both hands |
| Hairpin without a target dynamic | ±20 velocity |
| Note length | 90% of written; staccato 50%, staccatissimo 25%, tenuto 100%, slurred 100% plus a 5% legato overlap |
| Numeric velocity | `\velN`, clamped to 1-127, replaces the dynamic level for that note |
| Fermata | Tempo dip over the item's share: x1.5, `\fermata.long` x2; ticks unchanged |
| Accent, marcato | +15, +25 velocity |

These are constants at the top of `rsn2midi.py`.

## Errors

Errors use the spec format and codes ([tab 11](spec/11-validation.md)), and stop the conversion with exit status 1. A file that cannot be read or written gives exit status 2.

```
song.rsn:4:2 error RSN-E101: bar overflows by 1/4 (absolute values total 5/4, bar is 1)
```

Rules worth knowing:

- **Ties (`E105`):** a tie needs a matching note in at least one pass through the piece. A tie into the first ending is valid even when the second ending has no such note.
- **Slurs (`E305`) and hairpins (`E306`):** these are checked in written order. The error points at the place where the open one starts.
- **Tab techniques (`E307`):** `h`, `p` and `/` need a later note on the same string in the same voice, in at least one pass.

Warnings are printed too, but the file is still converted:

| Code | Reported when |
| --- | --- |
| `W201` | A lyric bar does not match the notes of its voice (an empty lyric bar is accepted) |
| `W202` | The bar number at the start of a line is wrong |
| `W203` | A chord symbol or figure is not in the grammar |
| `W204` | A lyric, chord or figure line has no music line or staff |
| `W301` | A field is set in the frontmatter and in a directive; the frontmatter wins |
| `W302` | The same accidental is written twice in one bar without `?`; one that only repeats the key signature is not reported |
| `W304` | A substitute is used: unknown instrument, microtone beyond ±200 cents, late `pickup`, more than 15 pitched parts |
| `W305` | An inline `\time` on one staff leaves parallel staves with different meters in the same bar (positioned at the `\time`) |
| `W306` | A `ch:`/`fb:` bar whose items all carry explicit durations/weights that do not sum to the bar meter; a bar with any plain item, an empty bar, or a held bar is not checked |

`W303` is reserved and unused and is never reported (see the spec, tab 11). A `\time` written on only one staff is reported as `W305` when it leaves parallel staves with different meters in the same bar; repeating the same inline `\time` on every staff, or a single-staff file, is not reported. See the cheat sheet, "Meter and key changes with several staves". Chord and figure rhythm: if every item in a `ch:`/`fb:` bar carries an explicit duration (`:n`) or weight (`@w`, `!n`), the converter warns (`W306`) when they do not sum to the bar meter (quarter-note beats); if no durations are present, no rhythm is expected and nothing is checked.

## Limits

Input beyond these limits is an error, so a damaged file cannot use up time or memory. They are constants at the top of `rsn2midi.py`.

| Limit | Value |
| --- | --- |
| Nested groups | 100 levels |
| Items made by `!` and `*` | 10,000 in one bar (a 4/4 bar has 3,840 MIDI ticks), 100,000 in the file |
| One `R*n` | 10,000 bars |
| Written bars, bars played | 100,000 and 200,000 |
| Notes played | 500,000 |
| Motifs | 32 nested levels, 1,000,000 characters added to the file |

## Tests

```
pip install mido
python test_rsn2midi.py
```

`test_rsn2midi.py` checks the output with an independent MIDI reader. It covers rhythm, pitch, score layout, form, motifs, includes, error and warning codes, limits, the command line, the five example files and every example in the cheat sheet.
