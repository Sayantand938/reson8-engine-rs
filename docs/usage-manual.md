# `rsn` operator manual

The single Rust binary `rsn` is the whole toolchain: ABC conversion, MIDI
compilation/checking, LilyPond/PDF sheet music, audio rendering (Decent
Sampler via VST3 — the only renderer), SheetSage2 transcription, and the
chained pipeline. The format
it reads and writes is RSN 1.0 — see `docs/spec/01-overview-and-index.md`
(index). This manual
covers only operating the binary; per-subcommand behaviour details are in
the thin guides `docs/rsn2midi.md`, `docs/abc2rsn.md` and `docs/rsn2ly.md`.

> There is no `--version` flag: `rsn --version` is an unknown subcommand
> (usage printed, exit 2). `rsn --help`, `rsn -h`, `rsn help`, and
> `rsn <subcommand> --help` all print the same usage text (to stderr) and
> exit 0.

## Build and locate the binary

```bash
cd ~/Projects/reson8-engine-rs
cargo build --release --features vst   # audio rendering needs the vst feature
                                         # (builds the rsn-vst-render helper)
export RSN="$PWD/target/release/rsn"
"$RSN" --help
```

Every example below writes `$RSN` for that path. In the studio repo the
same convention is used (`RSN=~/Projects/reson8-engine-rs/target/release/rsn`).

## Usage (verbatim from --help)

```
rsn - RSN tools

USAGE:
  rsn midi <input.rsn> [-o out.mid] [--check] [--realize-chords]
  rsn abc <input.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]
  rsn ly <input.rsn> [-o out.ly] [--paper a4|a5|letter]
  rsn pdf <input.rsn> [-o out.pdf] [--png] [--paper a4|a5|letter]
  rsn audio <input.rsn> [-o out.wav] [--soundfont plugin.vst3] [--impl vst] [--reverb WET] [--loudnorm LUFS] [--config FILE] [--realize-chords] [--stems-dir DIR [--by-staff] [--stem-names auto|part-id] [--soundfont-for PART=PATH ...] [--impl-for PART=ENGINE ...] [--gain-for PART=GAIN ...] [--mix-out FILE]]
  rsn transcribe <audio> --slug SLUG [--out-root DIR] [--sheetsage2 PATH] [--python PATH] [--max-seconds N] [--device cpu|cuda] [--threads N] [--force]
  rsn pipeline <audio> --slug SLUG [--out-root DIR] [--sheetsage2 PATH] [--python PATH] [--max-seconds N] [--device cpu|cuda] [--threads N] [--force] [--skip-pdf] [--skip-audio] [--soundfont PATH] [--soundfont-for PART=PATH ...] [--impl vst] [--config FILE] [--impl-for PART=ENGINE ...] [--gain-for PART=GAIN ...] [--mix-out FILE] [--by-staff]
  rsn renumber <input.rsn> [-o out.rsn]
```

Valued flags also accept the `--flag=value` form everywhere they accept
`--flag value`. Output path flags are `-o` / `--output`.

## Exit codes

Verified against the binary (no other codes are produced):

| Code | Meaning | Examples |
| --- | --- | --- |
| 0 | Success (including `--help`) | a conversion/check/render that wrote its output; `--check` on a valid file |
| 1 | Content or external-tool failure | RSN validation errors (`<file>:<line>:<col> error RSN-E…` on stderr); warnings use the same `RSN-W…` format and do not fail the run; `lilypond` not on PATH for `pdf`; LilyPond or audio renderer subprocess failed; renderer helper (`rsn-vst-render`) or `.vst3` plugin not found; `abc` found no tunes (or none with the `--tune` number); transcribe/pipeline preflight failures (missing SheetSage2 checkout/runner, Python, or audio file — reported as a numbered list); pipeline stage failure; refusing to overwrite a differing existing file without `--force` |
| 2 | Usage or I/O error | no subcommand; unknown subcommand; missing input or missing `--slug`; a flag missing its value; an invalid choice for `--paper` / `--impl` / `--stem-names`; `--soundfont` not supplied to `rsn audio` (no soundfont is bundled); incompatible flag combinations (see `audio`); input/output file could not be read or written |

Two parser quirks worth knowing: `midi` and `abc` take the first positional
argument as the input and do not reject unknown `--flags` (such a flag is
treated as a positional, so it usually ends in an exit-2 file-not-found);
`ly`, `pdf`, `audio` and `renumber` reject unrecognized dash-flags and extra
positionals with exit 2.

## `rsn midi` — RSN to MIDI, and the checker

```bash
$RSN midi song.rsn                      # writes song.mid next to the input
$RSN midi song.rsn -o out.mid
$RSN midi song.rsn --check              # validate only; writes nothing
$RSN midi song.rsn --realize-chords     # plus a strummed Chords part per ch: part
```

- Output is a type-1 Standard MIDI File (960 PPQ). On success it prints
  `Wrote <path>: <notes> notes, <bars> bars played (<written> written), <s> s`;
  `--check` instead prints `<input>: valid; …` and exits 0 without writing.
- `--realize-chords` is off by default (output is then unchanged). When on,
  each part that has `ch:` lines gains a `<part>-chords` part playing one
  strummed chord per `ch:` segment — this is a CLI option (spec tab 14);
  `midi.gchord` (next bullet) is the one RSN setting it reads. Unknown
  chord symbols keep their `W203` warning and emit no notes. `rsn audio`
  accepts the same flag; `rsn pipeline` does not pass it (see `pipeline`
  below).
- `midi.gchord` sets a strumming pattern used only with `--realize-chords`:
  frontmatter `midi.gchord: bzzczz`, or a `midi.gchord bzzczz` directive
  below the `---` (changeable mid-song at barlines; a later directive
  overrides the frontmatter). One character per eighth note — `b` bass +
  chord, `c` chord without the bass pitch, `f` bass only, `z` rest —
  restarting at each barline (cut off in shorter bars, cycling in longer
  ones), over the chord segment covering each eighth. Strokes stagger
  30 ms low to high (velocity dropping 4 points per string) and ring
  until the next stroke or the end of their chord segment. Empty or other
  characters are error `RSN-E303`; `midi.gchord none` (directive or
  frontmatter) clears the pattern. Without `midi.gchord`, `--realize-chords`
  is unchanged (one strum per chord segment); in 6/8, `bzzczz` works well.
- Lyrics, chord symbols (without `--realize-chords`), figured bass,
  ornaments and grace notes are parsed and checked but not played as
  themselves. See `docs/rsn2midi.md` and spec tab 14 for what is played.

## `rsn abc` — ABC to RSN

```bash
$RSN abc tune.abc                       # writes tune.rsn
$RSN abc tunes.abc                      # several tunes: tunes-1.rsn, tunes-2.rsn … (by X: number)
$RSN abc tunes.abc --tune 3             # only X:3
$RSN abc tune.abc --midi                # also tune.mid, through the midi compiler
$RSN abc tune.abc --stdout              # print the RSN to stdout, write no file
$RSN abc tune.abc -o out.rsn            # output base name (multi-tune: out-<X>.rsn)
```

- Warnings print to stderr in `RSN-W…` form. If `--midi` conversion of a
  written RSN fails, the RSN stays written, the error is printed, and the
  command exits 1. With `--stdout`, `--midi` has no effect.
- Exit 1 also when no tunes are found, or none with the `--tune` number
  (`<input>: no tunes found with X:<n>`). Exit 2 when the input cannot be
  read or an output cannot be written.
- Converted RSN is a starting point: in the studio workflow the ABC is
  archived immutable and all later edits happen in the RSN.

## `rsn ly` — RSN to LilyPond

```bash
$RSN ly song.rsn                        # writes song.ly next to the input
$RSN ly song.rsn -o out.ly --paper a5
```

- `--paper` accepts `a4` (default), `a5` and `letter` as shown in `--help`;
  the code also accepts `screen`, which falls back to A4 with a warning
  (`screen paper preset is not a print size; using A4`). Any other value
  exits 2.
- Emission is from the written representation (repeats/voltas as written,
  ornaments/grace notes as notation marks, not MIDI subdivisions). Tab and
  drum staves are deferred: a warning (`tab/drums notation deferred`) and
  either a pitched-staff fallback or omission for `of=` alternates.
- No external tool is needed. Exit 1 on RSN validation errors, 2 on
  usage/I/O errors. See `docs/rsn2ly.md`.

## `rsn pdf` — RSN to PDF (and PNG)

```bash
$RSN pdf song.rsn                       # writes song.pdf next to the input
$RSN pdf song.rsn -o out.pdf --png --paper letter
```

- Renders through the `lilypond` binary on PATH (checked first, before
  conversion). `--paper` takes the same values as `ly` (default `a4`;
  `screen` also accepted, with the A4 fallback warning).
- `--png` additionally runs LilyPond with `--png`, writing PNG page(s)
  next to the PDF (`<stem>.png`, `<stem>-page1.png`, … as LilyPond names
  them).
- Missing LilyPond is a clean error, exit 1: `lilypond not found on PATH;
  install LilyPond … or use rsn ly to write the .ly file without it` — in
  that case fall back to `rsn ly`. A LilyPond failure also exits 1 and
  prints the tail of LilyPond's output.

## `rsn audio` — render WAV, optionally per-part/per-staff stems

```bash
$RSN audio song.rsn -o mix.wav --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
$RSN audio song.rsn --stems-dir stems --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
$RSN audio song.rsn --stems-dir stems --by-staff --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
$RSN audio song.rsn --stems-dir stems --soundfont ~/.vst3/DecentSampler.vst3 --impl vst --soundfont-for bass=~/.vst3/DecentSampler.vst3 --realize-chords
$RSN audio song.rsn --stems-dir stems --realize-chords --mix-out final.wav
```

- `--soundfont <file.vst3>` has no bundled default (nothing is
  bundled), but it no longer has to come from the command line: the
  plugin (and engine) for each part resolve through layers (§"Audio
  config" below). If no layer supplies a font, the command exits 2
  naming `--soundfont`. A nonexistent plugin file also exits 2.
- **Decent Sampler via VST is the only renderer.** `--impl vst` is the
  only accepted engine: the `--soundfont` is a `.vst3` plugin bundle
  (on this machine `~/.vst3/DecentSampler.vst3`), rendered headlessly
  by the sibling `rsn-vst-render` helper (see below; requires a
  `--features vst` build). Passing `--impl sfizz` or `--impl
  fluidsynth` now errors (exit 2): both renderers were removed, and
  `rsn` no longer invokes `sfizz_render` or `fluidsynth`. SFZ/SF2
  libraries are not rendered directly any more — load them inside
  Decent Sampler via preset states (§"Decent Sampler (VST) setup"
  below). A missing helper/plugin exits 1; a `--soundfont` that is
  not a `.vst3` bundle exits 2.
- **VST details:** the helper feeds the stem MIDI to the plugin in
  blocks at 48 kHz and writes 16-bit WAV, so stems and `--mix-out`
  work unchanged. It is found next to the `rsn` binary, on PATH, or
  via `$RSN_VST_RENDER`. A plugin preset/state can be supplied per
  instrument with `preset = "<path>"` in a global-config instrument
  profile (or `audio.<part>.preset` in the RSN header); `.vstpreset`
  files and raw plugin state files are both accepted.
  The default output without `-o` is `<input-stem>.wav`.
- `--realize-chords` behaves as for `midi`, including any `midi.gchord`
  pattern.
- Stems: with `--stems-dir DIR` the command renders one WAV per part
  instead of a mix (`--by-staff`: one per staff), and prints a manifest on
  stdout, one tab-separated line per stem:
  `stem<TAB><name><TAB>notes=<n><TAB>wav=<path><TAB>bytes=<n>`.
  `--stem-names auto|part-id` controls naming (`auto` is the default;
  under `--by-staff` auto names are `<part-id>-<staff-suffix>.wav`).
  Repeated `--soundfont-for PART=PATH` overrides the soundfont for one
  part (both staves under `--by-staff`); an unknown part exits 2, naming
  it, before anything is rendered.
- Incompatible combinations exit 2: `-o` with `--stems-dir`;
  `--soundfont-for`, `--impl-for` or `--gain-for` without
  `--stems-dir`; `--mix-out` without `--stems-dir`;
  `--stem-names part-id` with `--by-staff`; `--reverb` or
  `--loudnorm` with `--stems-dir` but no `--mix-out`.
- `--impl-for PART=ENGINE` (repeatable) picks the renderer for one
  part (`vst` — the only renderer; the removed engines error exit 2);
  `--gain-for PART=GAIN`
  (repeatable, non-negative number) sets one part's linear gain for the
  integrated mix. Unknown parts exit 2 like `--soundfont-for`.
- `--mix-out FILE` (only with `--stems-dir`) mixes the just-rendered
  stems into one WAV inside the engine — no ffmpeg step. Stems must all
  be 16-bit PCM with the same sample rate/channel count; the mix length
  is the longest stem (shorter stems are zero-padded, never padded
  infinitely). Gains resolve per part (see below); if the summed peak
  would exceed 0.99 the whole mix is scaled down by one factor (balance
  preserved) with a warning, so the mix never clips. Prints
  `mix<TAB><path><TAB>frames=<n><TAB>peak=<peak><TAB>scale=<factor>`.

- `--reverb WET` (0..1) and `--loudnorm LUFS` (e.g. `-14` for
  YouTube parity) post-process only the final mix / single render
  inside the engine — stems stay dry. Reverb is algorithmic
  (Freeverb-style) with a 1 s ring-out tail appended; loudness
  normalization is BS.1770 integrated loudness to the target with
  a −1 dBTP lookahead limiter. With `--stems-dir` they require
  `--mix-out`. Prints a `post` manifest line when applied.

### Audio config: global profiles, RSN header, CLI

Per-part rendering (which instrument/soundfont, which engine, which mix
gain) resolves highest-precedence first:

1. CLI: `--soundfont-for` / `--impl-for` / `--gain-for`, then the base
   `--soundfont` / `--impl`.
2. RSN header (frontmatter): `audio.<part>.soundfont`,
   `audio.<part>.impl`, `audio.<part>.instrument`, `audio.<part>.gain`;
   for a single (non-stems) mix `audio.soundfont` / `audio.impl` act as
   the song defaults. An `audio.<part>.*` key for a part that does not
   exist exits 2, naming it.
3. Global config file `[parts]` mapping part id -> instrument profile,
   then `[defaults]`.
4. Inference from the plugin extension (`.vst3` → `vst`).

The global config lives at `$XDG_CONFIG_HOME/reson8/config.toml`
(default `~/.config/reson8/config.toml`), is selected explicitly with
`--config FILE`, or via `$RSN_CONFIG` (empty string disables it). It is
a small TOML subset (sections, `key = value`, `#` comments, quoted
strings; `~/` expands to `$HOME`):

```toml
[defaults]
impl = "vst"
soundfont = "~/.vst3/DecentSampler.vst3"
preset = "~/.local/share/sfz-libraries/mg-soft-nylon/mg-soft-nylon-state.bin"

[instruments.piano]
impl = "vst"
soundfont = "~/.vst3/DecentSampler.vst3"
preset = "~/.local/share/sfz-libraries/SalamanderGrandPianoV3_44.1khz16bit/salamander-state.bin"

[parts]
ins = "piano"
vocal = "shiny-guitar"

[gains]
vocal = 1.2
```

Instrument profiles are reusable across songs; a song overrides one part
in its RSN header, e.g. `audio.ins.instrument: piano` or
`audio.vocal.gain: 0.8`. `pipeline` accepts the same `--config`,
`--impl-for`, `--gain-for` and `--mix-out` flags for its audio stage,
and runs that stage when a config supplies the fonts even without
`--soundfont`.

### Decent Sampler (VST) setup and preset states

Install the plugin with `scripts/setup-decent-sampler.sh` (pinned
official 1.48.0 Linux static tarball, into `~/.vst3/`), then copy
`examples/reson8-global-config.toml` to
`~/.config/reson8/config.toml` and adjust paths. Per-instrument
presets are plugin state files, generated from each pack's
`.dspreset` with `examples/make-decent-state.py` (template:
`examples/decent-default-state.bin`, captured from a fresh load);
SFZ libraries can be converted first with
`examples/sfz-to-dspreset.py`. Reference the generated state as the
instrument's `preset =` in the global config. Prefer raw state files
(`.bin`, with absolute sample paths) over `.vstpreset` files:
Decent Sampler presets saved as `.vstpreset` store relative sample
paths that mis-resolve in preset context and render silence
(exit 0) — verified against Decent Sampler 1.48.0.

## `rsn transcribe` — SheetSage2 audio to ABC, installed in the song layout

```bash
$RSN transcribe song.wav --slug my-song
$RSN transcribe song.wav --slug my-song --max-seconds 60 --threads 4 --force
```

- `--slug SLUG` is required (missing: exit 2, `--slug is required`).
- Defaults: `--out-root` is `~/Projects/reson8-studio/songs`; the
  SheetSage2 checkout is `--sheetsage2 PATH`, else `$RSN_SHEETSAGE2`, else
  `~/Projects/sheetsage2-cpu`; the interpreter used to run SheetSage2's
  runner script is `--python PATH`, else `$RSN_PYTHON`, else `python3`.
  (That interpreter is only for the external SheetSage2 model; `rsn`
  itself is the Rust binary.) `--max-seconds N`, `--device cpu|cuda` and
  `--threads N` are forwarded to the model only when supplied.
- Layout created under `<out-root>/<slug>/`: `abc/<slug>.abc` (the model's
  ABC output, the frozen original), and `transcribe/` with the model's
  other outputs (`melody.mid`, `structure.lab`, token files when present).
  The model runs into a staging dir `<slug>/.transcribe-tmp/`, removed on
  success and kept (path reported) on failure.
- Preflight: a missing audio file, SheetSage2 directory/runner, or Python
  interpreter is reported as a numbered list on stderr, exit 1.
- Overwrite guard: an existing `<slug>.abc` that differs is never
  overwritten — exit 1, `already exists, refusing to overwrite original
  (use --force to replace)`. A byte-identical existing file is kept with a
  note. `--force` replaces differing files.

## `rsn pipeline` — transcribe to finished renders in one pass

```bash
$RSN pipeline song.wav --slug my-song --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
$RSN pipeline song.wav --slug my-song --skip-pdf --skip-audio   # abc + rsn + midi only
```

Takes all `transcribe` flags (same defaults and overwrite guard), plus:

- `--skip-pdf` / `--skip-audio` skip those stages. The PDF stage is also
  skipped (with a warning, not a failure) when `lilypond` is not on PATH,
  and the audio stage is skipped (warning) when no `--soundfont` is given.
- `--soundfont PATH` (a `.vst3` bundle), repeated `--soundfont-for PART=PATH`, `--impl
  vst` (the only renderer) and `--by-staff` configure the audio stage, which
  renders per-part stems into `<slug>/audio/` exactly as
  `rsn audio --stems-dir` would.
- Stages print as `[1/5] transcribe`, `[2/5] abc -> rsn`, `[3/5] midi`,
  `[4/5] pdf`, `[5/5] audio`. Any stage failure stops the run, exits 1
  naming the stage (`rsn pipeline: stage <n> (<name>) failed: …`), and
  leaves already-written outputs in place, so re-runs resume. A successful
  run ends with a tab-separated summary (`slug`, `abc`, `rsn`, `midi`, and
  `pdf`/`audio` when present).
- Layout under `<out-root>/<slug>/`: `abc/<slug>.abc`, `transcribe/…`,
  `rsn/<slug>.rsn` + `rsn/<slug>.mid`, `pdf/<slug>.pdf` (unless skipped),
  `audio/` stems (unless skipped).
- Neither the pipeline MIDI stage nor its audio stage passes
  `--realize-chords` (the flag does not exist on `pipeline`): re-render by
  hand with `rsn midi … --realize-chords` / `rsn audio … --realize-chords`
  when you want the realized Chords parts.

## `rsn renumber` — renumber bar groups in a legacy file

`rsn renumber <input.rsn> [-o out.rsn]` renumbers bar groups 1..n by order.
With no `-o` it edits the input in place (atomically, preserving its mode,
and only when something changes); with `-o` it writes the result there and
leaves the input untouched. It is a faithful port of the retired Python
`renumber` (`scripts/rsn.py`, reson8-studio history): only the leading bar
number on each numbered body line changes — spacing, comments, section
headings and the `+++` header are preserved byte-for-byte, and the output
ends with exactly one trailing newline. A voice line whose number does not
match the ` <n> @ …` group it sits in is refused with exit 1
(`<file>:<line>:1 error RSN-E301: bar … sits in the group of bar …; fix the
grouping first (nothing written)`) and nothing is written. Renumbering is
idempotent. The legacy `+++` format is not otherwise accepted by this
binary (`rsn midi` on such a file fails with E301 before and after), so
renumber's validation there is the grouping check itself. RSN 1.0 files
(`rsn 1.0` first line) carry no explicit bar numbers — bars are positional
— so renumber validates them (as `midi --check` would) and copies them
unchanged; a validation failure is exit 1 and writes nothing. Usage and
I/O errors are exit 2.

## Not in the binary

- There is no `humanize` subcommand or token. The only timing spread is
  the fixed 30 ms strum stagger (spec tab 14).
- There is no intermediate-format conversion subcommand: the `.rsn` file is
  the editable source, and the subcommands above render from it directly.
- MusicXML output is not yet written.

## Environment paths on this machine

Soundfont paths come from flags, the RSN header, or the global audio
config (above) — the binary searches no directories on its own. External
tools are found on `PATH`. Verified on this machine:

| Thing | Path / how it is found |
| --- | --- |
| SFZ sample libraries | `~/.local/share/sfz-libraries/` — loaded **inside Decent Sampler** via preset states (convert with `examples/sfz-to-dspreset.py`, generate state with `examples/make-decent-state.py`); do not pass `.sfz` files directly to `--soundfont` |
| Decent Sampler plugin | `~/.vst3/DecentSampler.vst3` (installed by `scripts/setup-decent-sampler.sh`); pass it as `--soundfont … --impl vst` (requires a `--features vst` build) |
| `lilypond` | on `PATH` (`/usr/bin/lilypond` here); required by `pdf` only |
| `rsn-vst-render` helper | next to the `rsn` binary (`target/release/`), on `PATH`, or via `$RSN_VST_RENDER`; required by `audio` — Decent Sampler via VST is the only renderer, and `sfizz_render`/`fluidsynth` are no longer invoked |
| `ffmpeg` | on `PATH`; not used by `rsn` itself — stem mixing is in-engine via `--mix-out`; ffmpeg remains for one-off external mixes |
| SheetSage2 checkout | default `~/Projects/sheetsage2-cpu` (contains its `run_transcribe.py` runner); override with `--sheetsage2` or `$RSN_SHEETSAGE2` |
| SheetSage2 interpreter | `--python`, else `$RSN_PYTHON`, else `python3` |
| Studio song layout | default `--out-root` `~/Projects/reson8-studio/songs`; see that repo's `README.md` |

## Worked example: one song, end to end

In the studio repo (`~/Projects/reson8-studio`), with the source WAV at
`songs/<slug>/transcribe/<slug>.wav` (downloaded there with `yt-dlp`; see
the studio README Workflow):

```bash
export RSN=~/Projects/reson8-engine-rs/target/release/rsn

# 1. Transcribe once; archive the ABC immutable. (--force only to replace)
$RSN transcribe songs/<slug>/transcribe/<slug>.wav --slug <slug>

# 2. Convert the archived ABC to the editable RSN, then validate.
$RSN abc songs/<slug>/abc/<slug>.abc -o songs/<slug>/rsn/<slug>.rsn
$RSN midi songs/<slug>/rsn/<slug>.rsn --check

# 3. Edit the .rsn by ear; after every edit batch re-check, re-render, listen:
$RSN midi songs/<slug>/rsn/<slug>.rsn --check

# 4. Sheet music (PDF + PNG pages) and MIDI with realized chords:
$RSN pdf songs/<slug>/rsn/<slug>.rsn -o songs/<slug>/pdf/<slug>.pdf --png
$RSN midi songs/<slug>/rsn/<slug>.rsn -o songs/<slug>/midi/<slug>.mid --realize-chords

# 5. Per-staff stems, mixed in-engine by --mix-out (fonts/gains from the
# global config or flags; no ffmpeg step):
$RSN audio songs/<slug>/rsn/<slug>.rsn --stems-dir songs/<slug>/audio/stems \
  --by-staff --realize-chords --impl vst \
  --soundfont ~/.vst3/DecentSampler.vst3 \
  --mix-out songs/<slug>/audio/<slug>.wav
# (per-part libraries, e.g. the Spanish classical guitar, come from
# Decent Sampler preset states in the global config / RSN header)
```

Or the straight first pass in one command (steps 1–2 plus midi/pdf/stems;
add `--skip-pdf` / `--skip-audio` / `--soundfont-for` as needed):

```bash
$RSN pipeline songs/<slug>/transcribe/<slug>.wav --slug <slug> \
  --soundfont ~/.vst3/DecentSampler.vst3 --impl vst
```

### Smoke test on the Twinkle example

```bash
$RSN midi examples/1-twinkle.rsn --check
# 1-twinkle.rsn: valid; 14 notes, 4 bars played (4 written), 9.6 s   (exit 0)
$RSN midi examples/1-twinkle.rsn -o /tmp/tw.mid
$RSN abc examples/abc/basic.abc --stdout | head
$RSN pdf examples/1-twinkle.rsn -o /tmp/tw.pdf --png                # needs lilypond
$RSN audio examples/1-twinkle.rsn --stems-dir /tmp/stems \
  --soundfont ~/.vst3/DecentSampler.vst3 --impl vst                  # needs Decent Sampler + rsn-vst-render (--features vst build)
```

## Troubleshooting

| Symptom | Exit | Fix |
| --- | --- | --- |
| `lilypond not found on PATH; install LilyPond … or use rsn ly …` | 1 | Install LilyPond and put it on `PATH`, or use `rsn ly` to write the `.ly` file and render it elsewhere. In `pipeline` this only skips the PDF stage. |
| `rsn audio: --soundfont … is required to render audio (no default soundfont is bundled)` | 2 | Pass `--soundfont <file.vst3>` (the Decent Sampler bundle; see Environment paths). `pipeline` instead skips its audio stage with a warning. |
| `rsn-vst-render` helper / `.vst3` plugin not found … | 1 | Build with `--features vst` so the helper sits next to `rsn`, or put it on `PATH` / set `$RSN_VST_RENDER`; install Decent Sampler (`scripts/setup-decent-sampler.sh`). |
| `--impl sfizz` / `--impl fluidsynth` (removed engines) | 2 | Those renderers were removed. Use `--impl vst` with the Decent Sampler `.vst3` plugin; load SFZ libraries inside Decent Sampler via preset states. |
| `cannot infer a renderer for soundfont …; pass --impl …` | 2 | The plugin is not a `.vst3` bundle (and no usable `--impl` was given): pass `--impl vst` with a `.vst3` plugin such as Decent Sampler. |
| Transcribe/pipeline prints `cannot run SheetSage2 transcription:` + a numbered list | 1 | Fix each numbered item: point `--sheetsage2`/`$RSN_SHEETSAGE2` at a SheetSage2 checkout (default `~/Projects/sheetsage2-cpu`), `--python`/`$RSN_PYTHON` at a Python interpreter, and pass an existing audio file. |
| `… already exists, refusing to overwrite original (use --force to replace)` | 1 | The existing ABC/RSN differs from the new one. Keep it (byte-identical files are kept automatically), move it aside, or re-run with `--force` to replace deliberately. |
| `<file>:<line>:<col> error RSN-E…: …` | 1 | A validation error: fix that spot in the `.rsn` and re-run `rsn midi <file> --check`. Codes are listed in spec tab 11. |
| SheetSage2 ABC export failed on off-grid notes (`transcribe` stops, staging dir `.transcribe-tmp/` kept) | 1 | Salvage procedure: see “Salvage caveat” in `~/Projects/reson8-studio/docs/rsn-format.md` — regenerate the ABC from the retained model output dropping the off-grid note(s), reinsert them by hand, back up as `<slug>.salvaged.bak`, install as `abc/<slug>.abc`, and re-run only the conversion/edit/render stages (do not re-run transcribe). Confirm any heuristic/off-grid relabel by ear. |
| `rsn: unknown subcommand "…"` | 2 | Only `midi`, `abc`, `ly`, `pdf`, `audio`, `transcribe`, `pipeline`, `renumber` (plus help) exist. There is no `--version`. |