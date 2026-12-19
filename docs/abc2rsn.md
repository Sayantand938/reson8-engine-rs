# abc2rsn

Converts ABC notation (version 2.1) to RSN 1.0. Pure Python 3.8+, no dependencies.

```
python abc2rsn.py tune.abc                  # writes tune.rsn
python abc2rsn.py tunes.abc                 # several tunes: tunes-1.rsn, tunes-2.rsn ... (by X: number)
python abc2rsn.py tunes.abc --tune 3        # only X:3
python abc2rsn.py tune.abc --midi           # also tune.mid, through rsn2midi
python abc2rsn.py tune.abc --stdout         # print the RSN
```

As a library:

```python
from abc2rsn import convert_abc
for tune in convert_abc(open("tunes.abc").read()):
    print(tune.number, tune.title, tune.warnings)
    open(f"{tune.number}.rsn", "w").write(tune.rsn)
```

## Example

```
X:1
T:Pickup Jig
M:6/8
L:1/8
K:D
A|:d2f a2f|g>fe f2d|e^ce g2e|fdB A2A|
d2f a2f|bag f2d|e2c d3-|d3 d2:|
```

becomes

```
key D  time 6/8
pickup 1/8

| a4 |: d5@2 f5 a5@2 f5 | g5@3 f5 e5@2 f5@4 d5@2 | e5 c#5 e5 g5@2 e5 | f5 d5 b4 a4@2 a4 |

| d5@2 f5 a5@2 f5 | b5 a5 g5 f5@2 d5 | e5@2 c5 d5@3~ | d5:4. d5:4 :|
```

## What is converted

| ABC | RSN |
| --- | --- |
| `T: C: O: S: N: Z: R: X:` | Frontmatter (`title`, `subtitle`, `composer`, `source`, `notes`, `x-abc`) |
| `K:` with modes, `exp` and extra accidentals | `key G`, `key Em`, `key D dorian`, `key [f# bb]` |
| `M: L: Q:` | `time`, rhythm, `tempo` (with beat and text) |
| Notes, `^ _ = ^^ __`, `' ,` | Notes with accidentals and octave numbers: `C` is `c4`, `c` is `c5`, `c'` is `c6`, `C,` is `c3` |
| Lengths, `>` `<`, `(3`, `(p:q:r` | Weights per bar, groups for tuplets |
| Chords `[CEG]`, ties `-`, slurs `( )` | `[c4,e4,g4]`, `~`, `( )` |
| `z x Z4 X` | `r`, `s`, `R` bars |
| `{g}` `{/g}` | `\grace[g5]`, `\acc[g5]` |
| `!p! !<(! . ~ T H M P u v S O !D.C.!` and others | Dynamics, hairpins, articulations, ornaments, navigation |
| `"G7"`, `"^text"` | `ch:` lines, `^"text"` |
| `|: :| :: [1 |2 :|2 || |]` | RSN bar lines and voltas |
| `[K:] [M:] [L:] [Q:]`, field lines mid-tune | `\key`, `\time`, `\tempo` |
| `V:` voices, `name=`, `clef=`, `%%MIDI program` | Parts and staves with `instrument=` |
| `w:` lyrics, several verses | `ly:`, `ly2:` lines; a syllable on a tied note gets `+` |
| `&` voice overlay | A second voice line on the same staff (`.v2:`), padded with a spacer |
| `U:W=!fermata!` | The letter is read as that decoration |
| `m:` macros, static and transposing (`m: ~n2 = (3o/n/m/ n`) | Expanded before conversion |
| `^/C` `_1/4E` `^3/4C` | Cents: `c4<+50>`, `e4<-25>`, `c4<+75>`, repeated on every note they last to in the bar |

## How rhythm is written

Each bar is written with RSN weights. The unit (one share) is the most common note length in the bar for which every other length is a whole multiple. Notes of that length need no suffix, so `c2A2 A2BA` becomes `c5@2 a4@2 a4@2 b4 a4`.

Bars that do not match the meter keep their exact timing:

- An opening bar shorter than the meter becomes `pickup`.
- A short final bar after a pickup is written with exact note values (`d5:4. d5:4`), as RSN allows.
- Any other short or long bar gets `\time` for that bar and `\time` back afterwards.
- `M:none` writes each bar's length with `\len`.

## Differences and limits

- ABC gives a lyric syllable to a tied-into note; RSN skips tied-into notes. A hold (`_`) on such a note needs nothing in RSN. A real syllable there is written with RSN's `+` marker (`la +la`), so no words are lost.
- An overlay shares the bar's accidentals with the main voice, as voices on one printed staff do.
- RSN cannot put a repeat start and a volta on one bar line (`|:[1`). Those endings are written as plain bars, with a warning.
- Not converted, with a warning: multi-bar overlays (`(&...&)`, read as one-bar overlays) and part order (`P:`).
- Percussion clefs are converted as pitched notes.

All warnings name the file and line.

## Verification

Each test in `test_abc2rsn.py` converts ABC to RSN, compiles the RSN with `rsn2midi`, and reads the MIDI back with mido. When music21 is installed, the tests also compare every note's pitch and onset with music21's own reading of the same ABC.

Where music21 differs, the differences come from music21's own gaps: it ignores inline `[K:]`, `exp` keys, invisible rests `x` and multi-bar rests `Z`. It also drops a note marked `H.` (fermata plus staccato), plays interleaved voices one after another, and does not read overlays, `U:`, macros or microtones. The comparison leaves out the tunes that use those; the unit tests check them against hand-worked values instead.

A further 20,000 randomly corrupted ABC files produced no crashes and no invalid RSN.
