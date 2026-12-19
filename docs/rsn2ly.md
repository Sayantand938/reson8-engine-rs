# rsn2ly / rsn2pdf — RSN to sheet music (LilyPond)

`rsn2ly.py` converts an RSN file to a LilyPond `.ly` file; `rsn2pdf.py`
renders that to PDF (and optionally PNG pages) with the LilyPond binary.
Both are pure Python 3.8+ with no dependencies; `rsn2pdf` additionally
needs `lilypond` on PATH.

```
python rsn2ly.py song.rsn                 # writes song.ly next to it
python rsn2ly.py song.rsn -o out.ly --paper a5
python rsn2pdf.py song.rsn                # writes song.pdf next to it
python rsn2pdf.py song.rsn -o out.pdf --png --paper letter
```

`--paper` accepts `a4` (default), `a5` and `letter`
(`\paper paper-width/height` in mm). `screen` is accepted for
compatibility and falls back to A4 with a warning, since a screen size
is not a print size. Title, composer, subtitle, lyricist (as poet),
arranger and copyright come from the frontmatter or `title`/`composer`/…
directives into the LilyPond `\header`.

## How it works

`rsn2ly` reuses the `rsn2midi` parser passes — `Converter.parse_structure`,
`prepare_structure` and `render` (validation only) — but emits from the
**written** representation: the per-bar `GBar.lines` text per staff/voice,
parsed with `BarParser`, instead of the MIDI-realised expansion.
Consequences:

- repeats and voltas are written as `\repeat volta n { … } \alternative { … }`;
- ornaments are LilyPond ornament scripts (`\trill`, `\mordent`, `\prall`,
  `\turn`, inverted turn glyph, `\fermata`, `\arpeggio`, `\glissando`),
  never subdivided notes;
- grace notes are `\grace` / `\acciaccatura` / `\appoggiatura` blocks;
- bars, voices (`.vN` lines and in-bar `[a, b]` layers), groups and motifs
  appear as written. Motifs are already text-substituted by the parser.

`rsn2midi` behaviour is unchanged: no parser code was modified.

### Decisions worth knowing

- **Grace × ornament.** A grace before an ornamented note keeps both: the
  grace in front of the note, the ornament as a script on it. In MIDI the
  grace steals time and the ornament subdivides the remainder; in notation
  neither consumes written time, so counts and bar totals stay exact.
- **Pitch spelling.** Notes are written with their *sounding* alteration
  made explicit (the RSN accidental if given, else the key-signature or
  tied alteration that sounds), in LilyPond `english` absolute notation:
  RSN `c4` (middle C) is `c'`, `c5` is `c''`, `c3` is `c`, `c2` is `c,`.
  LilyPond prints an accidental only when it differs from the key
  signature, and the sounding pitch is always right. Transposing
  instruments are written at pitch.
- **Durations and tuplets.** Each written share (weights and absolute
  values resolved exactly, as in `render_seq`) becomes plain/dotted values,
  tied if a share needs splitting. A group of equal shares that cannot be
  written plainly becomes a `\tuplet p/q` (the ratio prefix in RSN is
  discarded by the parser, so the ratio is inferred from the shares);
  anything else falls back to a scaled duration such as `c4*4/3`.
- **Chord symbols** go to a `\chordmode` ChordNames context per staff,
  following the same repeat plan as the notes. LilyPond chordmode quirks
  are handled by construction: a space separates quality and duration
  (`g:7 2`), dotted durations after a quality are written as tied plain
  values, flat extensions are emitted last (`c:7+11.9-`), and `addN`
  becomes a plain extension while `noN` is dropped.
- **Lyrics** are attached with `\lyricsto` to a named voice. RSN `_`
  (hold/melisma) becomes a LilyPond `_` extender, `*` (skip) an empty
  syllable, `-` a `--` hyphen, `+syllable` loses its `+`, and quoted
  syllables stay quoted. Grace notes are outside the lyric voice, so they
  consume no syllable. Lyrics are written once through the written bars:
  on a repeated pass LilyPond advances through the text, so second-ending
  verses should be supplied as a second `ly2:` verse only for the
  alternatives, not as a full duplicate stream.

## Supported

Pitches (all octaves and double accidentals), dotted/plain/tuplet/scaled
durations, ties (including across barlines and decomposition ties), chords,
rests and multi-bar rests, in-bar voices and `.vN` voice lines, groups,
motifs, slurs and phrasing slurs, dynamics, sudden accents and hairpins
(`\cresc`/`\dim` are drawn as hairpins), articulations
(staccato/staccatissimo/tenuto/portato/accent/marcato) as scripts,
ornaments and fermata (above), grace notes (above), arpeggio marks,
single-note tremolo (`\trem:N` becomes a LilyPond `:N` tremolo), glissando,
pedal marks (`\sustainOn`/`\sustainOff`), ottava lines, up/down-bow,
fingerings `\1`–`\5`, key/time/tempo changes (directives and inline),
initial key/time signatures per staff, rehearsal `mark` lines, segno/coda/
D.C./D.S./fine/coda texts, pickup bars (`\partial`), free-time bars
(absolute durations, no time signature printed), multi-staff parts
(two staves of a part become a `PianoStaff`, more a `StaffGroup`), lyrics
and chord symbols as above, and `\break`/`\pagebreak` hints.

Performance-only commands are **not** engraved as sound but neither are
they silent by accident: swing/`feel` and tempo curves (`rit.`/`accel.`)
and strum direction (`strum up/down`, `rasgueado`) become italic text
marks; rudiments (`flam`, `drag`, `roll`, `buzz`, two-note `trem2`) become
text marks; velocity and timing colour (`\velN`, `\ghost`, `\pm`, `\ring`,
`\chunk`, pick direction) is omitted. Strummed chords themselves are
written as ordinary chords.

## Deferred

- **Tab and drum staves.** Tab notation is not engraved. A tab staff that
  is an alternate notation (`of=…`) is omitted (the pitched staff already
  shows the music); any other tab or percussion staff is rendered as a
  pitched staff using the sounding pitches (tuning/capo/kit). Either way a
  warning is printed: `tab/drums notation deferred: …`.
- **Microtones and bends.** Cents alterations (`<+50>`) and `\bend`,
  `\prebend`, `\scoop`, `\fall`, `\vib` are not engraved; the plain pitch
  is written.
- **Figured bass** (`fb:` lines) is parsed and checked by the shared
  parser but not engraved.
- **Text marks** (`^"dolce"`) are discarded by the shared parser before
  either converter sees them, so they are not engraved.
- Per-chord-member articulations and notehead styles (`\x`, `\diamond`,
  `\slash`) have no single-note LilyPond equivalent and are omitted;
  member dynamics are applied to the whole chord.
- Nested repeats are flattened to sequential repeat segments.

## Errors

Invalid RSN fails with the same `RSN-E…` diagnostics as `rsn2midi`
(exit 1). `rsn2pdf` exits 2 with a clean message when `lilypond` is not
on PATH, and surfaces LilyPond's own log tail with exit 1 when LilyPond
fails. Conversion warnings (including the tab/drums deferral above) go to
stderr.

Tests: `test_rsn2ly.py` (snippet/golden checks per construct plus a
rendered-PDF integration test, skipped when LilyPond is absent).