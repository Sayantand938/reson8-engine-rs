# Reson8 Engine (Rust)

The binary remains named `rsn` (`target/release/rsn`); only the repository folder/project title changed.

A Rust implementation of RSN 1.0. It began as a port of the retired Python RSN tools; the Python implementation is now retired and archived as a git bundle kept outside this repo at `~/Backups/rsn-python-legacy.bundle` (HEAD `fe95b69`), and this Rust repo is the home of RSN — spec documents now in `docs/`, examples in `examples/`, fixtures in `tests/fixtures/`.
The port target is **byte-identical output**: for every committed
example `.rsn`, `rsn midi` produces a `.mid` byte-for-byte equal to the
committed file, and `rsn abc` produces RSN text byte-for-byte equal to
the retired Python ABC converter (all committed ABC examples, ABC fixtures and the
13 reson8 originals). See `PARITY.md` for the measured per-file status.

## What RSN is

RSN is a plain-text music notation written bar by bar, like sheet music by hand. Every note carries its octave number (`c4` is middle C), so each note means exactly what it says. This package has the specification, a reference compiler that turns `.rsn` files into MIDI, a converter from ABC notation, tests and examples.

```
rsn 1.0
title "Twinkle Twinkle Little Star"
key C  time 4/4  tempo 100

| c4 c4 g4 g4 | a4 a4 g4@2 | f4 f4 e4 e4 | d4 d4 c4@2 |]
```

Errors follow the spec's format, so editors and agents can read them:
`song.rsn:4:2 error RSN-E101: bar overflows by 1/4 (absolute values total 5/4, bar is 1)`.

The compiler plays pitch, rhythm, ties, chords, voices, parts, dynamics, articulations, slurs, pedal, tempo and key changes, repeats, voltas, D.C., D.S., coda, motifs, includes, tab and drums. It parses and checks lyrics, chord symbols, figured bass, ornaments and grace notes but does not play them (chord symbols are performed with `--realize-chords`). MusicXML output is not yet written.

### Sheet music (LilyPond)

`rsn ly` writes LilyPond sheet music from the written representation (repeats/voltas as written, ornaments and grace notes as notation marks, not MIDI-realised subdivisions); `rsn pdf` renders it with the `lilypond` binary (a clean error if LilyPond is absent). Tab and drum staves are deferred: they fall back to a pitched staff (or are omitted when they are an `of=` alternate notation) with a `tab/drums notation deferred` warning. Swing/feel and strum direction are performance-only and become text marks; velocity/timing colour is omitted. See `docs/rsn2ly.md` for emitted form and decisions, and `docs/usage-manual.md` for flags and exit codes.

## Reading the spec

Start with `docs/spec/01-overview-and-index.md`. Its index says which sections a task needs, so a person or an AI agent can load only those. Section numbers match file names: "see 04" means `docs/spec/04-rhythm.md`. For writing simple files, `15-quick-reference.md` alone is enough. The operator manual is `docs/usage-manual.md`; the thin per-subcommand guides are `docs/rsn2midi.md`, `docs/abc2rsn.md` and `docs/rsn2ly.md`.

| File | Covers |
| --- | --- |
| `01-overview-and-index.md` | Goals, conventions, index |
| `02-file-structure.md` | Version line, frontmatter, directives |
| `03-pitch.md` | Notes, accidentals, octaves, rests |
| `04-rhythm.md` | Bars as cycles, durations, ties, tuplets |
| `05-score-layout.md` | Chords, voices, parts, staves, systems |
| `06-expression.md` | Dynamics, articulations, slurs, ornaments |
| `07-structure.md` | Bar lines, repeats, D.C., D.S., coda |
| `08-lyrics-and-chords.md` | Lyrics, chord symbols, figured bass |
| `09-tab-and-percussion.md` | Guitar tab, drum kits |
| `10-reuse-and-advanced.md` | Motifs, includes, cues, divisi |
| `11-validation.md` | Error and warning codes |
| `12-grammar.md` | Formal EBNF grammar |
| `13-examples.md` | Five complete files |
| `14-conversion.md` | MusicXML, MIDI, ABC mapping; conformance |
| `15-quick-reference.md` | Every token on one page |
| `16-changelog.md` | Changes from the first draft |
| `17-ai-cheat-sheet.md` | The AI cheat sheet, as a spec section |

## Using RSN with an AI model

Give the model `docs/RSN-cheatsheet-for-AI.md` as context. It fits in one file, covers everything needed to write valid RSN, and ends with a self-check that runs `rsn midi --check`. Every example in it is tested.

## Repository contents

| Path | What it is |
| --- | --- |
| `examples/` | The five spec examples as `.rsn` files, with the `.mid` files they compile to |
| `examples/abc/` | 11 ABC test files (13 tunes) with the `.rsn` and `.mid` files they convert to |
| `tests/fixtures/abc/` | ABC converter fixtures |
| `docs/RSN-cheatsheet-for-AI.md` | One-file cheat sheet for AI models: rules, every token, templates, condensed grammar, common mistakes, self-check |
| `docs/spec/` | The same specification split into 17 self-contained sections |
| `docs/usage-manual.md` | Operator manual for the `rsn` binary: build, every subcommand and flag, exit codes, worked examples, troubleshooting |
| `docs/rsn2midi.md` | Thin `rsn midi` guide: flags, what is played, `--realize-chords`, exit codes |
| `docs/rsn2ly.md` | Thin `rsn ly`/`rsn pdf` guide: flags, emitted form, deferred constructs, exit codes |
| `docs/abc2rsn.md` | Thin `rsn abc` guide: flags, output naming, `--midi`/`--stdout`, exit codes |

The former Python quick start (installing the Python package and putting its commands on PATH) is retired with the Python repo; its sources, tests and `RSN-1.0.zip` are preserved in the git bundle at `~/Backups/rsn-python-legacy.bundle` and the Rust commands above replace them (`cargo build`, then `rsn midi|abc|ly|pdf|audio ...`).
No external crates: the binary uses only the Rust standard library
(hand-rolled argument parsing, a small exact-rational `Fraction` type,
and hand-written parsers in place of Python `re`).

## Subcommands

| Command | Status | Notes |
| --- | --- | --- |
| `rsn midi <in.rsn> [-o out.mid] [--check] [--realize-chords]` | **implemented** | RSN → SMF (type 1, 960 PPQ), Rust port of the retired Python compiler; `--realize-chords` adds a strummed guitar-like part per `.ch` source part (off by default, output byte-identical) |
| `rsn abc <in.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]` | **implemented** | ABC → RSN, Rust port of the retired Python ABC converter; byte-identical on all golden corpora |
| `rsn ly <in.rsn> [-o out.ly] [--paper a4\|a5\|letter\|screen]` | **implemented** | RSN → LilyPond, Rust port of the retired Python LilyPond emitter; byte-identical on all golden corpora |
| `rsn pdf <in.rsn> [-o out.pdf] [--png] [--paper a4\|a5\|letter]` | **implemented** | renders `.ly` to a temp dir, then shells to `lilypond` on PATH (clean error if missing); `--png` passes through |
| `rsn audio <in.rsn> [-o out.wav] [--soundfont file.vst3] [--impl vst] [--reverb WET] [--loudnorm LUFS] [--realize-chords] [--stems-dir DIR [--by-staff] [--stem-names auto\|part-id] [--soundfont-for PART=PATH ...]]` | **implemented** | renders `.mid` to a temp dir, then Decent Sampler (`.vst3`) headlessly via the `rsn-vst-render` helper (`--features vst` build; the only renderer — `sfizz`/`fluidsynth` were removed and now error exit 2, and SFZ libraries load inside Decent Sampler via preset states); no default plugin bundled; `--stems-dir` renders one WAV per part/staff instead of the mix |
| `rsn transcribe <audio> --slug SLUG [--out-root DIR] [--sheetsage2 PATH] [--python PATH] [--max-seconds N] [`--device cpu\|cuda`] [--threads N] [--force]` | **implemented** | runs external SheetSage2 (`run_transcribe.py`) into a staging dir, installs `abc/<slug>.abc` + `transcribe/` artifacts; refuses to overwrite a differing abc (see below) |
| `rsn pipeline <audio> --slug SLUG [transcribe flags] [--skip-pdf] [--skip-audio] [--soundfont PATH] [--soundfont-for PART=PATH ...] [--impl vst] [--by-staff]` | **implemented** | transcribe → abc→rsn → midi → pdf → audio stems as 5 numbered stages; resumable, `--force` replaces differing outputs |

Exit codes for `midi`: `0` success, `1` RSN error
(`<file>:<line>:<col> error RSN-<code>: <message>` on stderr), `2` IO error.
Warnings use the same `RSN-W…` format.

### Chord realization (`--realize-chords`)

`rsn midi --realize-chords` (and `rsn audio --realize-chords`) adds, per part
with `.ch` lines, a `Chords` part (`<part>-chords`, one treble staff) playing
one root-position strummed chord per `.ch` segment (weights/durations/holds
as parsed for W306; bars without `.ch` are rests; unknown symbols keep their
W203 warning and emit no notes). Voicing: root is the lowest pitch ≥ MIDI 43
(guitar register), quality/alteration pitch-class offsets per the table in
`src/chords.rs` (sus/add/no/#b parts applied in token order; pitches above
71 dropped). Notes are staggered 30 ms/string low→high with a −4 velocity
gradient over the source part's dynamics. Default off: output is
byte-identical to before (all goldens unchanged).

### Audio stems

Without `--stems-dir`, `rsn audio` renders the full mix (previous behaviour).
With `--stems-dir DIR` it renders one WAV **per part** (a part's staves together
on the part's channel/track), or one WAV **per staff** with `--by-staff`.
Stems are built by filtering the converter's merged note arena
(`Converter::build_stems`/`convert_stems` in `src/convert.rs`): each stem MIDI is
the conductor track plus that unit's track, written by the same SMF writer —
the full-mix (`StemMode::All`) output is unchanged. (Splitting the mix SMF by
track would work per part — the type-1 layout is conductor + one track per
part — but a part's staves share that track and channel, so `--by-staff`
needs the IR filter.)

```
rsn audio in.rsn --stems-dir stems --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
rsn audio in.rsn --stems-dir stems --by-staff --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
rsn audio in.rsn --stems-dir stems --soundfont ~/.vst3/DecentSampler.vst3 --impl vst --soundfont-for bass=~/.vst3/DecentSampler.vst3
```

- File naming: `<part-id>.wav` (sanitized); with `--by-staff`, `auto` naming is
  `<part-id>-<staff-suffix>.wav`. `--stem-names part-id` forces the bare part
  id and cannot be combined with `--by-staff` (exit 2). Collisions after
  sanitizing get a deterministic `-2`, `-3`, … suffix.
- Manifest: one tab-separated line per stem on stdout —
  `stem<TAB><name><TAB>notes=<n><TAB>wav=<path><TAB>bytes=<n>`.
- Post-processing: `--reverb WET` (0..1) and `--loudnorm LUFS`
  (e.g. `-14` for YouTube parity) apply in-engine to the final
  mix / single render only (stems stay dry; with `--stems-dir` they
  require `--mix-out`): algorithmic reverb with a 1 s ring-out tail,
  and BS.1770 loudness normalization to the target with a −1 dBTP
  limiter.
- Plugins: `--soundfont` (a `.vst3` bundle — Decent Sampler is the only
  renderer, via `--impl vst` and the `rsn-vst-render` helper) is required
  as the default for every stem, with a per-instrument preset/state
  supplied via the layered audio config. Repeated `--soundfont-for
  PART=PATH` overrides the plugin for one part (both its staves under
  `--by-staff`); an unknown part exits 2 naming it, before anything is
  rendered. `--impl vst` applies to all stems; passing the removed
  `sfizz`/`fluidsynth` engines errors exit 2.

### Transcribe & pipeline

`rsn transcribe` runs the external SheetSage2 model
(`run_transcribe.py` in a SheetSage2 checkout) on an audio file and
installs its ABC output into the reson8 song layout; `rsn pipeline`
chains that with ABC → RSN (`rsn abc` internals), MIDI, PDF and audio stems.

```
rsn transcribe song.wav --slug my-song
rsn transcribe song.wav --slug my-song --max-seconds 60 --threads 4
rsn pipeline song.wav --slug my-song --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
rsn pipeline song.wav --slug my-song --skip-pdf --skip-audio   # abc + rsn + midi only
```

- Defaults: `--out-root ~/Projects/reson8-studio/songs`, `--sheetsage2` from
  `$RSN_SHEETSAGE2` else `~/Projects/sheetsage2-cpu`, `--python` from
  `$RSN_PYTHON` else `python3`. Missing SheetSage2 dir/runner, Python or
  audio file are reported as a numbered list on stderr, exit 1.
- The model runs as a subprocess with stdout/stderr inherited (progress
  streams unbuffered) into the staging dir `<out-root>/<slug>/.transcribe-tmp/`,
  which is removed on success and kept (path reported) on failure.
- Optional `--max-seconds N`, `--device cpu|cuda` and `--threads N` are
  forwarded to `run_transcribe.py` only when supplied.
- Layout created under `<out-root>/<slug>/`: `abc/<slug>.abc` (the model's
  `score.abc`), `transcribe/` (`melody.mid`, `structure.lab`,
  `tokens.json`/`tokens.txt` when present), `rsn/<slug>.rsn` + `<slug>.mid`
  (pipeline), `pdf/<slug>.pdf` (pipeline, unless `--skip-pdf`),
  `audio/` stems (pipeline, unless `--skip-audio`).
- Overwrite guard: an existing `<slug>.abc` (or, in the pipeline, the
  generated `.rsn`) that *differs* is never overwritten — the command exits 1
  with `already exists, refusing to overwrite original (use --force to replace)`.
  Byte-identical outputs are kept with a note, which (with the pipeline's
  stage outputs staying in place) makes re-runs resumable. `--force`
  replaces differing files.
- Pipeline stages are printed as `[1/5] transcribe` … `[5/5] audio`; any
  stage failure stops the run, exits 1 naming the stage, and leaves
  already-written outputs in place. Missing `lilypond` warns and skips the
  PDF stage (not a failure); the audio stage warns and skips when no
  `--soundfont` is given, otherwise it renders per-part stems into
  `<slug>/audio/` (`--soundfont-for PART=PATH`, `--impl vst`
  and `--by-staff` behave as for `rsn audio --stems-dir`).
## Architecture

The Rust code mirrors the Python pass structure (structure → form/play-order
→ render → ties/dynamics/SMF), with analogous names:

- `src/frac.rs` — `Fraction` (exact rational, normalized, `i128` num/den),
  bankers-rounding helpers matching Python `round()` on fractions/floats.
- `src/model.rs` — score IR: `PitchTok` (letter/octave/alteration/cents,
  drum name, tab string/fret/tech), `Item`/`Cmd`/`Grace` syntax tree,
  `Part`, `Staff`, `GBar`, `NoteEv`, `BarOut`/`BarRecord`,
  `VState`/`SState`, plus the constant tables also in a shared Python module
  (GM programs/drums, key/mode fifths, dynamics, timing constants).
- `src/parse.rs` — small parsers (`key_alts`, `parse_time`, `parse_tempo`,
  `parse_feel`, `swing_map`), source loading (comments, frontmatter,
  `include`), barline splitting/combining, `R*n` expansion, and the
  lyric/chord/figure validators.
- `src/barparser.rs` — `BarParser`: one bar's text → elements (notes,
  chords, groups, in-bar voices, holds, repeats `!`/`*`, suffixes
  `:dur`/`@weight`/ties/articulations/attached commands, `\grace[…]`).
- `src/convert.rs` — `Converter` with the four passes of the Python file:
  1. structure (systems, parts/staves, directives, motifs),
  2. form (`prepare_structure` volta groups, `play_order` repeats /
     D.C./D.S./coda/fine),
  3. render (`render_seq` rhythm model, `render_item`, `emit` with
     grace steals, ornaments, tremolo/roll/buzz/flam/drag/strum
     subdivisions, bend envelopes; `settle` accidental resolution),
  4. build (play-order expansion, swing mapping, tie merging, tab
     hammer-on/pull-off and gliss ramps, velocity/CC11 dynamics,
     tempo curves and fermata dips, SMF writing at 960 PPQ with RPN
     pitch-bend range statements).
  Notes live in an arena (`Vec<NoteEv>`, referenced by index) — the Rust
  analogue of Python sharing `NoteEv` objects between a voice's
  `last_notes`, the settle pass, and tie/hold origins.
- `src/abc.rs` — ABC → RSN port: field parsers (meter/key/tempo/length),
  `TuneParser` (headers, voices, macros, user decorations), `VoiceWriter`
  (accidentals/ties/slurs/hairpins resolution via a mark arena, lyrics,
  overlays), repeat/volta fixing, play-order links, and tune assembly
  with the same output naming/dedup rules as Python.
- `src/main.rs` — CLI: `midi`, `abc`, `ly`, `pdf` (via `lilypond`),
  `audio` (via Decent Sampler VST3, `rsn-vst-render` helper), `transcribe` (via SheetSage2's
  `run_transcribe.py`) and `pipeline` (all of the above chained) all implemented.

## Port status (per Python feature)

| Feature (`midi`) | Status |
| --- | --- |
| Lexer/parser, frontmatter, includes, directives | done |
| Validation errors (codes + file:line:col positions) | done (see deviations in PARITY.md) |
| Rhythm model (groups, weights, holds, `!`, `*`, absolute `:dur`, tuplets) | done |
| Ties, chords, in-bar voices, `.vN` lines, spacers, multi-bar rests | done |
| Dynamics + hairpins (velocity, CC11), sudden accents, `\velN` | done |
| Pitch bend (`<±cents>`), bend/prebend/release/scoop/fall, vibrato, RPN range | done |
| Grace notes (`\grace`/`\acc`/`\app` steals), flam/drag rudiments | done |
| Ornaments (trill, mordent, prall, turn/invturn subdivisions) | done |
| Strum/arpeggio stagger, tremolo (`\trem:N`, `\trem2:N`), roll, buzz, rasgueado | done |
| Swing `feel`, tempo curves (`\rit`/`\rall`/`\accel`/`\atempo`), fermata dips | done |
| Key/time/tempo changes (incl. inline `\key`/`\time`/`\len`), pickup, free time, polymeter | done |
| Repeats, voltas, D.C./D.S./coda/fine | done |
| Motifs (`let`/`$name`, transposition) | done |
| Tablature (tunings, capo, h/p/slide linking, bends), percussion (GM kit, custom `kit`) | done |
| Sustain/soft pedal CC64/CC67, ottava, transposition, articulations, slurs | done |
| Lyrics / chord symbols / figured bass | parsed & checked, not performed (as in Python); chord symbols are performed only with `--realize-chords` (`rsn midi`/`rsn audio`, see below) |
| `rsn abc` (ABC → RSN) | done — byte-identical on examples, fixtures, reson8 originals |
| `rsn ly` (RSN → LilyPond) | done — byte-identical `.ly` on 18 examples + 13 reson8 |
| `rsn pdf` (RSN → PDF via LilyPond) | done — twinkle + 13 reson8 render via `rsn pdf` |
| Audio rendering (Decent Sampler VST3) | done (no Python oracle) — `rsn audio --soundfont <file.vst3> --impl vst`, plus per-part/per-staff stems via `--stems-dir`; SFZ libraries load inside Decent Sampler via preset states |
| Transcribe + pipeline (SheetSage2 → abc/rsn/midi/pdf/audio) | done (no Python oracle) — `rsn transcribe` / `rsn pipeline`; stub-based tests in `tests/transcribe_pipeline.rs` (no real model) |

## Build & test

```
cargo build
cargo test            # unit/smoke tests + golden byte-compare harness
cargo run -- midi examples/1-twinkle.rsn --check
```

`tests/abc_golden.rs` runs `rsn abc` on the 11 ABC examples (13 tunes,
byte-compared to the committed `.rsn`), the 7 ABC fixtures and the 13
reson8 originals (byte-compared, stderr-compared and note-count-compared
against the Python oracle generated at test time; skips gracefully when
the oracle/venv is absent). `tests/golden.rs` runs the binary on every committed example
(`examples/*.rsn` and `examples/abc/*.rsn` that has a
committed `.mid`) and byte-compares against the committed `.mid`,
printing per-file PASS/FAIL with the first-diff offset. If the examples
dir is not found it skips gracefully; point
`RSN_EXAMPLES_DIR` at this repo's `examples/` directory to force it.
`tests/audio_stems.rs` renders stems through the audio renderer
(`RSN_TEST_SOUNDFONT` overrides the search; skips when none is available),
checks the WAVs are non-silent with a dependency-free RIFF parser, and asserts
repeat-run determinism. The Python test suites are ported as
`tests/ported_rsn2midi.rs` (134 tests + 3 regression tests),
`tests/ported_abc2rsn.rs` (76) and `tests/ported_rsn2ly.rs` (21) — see the
coverage map in `PARITY.md`. Shared MIDI helpers live in `tests/common/mod.rs`.

## Roadmap

1. (done) `rsn ly` / `rsn pdf` / `rsn audio` ported and wired.
3. (done) Port the Python test suites (231 tests) as Rust integration tests.

## License

None declared — the retired Python repo shipped no license file either.