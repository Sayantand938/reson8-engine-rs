use std::path::{Path, PathBuf};
use std::process::Command;

fn oracle_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("RSN_EXAMPLES_DIR") { let p = PathBuf::from(d); if p.is_dir() { return Some(p); } }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for cand in [manifest.join("examples"), manifest.parent()?.join("rsn").join("examples")] { if cand.is_dir() { return Some(cand); } }
    None
}
fn oracle_root() -> Option<PathBuf> { oracle_dir().map(|d| d.parent().unwrap().to_path_buf()) }
fn python_exe() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RSN_PYTHON") { let pb = PathBuf::from(&p); if pb.is_file() { return Some(pb); } }
    let cand = PathBuf::from("/tmp/opencode/rsn-venv/bin/python");
    if cand.is_file() { Some(cand) } else { None }
}
fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-abcgolden-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&d).unwrap(); d
}
fn run(bin: &Path, args: &[&str]) -> std::process::Output { Command::new(bin).args(args).output().unwrap() }
fn note_count(bin: &Path, rsn: &Path) -> Option<String> {
    let o = Command::new(bin).args(["midi"]).arg(rsn).arg("--check").output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout).to_string();
    s.split(" notes").next().and_then(|h| h.rsplit(' ').next().map(|x| x.to_string())).filter(|x| x.chars().all(|c| c.is_ascii_digit()))
}
fn rsn_files(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() { let p = e.path(); let n = p.file_name().unwrap().to_string_lossy().to_string();
            if n.starts_with(prefix) && n.ends_with(".rsn") { v.push(p); } }
    }
    v.sort(); v
}

#[test]
fn abc_examples_byte_identical() {
    let Some(dir) = oracle_dir() else { eprintln!("SKIP: oracle examples dir not found"); return; };
    let abc_dir = dir.join("abc");
    let bin = PathBuf::from(env!("CARGO_BIN_EXE_rsn"));
    let tmp = tmpdir("examples");
    let mut abc_files: Vec<PathBuf> = vec![];
    for e in std::fs::read_dir(&abc_dir).unwrap().flatten() { let p = e.path(); if p.extension().map(|x| x == "abc").unwrap_or(false) { abc_files.push(p); } }
    abc_files.sort();
    assert_eq!(abc_files.len(), 11, "expected 11 example .abc files");
    let mut checked = 0;
    for f in &abc_files {
        let stem = f.file_stem().unwrap().to_string_lossy().to_string();
        let base = tmp.join(format!("{}.rsn", stem));
        let o = run(&bin, &["abc", f.to_str().unwrap(), "-o", base.to_str().unwrap()]);
        assert!(o.status.success(), "rsn abc {} failed: {}", stem, String::from_utf8_lossy(&o.stderr));
        let produced = rsn_files(&tmp, &stem);
        assert!(!produced.is_empty(), "{}: no output produced", stem);
        let expected: Vec<PathBuf> = {
            let mut v = vec![];
            for e in std::fs::read_dir(&abc_dir).unwrap().flatten() { let p = e.path(); let n = p.file_name().unwrap().to_string_lossy().to_string();
                if (n == format!("{}.rsn", stem) || n.starts_with(&format!("{}-", stem))) && p.extension().map(|x| x == "rsn").unwrap_or(false) { v.push(p); } }
            v
        };
        assert_eq!(produced.len(), expected.len(), "{}: produced {} files, expected {}", stem, produced.len(), expected.len());
        for p in &produced {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let want = abc_dir.join(&name);
            assert!(want.is_file(), "{}: no committed golden {}", stem, name);
            let got = std::fs::read(p).unwrap(); let exp = std::fs::read(&want).unwrap();
            assert_eq!(got, exp, "{}: {} differs from committed golden", stem, name);
            assert_eq!(note_count(&bin, p), note_count(&bin, &want), "{}: note count differs", name);
            checked += 1;
        }
        let _ = Path::new("");
    }
    eprintln!("abc examples: {}/13 tune files byte-identical", checked);
    assert_eq!(checked, 13);
}fn compare_group(tag: &str, files: &[PathBuf], py: &Path, oracle_py: &Path) {
    let bin = PathBuf::from(env!("CARGO_BIN_EXE_rsn"));
    let tmp_py = tmpdir(&format!("{}-py", tag));
    let tmp_rs = tmpdir(&format!("{}-rs", tag));
    for f in files {
        let stem = f.file_stem().unwrap().to_string_lossy().to_string();
        let py_base = tmp_py.join(format!("{}.py.rsn", stem));
        let rs_base = tmp_rs.join(format!("{}.rs.rsn", stem));
        let po = Command::new(py).arg(oracle_py).arg(f).arg("-o").arg(&py_base).output().unwrap();
        let ro = run(&bin, &["abc", f.to_str().unwrap(), "-o", rs_base.to_str().unwrap()]);
        assert_eq!(po.status.code(), ro.status.code(), "{}: exit codes differ py={:?} rs={:?} pyerr={} rserr={}", stem, po.status.code(), ro.status.code(), String::from_utf8_lossy(&po.stderr), String::from_utf8_lossy(&ro.stderr));
        assert_eq!(po.stderr, ro.stderr, "{}: stderr differs\npy:\n{}\nrs:\n{}", stem, String::from_utf8_lossy(&po.stderr), String::from_utf8_lossy(&ro.stderr));
        let py_files = rsn_files(&tmp_py, &format!("{}.py", stem));
        let rs_files = rsn_files(&tmp_rs, &format!("{}.rs", stem));
        assert_eq!(py_files.len(), rs_files.len(), "{}: tune file counts differ", stem);
        for (pf, rf) in py_files.iter().zip(rs_files.iter()) {
            let pnb = pf.file_name().unwrap().to_string_lossy().replace(".py", ".rs");
            assert_eq!(pnb, rf.file_name().unwrap().to_string_lossy().to_string(), "{}: output names differ", stem);
            let got = std::fs::read(rf).unwrap(); let exp = std::fs::read(pf).unwrap();
            assert_eq!(got, exp, "{}: RSN bytes differ", stem);
            assert_eq!(note_count(&bin, rf), note_count(&bin, pf), "{}: note counts differ via rsn midi", stem);
        }
    }
}

#[test]
fn abc_fixtures_match_python_oracle() {
    let (Some(root), Some(py)) = (oracle_root(), python_exe()) else { eprintln!("SKIP: oracle root or python venv not found"); return; };
    let bin = PathBuf::from(env!("CARGO_BIN_EXE_rsn")); let _ = bin;
    let oracle_py = root.join("abc2rsn.py");
    if !oracle_py.is_file() { eprintln!("SKIP: abc2rsn.py not found"); return; }
    let dir = root.join("tests").join("fixtures").join("abc");
    let mut files: Vec<PathBuf> = vec![];
    for e in std::fs::read_dir(&dir).unwrap().flatten() { let p = e.path(); if p.extension().map(|x| x == "abc").unwrap_or(false) { files.push(p); } }
    files.sort();
    assert_eq!(files.len(), 7, "expected 7 abc fixtures");
    compare_group("fixtures", &files, &py, &oracle_py);
    eprintln!("abc fixtures: 7/7 files byte-identical to Python oracle");
}

#[test]
fn abc_reson8_originals_match_python_oracle() {
    let (Some(root), Some(py)) = (oracle_root(), python_exe()) else { eprintln!("SKIP: oracle root or python venv not found"); return; };
    let oracle_py = root.join("abc2rsn.py");
    if !oracle_py.is_file() { eprintln!("SKIP: abc2rsn.py not found"); return; }
    let songs = root.parent().map(|p| p.join("reson8-studio").join("songs")).unwrap_or_else(|| PathBuf::from("/home/sayantan/Projects/reson8-studio/songs"));
    let songs = if songs.is_dir() { songs } else { PathBuf::from("/home/sayantan/Projects/reson8-studio/songs") };
    if !songs.is_dir() { eprintln!("SKIP: reson8 songs dir not found at {:?}", songs); return; }
    let mut files: Vec<PathBuf> = vec![];
    if let Ok(rd) = std::fs::read_dir(&songs) {
        for e in rd.flatten() {
            let abc = e.path().join("abc");
            if let Ok(rd2) = std::fs::read_dir(&abc) { for e2 in rd2.flatten() { let p = e2.path(); if p.extension().map(|x| x == "abc").unwrap_or(false) { files.push(p); } } }
        }
    }
    files.sort();
    if files.is_empty() { eprintln!("SKIP: no reson8 abc originals found"); return; }
    assert_eq!(files.len(), 13, "expected 13 reson8 originals, found {}", files.len());
    compare_group("reson8", &files, &py, &oracle_py);
    eprintln!("abc reson8: 13/13 files byte-identical to Python oracle");
}

#[test]
fn abc_cli_flags() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let tmp = tmpdir("cli");
    let src = tmp.join("t.abc");
    std::fs::write(&src, "X:1\nT:Smoke\nM:4/4\nL:1/4\nK:C\nC D E F|]\nX:2\nT:Second\nM:4/4\nL:1/4\nK:G\nB,2 A2|]\n").unwrap();
    // --stdout single tune via --tune
    let o = Command::new(bin).args(["abc"]).arg(&src).arg("--tune").arg("2").arg("--stdout").output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stdout).contains("Second"));
    // --tune missing -> exit 1
    let o = Command::new(bin).args(["abc"]).arg(&src).arg("--tune").arg("99").arg("--stdout").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    // missing input file -> exit 2
    let o = Command::new(bin).args(["abc"]).arg(tmp.join("nope.abc")).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    // default naming: <name>-<tune>.rsn for multi-tune (copy src to cwd tmp)
    let o = Command::new(bin).arg("abc").arg(&src).current_dir(&tmp).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(tmp.join("t-1.rsn").is_file() && tmp.join("t-2.rsn").is_file(), "default naming for multi-tune");
    // --midi writes .mid alongside
    let single = tmp.join("s.abc");
    std::fs::write(&single, "X:1\nT:One\nM:4/4\nL:1/4\nK:C\nC D E F|]\n").unwrap();
    let o = Command::new(bin).args(["abc"]).arg(&single).arg("--midi").current_dir(&tmp).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(tmp.join("s.rsn").is_file() && tmp.join("s.mid").is_file());
}