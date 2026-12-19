# 16 · Changelog

**Scope:** what this revision changed from the first draft. **Needs:** nothing.

Revision 2 keeps the version number 1.0 because no file has been published under the first draft. Changes that alter meaning are marked **breaking**.

| Area | Change | Tab |
| --- | --- | --- |
| Structure | Spec split into 16 self-contained tabs, each with scope and dependencies, plus an index for selective loading | 01 |
| Rests | **Breaking.** `~` is no longer a rest; it only means tie (and elision in lyrics). Use `r` | 03, 04 |
| Accidentals | **Breaking.** Cautionary accidental is `f#?4`, not `(f#)`, which clashed with slur `(` | 03 |
| Accidentals | **Breaking.** `x` removed as double sharp; it clashed with dead notes and `\x`. Use `##` | 03 |
| Octaves | **Breaking.** Every note carries its octave number (`c4` is middle C). Relative and fixed octave modes, the + and - marks, the `octave` and `pitchmode` directives and staff `octave=` are removed; a missing number is `RSN-E308` | 03 |
| Rhythm | An item takes a duration or a weight, not both (`E103`) | 03, 04 |
| Ties | Tie after a group ties its last item; after a chord, every note | 04 |
| Bar checking | Final bar may be short when a pickup is set | 04 |
| Free time | `time none` bars defined; `\len` added | 04 |
| Voices | Chord vs voices decided by layer size, stated explicitly | 05 |
| Systems | Staves absent from a system rest; `R*n` and motifs count as their bars | 05 |
| Clefs | Octave clefs use sounding pitch, as in MusicXML | 05 |
| Polymeter | Moved next to the system rules | 05 |
| Expression | Attachment vs event defined for text, slurs and dynamics; ornaments must attach | 06 |
| Bar lines | Combined tokens `:\|2`, `\|\|2`, `\|]2` added | 07 |
| Bar lines | **Breaking.** Dashed bar `.\|` replaced by the event `\dashed` | 07 |
| Navigation | Jump timing and missing-target errors defined | 07 |
| Lyrics | Trailing hyphen continues a word into the next bar | 08 |
| Chord symbols | `b5`, `#5`, `add11`, `no5` and parenthesised alterations added | 08 |
| Tablature | **Breaking.** One slide token `/`; direction from the frets. Named tunings and `\tap` added | 09 |
| Percussion | Kit names replace note letters on perc staves; reserved names listed | 09 |
| Motifs | Interval names, recursion and duplicate errors defined | 10 |
| Validation | Full error and warning code list with JSON output option | 11 |
| Grammar | Rewritten: lyric, chord and figure lines wired in; commands may start with digits (`\8va`); octave rule fixed; tab techniques, beam groups, motif references and continuation lines added | 12 |
| Examples | Group tie fixed in the band score; guitar tab example added; all examples written with octave numbers; three octave errors that relative mode had hidden (in examples 1 and 4 and the lyric example) are gone | 13 |
| Media type | `text/x-rsn` changed to `text/vnd.rsn`, since `x-` types are deprecated (RFC 6648) | 02 |
| Validation | Codes `W204` and `W304` added; `E105`, `E305`, `E401` and `W203` described more exactly | 11 |
| Accidentals | Order of accidentals shared by voices on one staff stated | 03 |
| Lyrics | A leading + puts a syllable on a tied-into note (+la), so ABC lyrics convert without loss | 08, 12 |
| Tools | Rust port, 2026-12-19: the `rsn` binary is the implementation (`midi`, `abc`, `ly`, `pdf`, `audio`, `transcribe`, `pipeline`); chord realization is the `--realize-chords` CLI option, not notation | 11, 14, 17 |
| Tools | The former Python implementation is retired and archived as a git bundle (`~/Backups/rsn-python-legacy.bundle`); dated 2026-12-19, its per-tool commands must not be followed — use the Rust `rsn` subcommands (see `docs/usage-manual.md`) | 16 |
| Tools | Rust `renumber` port, 2026-12-19: `rsn renumber <input.rsn> [-o out.rsn]` ports the retired Python bar-group renumbering for legacy `+++` files (leading numbers only, grouping mismatch refused with nothing written); RSN 1.0 files have positional bars and are validated and copied unchanged | 16 |
