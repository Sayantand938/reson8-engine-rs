# 03 · Pitch

**Scope:** note tokens, accidentals, key and bar accidental rules, octaves, microtones, rests. **Needs:** 02 for `key`.

## Anatomy of a note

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

## Letters and accidentals

- Letters: `c d e f g a b`.
- Accidentals: `#` sharp, `b` flat, `##` double sharp, `bb` double flat, `n` natural.
- A `?` after the accidental makes it cautionary, printed in parentheses: `f#?4`, `bn?4`.
- Spelling is kept exactly: `f#4` and `gb4` sound the same but stay different notes on the page.
- After a letter, `b` is always a flat. So `bb4` is B flat and `bbb4` is B double flat.

## Key signature and bar accidentals

RSN reads like the printed page:

1. A plain letter takes the key signature. In `key D`, `f4` sounds as F sharp.
2. An explicit accidental applies to that letter, in that octave and on that staff, until the bar ends.
3. `n` cancels it, or cancels the key signature for that letter.
4. An accidental on a tied note carries across the bar line only for the tied-into note.
5. Voices on one staff share these accidentals in time order: an accidental or a `\key` changes the notes that sound after it, whichever voice they are in. Notes at the same moment are read in voice order.

Players MUST apply these rules. Converters MUST write explicit accidentals where the target format needs them.

## Octaves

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

## Microtones

Cents in angle brackets follow the octave: `c4<+50>` is a quarter tone sharp, `e4<-14>` is 14 cents flat. Cents are added to the spelled pitch. Engraving uses the nearest quarter-tone or arrow symbol; playback uses the exact value, by pitch bend after an RPN statement of a +-2-semitone bend range (14). Cents beyond +-200 are clamped to the range (`RSN-W304`). Pitch bend is channel-wide, so overlapping notes on one part share a single bend at a time (14).

## Rests and spacers

| Token | Meaning |
| --- | --- |
| `r` | Rest |
| `R` | Whole-bar rest, centred in the bar |
| `R*8` | Eight bars of rest, counting as 8 bars (see 05) |
| `s` | Spacer: takes time, prints nothing |

Rests take durations and weights like notes: `r@2`, `r:8`.
