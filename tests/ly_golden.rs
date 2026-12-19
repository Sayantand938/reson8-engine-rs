use std::path::{Path, PathBuf};
use std::process::Command;

fn examples_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("RSN_EXAMPLES_DIR") {
        let p = PathBuf::from(d);
        if p.is_dir() { return Some(p); }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if manifest.join("examples").is_dir() { Some(manifest.join("examples")) } else { manifest.parent()?.join("rsn").join("examples").is_dir().then(|| manifest.parent().unwrap().join("rsn").join("examples")) }
}
fn oracle_root() -> Option<PathBuf> { examples_dir().map(|d| d.parent().unwrap().to_path_buf()) }
fn python_exe() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RSN_PYTHON") { let pb = PathBuf::from(&p); if pb.is_file() { return Some(pb); } }
    let cand = PathBuf::from("/tmp/opencode/rsn-venv/bin/python");
    if cand.is_file() { Some(cand) } else { None }
}
fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-lygolden-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&d).unwrap(); d
}
fn bin() -> PathBuf { PathBuf::from(env!("CARGO_BIN_EXE_rsn")) }

fn compare_ly(py: &Path, oracle_ly: &Path, rsn_file: &Path, tag: &str) {
    let tmp_py = tmpdir(&format!("{}-py", tag));
    let tmp_rs = tmpdir(&format!("{}-rs", tag));
    let stem = rsn_file.file_stem().unwrap().to_string_lossy().to_string();
    let py_out = tmp_py.join(format!("{}.ly", stem));
    let rs_out = tmp_rs.join(format!("{}.ly", stem));
    let po = Command::new(py).arg(oracle_ly).arg(rsn_file).arg("-o").arg(&py_out).output().unwrap();
    let ro = Command::new(bin()).arg("ly").arg(rsn_file).arg("-o").arg(&rs_out).output().unwrap();
    assert_eq!(po.status.code(), ro.status.code(), "{}: exit codes differ py={:?} rs={:?} pyerr={} rserr={}", stem, po.status.code(), ro.status.code(), String::from_utf8_lossy(&po.stderr), String::from_utf8_lossy(&ro.stderr));
    assert_eq!(po.stderr, ro.stderr, "{}: stderr differs\npy:\n{}\nrs:\n{}", stem, String::from_utf8_lossy(&po.stderr), String::from_utf8_lossy(&ro.stderr));
    let got = std::fs::read(&rs_out).unwrap();
    let exp = std::fs::read(&py_out).unwrap();
    assert_eq!(got, exp, "{}: .ly bytes differ (got {} bytes, want {} bytes)", stem, got.len(), exp.len());
}

#[test]
fn ly_examples_byte_identical() {
    let (Some(dir), Some(py), Some(root)) = (examples_dir(), python_exe(), oracle_root()) else {
        eprintln!("SKIP: oracle examples dir or python venv not found");
        return;
    };
    let oracle_ly = root.join("rsn2ly.py");
    if !oracle_ly.is_file() { eprintln!("SKIP: rsn2ly.py not found"); return; }
    let mut files: Vec<PathBuf> = vec![];
    for sub in [&dir, &dir.join("abc")] {
        for e in std::fs::read_dir(sub).unwrap().flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "rsn").unwrap_or(false) { files.push(p); }
        }
    }
    files.sort();
    assert_eq!(files.len(), 18, "expected 18 committed .rsn examples, found {}", files.len());
    for f in &files {
        compare_ly(&py, &oracle_ly, f, "ex");
    }
    eprintln!("ly examples: 18/18 byte-identical (+stderr) to Python rsn2ly");
}

#[test]
fn ly_reson8_byte_identical() {
    let (Some(root), Some(py)) = (oracle_root(), python_exe()) else {
        eprintln!("SKIP: oracle root or python venv not found"); return;
    };
    let oracle_ly = root.join("rsn2ly.py");
    let oracle_abc = root.join("abc2rsn.py");
    if !oracle_ly.is_file() || !oracle_abc.is_file() { eprintln!("SKIP: oracle scripts not found"); return; }
    let songs = root.parent().map(|p| p.join("reson8-studio").join("songs")).unwrap_or_else(|| PathBuf::from("/home/sayantan/Projects/reson8-studio/songs"));
    let songs = if songs.is_dir() { songs } else { PathBuf::from("/home/sayantan/Projects/reson8-studio/songs") };
    if !songs.is_dir() { eprintln!("SKIP: reson8 songs dir not found at {:?}", songs); return; }
    let mut files: Vec<PathBuf> = vec![];
    if let Ok(rd) = std::fs::read_dir(&songs) {
        for e in rd.flatten() {
            let abc = e.path().join("abc");
            if let Ok(rd2) = std::fs::read_dir(&abc) {
                for e2 in rd2.flatten() {
                    let p = e2.path();
                    if p.extension().map(|x| x == "abc").unwrap_or(false) { files.push(p); }
                }
            }
        }
    }
    files.sort();
    assert_eq!(files.len(), 13, "expected 13 reson8 originals, found {}", files.len());
    let tmp_rsn = tmpdir("reson8-rsn");
    for f in &files {
        let stem = f.file_stem().unwrap().to_string_lossy().to_string();
        let base = tmp_rsn.join(format!("{}.rsn", stem));
        let o = Command::new(&py).arg(&oracle_abc).arg(f).arg("-o").arg(&base).output().unwrap();
        assert!(o.status.success(), "python abc2rsn {} failed: {}", stem, String::from_utf8_lossy(&o.stderr));
        // abc2rsn may suffix the tune number; find produced file(s)
        let produced: Vec<PathBuf> = std::fs::read_dir(&tmp_rsn).unwrap().flatten()
            .map(|e| e.path())
            .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(&stem) && p.extension().map(|x| x == "rsn").unwrap_or(false))
            .collect();
        assert_eq!(produced.len(), 1, "{}: expected 1 rsn from abc2rsn, found {:?}", stem, produced);
        compare_ly(&py, &oracle_ly, &produced[0], "reson8");
    }
    eprintln!("ly reson8: 13/13 byte-identical (+stderr) to Python rsn2ly");
}

fn ly_of(text: &str) -> (bool, String, String) {
    let tmp = tmpdir("feat");
    let src = tmp.join("t.rsn");
    std::fs::write(&src, text).unwrap();
    let out = tmp.join("t.ly");
    let o = Command::new(bin()).arg("ly").arg(&src).arg("-o").arg(&out).output().unwrap();
    let body = std::fs::read_to_string(&out).unwrap_or_default();
    (o.status.success(), body, String::from_utf8_lossy(&o.stderr).to_string())
}

#[test]
fn ly_feature_cases() {
    // pitch octaves / accidentals
    let (ok, ly, _) = ly_of("rsn 1.0\ntime 4/4\n| c2:4 c3:4 c4:4 c5:4 | c6:4 c#4:4 db4:4 c##4:4 | dbb4@2 r@2 |]\n");
    assert!(ok);
    for tok in ["c,4", "c4", "c'4", "c''4", "c'''4", "cs'4", "df'4", "css'4", "dff'2"] {
        assert!(ly.split_whitespace().any(|t| t == tok), "missing token {}", tok);
    }
    // key signature writes sounding alteration explicitly
    let (ok, ly, _) = ly_of("rsn 1.0\nkey G  time 4/4\n| f4@4 |\n");
    assert!(ok && ly.split_whitespace().any(|t| t == "fs'1") && ly.contains("\\key g \\major"), "key spelling");
    // tuplet group
    let (ok, ly, _) = ly_of("rsn 1.0\ntime 4/4\n| 3:2[c4 d4 e4] f4 g4 a4 |]\n");
    assert!(ok && ly.split_whitespace().collect::<Vec<_>>().join(" ").contains("\\tuplet 3/2 { c'8 d'8 e'8 }"), "tuplet");
    // volta repeats
    let (ok, ly, _) = ly_of("rsn 1.0\ntime 4/4\n|: c4 d4 e4 f4 |1 g4:4. a8 g2 :|2 f4@4 |]\n");
    assert!(ok);
    let norm = ly.split_whitespace().collect::<Vec<_>>().join(" ");
    let main_pos = norm.find("c'4 d'4 e'4 f'4").expect("main bar");
    let alt_pos = norm.find("\\alternative").expect("alternative");
    assert!(main_pos < alt_pos && alt_pos < norm.find("g'4.").unwrap() && norm.find("g'4.").unwrap() < norm.find("f'1").unwrap(), "volta order");
    // grace kinds
    let (ok, ly, _) = ly_of("rsn 1.0\ntime 4/4\n| \\grace[d4:16] c4:4 d4:4 e4:4 f4:4 | \\acc[d4:16] c4:4 d4:4 e4:4 f4:4 | \\app[d4:8] c4:4 d4:4 e4:4 f4:4 |]\n");
    assert!(ok);
    let norm = ly.split_whitespace().collect::<Vec<_>>().join(" ");
    for frag in ["\\grace { d'16 }", "\\acciaccatura { d'16 }", "\\appoggiatura { d'8 }"] {
        assert!(norm.contains(frag), "grace {}", frag);
    }
    // chordmode integration
    let (ok, ly, _) = ly_of("rsn 1.0\ntitle \"T\"\ntime 4/4\nch: | C@2 G7@2 |\n| c4@4 |]\n");
    assert!(ok && ly.split_whitespace().collect::<Vec<_>>().join(" ").contains("\\chordmode { <c e g> 2 <g b d' f'> 2"), "chordmode");
    // tab deferred warning text
    let (ok, _ly, err) = ly_of("rsn 1.0\ntime 4/4\npart gtr \"Guitar\"\nstaff gtr.std clef=treble8vb\nstaff gtr.tab clef=tab tuning=guitar of=gtr.std\ngtr.std: | e3@4 |]\ngtr.tab: | s@4 |]\n");
    assert!(ok && err.contains("tab/drums notation deferred") && err.contains("gtr.tab"), "tab warning: {}", err);
    // invalid input exit 1
    let tmp = tmpdir("bad");
    let src = tmp.join("bad.rsn");
    std::fs::write(&src, "rsn 1.0\ntime 4/4\n| c4:4 c4:4 c4:4 c4:4 c4:4 |]\n").unwrap();
    let o = Command::new(bin()).arg("ly").arg(&src).arg("-o").arg(tmp.join("x.ly")).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    // determinism: repeated runs byte-identical
    let tmp2 = tmpdir("det");
    let src2 = tmp2.join("t.rsn");
    std::fs::write(&src2, "rsn 1.0\ntime 4/4\n| c4 d4 e4 f4 |]\n").unwrap();
    let mut first: Option<Vec<u8>> = None;
    for k in 0..3 {
        let out = tmp2.join(format!("t{}.ly", k));
        let o = Command::new(bin()).arg("ly").arg(&src2).arg("-o").arg(&out).output().unwrap();
        assert!(o.status.success());
        let bytes = std::fs::read(&out).unwrap();
        if let Some(f) = &first { assert_eq!(*f, bytes, "run {} differs", k); } else { first = Some(bytes); }
    }
}

#[test]
fn pdf_renders_twinkle() {
    // Skip when lilypond is not on PATH.
    let pathvar = std::env::var_os("PATH").unwrap_or_default();
    let have_lily = std::env::split_paths(&pathvar).any(|d| d.join("lilypond").is_file());
    if !have_lily { eprintln!("SKIP: lilypond not on PATH"); return; }
    let Some(dir) = examples_dir() else { eprintln!("SKIP: oracle examples dir not found"); return; };
    let tmp = tmpdir("pdf");
    let out = tmp.join("1-twinkle.pdf");
    let o = Command::new(bin()).arg("pdf").arg(dir.join("1-twinkle.rsn")).arg("-o").arg(&out).output().unwrap();
    assert!(o.status.success(), "rsn pdf failed: {}", String::from_utf8_lossy(&o.stderr));
    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.len() > 10000, "pdf too small: {} bytes", bytes.len());
    assert!(bytes.starts_with(b"%PDF-"), "not a PDF");
    // Page count via pdfinfo when available.
    let have_pdfinfo = std::env::split_paths(&pathvar).any(|d| d.join("pdfinfo").is_file());
    if have_pdfinfo {
        let o = Command::new("pdfinfo").arg(&out).output().unwrap();
        let text = String::from_utf8_lossy(&o.stdout).to_string();
        let pages: i64 = text.lines()
            .find(|l| l.starts_with("Pages:"))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        assert!(pages >= 1, "pdfinfo pages: {}", pages);
        eprintln!("pdf twinkle: {} bytes, {} page(s) (pdfinfo)", bytes.len(), pages);
    }
}

#[test]
fn ly_chords_use_explicit_pitches_and_custom_namer() {
    // Regression: LilyPond 2.26 chordmode templates construct wrong
    // pitch sets (d:m -> root+9th only) and its default namer then
    // misnames every qualified chord (Dm -> "Dsus2"). The engine must
    // emit explicit pitch sets and name them with its own namer fed by
    // a per-song interval -> suffix table.
    let dir = tmpdir("chordnames");
    let rsn = dir.join("chords.rsn");
    std::fs::write(&rsn, "rsn 1.0\n---\ntitle: T\n---\nkey F  time 4/4  tempo 77\n\npart vocal \"Vocal Melody\"\nstaff vocal clef=treble\n\nvocal.ch: | Bbmaj7 | Dm | A7 | C6 | E7/B | F |\nvocal:    | R | R | R | R | R | R |\n").unwrap();
    let out = dir.join("chords.ly");
    let o = Command::new(bin()).arg("ly").arg(&rsn).arg("-o").arg(&out).output().unwrap();
    assert!(o.status.success(), "rsn ly failed: {}", String::from_utf8_lossy(&o.stderr));
    let ly = std::fs::read_to_string(&out).unwrap();
    assert!(ly.contains("rsn-chord-names"), "custom namer missing:\n{}", ly);
    assert!(ly.contains("(list 0 3 7) \"m\""), "minor table entry missing:\n{}", ly);
    assert!(ly.contains("(list 0 4 7 11) \"maj7\""), "maj7 table entry missing:\n{}", ly);
    assert!(ly.contains("<bf d' f' a'>"), "explicit Bbmaj7 pitches missing:\n{}", ly);
    assert!(ly.contains("<b, e gs b d'>"), "explicit E7/B pitches missing:\n{}", ly);
    assert!(!ly.contains("bf:maj7"), "template token leaked:\n{}", ly);
    assert!(!ly.contains("d:m"), "template token leaked:\n{}", ly);
}

#[test]
fn ly_staff_music_is_braced() {
    // Regression: single-voice staff music was emitted unbraced
    // (\new Staff \with {...} \clef ... <notes>), so LilyPond treated
    // each bar as a new implicit staff (PDF exploded vertically), and
    // in a chord staff every vocal bar became simultaneous at time 0.
    // Every staff's music must be one sequential { ... } expression.
    let dir = tmpdir("braced");
    let rsn = dir.join("two-staff.rsn");
    std::fs::write(&rsn, "rsn 1.0\n---\ntitle: T\n---\nkey F  time 4/4  tempo 77\n\npart vocal \"Vocal Melody\"\nstaff vocal clef=treble\npart ins \"Ins Melody\"\nstaff ins clef=treble\n\nvocal.ch: | Bbmaj7 | F |\nvocal:    | R | d4 f4 d4 f4 |\nins:      | a4 a4 a4 a4 | R |\n").unwrap();
    let out = dir.join("two-staff.ly");
    let o = Command::new(bin()).arg("ly").arg(&rsn).arg("-o").arg(&out).output().unwrap();
    assert!(o.status.success(), "rsn ly failed: {}", String::from_utf8_lossy(&o.stderr));
    let ly = std::fs::read_to_string(&out).unwrap();
    let braced_clefs = ly.matches("{ \\clef").count();
    assert_eq!(braced_clefs, 2, "each staff's music must be wrapped in braces with clef inside; got:\n{}", ly);
}
