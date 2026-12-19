# rsn-rust

A Rust port of the Python RSN tools in `../rsn` (`rsn2midi.py`, the oracle).
The port target is **byte-identical MIDI output**: for every committed
example `.rsn`, `rsn midi` produces a `.mid` byte-for-byte equal to the
committed file. See `PARITY.md` for the measured per-file status.

No external crates: the binary uses only the Rust standard library
(hand-rolled argument parsing, a small exact-rational `Fraction` type,
and hand-written parsers in place of Python `re`).

## Subcommands

| Command | Status | Notes |
| --- | --- | --- |
| `rsn midi <in.rsn> [-o out.mid] [--check]` | **implemented** | RSN → SMF (type 1, 960 PPQ), port of `rsn2midi.py` |
| `rsn abc <in.abc> ...` | stub | errors `not yet ported` (ABC → RSN is the next port) |
| `rsn ly <in.rsn> ...` | stub | errors `not yet ported` (RSN → LilyPond follows the ABC port) |
| `rsn pdf <in.rsn> [-o out.pdf]` | stub | structured to render `.ly` then shell to `lilypond`; blocked on `ly` |
| `rsn audio <in.rsn> [-o out.wav] [--impl sfizz\|fluidsynth]` | stub | structured to render `.mid` then shell to sfizz/fluidsynth |

Exit codes for `midi` match the Python tool: `0` success, `1` RSN error
(`<file>:<line>:<col> error RSN-<code>: <message>` on stderr), `2` IO error.
Warnings use the same `RSN-W…` format.

## Architecture

The Rust code mirrors the Python pass structure (structure → form/play-order
→ render → ties/dynamics/SMF), with analogous names:

- `src/frac.rs` — `Fraction` (exact rational, normalized, `i128` num/den),
  bankers-rounding helpers matching Python `round()` on fractions/floats.
- `src/model.rs` — score IR: `PitchTok` (letter/octave/alteration/cents,
  drum name, tab string/fret/tech), `Item`/`Cmd`/`Grace` syntax tree,
  `Part`, `Staff`, `GBar`, `NoteEv`, `BarOut`/`BarRecord`,
  `VState`/`SState`, plus the constant tables also in `_rsn_common.py`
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
- `src/main.rs` — CLI: `midi` implemented; `abc`/`ly`/`pdf`/`audio` stubs
  (the `pdf`/`audio` arms already structure the intended external
  `lilypond` / `sfizz`/`fluidsynth` `Command` calls).

## Port status (per Python feature)

| Feature (`rsn2midi.py`) | Status |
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
| Lyrics / chord symbols / figured bass | parsed & checked, not performed (as in Python) |
| `abc2rsn.py` (ABC → RSN) | stub — next port |
| `rsn2ly.py` (RSN → LilyPond) | stub — after ABC |
| `rsn2pdf.py`, audio rendering | stub (blocked on `ly` / on rendering) |

## Build & test

```
cargo build
cargo test            # unit/smoke tests + golden byte-compare harness
cargo run -- midi ../rsn/examples/1-twinkle.rsn --check
```

`tests/golden.rs` runs the binary on every committed example
(`../rsn/examples/*.rsn` and `../rsn/examples/abc/*.rsn` that has a
committed `.mid`) and byte-compares against the committed `.mid`,
printing per-file PASS/FAIL with the first-diff offset. If the oracle
checkout is not next to this crate it skips gracefully; point
`RSN_EXAMPLES_DIR` at the Python repo's `examples/` directory to force it.

## Roadmap

1. Port `abc2rsn.py` behind `rsn abc` (then golden-test ABC → RSN → MIDI).
2. Port `rsn2ly.py` behind `rsn ly`; wire `rsn pdf` to `lilypond`.
3. Audio: render MIDI then invoke sfizz/fluidsynth from `rsn audio`.
4. Port the Python test suites (231 tests) as Rust integration tests.

## License

None declared — matching the Python repo, which ships no license file.