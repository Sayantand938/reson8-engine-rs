# 04 · Rhythm

**Scope:** the bar-as-cycle model, weights, holds, repeats, absolute values, ties, tuplets, bar checking, swing. **Needs:** 03 for note tokens.

## Bars as cycles

Every bar is one cycle whose length is the time signature. Its items split that length by weight, so rhythm is written by division. A converter turns each share into notated values afterwards.

## The six rules

1. **Even split.** Items share the bar equally. `| c4 d4 e4 f4 |` in 4/4 is four quarters; in 6/8, `| c4 d4 |` is two dotted quarters.
2. **Groups.** `[ ... ]` is one item; its contents split that item’s share. `| c4 d4 [e4 f4] g4 |` makes e and f eighths. Groups nest.
3. **Weight.** `@w` gives an item w shares instead of 1. `w` is a whole number, a decimal or a fraction: `@2`, `@1.5`, `@3/2`. Decimals are read as exact fractions (`1.5` = 3/2).
4. **Hold.** `_` adds one share to the item before it: `c4 _ e4 f4` equals `c4@2 e4 f4`. A `_` that starts a bar extends the last item of the previous bar and ties it over.
5. **Repeat.** `c4!3` is three items (`c4 c4 c4`). `c4*3` is three notes squeezed into one item’s share. Both work on groups and chords.
6. **Absolute values.** `:1 :2 :4 :8 :16 :32 :64`, with dots (`:4.`, `:8..`), fix an item’s length. Absolute items take their time first; the remaining time is split among weighted items.

## Worked examples (4/4)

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

## Ties

`~` directly after a note, chord or group is a tie. It ties to the next note of the same pitch in the same voice, across bar lines too: `| c4 d4 e4 f4~ | f4 g4 a4 b4 |`.

- After a chord, every note of the chord is tied: `[c4,e4,g4]~`. To tie only some, mark them inside: `[c4~,e4,g4]`.
- After a group, only the group’s last item is tied: `[e4 f4]~` ties f.
- `~` is only ever a tie. A tie with no matching next note is an error (`RSN-E105`).

## Tuplets

When a share cannot be written with plain or dotted values, the converter writes a tuplet: three items in one beat become a triplet. To set the bracket’s label, prefix the group with its ratio: `3:2[c4 d4 e4]`, `5:4[c4 d4 e4 f4 g4]`. The ratio only labels the bracket; timing still comes from the share.

## From shares to notation

A converter MUST split each share into notated values that respect the beat structure of the time signature, tying across beat boundaries where convention requires. All arithmetic MUST use exact fractions. For MIDI, the recommended resolution is 960 ticks per quarter note.

## Bar checking

- A bar with at least one weighted item always fills exactly.
- Absolute values that exceed the bar are an error (`RSN-E101`). Absolute values that fall short with no weighted item to fill the rest are an error (`RSN-E102`).
- Exempt: `R`, `R*n`, the pickup bar, and the final bar when a pickup is set, which MAY be short by up to the pickup’s length.

## Free time

With `time none`, a bar has the length of its absolute values. A bar that uses weights in free time MUST state its length first with `\len 5/4` (`RSN-E106`).

## Swing and feel

`feel swing8` changes playback only; notation stays straight. Any denominator works (`swing4`, `swing8`, `swing16`, `swing32`), with an optional ratio such as `swing8 2:1`. `feel straight` turns it off. The inline event `\feel swing8` (or `\feel straight`) changes the feel from its own point in the bar onward, and the new feel stays in effect for later bars until changed again.
