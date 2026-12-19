# 08 · Lyrics, chord symbols and figured bass

**Scope:** `ly:`, `ch:` and `fb:` lines and how they align with notes. **Needs:** 04, 05.

## Shared rules

Lyric, chord-symbol and figured-bass lines sit in a system under or over their staff and align bar for bar with it. Their tokens have their own meaning: a letter here is never a note. They MAY use plain bar lines even where the music has repeats.

## Lyrics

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

## Chord symbols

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

## Figured bass

An `fb:` line under a bass staff uses the same rhythm rules as chord symbols. Figures stack with `/`, top figure first; an accidental follows its number, and a lone accidental applies to the third.

```
bass:    | c3 g2 a2 e2 |
bass.fb: | 5/3 6 6/4 # |
```

`_` continues the previous figure with an extender line. Unknown figures are kept as text and warned (`RSN-W203`).

## Chord and figure rhythm (W306)

If every item in a `ch:` or `fb:` bar carries an explicit duration or weight (`:n`, `@w`, or an `!n` repeat; `*n` squeezes into one share), the lengths are added in quarter-note beats (`:4` is one beat, `@2` is two beats, a leading `_` extends the previous bar and is not counted, and empty or held bars are not checked). If the sum differs from the bar's meter for the staff the line belongs to, the converter warns (`RSN-W306`). It is a warning, not an error, because chord and figure lines are annotations checked like lyrics (`RSN-W201`): a wrong annotation rhythm must not block the sounding music. If any item in the bar has no explicit duration or weight, no absolute rhythm is expected for that bar and nothing is summed or checked.
