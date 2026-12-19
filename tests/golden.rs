use std::path::{Path, PathBuf};
use std::process::Command;

fn examples_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("RSN_EXAMPLES_DIR") {
        let p = PathBuf::from(d);
        if p.is_dir() { return Some(p); }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for cand in [manifest.parent()?.join("rsn").join("examples"), manifest.join("examples"), manifest.parent()?.join("examples")] {
        if cand.is_dir() { return Some(cand); }
    }
    None
}
fn first_diff(a: &[u8], b: &[u8]) -> Option<usize> {
    for i in 0..a.len().min(b.len()) { if a[i] != b[i] { return Some(i); } }
    if a.len() != b.len() { Some(a.len().min(b.len())) } else { None }
}
#[test]
fn golden_examples_byte_identical() {
    let Some(dir) = examples_dir() else {
        eprintln!("SKIP golden: oracle examples dir not found (set RSN_EXAMPLES_DIR)");
        return;
    };
    let bin = env!("CARGO_BIN_EXE_rsn");
    let tmp = std::env::temp_dir().join(format!("rsn-golden-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let mut files: Vec<PathBuf> = vec![];
    for sub in [&dir, &dir.join("abc")] {
        if let Ok(rd) = std::fs::read_dir(sub) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "rsn").unwrap_or(false) && p.with_extension("mid").is_file() {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "no golden examples found in {:?}", dir);
    let mut results = vec![];
    let mut failures = vec![];
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let out = tmp.join(format!("{}.mid", name.trim_end_matches(".rsn")));
        let status = Command::new(bin).arg("midi").arg(f).arg("-o").arg(&out).output().unwrap();
        if !status.status.success() {
            let msg = format!("FAIL {} (exit {}): {}", name, status.status.code().unwrap_or(-1), String::from_utf8_lossy(&status.stderr));
            eprintln!("{}", msg); failures.push(msg.clone()); results.push(msg); continue;
        }
        let got = std::fs::read(&out).unwrap();
        let want = std::fs::read(f.with_extension("mid")).unwrap();
        if got == want {
            let msg = format!("PASS {}", name); eprintln!("{}", msg); results.push(msg);
        } else {
            let msg = format!("FAIL {} first-diff offset {:?} (got {} bytes, want {} bytes)", name, first_diff(&got, &want), got.len(), want.len());
            eprintln!("{}", msg); failures.push(msg.clone()); results.push(msg);
        }
    }
    eprintln!("golden: {}/{} passed\n{}", results.iter().filter(|r| r.starts_with("PASS")).count(), results.len(), results.join("\n"));
    assert!(failures.is_empty(), "golden failures:\n{}", failures.join("\n"));
}
#[test]
fn smoke_midi_and_stubs() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let tmp = std::env::temp_dir().join(format!("rsn-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let src = tmp.join("t.rsn");
    std::fs::write(&src, "rsn 1.0\ntitle \"T\"\nkey C time 4/4 tempo 120\n| c4 d4 e4 f4 |]\n").unwrap();
    let out = tmp.join("t.mid");
    let s = Command::new(bin).args(["midi"]).arg(&src).arg("-o").arg(&out).output().unwrap();
    assert!(s.status.success(), "midi failed: {}", String::from_utf8_lossy(&s.stderr));
    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.starts_with(b"MThd"), "not a MIDI file");
    // --check
    let s = Command::new(bin).args(["midi"]).arg(&src).arg("--check").output().unwrap();
    assert!(s.status.success());
    // abc (tests/abc_golden.rs) and ly (tests/ly_golden.rs) are implemented.
    // pdf renders via lilypond when present, else a clean 'not found' error.
    let pdfout = tmp.join("t.pdf");
    let s = Command::new(bin).args(["pdf"]).arg(&src).arg("-o").arg(&pdfout).output().unwrap();
    if s.status.success() {
        let meta = std::fs::metadata(&pdfout).unwrap();
        assert!(meta.len() > 10000, "pdf too small: {}", meta.len());
    } else {
        assert!(String::from_utf8_lossy(&s.stderr).contains("lilypond not found"), "pdf missing-lilypond error: {}", String::from_utf8_lossy(&s.stderr));
    }
    // audio without --soundfont fails naming the missing flag
    let s = Command::new(bin).args(["audio"]).arg(&src).output().unwrap();
    assert!(!s.status.success(), "audio without --soundfont should fail");
    assert!(String::from_utf8_lossy(&s.stderr).contains("--soundfont"), "audio error should name --soundfont: {}", String::from_utf8_lossy(&s.stderr));
    // invalid input: exit 1 with RSN-E301
    let bad = tmp.join("bad.rsn");
    std::fs::write(&bad, "rsn 1.0\nkey C time 4/4\n| z9 |\n").unwrap();
    let s = Command::new(bin).args(["midi"]).arg(&bad).output().unwrap();
    assert_eq!(s.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&s.stderr).contains("RSN-E301"));
}

#[test]
fn fraction_basics() {
    use rsn::frac::Fraction as F;
    assert_eq!(F::new(2, 4), F::new(1, 2));
    assert_eq!(F::parse("1.5").unwrap(), F::new(3, 2));
    assert_eq!(F::parse("3/2").unwrap(), F::new(3, 2));
    assert_eq!((F::new(1,2)+F::new(1,3)).to_string(), "5/6");
    assert_eq!(F::new(5,2).round_half_even(), 2); // bankers
    assert_eq!(F::new(7,2).round_half_even(), 4);
}