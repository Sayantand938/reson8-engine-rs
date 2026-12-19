use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn run_env(args: &[&str], cfg: &str) -> Output {
    Command::new(bin()).args(args).env("RSN_CONFIG", cfg).output().unwrap()
}

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-audio-config-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn test_soundfont() -> Option<PathBuf> {
    let on_path = std::env::var("PATH").map(|p| {
        std::env::split_paths(&p).any(|d| d.join("fluidsynth").is_file())
    }).unwrap_or(false);
    if !on_path { return None; }
    if let Ok(p) = std::env::var("RSN_TEST_SOUNDFONT") {
        let pb = PathBuf::from(p);
        if pb.is_file() { return Some(pb); }
    }
    for cand in ["/usr/share/soundfonts/FluidR3_GM.sf2", "/usr/share/soundfonts/FluidR3_GS.sf2"] {
        let pb = PathBuf::from(cand);
        if pb.is_file() { return Some(pb); }
    }
    None
}

fn wav_frames(path: &Path) -> (usize, usize) {
    // Returns (frames, max_abs_sample).
    let b = std::fs::read(path).unwrap();
    assert!(b.len() > 44 && &b[0..4] == b"RIFF", "not a WAV: {:?}", path);
    let mut channels = 0usize;
    let mut bits = 0u16;
    let mut data: Option<&[u8]> = None;
    let mut off = 12usize;
    while off + 8 <= b.len() {
        let id = &b[off..off + 4];
        let size = u32::from_le_bytes([b[off + 4], b[off + 5], b[off + 6], b[off + 7]]) as usize;
        let body_start = off + 8;
        let body_end = (body_start + size).min(b.len());
        if id == b"fmt " {
            channels = u16::from_le_bytes([b[body_start + 2], b[body_start + 3]]) as usize;
            bits = u16::from_le_bytes([b[body_start + 14], b[body_start + 15]]);
        } else if id == b"data" {
            data = Some(&b[body_start..body_end]);
        }
        off = body_end + (size % 2);
    }
    let data = data.expect("WAV has no data chunk");
    assert_eq!(bits, 16, "expected 16-bit WAV: {:?}", path);
    assert!(channels > 0);
    let frame_bytes = 2 * channels;
    let frames = data.len() / frame_bytes;
    let max_abs = data
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs() as usize)
        .max()
        .unwrap_or(0);
    (frames, max_abs)
}

const TWO_PARTS: &str = "rsn 1.0\nkey C time 4/4 tempo 100\npart top \"Top\" instrument=53\nstaff top clef=treble\npart low \"Low\" instrument=33\nstaff low clef=bass\ntop: | c5 e5 g5 e5 |]\nlow: | c3 g2 c3 g2 |]\n";

#[test]
fn config_file_supplies_soundfont_and_parts() {
    let Some(sf) = test_soundfont() else {
        eprintln!("SKIP audio_config: no fluidsynth/.sf2 available");
        return;
    };
    let dir = tmpdir("cfgfile");
    let src = dir.join("two.rsn");
    std::fs::write(&src, TWO_PARTS).unwrap();
    let cfg = dir.join("config.toml");
    std::fs::write(&cfg, format!(
        "[defaults]\nimpl = \"fluidsynth\"\n\n[instruments.gm]\nimpl = \"fluidsynth\"\nsoundfont = \"{}\"\n\n[parts]\ntop = \"gm\"\nlow = \"gm\"\n",
        sf.display()
    )).unwrap();
    let sdir = dir.join("stems");
    // No --soundfont on the command line: the config file must supply it.
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--config", cfg.to_str().unwrap(),
    ], "");
    assert!(o.status.success(), "config stems render failed: {}", String::from_utf8_lossy(&o.stderr));
    for stem in ["top", "low"] {
        let wav = sdir.join(format!("{}.wav", stem));
        assert!(wav.is_file(), "stem missing: {:?}", wav);
        let (_, max_abs) = wav_frames(&wav);
        assert!(max_abs > 0, "stem is silent: {:?}", wav);
    }
}

#[test]
fn rsn_header_audio_soundfont_supplies_font() {
    let Some(sf) = test_soundfont() else {
        eprintln!("SKIP audio_config: no fluidsynth/.sf2 available");
        return;
    };
    let dir = tmpdir("header");
    let src = dir.join("one.rsn");
    std::fs::write(&src, format!(
        "rsn 1.0\n---\ntitle: \"Header\"\naudio.main.soundfont: {}\naudio.main.impl: fluidsynth\n---\nkey C time 4/4 tempo 100\n| c4 c4 g4 g4 | a4 a4 g4@2 |]\n",
        sf.display()
    )).unwrap();
    let sdir = dir.join("stems");
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
    ], "");
    assert!(o.status.success(), "header stems render failed: {}", String::from_utf8_lossy(&o.stderr));
    let wav = sdir.join("main.wav");
    assert!(wav.is_file(), "stem missing: {:?}", wav);
    assert!(wav_frames(&wav).1 > 0, "stem is silent");
}

#[test]
fn mix_out_sums_stems_with_gains() {
    let Some(sf) = test_soundfont() else {
        eprintln!("SKIP audio_config: no fluidsynth/.sf2 available");
        return;
    };
    let dir = tmpdir("mixout");
    let src = dir.join("two.rsn");
    std::fs::write(&src, TWO_PARTS).unwrap();
    let sdir = dir.join("stems");
    let mix = dir.join("final.wav");
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--soundfont", sf.to_str().unwrap(),
        "--impl", "fluidsynth",
        "--gain-for", "top=0.5",
        "--gain-for", "low=0.25",
        "--mix-out", mix.to_str().unwrap(),
    ], "");
    assert!(o.status.success(), "mix-out render failed: {}", String::from_utf8_lossy(&o.stderr));
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.contains("mix\t"), "manifest must name the mix: {}", stdout);
    let (mix_frames, mix_max) = wav_frames(&mix);
    assert!(mix_max > 0, "mix is silent");
    let stem_frames = ["top", "low"].iter().map(|s| wav_frames(&sdir.join(format!("{}.wav", s))).0).max().unwrap();
    assert_eq!(mix_frames, stem_frames, "mix length must equal the longest stem");
}

#[test]
fn impl_for_and_mix_out_validation() {
    let dir = tmpdir("validate");
    let src = dir.join("two.rsn");
    std::fs::write(&src, TWO_PARTS).unwrap();
    let sdir = dir.join("stems");

    // --impl-for with an unknown engine: exit 2 naming --impl-for.
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--soundfont", "/nonexistent.sf2",
        "--impl-for", "top=bogus",
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("--impl-for") && err.contains("bogus"), "error must name --impl-for and the value: {}", err);

    // --mix-out without --stems-dir: exit 2.
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--soundfont", "/nonexistent.sf2",
        "--mix-out", dir.join("final.wav").to_str().unwrap(),
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--mix-out"), "error must name --mix-out");

    // Malformed config file: exit 2 naming the config path.
    let bad_cfg = dir.join("bad.toml");
    std::fs::write(&bad_cfg, "this is not toml at all\n").unwrap();
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--config", bad_cfg.to_str().unwrap(),
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("bad.toml"), "error must name the config file");
}