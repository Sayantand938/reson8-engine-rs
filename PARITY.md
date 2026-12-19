# Parity report — reson8-engine-rs vs Python oracle (retired)

The Python implementation formerly in `../rsn` was retired and deleted on 2026-12-19 after verification. Its full git history (including `RSN-1.0.zip` and the Python sources/tests) is preserved outside this repo at `~/Backups/rsn-python-legacy.bundle` (745K, `git bundle verify` passed; HEAD `fe95b69`).

At retirement the Rust port was byte-identical to the Python oracle on every checked corpus: 18/18 committed MIDI examples, 11/11 ABC examples (13 tunes), 7/7 ABC fixtures, 13/13 reson8 originals, including identical stderr warning text and exit codes. Live oracle-comparison tests skip gracefully when the Python scripts/venv are absent (recoverable from the bundle); `cargo test --release` passes with no Python repo present.

This Rust repo is now the home of RSN: spec in `docs/spec/`, examples in `examples/`, ABC fixtures in `tests/fixtures/abc/`.
