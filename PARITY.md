# Parity report — reson8-engine-rs vs Python oracle (`../rsn`)

## Retirement note (2026-12-19)

The Python implementation formerly in `../rsn` has been retired and deleted after verification. Its full git history (including `RSN-1.0.zip` and the Python sources/tests) is preserved in the committed bundle `archive/rsn-python-legacy.bundle` (745K, `git bundle verify` passed; HEAD `fe95b69`). This Rust repo is now the home of RSN: spec docs were migrated to `docs/`, examples to `examples/`, ABC fixtures to `tests/fixtures/abc/`, and the cheat sheet to both `docs/RSN-cheatsheet-for-AI.md` and `RSN-cheatsheet-for-AI.md`. References below to the Python oracle and `../rsn` paths are historical; golden tests now read the committed local copies, and the live Python-oracle comparison tests (`abc_fixtures_match_python_oracle`, reson8 originals, `ly_*_byte_identical`) skip gracefully when the Python scripts/venv are absent (recoverable from the bundle). `cargo test --release` passes with no Python repo present.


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

Chord realization (`--realize-chords` on `rsn midi` and `rsn audio`, no Python
oracle; default off and byte-identical, so the 18/18 goldens above are
unchanged): each part with `.ch` lines gains a `<part>-chords` part (name
`Chords`, one treble staff) with one strummed root-position chord per `.ch`
segment (30 ms/string stagger, −4 velocity/string over the source dynamics;
voicing table in `src/chords.rs`). Verified 2026-12-19: twinkle gains 21 notes
(7 segments × triads); Amar (`amar-bhitoro-bahire.rsn`) gains 442 notes
(126 segments; 640 → 1082) with warnings unchanged, and
`rsn audio --realize-chords --stems-dir … --impl fluidsynth` with
FluidR3_GM.sf2 renders `vocal-chords.wav` (442 notes) alongside vocal/ins.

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

### Transcribe and pipeline

`rsn transcribe` / `rsn pipeline` have no Python oracle: they drive the
external SheetSage2 checkout (`run_transcribe.py`) and then reuse the
implemented abc/midi/pdf/audio internals. Verified with a stub
SheetSage2 (`tests/transcribe_pipeline.rs`, fake `run_transcribe.py`
writing a 2-bar ABC + minimal MIDI + `tokens.txt`; the test Python is
`/tmp/opencode/rsn-venv/bin/python` when present):

| Feature | Result |
| --- | --- |
| `rsn transcribe` installs `abc/<slug>.abc` + `transcribe/` artifacts, removes staging, prints slug/abc/artifact manifest | PASS (stub) |
| `rsn pipeline --skip-audio` produces rsn + mid; stages `[1/5]`–`[5/5]` printed; second run resumable (identical outputs kept) | PASS (stub) |
| Pipeline PDF stage renders via lilypond when present | PASS (stub, lilypond on PATH) |
| Missing SheetSage2 dir / Python → numbered error list, exit 1, naming `--sheetsage2`/`RSN_SHEETSAGE2` resp. `--python`/`RSN_PYTHON` | PASS |
| Differing existing abc → `already exists, refusing to overwrite original (use --force to replace)`, exit 1, original unchanged, staging kept | PASS |

Determinism is not asserted for the transcribe stage (model output);
the abc→rsn→midi stages downstream of it are the byte-identical ports
covered above.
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

All four former deviations are fixed (regression tests in
`tests/ported_rsn2midi.rs` / `tests/ported_abc2rsn.rs`):

1. `BarParser::expand` now raises `E303` ("repeats make more than 10000
   items in this bar") per bar for both `!` and `*`, at the item column —
   `test_regression_max_bar_items_e303`.
2. The harmonic (`\harmN`) range check for non-spelled (tab) notes is
   enforced in `make_atoms` (`E303` pitch outside the MIDI range) —
   `test_regression_tab_harm_range`.
3. Chord-symbol/figure validation (`bad_symbols`) is an exact hand
   matcher for the Python `CHORD`/`FIGURE` regexes (backtracking parts,
   validated parenthesised parts) — `test_regression_chord_figure_regexes`.
4. Motif-reference tail validation matches Python `MOTIF_REF` +
   `MOTIF_TAIL` exactly (optional transpose only with digits, tail on
   the next two chars, `found` token stops at whitespace/`|,]})`) —
   `test_malformed_reference`.

Remaining known difference: error/warning messages quote interpolated
strings with Rust `{:?}` (double quotes) where Python uses `!r` (single
quotes). Codes, positions and the rest of the message text are identical;
only the quoting style of embedded tokens differs.

### Bugs found by the ported test suites (all fixed)

- Tied accidentals did not carry across bar lines or into later volta
  endings (tied-map ends are now rebased to 0 per bar, as in Python, and
  the `carry` map is keyed by `before`, not by bar index).
- `load_source_text` evaluated `read_text(path)` eagerly, so
  `Converter::from_text` read the file anyway and failed for text input.
- YAML double-quoted scalars did not decode `\uXXXX` escapes and
  single-quoted scalars mishandled doubled `''` quotes.
- Frontmatter fields were accepted when indented (nested keys falsely
  raised `E406`); the UTF-8 error reported byte `0x00` instead of the
  offending byte.
- `\rsntrpush:<non-number>` was silently accepted instead of `E302`;
  exceeding `MAX_PLAYED_BARS` silently truncated the play order instead
  of raising `E203`.
- A bar-end mark after a multi-bar rest (`Z2!fine!|`) landed on the
  first rest bar instead of the last.
- `Converter` now exposes `stats_end_tick` mirroring Python `stats`.

## Ported test suites

`tests/ported_rsn2midi.rs` (134 Python tests + 3 regression tests),
`tests/ported_abc2rsn.rs` (76) and `tests/ported_rsn2ly.rs` (21) port the
Python unittest/pytest suites of the same names. Coverage map
(Python class -> Rust `#[test]` fns, same names unless noted):

| Python file / class | Rust file | Count |
| --- | --- | --- |
| test_rsn2midi.Rhythm | ported_rsn2midi | 8 |
| test_rsn2midi.Pitch | ported_rsn2midi | 8 |
| test_rsn2midi.Score | ported_rsn2midi | 6 |
| test_rsn2midi.Form | ported_rsn2midi | 9 |
| test_rsn2midi.Errors | ported_rsn2midi | 2 |
| test_rsn2midi.AccidentalOrder | ported_rsn2midi | 9 |
| test_rsn2midi.Motifs | ported_rsn2midi | 3 |
| test_rsn2midi.Validation | ported_rsn2midi | 17 |
| test_rsn2midi.Declarations | ported_rsn2midi | 6 |
| test_rsn2midi.Limits | ported_rsn2midi | 2 |
| test_rsn2midi.CommandLine | ported_rsn2midi | 1 |
| test_rsn2midi.SpecExamples | ported_rsn2midi | 1 |
| test_rsn2midi.CheatSheet | ported_rsn2midi | 3 |
| test_rsn2midi.TimingGestures | ported_rsn2midi | 15 |
| test_rsn2midi.TempoDynamicsArticulation | ported_rsn2midi | 16 |
| test_rsn2midi.PitchOrnamentBend | ported_rsn2midi | 28 |
| test_abc2rsn.Pitch | ported_abc2rsn | 9 |
| test_abc2rsn.Rhythm | ported_abc2rsn | 11 |
| test_abc2rsn.Structure | ported_abc2rsn | 14 |
| test_abc2rsn.FormerLimits | ported_abc2rsn | 8 |
| test_abc2rsn.Regressions | ported_abc2rsn | 22 |
| test_abc2rsn.Corpus | ported_abc2rsn | 2 |
| test_abc2rsn.Robustness | ported_abc2rsn | 3 |
| test_abc2rsn.FeatureFixtures | ported_abc2rsn | 7 |
| test_rsn2ly (module functions) | ported_rsn2ly | 21 |

Adaptations (same assertions, different harness): music21 cross-checks
use the committed expected note lists / `.mid` goldens instead of
music21; the randomised Robustness mutations use a local xorshift PRNG
instead of Python `random` (same properties asserted); the boba-tunnel
corpus test drives the Rust binary instead of the Python scripts and
skips when the reson8 corpus is absent; `test_generous_input_is_accepted`
runs on a 64 MiB-stack thread (debug-build recursion); two
FeatureFixtures tests carry a `_fixture` suffix where the name collided
with an earlier class (`test_lyrics_fixture`, `test_broken_rhythm_fixture`).
Skips mirror Python's: SpecExamples/CheatSheet/Corpus return early when
the oracle checkout is not next to this crate, and the PDF render test
returns early when `lilypond` is not installed.
## Not yet ported

`pdf` and `audio` subcommands are implemented (see LilyPond/PDF/Audio below)
with `not yet ported`. See README roadmap. The `abc` subcommand is
implemented (see the ABC section above).