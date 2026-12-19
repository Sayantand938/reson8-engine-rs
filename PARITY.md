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

**Result: 18/18 committed examples byte-identical (100%).**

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

`abc` (ABC → RSN), `ly` (RSN → LilyPond), `pdf`, `audio` subcommands
are stubs that exit 1 with `not yet ported`. See README roadmap.