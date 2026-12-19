# 14 · Conversion, conformance and extension

**Scope:** mapping to MusicXML, MIDI and ABC, conformance levels, vendor extensions, versioning. **Needs:** nothing.

## Mapping to other formats

Every RSN 1.0 feature has a MusicXML 4.0 equivalent, so RSN to MusicXML and back MUST be lossless for those features. MIDI and ABC conversions keep what those formats can hold.

| RSN | MusicXML 4.0 | MIDI | ABC |
| --- | --- | --- | --- |
| `title`, `composer` | `<work-title>`, `<creator type="composer">` | Track name, text meta | `T:`, `C:` |
| `key`, `time`, `tempo` | `<key>`, `<time>`, `<sound tempo>` | Key, time, tempo meta events | `K:`, `M:`, `Q:` |
| Bar | `<measure>` | Bar positions from time signature | `\|` |
| Share or `:dur` | `<duration>`, `<type>`, `<dot>`, `<time-modification>` | Note on/off at 960 PPQ | Note length |
| `~` tie | `<tie>`, `<tied>` | One sustained note | `-` |
| `[c4,e4,g4]` | `<chord/>` | Simultaneous notes | `[ceg]` |
| Staff, `.v2` voice | `<staff>`, `<voice>` | Channel or track | `V:` |
| `part` | `<score-part>` | Track and program change | `V:` with `name=` |
| Dynamics, hairpins | `<dynamics>`, `<wedge>` | Velocity plus CC 11 expression | `!p!`, `!<(!` |
| Articulations | `<articulations>` | Length and velocity | `.`, `!>!` |
| `( )` slur | `<slur>` | Legato overlap (+5%) | `( )` |
| `\rit:60`, `\accel`, `\atempo`; `\fermata.long` | `<direction>`, fermata | Stepped tempo events; fermata = tempo dip over the item's share | None |
| Repeats, voltas | `<repeat>`, `<ending>` | Expanded in time | `\|:`, `:\|`, `[1` |
| D.C., D.S., coda | `<sound dacapo>`, `<segno>`, `<coda>` | Expanded in time | `!D.C.!`, `!segno!` |
| Lyrics | `<lyric>`, `<syllabic>` | Lyric meta events | `w:` |
| Chord symbols | `<harmony>` | Optional backing track | `"C"` |
| Figured bass | `<figured-bass>` | None | None |
| Tab `string.fret` | `<string>`, `<fret>` | Pitch from tuning | None |
| Percussion names | `<unpitched>`, `<instrument>` | Channel 10 notes | `%%MIDI drum` (partial) |
| Microtones | `<alter>` with decimals | Pitch bend | None |
| Ornaments, glissando | `<trill>`, `<turn>` | Subdivided notes in the note's share (06) | `!trill!` |
| Tab bends, slides, vibrato | `<bend>` | Pitch bend, +-2 semitones (09) | None |
| Harmonic partials | `<harmonics>` | Sounded pitch at the partial (06, 09) | None |
| Motifs, includes | Expanded | Expanded | Expanded |

## Timing gestures in MIDI

Timing gestures are attachments; a bare event form does nothing. All of this is exact and deterministic: no randomness anywhere.

- **Grace notes** (`\grace`, `\acc`, `\app`): sound in the front of the main note's share, stealing 1/4, 1/8 or 1/2 of that share in total (capped at 3/4 for several graces). The main note starts after the steal and ends unchanged. Grace notes take no lyric slot.
- **Arpeggio and strum stagger:** successive notes start 30 ms apart, an absolute time independent of tempo (converted through the current tempo), capped so the last note starts no later than halfway through the share; every note still ends at the share end. `\arpeggio` / `\arpeggio.up` / `\strum` / `\strum.down` go low to high, `\arpeggio.down` / `\strum.up` high to low. A strum also drops velocity by 4 points per successive string, so the first-heard string is loudest; an arpeggio keeps one velocity.
- **Tremolo:** `\trem:N` repeats the note or chord at denominator N across its share, each repeat gated normally; only the last repeat carries a tie. `\trem2:N` on a note or chord alternates it with the following note or chord across both shares combined; the following item then does not sound separately. Repeats after the first take no lyric slot.
- **Rasgueado:** `\rasgueado:N` (default 3, 1 to 16) repeats a down-strum of the chord N times within the share, 30 ms per string in each repeat; velocity drops 4 points per string and 8% per repeat.
- **Drum rudiments and repeats:** `\flam` is one grace hit at 70% velocity stealing 1/32 (at most a quarter of the share); `\drag` is two hits at 60% and 80% stealing 1/16 together (at most a quarter). `\roll` is seven accelerating hits weighted 4, 4, 2, 2, 1, 1, 1 with velocity rising from 70% to 115%. `\buzz` is constant 32nd repeats (at least two), velocity unchanged. Only the final hit carries a tie.
- **Let ring:** `\ring` uses gate 1.0: the note sounds to the end of its share, with no gap before the next note.

Pitch bend in MIDI playback is stated once per bending track with the RPN sequence CC 101 = 0, CC 100 = 1, CC 6 = 2 (a +-2-semitone range) and is reset at each note's end. Pitch bend is channel-wide: a part has one channel, so bends, glissandi, slides and vibrato on overlapping notes of one part share a single bend at a time, and a bend on a chord is played as one envelope. Bends are clamped to +-2 semitones (`RSN-W304`).

**Chord realization (optional, off by default):** a MIDI converter MAY offer `--realize-chords`. For each part with `ch:` lines it adds a part `<part>-chords` named `Chords` (same program, one treble staff) in which every chord-symbol segment (split by the tab-04 share rules, with W203/W306 unchanged) is one strummed chord: root pitch is the lowest MIDI note >= 43 with the root pitch class, tones are placed smallest-first above it with `add9`/`add11`-class extensions at their compound degree offsets, tones above 71 are dropped, `/bass` is parsed but ignored (root position), notes stagger 30 ms low to high with velocity dropping 4 points per string over the source part's dynamic, gated normally, never tied across segments, and taking no lyric slots. Bars without a `ch:` line are rests; parts without `ch:` lines get no Chords part. An optional `midi.gchord` pattern in the RSN header — frontmatter field `midi.gchord: bzzczz` (sets the initial pattern) or directive line `midi.gchord bzzczz` below the `---` (may change the pattern mid-song at a barline; a later directive overrides an earlier setting) — is used only with `--realize-chords`. It has one character per eighth note: `b` = bass + chord, `c` = chord without the bass pitch, `f` = bass only, `z` = rest. The pattern restarts at each barline, is cut off in a bar shorter than the pattern, and cycles within a longer bar; the chord at a step is the chord-symbol segment covering that eighth. Each stroke staggers 30 ms low to high with velocity dropping 4 points per string, and rings until the next stroke or the end of its chord segment. The value `none` clears the pattern (restoring the default below); an empty pattern or one containing characters other than `b`/`c`/`f`/`z` is error `RSN-E303`. Without `midi.gchord`, realization is unchanged (one strum per chord segment); for 6/8, `bzzczz` is a suitable pattern. Realization is a pure function of the symbol, register and any `midi.gchord` pattern. Apart from `midi.gchord`, it is a converter flag only: the RSN syntax is unchanged.

## Import rules

- **From MusicXML:** write a bar with weights when every value in it is a whole multiple of the smallest; otherwise use absolute values.
- **From MIDI:** quantize first and record the grid in a `notes` directive, for example `notes "Quantized to 1/16"`.
- **Motifs** are not recovered on import; tools MAY detect repeated bars and offer them.

## Conformance levels

| Level | Must support | Typical tools |
| --- | --- | --- |
| Core | 02, 03, 04, bar lines, repeats and voltas from 07 | Practice apps, simple players, tune archives |
| Standard | Core, plus 05, 06, the rest of 07, 08, 10 | Notation editors, publishers’ converters |
| Full | Standard, plus 09, microtones, ottava, pedal, custom keys, feel | Engraving and DAW integration |

- A tool MUST state its level.
- A tool that meets an element above its level MUST keep it unchanged when re-saving and SHOULD warn (`RSN-W303`).

## Extensions

- Vendor commands start with `\x-` and a vendor name: `\x-acme.reverb 30`. Tools that do not know one MUST keep it and ignore it.
- Vendor directives and options use the same prefix: `x-acme.layout compact`, `staff pno.rh x-acme.color=blue`.
- Vendor frontmatter fields use `x-<vendor>` (see 02).

## Versioning

- Minor versions (1.1, 1.2) only add features; a 1.0 file stays valid and means the same.
- A major version may change meaning. Tools MUST refuse a major version they do not know (`RSN-E405`) and SHOULD read a newer minor version, warning on unknown tokens.

## Adoption path

A specification alone does not make a standard. In order, RSN needs:

1. An open-source reference parser and validator that emits the codes in 11.
2. A conformance test suite: RSN files with their expected MusicXML and expected errors.
3. Two-way MusicXML and MIDI converters.
4. Editor support: syntax highlighting, live preview, automatic bar alignment.
5. An open change process, such as a public repository with numbered proposals.
