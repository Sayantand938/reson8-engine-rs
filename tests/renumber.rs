use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-renumber-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(bin()).args(args).output().unwrap();
    (o.status.code().unwrap_or(-1),
     String::from_utf8_lossy(&o.stdout).to_string(),
     String::from_utf8_lossy(&o.stderr).to_string())
}

const LEGACY_BAD_NUMBERS: &str = "+++\nformat = \"reson8-rsn\"\nversion = 2\n+++\n\n## intro\n7 @ 4/4\n7 Vocal c4:4\n7 Ins c4:4\n9 @ 4/4\n9 Vocal c4:4\n9 Ins c4:4\n";
const LEGACY_FIXED: &str = "+++\nformat = \"reson8-rsn\"\nversion = 2\n+++\n\n## intro\n1 @ 4/4\n1 Vocal c4:4\n1 Ins c4:4\n2 @ 4/4\n2 Vocal c4:4\n2 Ins c4:4\n";

#[test]
fn legacy_renumber_output_option() {
    let d = tmpdir("out");
    let inp = d.join("song.rsn"); std::fs::write(&inp, LEGACY_BAD_NUMBERS).unwrap();
    let out = d.join("fixed.rsn");
    let (rc, stdout, _err) = run(&["renumber", inp.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(rc, 0);
    assert!(stdout.contains("wrote"), "{stdout}");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), LEGACY_FIXED);
    assert_eq!(std::fs::read_to_string(&inp).unwrap(), LEGACY_BAD_NUMBERS, "-o must not touch the input");
}

#[test]
fn legacy_renumber_in_place_and_idempotent() {
    let d = tmpdir("inplace");
    let inp = d.join("song.rsn"); std::fs::write(&inp, LEGACY_BAD_NUMBERS).unwrap();
    let (rc, _o, _e) = run(&["renumber", inp.to_str().unwrap()]);
    assert_eq!(rc, 0);
    let once = std::fs::read_to_string(&inp).unwrap();
    assert_eq!(once, LEGACY_FIXED);
    let (rc, _o, _e) = run(&["renumber", inp.to_str().unwrap()]);
    assert_eq!(rc, 0);
    assert_eq!(std::fs::read_to_string(&inp).unwrap(), once, "second renumber must be a no-op");
}

#[test]
fn legacy_grouping_mismatch_exit1_nothing_written() {
    let d = tmpdir("grouping");
    let src = "+++\nversion = 2\n+++\n5 @ 4/4\n5 Vocal c4:4\n6 Ins c4:4\n";
    let inp = d.join("song.rsn"); std::fs::write(&inp, src).unwrap();
    let out = d.join("fixed.rsn");
    let (rc, _o, err) = run(&["renumber", inp.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(rc, 1);
    assert!(err.contains("sits in the group of bar 5"), "{err}");
    assert!(err.contains("error RSN-E301"), "{err}");
    assert!(!out.exists(), "nothing may be written on a grouping error");
    assert_eq!(std::fs::read_to_string(&inp).unwrap(), src);
}

#[test]
fn new_format_is_validated_identity() {
    // RSN 1.0 examples carry no explicit bar numbers: renumber copies them
    // unchanged, and the copy passes `midi --check` with the same counts.
    let ex = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("1-twinkle.rsn");
    if !ex.is_file() { eprintln!("SKIP new_format_is_validated_identity: {}", ex.display()); return; }
    let d = tmpdir("v1");
    let out = d.join("copy.rsn");
    let (rc, _o, err) = run(&["renumber", ex.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(rc, 0, "{err}");
    assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(&ex).unwrap());
    let (rc1, o1, _) = run(&["midi", "--check", ex.to_str().unwrap()]);
    let (rc2, o2, _) = run(&["midi", "--check", out.to_str().unwrap()]);
    assert_eq!((rc1, rc2), (0, 0));
    assert!(o1.contains("14 notes") && o2.contains("14 notes"), "{o1} / {o2}");
}

#[test]
fn usage_and_io_errors_exit2() {
    let (rc, _o, _e) = run(&["renumber"]);
    assert_eq!(rc, 2);
    let (rc, _o, e) = run(&["renumber", "--bogus"]);
    assert_eq!(rc, 2);
    assert!(e.contains("unrecognized arguments"), "{e}");
    let (rc, _o, _e) = run(&["renumber", "/nonexistent.rsn"]);
    assert_eq!(rc, 2);
    let (rc, _o, e) = run(&["renumber", "--help"]);
    assert_eq!(rc, 0);
    assert!(e.contains("rsn renumber <input.rsn> [-o out.rsn]"), "{e}");
}