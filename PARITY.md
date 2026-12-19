# Parity report — rsn-rust vs Python oracle (`../rsn`)

Measured 2026-12-19. Method: run `rsn midi <example>.rsn -o out.mid` and
byte-compare (`cmp`) with the committed `.mid` next to each `.rsn`.
Cross-checks: the same comparison for (a) the 7 ABC fixtures in
`../rsn/tests/fixtures/abc` converted with Python `abc2rsn.py` first,
with Python `rsn2midi.py` as the reference output, and (b) synthetic
RSN snippets exercising rit./accel., grace+trill, mordent/turn,
tremolo/roll/flam, strum/arpeggio, bends/vibrato/scoop/fall, swing,
hairpins, motifs, D.S. al coda, fermata, in-bar voices, tuplets, and
tab hammer-ons — byte-compared against Python output, plus identical
error text/exit codes on invalid inputs.

**Result: 18/18 committed MIDI examples byte-identical (100%), and the
ABC port is byte-identical on every ABC corpus checked (100%): 11/11
examples (13 tunes), 7/7 fixtures, 13/13 reson8 originals. Stderr
warning text is identical to Python on all of those corpora.**

## Committed examples

| File | Result |
| --- | --- |
| `examples/1-twinkle.rsn` | PASS byte-identical |
| `examples/2-ode-to-joy.rsn` | PASS byte-identical |
| `examples/3-little-waltz.rsn` | PASS byte-identical |
| `examples/4-groove-in-c.rsn` | PASS byte-identical |
| `examples/5-riff-study.rsn` | PASS byte-identical |
| `examples/abc/basic.rsn` | PASS byte-identical |
| `examples/abc/irregular.rsn` | PASS byte-identical |
| `examples/abc/jig.rsn` | PASS byte-identical |
| `examples/abc/lyrics.rsn` | PASS byte-identical |
| `examples/abc/modes.rsn` | PASS byte-identical |
| `examples/abc/multi-7.rsn` | PASS byte-identical |
| `examples/abc/multi-8.rsn` | PASS byte-identical |
| `examples/abc/multi-9.rsn` | PASS byte-identical |
| `examples/abc/overlays.rsn` | PASS byte-identical |
| `examples/abc/repeats.rsn` | PASS byte-identical |
| `examples/abc/rests.rsn` | PASS byte-identical |
| `examples/abc/voices.rsn` | PASS byte-identical |
| `examples/abc/waltz.rsn` | PASS byte-identical |

## LilyPond (.ly) output

Method: run Python `rsn2ly.py <in>.rsn -o out.ly` and `rsn ly <in>.rsn -o out.ly`,
byte-compare the `.ly` files and stderr. Corpora: the 18 committed
`.rsn` examples above, plus the 13 reson8 originals (Python
`abc2rsn.py` -> both emitters).

**Result: .ly byte-identical 18/18 committed examples and 13/13 reson8
originals; stderr (incl. `tab/drums notation deferred: ...` warnings)
identical on all 31. Repeated runs are byte-identical (determinism
checked in `tests/ly_golden.rs`).**

## PDF and audio rendering

Method (manual verification, 2026-12-19): `rsn pdf` on twinkle + the 13
reson8 RSN files (Python `abc2rsn.py` output), asserting exit 0, PDF
exists and >10KB, page counts from `pdfinfo` where available.
**Result: 14/14 rendered, sizes 65KB–478KB, pages 1–7, no failures.**
`--png` passes through to `lilypond --png` (verified on twinkle).
Missing `lilypond` gives a clean error naming the install remedy
(exit 1). The golden harness (`tests/ly_golden.rs`, `tests/golden.rs`)
covers the twinkle render and the missing-lilypond/audio-flag errors.

Audio has no Python oracle. `rsn audio` renders MIDI to a temp file and
invokes `sfizz_render --sfz/--midi/--wav` (found at `/usr/bin/sfizz_render`)
or `fluidsynth -ni -F` (found at `/usr/bin/fluidsynth`), selected by
`--impl` or by the `--soundfont` extension. A soundfont is required
(none is bundled). Verified end-to-end on twinkle with a crafted minimal
`.sfz` (sine sample) and with the system `/usr/share/soundfonts/FluidR3_GM.sf2`:
both produced non-silent WAVs. Missing binary / missing `--soundfont`
error out (exit 1 / 2).

Per-stem rendering (`--stems-dir`, no Python oracle): stems are built by
filtering the converter IR (`build_stems`: `ByPart` = conductor + that part's
SMF track, `ByStaff` = notes filtered to one staff on the part's channel) —
not by splitting mix-SMF bytes, which cannot separate a part's staves.
Verified 2026-12-19 with the system FluidR3_GM.sf2 + fluidsynth, and with a
crafted sine `.sfz` + sfizz_render: twinkle -> 1 stem (`main`, 14 notes ==
mix, WAV byte-identical to the mix render); `examples/abc/voices.rsn` ->
`soprano`/`bass` stems (18 + 18 = 36 notes == mix, 3.4MB/3.1MB,
non-silent, mutually different); `3-little-waltz.rsn --by-staff` ->
`pno-rh`/`pno-lh` (20 + 32 = 52 notes == mix); `--soundfont-for bass=…`
changes only the bass stem. Errors: `--stems-dir` without `--soundfont`
exits 2 naming the flag; `--soundfont-for` with an unknown part exits 2
naming it and writes nothing. Repeat runs are byte-identical under both
renderers (determinism asserted in `tests/audio_stems.rs`).

## Extra differential checks (not committed goldens)

- ABC fixtures → Python `abc2rsn.py` → both converters: broken-rhythm,
  grace-notes, key-meter-change, lyrics, repeats-voltas-tie, tuplets
  PASS byte-identical; `multi-tune` errors in both (exit 2 at the
  abc2rsn step; rsn2midi also exit 2 in both implementations).
- 15 synthetic feature snippets: PASS byte-identical (rit, accel,
  grace+trill, mordent/turn/prall, trem:8/roll/flam, strum/arpeggio,
  bend/vib/scoop/fall, swing8, hairpin/CC11, motif+transpose,
  D.S. al coda, fermata, in-bar voices, tuplets/repeats, tab h/p).
- Invalid-input errors (unknown token, unlabelled line with parts,
  bad suffix order): identical `RSN-E…` text and positions in both.


## ABC port (`rsn abc`, port of `abc2rsn.py`)

Method: `tests/abc_golden.rs` runs `rsn abc` and byte-compares against
(a) the committed `examples/abc/*.rsn`, (b) the 7 fixtures converted with
the Python oracle at test time, and (c) the 13 reson8 originals in
`../reson8/songs/*/abc/*.abc` converted with the Python oracle at test
time. Stderr is compared byte-for-byte and note counts are compared via
`rsn midi --check` on both outputs.

| Corpus | Result |
| --- | --- |
| `examples/abc/*.abc` → committed `.rsn` | 11/11 files, 13/13 tunes byte-identical |
| `tests/fixtures/abc/*.abc` → Python oracle | 7/7 files byte-identical (multi-tune emits 2 files) |
| reson8 originals → Python oracle | 13/13 files byte-identical |
| Warnings (stderr) on the above | identical text and order |

Per-feature status (all done, byte-identical where exercised):

| Feature | Status |
| --- | --- |
| Headers (X/T/C/O/S/N/Z/R/H/W, file header, %%MIDI program) | done |
| Voices (V:, inline fields, clefs, programs, overlays `&`) | done |
| Repeats/voltas (counts, `::`, incomplete groups, start/end clash) | done |
| Grace notes (`{}` and `{/}` acciaccatura) | done |
| Lyrics (`w:` syllables, holds/skips/bar entries, tied-into notes) | done |
| Chord symbols (`"..."`, annotations `^_` etc.) | done |
| Tuplets (`(p:q:r`, defaults by meter) | done |
| Key/meter/tempo changes (mid-tune, inline, `exp` keys, HP pipes) | done |
| Multi-tune files (`--tune`, output naming/dedup) | done |
| Decorations/jumps (`!...!`, `+...+`, U:, m: macros, D.C./D.S./fine/coda) | done |
| Microtones (`^n/d`, `_n/d`, cents limits/warnings) | done |
| Broken rhythm, ties/slur/hairpin cleanup, pickup & free meter | done |

Additional synthetic differential checks (byte + stderr identical):
microtones with user decorations and chord symbols, segno/D.S. al coda/
fine jumps, bogus decorations with dangling slurs/hairpins, static and
transposing macros, `none`/`exp` keys, multi-bar rests, incomplete
voltas, overlays, and accidental/tie carry across bars.

Known ABC deviations: none observed. Python `%g` float formatting is
reimplemented for tempo/weight values (`py_g` in `src/abc.rs`); all
values exercised by the corpora match.

## Known deviations (not exercised by the examples)

1. `BarParser::expand` counts `!`/`*` repeats but does not raise the
   Python `E303` when one bar exceeds `MAX_BAR_ITEMS` (10 000) items;
   the whole-file `MAX_REPEATED` check in `render` is enforced.
2. The harmonic (`\harmN`) range check for non-spelled (tab) notes in
   `make_atoms` is not enforced; spelled pitches are range-checked in
   `settle` exactly as in Python.
3. Chord-symbol/figure validation (`bad_symbols`) uses a hand-rolled
   approximation of the Python regexes; it only affects W203 warnings,
   never MIDI bytes.
4. Motif-reference tail validation is a simplified scan.

## Not yet ported

`pdf` and `audio` subcommands are implemented (see LilyPond/PDF/Audio below)
with `not yet ported`. See README roadmap. The `abc` subcommand is
implemented (see the ABC section above).