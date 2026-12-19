# `rsn abc` — ABC to RSN

Thin guide to the `abc` subcommand. Operator flags and exit codes for all
subcommands are in `docs/usage-manual.md`; import rules are in
`docs/spec/14-conversion.md`.

```
rsn abc <input.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]
```

```bash
rsn abc tune.abc                  # writes tune.rsn
rsn abc tunes.abc                 # several tunes: tunes-1.rsn, tunes-2.rsn, … (by X: number)
rsn abc tunes.abc --tune 3        # only X:3
rsn abc tune.abc --midi           # also tune.mid, through rsn midi
rsn abc tune.abc --stdout         # print the RSN to stdout, write no file
rsn abc tune.abc -o out.rsn       # output base name (multi-tune: out-<X>.rsn)
```

Behaviour:

- Each converted tune prints `Wrote <path>: <title>`; warnings print to
  stderr in `RSN-W…` form. With `--stdout` the RSN text goes to stdout
  instead (tunes separated by a blank line) and `--midi` has no effect.
- `--midi` also compiles each written RSN to a `.mid` beside it. If that
  conversion fails, the RSN stays written, the error is printed, and the
  command exits 1.
- A repeated or unusable `X:` number in a multi-tune file produces a
  warning naming the file it was written to.

Exit codes: `1` when no tunes are found, or none with the requested
`--tune` number (`<input>: no tunes found with X:<n>`), and on the
`--midi` failure above; `2` when the input cannot be read or an output
cannot be written. `abc` takes the first positional as the input and does
not reject unknown flags (see the manual's exit-code notes).

In the studio workflow the converted RSN is the editable source and the
ABC it came from is archived immutable — never edit the ABC after
conversion (except the documented off-grid salvage; see
`~/Projects/reson8-studio/docs/rsn-format.md`).