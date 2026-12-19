# Public release checklist — Reson8 Engine (`rsn`)

Current state: v0.2.1 tagged locally, 293 tests passing, release
binaries built locally in `dist/`. GitHub remote/CI not yet pushed.
Work top to bottom; P0 items block a public release.

## Fix list (post-v0.3.1, 2026-12-19)

Ordered by impact. Checked-off items need a listen/test, not just code.

### Sound — eka musical quality

- [ ] Dynamics: lead/ins are all velocity 80 (no dynamics tokens in the
      RSN). Add phrase dynamics (downbeat/phrase accents, softer
      offbeats) to the lead; verify varied velocity distribution in
      the rendered MIDI and approve by ear.
- [ ] Pick the guitar timbre by A/B: MG Soft vs Meta Nylon vs Spanish
      SFZ at matched loudness, same RSN; freeze the winner as the
      default and remove the others from the default path.
- [ ] Set per-stem gains ([gains] in the global config): MG Soft lead
      runs ~7 dB below the upright piano stem; lead should sit on top
      of chords/piano in verses.
- [ ] A/B the collapsed lead against the pre-collapse repeats
      (backup was /tmp/eka-before-merge.rsn); keep whichever the user
      prefers musically, not just by note count.
- [ ] After any RSN musical change, regenerate MIDI + PDF + stems +
      mix together and commit the PDF, so notation never drifts
      from audio.

### Reproducibility — fresh machine / fresh clone

- [ ] Version the Decent Sampler setup: setup script or doc pinning
      the official 1.48.0 Linux tarball URL, install to ~/.vst3.
- [ ] Back up the global config: commit a template copy (engine
      examples/ or studio docs/) — ~/.config/reson8/config.toml is
      currently the only copy and contains absolute home paths.
- [ ] Keep the Decent preset-state generator with the libraries:
      make-decent-state.py + decent-default-state.bin live in
      ~/.local/share/sfz-libraries/ only; document regeneration in
      the manual so states can be rebuilt from pack .dspreset files.
- [x] Helper preload: fixed wait replaced with save_state polling
      (_fileLength markers + stability, 15 s cap); verified first
      note intact on the largest pack (Modern Acoustic, 275 MB).
- [x] Test the .vstpreset preset path in the helper: mechanically
      works, but stock Decent .vstpreset files render silence
      (relative-path bug) — documented; raw state files preferred.

### Engine / pipeline decisions

- [ ] Salamander piano in Decent Sampler: _samplePath to the .sfz
      loads silently (verified); either write an SFZ->dspreset
      converter script or accept Mum's Upright as the Decent piano.
- [x] sfizz/fluidsynth renderers removed from the engine (1.0.0);
      Decent Sampler via VST is the only renderer, shipped default
      config is Decent-only. Passing sfizz/fluidsynth errors exit 2.

### Public release (see P0–P2 below, still open)

- [ ] GitHub remote + push, CI green (with fluidsynth/lilypond
      installed so audio tests run), release-workflow dry run.
- [ ] LICENSE file + Cargo license field.
- [x] Fix skills-hub doc drift (midi.swing, mix.gains_by_channel).
- [ ] rsn --version.

## P0 — blockers

- [ ] Re-authenticate `gh` (`gh auth login -h github.com`), create the
      public repo, add `origin`, push `master` and tags `v0.1.0`–`v0.2.1`.
- [ ] Watch CI run green on GitHub (`ci.yml`: `cargo test --locked`).
- [ ] Make CI actually exercise audio: install `fluidsynth` + a GM
      soundfont (and `lilypond`) in `ci.yml` so the self-skipping audio
      tests (stems, config, mix-out, realize-chords audio) run instead
      of skipping.
- [ ] Dry-run the release workflow: push the next patch tag and verify
      the GitHub Release carries Linux/macOS/Windows binaries, each
      `.sha256`, and generated notes; smoke-test each binary
      (`rsn --help`, `rsn midi` on the Twinkle example).
- [x] Add a `LICENSE` file (MIT chosen) and the matching
      `license` field in `Cargo.toml`.
- [x] Fix skill-doc drift in the skills-hub repo: `reference/arrangement.md`
      still claims `midi.swing` and `mix.gains_by_channel` are read by
      the engine — neither exists in `src/`. Remove the claims or
      implement them; engine `docs/` is the truth.

## P1 — quality bar for a public release

- [x] `rsn --version` printing the Cargo version.
- [ ] Fuzz hardening beyond the 17-case battery in `tests/robustness.rs`:
      mutational fuzzing of `midi`/`ly`/`abc` inputs in CI; document the
      remaining invariant-based `unwrap()`s (abc/ly/convert) and why
      each is unreachable from user input.
- [ ] README first-run experience: download a release binary, `chmod +x`,
      quick-start (transcribe → abc → rsn → midi --check → audio), and
      runtime requirements (`sfizz_render` or `fluidsynth` for audio,
      `lilypond` for PDF, SheetSage2 for transcribe).
- [ ] Release build polish: decide strip/LTO in the release profile;
      record expected binary sizes in the release notes template.
- [ ] Docs-drift guard: add a CI test asserting the usage manual's
      verbatim `--help` block matches the binary's output.

## P2 — hygiene

- [ ] `cargo clippy` + `cargo fmt --check` in CI; clear or explicitly
      allowlist the 13 pre-existing warnings and dead code
      (`motif_safe`, `WN`).
- [ ] Windows/macOS path handling test pass (temp dirs, `python3`
      discovery for transcribe, lilypond lookup).
- [ ] Pin GitHub Actions by full SHA (currently major-version tags);
      keep workflow permissions minimal (already `contents: read` for
      CI, `contents: write` only for the release job).
- [ ] Document the versioning/tagging scheme (`vX.Y.Z` tags) and keep
      `CHANGELOG.md` entries per release with compare links.
- [ ] Performance sanity pass: time `cargo test` and a full
      13-song studio render on a clean machine; note numbers in the
      release notes if they regress.

## Done when

- [ ] Fresh clone builds with `cargo build --release` following only
      the README, CI is green on all three OSes, a tagged release is
      downloadable and checksum-verifiable, and every documented
      feature either exists in the binary or is removed from the docs.