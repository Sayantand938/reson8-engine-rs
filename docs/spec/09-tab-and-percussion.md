# 09 · Tablature and percussion

**Scope:** tab staves, `string.fret` notes and techniques, percussion staves and kits. **Needs:** 04, 05.

## Tablature staves

A tab staff uses `clef=tab` and a tuning, lowest string first:

```
staff gtr.tab clef=tab tuning=e2,a2,d3,g3,b3,e4 capo=0
```

The number of strings comes from the tuning. Common tunings MAY be named: `tuning=guitar`, `tuning=bass4`, `tuning=dropd`.

## Tab notes

In a tab line a note is `string.fret`, with string 1 the highest: `6.3` is the third fret of the low E string. `x` as the fret is a dead note: `6.x`. Chords use brackets: `[6.3,5.2,1.3]`. All rhythm (04) and expression (06) rules apply.

## Techniques

A connecting technique is a single letter or symbol right after the fret. It links the note to the next note on the same string.

| Technique | Syntax | Notes |
| --- | --- | --- |
| Hammer-on | `3.5h 3.7` |  |
| Pull-off | `3.7p 3.5` |  |
| Slide | `3.5/ 3.7`, `3.7/ 3.5` | Direction comes from the two frets |
| Bend | `2.8\bend1`, `2.8\bend1/2`, `2.8\bend0.5`, `2.8\bend-1` | Amount in whole tones; fractions, decimals and negatives are allowed |
| Pre-bend, release | `2.8\prebend1`, `\release` | The note starts already bent; `\release` ramps the bend back to zero (below) |
| Vibrato | `\vib` | Pitch-bend vibrato (below) |
| Scoop, fall | `2.8\scoop`, `2.8\fall` | Rise into the note from below; drop at the end of the note |
| Palm mute, let ring | `\pm`, `\ring` | `\ring` sounds the note to the end of its share (full gate, 14) |
| Harmonic | `\harm`, `\harm2`, `\harm3`, `\harm4` | The sounded pitch is the named partial; bare `\harm` is partial 2 (the octave) |
| Tap | `1.12\tap` | Accented legato attack |
Playback of tab techniques (MIDI):

- `\bendN` ramps the bend from 0 to its amount over the first half of the note and holds it; the bend resets at the note's end. Amounts beyond +-2 semitones are clamped (`RSN-W304`, see 14).
- `\prebendN` attacks with the bend already applied and holds it. `\release` written on the same note ramps it back to zero over the last quarter; written on (or before) the next note on the same string, it starts that note at the held bend and ramps to zero over its first half. A `\release` with no held pre-bend does nothing.
- `\scoop` starts 2 semitones flat and rises to pitch over the first quarter; `\fall` holds pitch, then falls 2 semitones over the last quarter. `\vib` is a +-50-cent pitch-bend vibrato with a period of 240 ticks (a sixteenth at 960 PPQ), starting after the shorter of a quarter of the note and an eighth.
- Hammer-on and pull-off do not re-attack the target note: there is no new note-on, and the pitch shifts by pitch bend at the target instead, so chains (`3.5h 3.7p 3.5/ 3.7`) bend at each step. The slide `/` is a pitch-bend ramp from the note to the next note on the same string over the note's share.
- A bend written on a chord plays one shared envelope for the chord (pitch bend is channel-wide, see 14).

## Pairing tab with standard notation

`staff gtr.tab clef=tab of=gtr.std` makes the tab follow the standard staff `gtr.std`. The tab is generated from it, choosing the lowest playable position, and a `gtr.tab:` line holds only overrides. In an override line, `s@n` leaves the generated tab unchanged for that time.

## Percussion staves

A percussion staff uses `clef=perc` and a kit. On a percussion staff, kit names replace pitches; note letters are not recognised. Everything else works the same.

```
staff dr clef=perc kit=gm
dr: | [hh*2!4, bd sn bd sn] |
```

This bar is eight hi-hat eighths over a kick and snare backbeat: `hh*2` is two hits in one share, and `!4` repeats it four times.

| Name | Instrument | Name | Instrument |
| --- | --- | --- | --- |
| `bd` | Bass drum | `cr` | Crash cymbal |
| `sn` | Snare | `rd` | Ride cymbal |
| `ss` | Side stick | `rb` | Ride bell |
| `hh` | Closed hi-hat | `ht`, `mt`, `lt` | High, mid, low tom |
| `hho` | Open hi-hat | `ft` | Floor tom |
| `hhp` | Pedal hi-hat | `cb`, `cl`, `tb` | Cowbell, clap, tambourine |

- Each name maps to its General MIDI drum note and a standard staff position.
- `\ghost`, `\pm`, `\velN` and `>` work on drum notes. Rudiments (all stealing from the front of the note's share, main hit delayed, end unchanged): `\flam` one grace hit at 70% velocity stealing 1/32 (at most a quarter of the share); `\drag` two grace hits at 60% and 80% stealing 1/16 together (at most a quarter); `\roll` seven accelerating hits with a crescendo; `\buzz` constant 32nd repeats (a press roll). See 14.
- Custom kits: `kit tk=c5 ag=d5` adds names on a perc staff, each with the staff position and MIDI note of that pitch. Names are 1 to 4 lowercase letters and MUST NOT be `r`, `s` or `R`.
