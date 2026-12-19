# `rsn ly` / `rsn pdf` — RSN to sheet music (LilyPond)

Thin guide to the `ly` and `pdf` subcommands. Operator flags and exit
codes for all subcommands are in `docs/usage-manual.md`.

```
rsn ly  <input.rsn> [-o out.ly]  [--paper a4|a5|letter]
rsn pdf <input.rsn> [-o out.pdf] [--png] [--paper a4|a5|letter]
```

```bash
rsn ly song.rsn                 # writes song.ly next to the input
rsn ly song.rsn -o out.ly --paper a5
rsn pdf song.rsn                # writes song.pdf next to the input
rsn pdf song.rsn -o out.pdf --png --paper letter
```

Behaviour:

- `--paper` accepts `a4` (default), `a5` and `letter`, as shown in
  `--help`; the code also accepts `screen`, which falls back to A4 with a
  warning (`screen paper preset is not a print size; using A4`). Any other
  value exits 2. Title, composer, subtitle, lyricist (as poet), arranger
  and copyright come from the frontmatter/`title`/`composer` directives
  into the LilyPond `\header`.
- `ly` emits from the written representation, not the MIDI-realised
  expansion: repeats/voltas are written as `\repeat volta … \alternative
  { … }`, ornaments are LilyPond ornament scripts (never subdivided
  notes), and grace notes are `\grace`/`\acciaccatura`/`\appoggiatura`
  blocks, so written bar totals stay exact. Swing/feel and strum direction
  are performance-only and become text marks; velocity/timing colour is
  omitted.
- Tab and drum staves are deferred: a `tab/drums notation deferred`
  warning, then a pitched-staff fallback — or omission when the staff is
  an `of=` alternate notation.
- `pdf` checks for `lilypond` on PATH before converting. Missing LilyPond
  exits 1 with a clean message pointing at `rsn ly`; a LilyPond failure
  exits 1 and prints the tail of its output. `--png` runs LilyPond a
  second time with `--png`, writing PNG page(s) beside the PDF.

Exit codes (both subcommands): `1` on RSN validation errors, missing
LilyPond (`pdf` only), or a failed LilyPond run; `2` on usage errors
(missing input/value, invalid `--paper`, unrecognized arguments) and I/O
errors.