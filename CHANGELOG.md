# Changelog

All notable changes to the Reson8 Engine (`rsn`) are documented here.
Release binaries are published by CI on GitHub Releases when a version
tag is pushed; the notes there are generated from the commit history
since the previous tag.

## [Unreleased]

### Added

- `rsn audio --reverb WET --loudnorm LUFS`: in-engine post-processing
  of the final mix / single render (stems stay dry) — algorithmic
  reverb and BS.1770 loudness normalization to a target (e.g. −14
  LUFS for YouTube parity) with a −1 dBTP ceiling. New `src/post.rs`
  (std-only DSP, no new dependencies).

## [1.0.1] - 2026-12-19

### Fixed

- `rsn ly` / `rsn pdf`: single-voice staff music is now emitted
  braced. Unbraced music made LilyPond re-parse each bar as a new
  implicit staff (PDF exploded vertically; every vocal bar in a
  chord staff became simultaneous at time zero).
- Chord symbols in sheet music: chords are now emitted as explicit
  pitch sets and named by a custom namer fed by a per-song
  interval-to-suffix table. LilyPond 2.26 chordmode templates
  construct wrong pitch sets (e.g. `d:m` yields root+9th only) and
  its default namer misnamed every qualified chord (Dm rendered
  "Dsus2", Bbmaj7 rendered with spurious "sus2 add3").
- `rsn audio`: a config preset is no longer suppressed when
  `--soundfont` is given explicitly. The documented invocation
  (`--soundfont DecentSampler.vst3 --impl vst`) previously rendered
  the plugin's empty default patch (silent WAV, exit 0). Presets
  now resolve independently of font source, gated by pairing with
  the profile/defaults soundfont so a preset is never forced onto
  a different plugin.

### Documentation / repo

- Canonical spec is the `docs/spec/` tabs; the combined single-file
  spec and the duplicate root cheat sheet were removed.
- Legacy Python bundle moved out of the repo (preserved at
  `~/Backups/rsn-python-legacy.bundle`); `PARITY.md` slimmed to a
  retirement stub.

## [1.0.0] - 2026-12-19

### Breaking changes

- Removed the sfizz and fluidsynth audio renderers. Decent Sampler
  via the VST3 helper (`--impl vst`, `rsn-vst-render`) is now the
  only renderer, and the shipped default config
  (`examples/reson8-global-config.toml`) is Decent-Sampler-only:
  install Decent Sampler yourself (`scripts/setup-decent-sampler.sh`)
  and adjust paths. Passing `--impl sfizz|fluidsynth` (or an
  `.sfz`/`.sf2` font) is now a coded exit-2 error.
- CI no longer installs fluidsynth/GM soundfonts; it installs
  Decent Sampler 1.48.0 so the VST tests run instead of skipping.

## [0.3.2] - 2026-12-19

### Added

- `rsn --version` / `-V`.
- MIT LICENSE.
- Decent Sampler setup script (`scripts/setup-decent-sampler.sh`),
  global-config template and preset-state generators under
  `examples/`; CI now installs fluidsynth + GM soundfont + lilypond
  so audio tests exercise their paths instead of skipping.

### Fixed

- VST preset preload: the helper now polls plugin state until
  streamed samples register (stable `_fileLength` markers) instead
  of a fixed wait, so first notes are not lost on large libraries.

## [0.3.1] - 2026-12-19

### Fixed

- Stems whose font comes from `[defaults]` now also pick up
  `[defaults] preset` (previously only the soundfont was inherited).

## [0.3.0] - 2026-12-19

### Added

- Headless VST3 rendering (`--impl vst` / `.vst3` inference, also via
  `--impl-for` and global-config instruments): the new
  `rsn-vst-render` helper binary (built with `--features vst`, so
  default builds stay dependency-free) loads a `.vst3` plugin with
  the `vst3-host` crate and bounces stem MIDI to 48 kHz WAV,
  including a preload wait for streaming samplers and optional
  preset/state files (`preset =` in instrument profiles,
  `audio.<part>.preset` in the RSN header). sfizz/fluidsynth remain
  supported as fallbacks.

## [0.2.1] - 2026-12-19

### Fixed

- Malformed input now fails with coded errors instead of panicking:
  chord symbols that realize to no pitches are RSN-E303 in both
  default and `midi.gchord` realization, swing-ratio and tab-fret
  integer overflows are RSN-E303, and a missing barline is RSN-E301.
  A robustness test suite covers these plus a malformed-input battery
  across `midi`/`ly`/`abc`.

## [0.2.0] - 2026-12-19

### Added

- `midi.gchord` strumming pattern for `--realize-chords`: one
  character per eighth note (`b` bass+chord, `c` chord, `f` bass only,
  `z` rest), set in the RSN header frontmatter
  (`midi.gchord: bzzczz`) or as a directive (`midi.gchord bzzczz`),
  changeable mid-song at barlines. Invalid patterns are RSN-E303.
  Without it, realization is unchanged (one strum per chord segment).

## [0.1.0] - 2026-12-19

First tagged release of the Rust `rsn` binary.

### Added

- Layered audio rendering configuration: reusable instrument profiles
  in a global config (`~/.config/reson8/config.toml`, selected with
  `--config` / `$RSN_CONFIG`) mapping parts to an engine
  (`sfizz`/`fluidsynth`) and soundfont path, with `[defaults]` and
  per-part `[gains]`.
- Per-song audio overrides in the RSN header:
  `audio.<part>.soundfont`, `.impl`, `.instrument`, `.gain`.
- `rsn audio` / `rsn pipeline` flags `--impl-for PART=ENGINE`,
  `--gain-for PART=GAIN`, and `--config FILE`.
- In-engine stem mixing with `--mix-out FILE`: rendered 16-bit PCM
  stems are summed in Rust (longest-stem length, per-part gains,
  peak-safe scaling instead of clipping) — no external ffmpeg step.
- `rsn renumber` subcommand (ported from the retired Python tools).

### Changed

- `rsn audio` no longer requires `--soundfont` on the command line when
  a config file or RSN header layer supplies the font.

### Notes

- The binary is dependency-light by design: it shells out to
  `sfizz_render`/`fluidsynth` for audio, `lilypond` for PDF, and
  SheetSage2 (via `--python`) for transcription.