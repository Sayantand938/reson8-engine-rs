use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn run(args: &[&str]) -> Output { let mut c = Command::new(bin()); c.args(args); in_engine_cmd(c).output().unwrap() }
fn run_p(args: &[String]) -> Output { let mut c = Command::new(bin()); c.args(args); in_engine_cmd(c).output().unwrap() }

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-audio-stems-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn vst_helper() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RSN_VST_RENDER") {
        let pb = PathBuf::from(&p);
        if pb.is_file() { return Some(pb); }
    }
    if let Some(p) = option_env!("CARGO_BIN_EXE_rsn-vst-render") {
        let pb = PathBuf::from(p);
        if pb.is_file() { return Some(pb); }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let exe_name = if cfg!(windows) { "rsn-vst-render.exe" } else { "rsn-vst-render" };
            let cand = dir.join(exe_name);
            if cand.is_file() { return Some(cand); }
            if let Some(parent) = dir.parent() {
                let cand = parent.join(exe_name);
                if cand.is_file() { return Some(cand); }
            }
        }
    }
    {
        let exe_name = if cfg!(windows) { "rsn-vst-render.exe" } else { "rsn-vst-render" };
        let cand = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("debug").join(exe_name);
        if cand.is_file() { return Some(cand); }
    }
    let rsn_bin = PathBuf::from(bin());
    if let Some(dir) = rsn_bin.parent() {
        let exe_name = if cfg!(windows) { "rsn-vst-render.exe" } else { "rsn-vst-render" };
        let cand = dir.join(exe_name);
        if cand.is_file() { return Some(cand); }
    }
    if let Ok(p) = std::env::var("PATH") {
        for dir in std::env::split_paths(&p) {
            let cand = dir.join("rsn-vst-render");
            if cand.is_file() { return Some(cand); }
        }
    }
    None
}

fn in_engine_cmd(mut cmd: Command) -> Command {
    cmd.env("RSN_CONFIG", "");
    match vst_helper() {
        Some(h) => { cmd.env("RSN_VST_RENDER", h); }
        None => { cmd.env_remove("RSN_VST_RENDER"); }
    }
    cmd
}

/// VST3 plugin for rendering tests, only when the rsn-vst-render
/// helper is also available (engine-side VST works in default builds
/// via helper discovery, so this is a runtime guard, not a cfg gate).
fn test_plugin() -> Option<PathBuf> {
    vst_helper()?;
    if let Ok(p) = std::env::var("RSN_TEST_VST3") {
        let pb = PathBuf::from(p);
        if pb.exists() { return Some(pb); }
    }
    let pb = PathBuf::from("/usr/lib/vst3/sfizz.vst3");
    if pb.exists() { Some(pb) } else { None }
}

fn examples_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("RSN_EXAMPLES_DIR") {
        let p = PathBuf::from(d);
        if p.is_dir() { return Some(p); }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for cand in [manifest.join("examples"), manifest.parent()?.join("rsn").join("examples")] {
        if cand.is_dir() { return Some(cand); }
    }
    None
}

/// Minimal WAV checker (no deps): parse RIFF/fmt/data, decode samples,
/// return (sample_count, variance, max_abs). Non-silent => variance > 0.
fn wav_stats(path: &Path) -> (usize, f64, f64) {
    let b = std::fs::read(path).unwrap();
    assert!(b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE", "not a WAV: {:?}", path);
    let mut fmt: Option<(u16, u16, u16)> = None; // (audio_format, channels, bits)
    let mut data: Option<&[u8]> = None;
    let mut off = 12usize;
    while off + 8 <= b.len() {
        let id = &b[off..off + 4];
        let size = u32::from_le_bytes([b[off + 4], b[off + 5], b[off + 6], b[off + 7]]) as usize;
        let body_start = off + 8;
        let body_end = (body_start + size).min(b.len());
        if id == b"fmt " {
            let f = u16::from_le_bytes([b[body_start], b[body_start + 1]]);
            let ch = u16::from_le_bytes([b[body_start + 2], b[body_start + 3]]);
            let bits = u16::from_le_bytes([b[body_start + 14], b[body_start + 15]]);
            fmt = Some((f, ch, bits));
        } else if id == b"data" {
            data = Some(&b[body_start..body_end]);
        }
        off = body_end + (size % 2);
    }
    let (format, _ch, bits) = fmt.expect("WAV has no fmt chunk");
    let data = data.expect("WAV has no data chunk");
    let mut samples: Vec<f64> = vec![];
    match (format, bits) {
        (1, 16) => {
            for c in data.chunks_exact(2) { samples.push(i16::from_le_bytes([c[0], c[1]]) as f64); }
        }
        (1, 8) => {
            for &v in data { samples.push(v as f64 - 128.0); }
        }
        (3, 32) => {
            for c in data.chunks_exact(4) { samples.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64); }
        }
        _ => panic!("unsupported WAV format {} bits {}", format, bits),
    }
    assert!(!samples.is_empty(), "WAV has no samples: {:?}", path);
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let var = samples.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / samples.len() as f64;
    let max_abs = samples.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    (samples.len(), var, max_abs)
}

fn assert_non_silent_wav(path: &Path) {
    let len = std::fs::metadata(path).unwrap().len();
    assert!(len > 10_000, "stem WAV too small ({} bytes): {:?}", len, path);
    let (n, var, max_abs) = wav_stats(path);
    assert!(var > 0.0 && max_abs > 0.0, "stem WAV is silent (samples={}, var={}, max_abs={}): {:?}", n, var, max_abs, path);
}

struct StemLine { name: String, notes: usize, wav: PathBuf, bytes: u64 }

fn parse_manifest(stdout: &[u8]) -> Vec<StemLine> {
    let text = String::from_utf8_lossy(stdout);
    let mut out = vec![];
    for line in text.lines() {
        if !line.starts_with("stem\t") { continue; }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 5, "bad manifest line: {:?}", line);
        let notes: usize = f[2].strip_prefix("notes=").unwrap().parse().unwrap();
        let wav = PathBuf::from(f[3].strip_prefix("wav=").unwrap());
        let bytes: u64 = f[4].strip_prefix("bytes=").unwrap().parse().unwrap();
        out.push(StemLine { name: f[1].to_string(), notes, wav, bytes });
    }
    out
}

fn check_notes(rsn: &Path) -> usize {
    let o = run(&["midi", rsn.to_str().unwrap(), "--check"]);
    assert!(o.status.success(), "midi --check failed: {}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8_lossy(&o.stdout);
    // "<input>: valid; N notes, ..."
    text.split("valid; ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap()
}

fn wav_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "wav").unwrap_or(false))
        .collect();
    v.sort();
    v
}

const ONE_PART: &str = "rsn 1.0\ntitle \"Stems Smoke\"\nkey C time 4/4 tempo 100\n| c4 c4 g4 g4 | a4 a4 g4@2 |]\n";
const TWO_PARTS_INLINE: &str = "rsn 1.0\nkey C time 4/4 tempo 100\npart top \"Top\" instrument=53\nstaff top clef=treble\npart low \"Low\" instrument=33\nstaff low clef=bass\ntop: | c5 e5 g5 e5 |]\nlow: | c3 g2 c3 g2 |]\n";
const PIANO_2STAFF: &str = "rsn 1.0\nkey C time 3/4 tempo 100\npart pno \"Piano\" instrument=piano\nstaff pno.rh clef=treble\nstaff pno.lh clef=bass\npno.rh: | e5 g5 c6 |]\npno.lh: | c3 e3 g3 |]\n";

#[test]
fn stems_one_part_matches_mix_and_is_deterministic() {
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP stems_one_part: no sfizz.vst3 plugin / rsn-vst-render helper available");
        return;
    };
    let dir = tmpdir("onepart");
    let src = dir.join("one.rsn");
    std::fs::write(&src, ONE_PART).unwrap();
    let sf_s = sf.to_str().unwrap();

    // Mix render.
    let mix = dir.join("mix.wav");
    let o = run(&["audio", src.to_str().unwrap(), "-o", mix.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst"]);
    assert!(o.status.success(), "mix render failed: {}", String::from_utf8_lossy(&o.stderr));

    // Stems render: 1 part -> 1 stem.
    let sdir = dir.join("stems");
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", sdir.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst"]);
    assert!(o.status.success(), "stems render failed: {} {}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let stems = parse_manifest(&o.stdout);
    assert_eq!(stems.len(), 1, "expected 1 stem, manifest: {}", String::from_utf8_lossy(&o.stdout));
    assert_eq!(stems[0].name, "main");
    assert_eq!(stems[0].notes, check_notes(&src), "stem notes must equal mix notes");
    assert_eq!(stems[0].wav, sdir.join("main.wav"));
    assert_eq!(stems[0].bytes, std::fs::metadata(&stems[0].wav).unwrap().len());
    assert_non_silent_wav(&stems[0].wav);
    // Single-part stem MIDI is the mix MIDI, so with a deterministic
    // renderer the WAVs must be byte-identical.
    assert_eq!(std::fs::read(&stems[0].wav).unwrap(), std::fs::read(&mix).unwrap(), "single-part stem WAV must equal mix WAV");

    // Determinism: a second stems run produces identical WAV bytes.
    let sdir2 = dir.join("stems2");
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", sdir2.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst"]);
    assert!(o.status.success(), "stems rerun failed: {}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read(sdir.join("main.wav")).unwrap(), std::fs::read(sdir2.join("main.wav")).unwrap(), "stem WAVs differ between runs (non-deterministic renderer?)");
}

#[test]
fn stems_two_parts() {
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP stems_two_parts: no sfizz.vst3 plugin / rsn-vst-render helper available");
        return;
    };
    let dir = tmpdir("twoparts");
    let src = match examples_dir().map(|d| d.join("abc").join("voices.rsn")) {
        Some(p) if p.is_file() => p,
        _ => {
            let p = dir.join("two.rsn");
            std::fs::write(&p, TWO_PARTS_INLINE).unwrap();
            p
        }
    };
    let sf_s = sf.to_str().unwrap();
    let sdir = dir.join("stems");
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", sdir.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst"]);
    assert!(o.status.success(), "stems render failed: {} {}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let stems = parse_manifest(&o.stdout);
    assert_eq!(stems.len(), 2, "expected 2 stems, manifest: {}", String::from_utf8_lossy(&o.stdout));
    let files = wav_files(&sdir);
    assert_eq!(files.len(), 2, "expected 2 WAV files in {:?}", sdir);
    let total: usize = stems.iter().map(|s| s.notes).sum();
    assert_eq!(total, check_notes(&src), "stem note counts must sum to the mix note count");
    for s in &stems {
        assert!(s.notes > 0, "stem {} has no notes", s.name);
        assert!(s.wav.is_file(), "stem wav missing: {:?}", s.wav);
        assert_eq!(s.bytes, std::fs::metadata(&s.wav).unwrap().len());
        assert_non_silent_wav(&s.wav);
    }
    assert_ne!(std::fs::read(&stems[0].wav).unwrap(), std::fs::read(&stems[1].wav).unwrap(), "the two stems must differ from each other");
}

#[test]
fn stems_by_staff() {
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP stems_by_staff: no sfizz.vst3 plugin / rsn-vst-render helper available");
        return;
    };
    let dir = tmpdir("bystaff");
    let src = dir.join("piano.rsn");
    std::fs::write(&src, PIANO_2STAFF).unwrap();
    let sf_s = sf.to_str().unwrap();

    // By part: the 2-stave piano is one stem.
    let sdir = dir.join("bypart");
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", sdir.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst"]);
    assert!(o.status.success(), "by-part render failed: {}", String::from_utf8_lossy(&o.stderr));
    let stems = parse_manifest(&o.stdout);
    assert_eq!(stems.len(), 1);
    assert_eq!(stems[0].name, "pno");

    // By staff: one stem per staff, counts summing to the mix total.
    let sdir = dir.join("bystaff");
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", sdir.to_str().unwrap(), "--soundfont", sf_s, "--impl", "vst", "--by-staff"]);
    assert!(o.status.success(), "by-staff render failed: {}", String::from_utf8_lossy(&o.stderr));
    let stems = parse_manifest(&o.stdout);
    assert_eq!(stems.len(), 2, "manifest: {}", String::from_utf8_lossy(&o.stdout));
    let names: Vec<&str> = stems.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"pno-rh") && names.contains(&"pno-lh"), "unexpected stem names: {:?}", names);
    let total: usize = stems.iter().map(|s| s.notes).sum();
    assert_eq!(total, check_notes(&src));
    for s in &stems { assert_non_silent_wav(&s.wav); }
    assert_ne!(std::fs::read(&stems[0].wav).unwrap(), std::fs::read(&stems[1].wav).unwrap());
}

#[test]
fn stems_errors() {
    let dir = tmpdir("errors");
    let src = dir.join("one.rsn");
    std::fs::write(&src, ONE_PART).unwrap();
    let src_s = src.to_str().unwrap();
    let sf = test_plugin().map(|p| p.to_str().unwrap().to_string()).unwrap_or_else(|| "/nonexistent.vst3".to_string());

    // --stems-dir without --soundfont: exit 2 naming --soundfont.
    let sdir = dir.join("nostemsfont");
    let o = run(&["audio", src_s, "--stems-dir", sdir.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--soundfont"), "error must name --soundfont: {}", String::from_utf8_lossy(&o.stderr));

    // --soundfont-for with an unknown part: nonzero, naming the part, no WAVs written.
    let sdir = dir.join("unknownpart");
    let o = run_p(&vec![
        "audio".into(), src_s.into(), "--stems-dir".into(), sdir.to_str().unwrap().into(),
        "--soundfont".into(), sf.clone(), "--soundfont-for".into(), format!("nope={}", sf),
    ]);
    assert!(!o.status.success(), "unknown --soundfont-for part must fail");
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("nope") && err.contains("--soundfont-for"), "error must name the unknown part: {}", err);
    if sdir.exists() {
        assert!(wav_files(&sdir).is_empty(), "no stem WAVs may be written when a --soundfont-for part is unknown");
    }

    // --soundfont-for without PART=PATH shape.
    let o = run_p(&vec![
        "audio".into(), src_s.into(), "--stems-dir".into(), dir.join("badshape").to_str().unwrap().into(),
        "--soundfont".into(), sf.clone(), "--soundfont-for".into(), "noequals".into(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("PART=PATH"), "stderr: {}", String::from_utf8_lossy(&o.stderr));

    // Invalid --stem-names choice.
    let o = run_p(&vec![
        "audio".into(), src_s.into(), "--stems-dir".into(), dir.join("badnames").to_str().unwrap().into(),
        "--soundfont".into(), sf.clone(), "--stem-names".into(), "bogus".into(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--stem-names"), "stderr: {}", String::from_utf8_lossy(&o.stderr));

    // --stem-names part-id combined with --by-staff.
    let o = run_p(&vec![
        "audio".into(), src_s.into(), "--stems-dir".into(), dir.join("collide").to_str().unwrap().into(),
        "--soundfont".into(), sf, "--by-staff".into(), "--stem-names".into(), "part-id".into(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--by-staff"), "stderr: {}", String::from_utf8_lossy(&o.stderr));

    // Removed renderers: exit 2 naming only 'vst' as the choice.
    for bad in ["sfizz", "fluidsynth"] {
        let o = run_p(&vec![
            "audio".into(), src_s.into(), "--stems-dir".into(), dir.join(format!("badimpl{}", bad)).to_str().unwrap().into(),
            "--soundfont".into(), "/nonexistent.vst3".into(), "--impl".into(), bad.into(),
        ]);
        assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(err.contains("--impl") && err.contains(bad) && err.contains("choose from 'vst'"), "error must name --impl, value and 'vst' choice: {}", err);
    }
}
