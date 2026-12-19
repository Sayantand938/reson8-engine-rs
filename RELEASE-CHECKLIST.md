# Public release checklist — Reson8 Engine (`rsn`)

Current state: v0.2.1 tagged locally, 293 tests passing, release
binaries built locally in `dist/`. GitHub remote/CI not yet pushed.
Work top to bottom; P0 items block a public release.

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
- [ ] Add a `LICENSE` file (pick MIT or Apache-2.0) and the matching
      `license` field in `Cargo.toml`. There is none today.
- [ ] Fix skill-doc drift in the skills-hub repo: `reference/arrangement.md`
      still claims `midi.swing` and `mix.gains_by_channel` are read by
      the engine — neither exists in `src/`. Remove the claims or
      implement them; engine `docs/` is the truth.

## P1 — quality bar for a public release

- [ ] `rsn --version` printing the Cargo version (today only `--help`).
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