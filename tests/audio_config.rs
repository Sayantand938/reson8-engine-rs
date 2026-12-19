use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn run_env(args: &[&str], cfg: &str) -> Output {
    let mut cmd = Command::new(bin());
    cmd.args(args).env("RSN_CONFIG", cfg);
    match vst_helper() {
        Some(h) => { cmd.env("RSN_VST_RENDER", h); }
        None => { cmd.env_remove("RSN_VST_RENDER"); }
    }
    cmd.output().unwrap()
}

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-audio-config-{}-{}", std::process::id(), name));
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
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP audio_config: no sfizz.vst3 plugin / rsn-vst-render helper available");
        return;
    };
    let dir = tmpdir("cfgfile");
    let src = dir.join("two.rsn");
    std::fs::write(&src, TWO_PARTS).unwrap();
    let cfg = dir.join("config.toml");
    std::fs::write(&cfg, format!(
        "[defaults]\nimpl = \"vst\"\n\n[instruments.gm]\nimpl = \"vst\"\nsoundfont = \"{}\"\n\n[parts]\ntop = \"gm\"\nlow = \"gm\"\n",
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
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP audio_config: no sfizz.vst3 plugin / rsn-vst-render helper available");
        return;
    };
    let dir = tmpdir("header");
    let src = dir.join("one.rsn");
    std::fs::write(&src, format!(
        "rsn 1.0\n---\ntitle: \"Header\"\naudio.main.soundfont: {}\naudio.main.impl: vst\n---\nkey C time 4/4 tempo 100\n| c4 c4 g4 g4 | a4 a4 g4@2 |]\n",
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
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP audio_config: no sfizz.vst3 plugin / rsn-vst-render helper available");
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
        "--impl", "vst",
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
        "--soundfont", "/nonexistent.vst3",
        "--impl-for", "top=bogus",
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("--impl-for") && err.contains("bogus"), "error must name --impl-for and the value: {}", err);

    // --mix-out without --stems-dir: exit 2.
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--soundfont", "/nonexistent.vst3",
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

    // Removed renderers: --impl sfizz/fluidsynth and --impl-for fluidsynth
    // fail exit 2 with only 'vst' offered.
    for bad in ["sfizz", "fluidsynth"] {
        let o = run_env(&[
            "audio", src.to_str().unwrap(),
            "--stems-dir", sdir.to_str().unwrap(),
            "--soundfont", "/nonexistent.vst3",
            "--impl", bad,
        ], "");
        assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(err.contains("--impl") && err.contains(bad) && err.contains("choose from 'vst'"), "error must name --impl, value and 'vst' choice: {}", err);
    }
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--soundfont", "/nonexistent.vst3",
        "--impl-for", "top=fluidsynth",
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("--impl-for") && err.contains("fluidsynth") && err.contains("choose from 'vst'"), "error must name --impl-for, value and 'vst' choice: {}", err);

    // Global-config instrument with a removed impl: exit 2 at resolve time.
    let bad_impl_cfg = dir.join("badimpl.toml");
    std::fs::write(&bad_impl_cfg, "[instruments.gm]\nimpl = \"sfizz\"\nsoundfont = \"/nonexistent.vst3\"\n\n[parts]\ntop = \"gm\"\nlow = \"gm\"\n").unwrap();
    let o = run_env(&[
        "audio", src.to_str().unwrap(),
        "--stems-dir", sdir.to_str().unwrap(),
        "--config", bad_impl_cfg.to_str().unwrap(),
    ], "");
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("sfizz") && err.contains("choose from 'vst'"), "error must name the invalid impl and 'vst' choice: {}", err);
}

#[test]
fn explicit_soundfont_still_gets_config_preset() {
    // Regression: passing --soundfont explicitly suppressed the config
    // preset in both single and stems resolution, so the VST helper
    // rendered the plugin's empty default patch (silence, exit 0).
    let dir = tmpdir("presetx");
    let helper = dir.join("fake-helper.sh");
    std::fs::write(&helper, "#!/bin/sh\necho \"$@\" >> \"$FAKE_HELPER_LOG\"\nprev=\"\"\nout=\"\"\nfor a in \"$@\"; do if [ \"$prev\" = \"--wav\" ]; then out=\"$a\"; fi; prev=\"$a\"; done\ncp \"$FAKE_WAV\" \"$out\"\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Minimal valid WAV (44-byte header, no frames) for the fake helper.
    let mut wav: Vec<u8> = vec![];
    wav.extend_from_slice(b"RIFF"); wav.extend_from_slice(&36u32.to_le_bytes());
    wav.extend_from_slice(b"WAVE"); wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); wav.extend_from_slice(&48000u32.to_le_bytes());
    wav.extend_from_slice(&96000u32.to_le_bytes()); wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes()); wav.extend_from_slice(b"data");
    wav.extend_from_slice(&0u32.to_le_bytes());
    let blank = dir.join("blank.wav");
    std::fs::write(&blank, &wav).unwrap();
    std::fs::write(dir.join("preset-state.bin"), b"fake").unwrap();
    let plugin = dir.join("plugin.vst3");
    std::fs::write(&plugin, b"fake").unwrap();
    let cfg = dir.join("cfg.toml");
    std::fs::write(&cfg, format!("[defaults]\npreset = \"~/preset-state.bin\"\n\n[instruments.gm]\nimpl = \"vst\"\nsoundfont = \"{}\"\npreset = \"~/preset-state.bin\"\n\n[parts]\nmain = \"gm\"\n", plugin.display())).unwrap();
    let src = dir.join("one.rsn");
    std::fs::write(&src, "rsn 1.0\n---\ntitle: \"T\"\n---\nkey C time 4/4 tempo 100\n| c4 c4 g4 g4 |]\n").unwrap();
    let log = dir.join("helper-args.log");
    let run = |args: &[&str]| -> Output {
        Command::new(bin()).args(args)
            .env("RSN_CONFIG", cfg.to_str().unwrap())
            .env("RSN_VST_RENDER", helper.to_str().unwrap())
            .env("FAKE_HELPER_LOG", log.to_str().unwrap())
            .env("FAKE_WAV", blank.to_str().unwrap())
            .env("HOME", dir.to_str().unwrap())
            .output().unwrap()
    };
    let o = run(&["audio", src.to_str().unwrap(), "-o", dir.join("out.wav").to_str().unwrap(), "--soundfont", plugin.to_str().unwrap(), "--impl", "vst"]);
    assert!(o.status.success(), "single render failed: {}", String::from_utf8_lossy(&o.stderr));
    let o = run(&["audio", src.to_str().unwrap(), "--stems-dir", dir.join("stems").to_str().unwrap(), "--soundfont", plugin.to_str().unwrap(), "--impl", "vst"]);
    assert!(o.status.success(), "stems render failed: {}", String::from_utf8_lossy(&o.stderr));
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    let expect = format!("--preset {}", dir.join("preset-state.bin").display());
    assert!(logged.contains(&expect), "helper must receive the config preset even with explicit --soundfont; argv:\n{}", logged);

    // But a config preset paired with a different plugin must NOT be
    // forced onto an explicitly chosen different plugin.
    let other = dir.join("sfizz.vst3");
    std::fs::write(&other, b"fake").unwrap();
    let decent = dir.join("DecentSampler.vst3");
    std::fs::write(&decent, b"fake").unwrap();
    let cfg2 = dir.join("cfg2.toml");
    std::fs::write(&cfg2, format!("[defaults]\nsoundfont = \"{}\"\npreset = \"~/preset-state.bin\"\n", decent.display())).unwrap();
    std::fs::write(&log, "").unwrap();
    let o = Command::new(bin()).args(["audio", src.to_str().unwrap(), "-o", dir.join("out2.wav").to_str().unwrap(), "--soundfont", other.to_str().unwrap(), "--impl", "vst"])
        .env("RSN_CONFIG", cfg2.to_str().unwrap())
        .env("RSN_VST_RENDER", helper.to_str().unwrap())
        .env("FAKE_HELPER_LOG", log.to_str().unwrap())
        .env("FAKE_WAV", blank.to_str().unwrap())
        .env("HOME", dir.to_str().unwrap())
        .output().unwrap();
    assert!(o.status.success(), "mismatched-plugin render failed: {}", String::from_utf8_lossy(&o.stderr));
    let logged2 = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(!logged2.contains("--preset"), "preset paired with a different plugin must not be passed; argv:\n{}", logged2);
}

#[test]
fn audio_post_flags_reverb_and_loudnorm() {
    // --reverb/--loudnorm post-process only the final mix (stems stay
    // dry and byte-identical); invalid values and stems-without-mix
    // are exit 2. Uses the fake-helper pattern with a real sine WAV.
    let dir = tmpdir("postflags");
    let helper = dir.join("fake-helper.sh");
    std::fs::write(&helper, "#!/bin/sh\nprev=\"\"\nout=\"\"\nfor a in \"$@\"; do if [ \"$prev\" = \"--wav\" ]; then out=\"$a\"; fi; prev=\"$a\"; done\ncp \"$FAKE_WAV\" \"$out\"\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut wav: Vec<u8> = vec![];
    let mut samples: Vec<i16> = vec![];
    for i in 0..48000i64 {
        let v = (0.25 * (2.0 * std::f64::consts::PI * 440.0 * i as f64 / 48000.0).sin() * 32767.0).round() as i16;
        samples.push(v);
    }
    let data_len = (samples.len() * 2) as u32;
    wav.extend_from_slice(b"RIFF"); wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE"); wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); wav.extend_from_slice(&48000u32.to_le_bytes());
    wav.extend_from_slice(&96000u32.to_le_bytes()); wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes()); wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in &samples { wav.extend_from_slice(&s.to_le_bytes()); }
    let fake = dir.join("fake.wav");
    std::fs::write(&fake, &wav).unwrap();
    let plugin = dir.join("plugin.vst3");
    std::fs::write(&plugin, b"fake").unwrap();
    let src = dir.join("one.rsn");
    std::fs::write(&src, "rsn 1.0\n---\ntitle: \"T\"\n---\nkey C time 4/4 tempo 100\n| c4 c4 g4 g4 |]\n").unwrap();
    let src_s = src.to_str().unwrap();
    let plugin_s = plugin.to_str().unwrap();
    let run = |args: &[&str]| -> Output {
        Command::new(bin()).args(args)
            .env("RSN_CONFIG", "")
            .env("RSN_VST_RENDER", helper.to_str().unwrap())
            .env("FAKE_WAV", fake.to_str().unwrap())
            .output().unwrap()
    };
    let o = run(&["audio", src_s, "--reverb", "2"]);
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--reverb"));
    let o = run(&["audio", src_s, "--loudnorm", "abc"]);
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--loudnorm"));
    let o = run(&["audio", src_s, "--stems-dir", dir.join("s0").to_str().unwrap(), "--soundfont", plugin_s, "--impl", "vst", "--reverb", "0.3"]);
    assert_eq!(o.status.code(), Some(2), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--mix-out"));
    // Single render: reverb pads a 1s tail, loudnorm caps the peak.
    let outwav = dir.join("out.wav");
    let o = run(&["audio", src_s, "-o", outwav.to_str().unwrap(), "--soundfont", plugin_s, "--impl", "vst", "--reverb", "0.32", "--loudnorm", "-14"]);
    assert!(o.status.success(), "single post render failed: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stdout).contains("post\t"), "post line missing: {}", String::from_utf8_lossy(&o.stdout));
    let (frames, max_abs) = wav_frames(&outwav);
    assert_eq!(frames, 96000, "reverb tail padding");
    assert!(max_abs > 0 && max_abs <= 30000, "post peak out of bounds: {}", max_abs);
    let out_bytes = std::fs::read(&outwav).unwrap();
    assert!(out_bytes[44 + 96000..].iter().any(|b| *b != 0), "reverb tail silent");
    // Stems: dry stem byte-identical; mix post-processed (= form).
    let sdir = dir.join("stems");
    let mix = dir.join("mix.wav");
    let o = run(&["audio", src_s, "--stems-dir", sdir.to_str().unwrap(), "--soundfont", plugin_s, "--impl", "vst", "--mix-out", mix.to_str().unwrap(), "--loudnorm=-20"]);
    assert!(o.status.success(), "stems post render failed: {}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read(sdir.join("main.wav")).unwrap(), wav, "stem must stay dry");
    let (mframes, mmax) = wav_frames(&mix);
    assert_eq!(mframes, 48000, "loudnorm-only must preserve length");
    assert!(mmax > 0 && mmax <= 30000, "mix post peak out of bounds: {}", mmax);
    assert_ne!(std::fs::read(&mix).unwrap(), wav, "mix must be post-processed");
}
