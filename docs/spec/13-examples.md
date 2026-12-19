# 13 · Full examples

**Scope:** five complete, valid RSN files. **Needs:** nothing; useful as few-shot input.

Each example is a complete file that is valid under this revision, with no errors or warnings.

## 1. Melody with lyrics and chord symbols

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

## 2. Absolute values, dynamics and voltas

```
rsn 1.0
title "Ode to Joy"
composer "Ludwig van Beethoven"
key C  time 4/4  tempo 112

|: \mf e4 e4 f4 g4 | g4 f4 e4 d4 | c4 c4 d4 e4 |1 e4:4. d4:8 d4@2 :|2 d4:4. c4:8 c4@2 |]
```

The dotted rhythm uses absolute values; `d4@2` takes the remaining half of the bar. `:|2` ends the repeat and opens the second ending in one token.

## 3. Piano score: two staves, slurs and pedal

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

## 4. Band score: bass, chord symbols and drums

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

## 5. Guitar: standard staff with generated tab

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
