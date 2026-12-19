//! Robustness: malformed user input must produce coded RSN errors
//! (exit 1/2 with an RSN-E… diagnostic), never a panic (exit 101).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-robust-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_src(dir: &Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).env("RSN_CONFIG", "").output().unwrap()
}

fn assert_no_panic(out: &Output, ctx: &str) {
    let code = out.status.code().unwrap_or(-1);
    assert_ne!(code, 101, "{}: panicked (exit 101): {}", ctx, String::from_utf8_lossy(&out.stderr));
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(!err.contains("panicked"), "{}: panic in stderr: {}", ctx, err);
}

fn assert_coded_error(out: &Output, code_str: &str, ctx: &str) {
    assert_no_panic(out, ctx);
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(err.contains(code_str), "{}: expected {} in stderr, got: {}", ctx, code_str, err);
}

#[test]
fn swing_ratio_overflow_is_e303_not_panic() {
    let dir = tmpdir("swing");
    let src = write_src(&dir, "s.rsn", "rsn 1.0\nkey C time 4/4 tempo 120 feel swing8 99999999999999999999999999999999999999999999999:1\n| c4 c4 c4 c4 |]\n");
    let o = run(&["midi", src.to_str().unwrap(), "--check"]);
    assert_eq!(o.status.code(), Some(1));
    assert_coded_error(&o, "RSN-E303", "swing ratio overflow");
    assert!(String::from_utf8_lossy(&o.stderr).contains("bad swing ratio"));
}

#[test]
fn fret_overflow_is_e303_not_panic() {
    let dir = tmpdir("fret");
    let src = write_src(&dir, "f.rsn", "rsn 1.0\nkey C time 4/4 tempo 120\npart gtr \"Guitar\" instrument=acoustic-guitar-steel\nstaff gtr.std clef=treble8vb\nstaff gtr.tab clef=tab tuning=guitar of=gtr.std\ngtr.std: | e3 e3 |]\ngtr.tab: | 6.99999999999999999999999999999999999999999999999 6.3 |]\n");
    let o = run(&["midi", src.to_str().unwrap(), "--check"]);
    assert_eq!(o.status.code(), Some(1));
    assert_coded_error(&o, "RSN-E303", "fret overflow");
}

#[test]
fn degenerate_chord_default_realization_is_e303() {
    let dir = tmpdir("degen");
    let src = write_src(&dir, "d.rsn", "rsn 1.0\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | Cno1no3no5 |]\nvocal: | c4 c4 c4 |]\n");
    let o = run(&["midi", src.to_str().unwrap(), "--check", "--realize-chords"]);
    assert_eq!(o.status.code(), Some(1));
    assert_coded_error(&o, "RSN-E303", "degenerate chord default path");
    assert!(String::from_utf8_lossy(&o.stderr).contains("Cno1no3no5"));
}

#[test]
fn malformed_inputs_never_panic() {
    let dir = tmpdir("battery");
    let cases: Vec<(&str, &str)> = vec![
        ("empty", ""),
        ("header-only", "rsn 1.0\n"),
        ("bad-version", "rsn 9.9\nkey C time 4/4 tempo 120\n| c4 |]\n"),
        ("tempo-huge", "rsn 1.0\nkey C time 4/4 tempo 99999999999999999999999999\n| c4 |]\n"),
        ("time-zero", "rsn 1.0\nkey C time 0/0 tempo 120\n| c4 |]\n"),
        ("time-huge", "rsn 1.0\nkey C time 99999/99999 tempo 120\n| c4 |]\n"),
        ("bad-key", "rsn 1.0\nkey Z time 4/4 tempo 120\n| c4 |]\n"),
        ("octave-huge", "rsn 1.0\nkey C time 4/4 tempo 120\n| c99999999999999999999999 |]\n"),
        ("rest-huge", "rsn 1.0\nkey C time 4/4 tempo 120\n| R*99999999999999999999999 |]\n"),
        ("unknown-directive", "rsn 1.0\nkey C time 4/4 tempo 120 frobnicate 3\n| c4 c4 c4 c4 |]\n"),
        ("bad-gchord", "rsn 1.0\n---\nmidi.gchord: bxq\n---\nkey C time 4/4 tempo 120\n| c4 c4 c4 c4 |]\n"),
        ("unclosed-quote", "rsn 1.0\nkey C time 4/4 tempo 120\npart v \"unterminated\nstaff v clef=treble\nv: | c4 c4 c4 c4 |]\n"),
        ("bar-overflow", "rsn 1.0\nkey C time 4/4 tempo 120\n| c4 c4 c4 c4 c4 c4 c4 c4 c4 |]\n"),
        ("volta-huge", "rsn 1.0\nkey C time 4/4 tempo 120\n| c4 c4 c4 c4 |]99999999999999999999999999\n"),
    ];
    for (name, text) in &cases {
        let src = write_src(&dir, &format!("{}.rsn", name), text);
        let o = run(&["midi", src.to_str().unwrap(), "--check"]);
        assert_no_panic(&o, &format!("midi case {}", name));
        let ly_out = dir.join(format!("{}.ly", name));
        let o = run(&["ly", src.to_str().unwrap(), "-o", ly_out.to_str().unwrap()]);
        assert_no_panic(&o, &format!("ly case {}", name));
    }
    // ABC conversion of malformed inputs must also fail cleanly.
    for (name, text) in [
        ("abc-empty", ""),
        ("abc-garbage", "this is not abc notation at all\n"),
        ("abc-no-header", "C D E F |]\n"),
    ] {
        let src = write_src(&dir, &format!("{}.abc", name), text);
        let out = dir.join(format!("{}.rsn", name));
        let o = run(&["abc", src.to_str().unwrap(), "-o", out.to_str().unwrap()]);
        assert_no_panic(&o, &format!("abc case {}", name));
    }
}
#[test]
fn version_flag_prints_cargo_version() {
    let o = run(&["--version"]);
    assert!(o.status.success(), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(out.contains(&format!("rsn {}", env!("CARGO_PKG_VERSION"))), "stdout: {}", out);
    let o = run(&["-V"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("rsn "));
}