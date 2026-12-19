# `rsn midi` — RSN to MIDI (and validator)

Thin guide to the `midi` subcommand. Operator flags and exit codes for all
subcommands are in `docs/usage-manual.md`; what the compiler plays is
specified in `docs/spec/14-conversion.md` (what is played) and
`docs/spec/11-validation.md` (error/warning codes).

```
rsn midi <input.rsn> [-o out.mid] [--check] [--realize-chords]
```

```bash
rsn midi song.rsn                        # writes song.mid next to the input
rsn midi song.rsn -o out.mid
rsn midi song.rsn --check                # validate only, writes nothing
rsn midi song.rsn --realize-chords -o out.mid
```

Behaviour:

- Output is a type-1 Standard MIDI File at 960 PPQ. Success prints
  `Wrote <path>: <n> notes, <b> bars played (<w> written), <s> s`;
  `--check` prints `<input>: valid; …` instead and exits 0 without
  writing a file.
- Played: pitch, rhythm, ties, chords, voices, parts, dynamics,
  articulations, slurs, pedal, tempo/key changes, repeats, voltas,
  D.C./D.S./coda, motifs, includes, tab and drums. Parsed and checked but
  not played as themselves: lyrics, chord symbols, figured bass, ornaments
  and grace notes.
- `--realize-chords` (off by default; a CLI option, not RSN notation — spec
  tab 14) adds, per part with `ch:` lines, a `<part>-chords` part playing
  one root-position strummed chord per `ch:` segment: root is the lowest
  pitch at or above MIDI 43, notes stagger 30 ms low-to-high with a −4
  velocity gradient, pitches above 71 are dropped, and unknown symbols
  keep their `W203` warning and emit no notes. Bars without `ch:` are
  rests in that part.
- Warnings (`RSN-W…`) print to stderr and do not fail the run.

Exit codes: `1` on RSN validation errors (formatted
`<file>:<line>:<col> error RSN-E…: <message>` on stderr); `2` when the
input cannot be read or the output cannot be written. `midi` takes the
first positional as the input and does not reject unknown flags (see the
manual's exit-code notes).