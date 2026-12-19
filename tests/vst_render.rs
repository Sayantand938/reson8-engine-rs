#![cfg(feature = "vst")]
//! VST rendering through the rsn-vst-render helper. Runs only when
//! the `vst` feature is enabled and a VST3 plugin is installed at
//! /usr/lib/vst3/sfizz.vst3 (the sfizz sampler as a plugin); the
//! rendered content depends on that plugin's loaded library, so
//! assertions cover the pipeline (exit, WAV format/duration), not
//! the sound.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }
fn helper() -> &'static str { env!("CARGO_BIN_EXE_rsn-vst-render") }

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).env("RSN_CONFIG", "").output().unwrap()
}

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-vst-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sfizz_vst3() -> Option<PathBuf> {
    let p = PathBuf::from("/usr/lib/vst3/sfizz.vst3");
    if p.exists() { Some(p) } else { None }
}

fn examples_dir() -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cand = manifest.join("examples");
    if cand.join("1-twinkle.rsn").is_file() { Some(cand) } else { None }
}

fn wav_ok(path: &Path) -> (u32, usize) {
    // (sample_rate, frames) from a plain 16-bit PCM WAV.
    let b = std::fs::read(path).unwrap();
    assert!(b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE", "not a WAV: {:?}", path);
    let ch = u16::from_le_bytes([b[22], b[23]]) as usize;
    let rate = u32::from_le_bytes([b[24], b[25], b[26], b[27]]);
    let bits = u16::from_le_bytes([b[34], b[35]]);
    assert_eq!(bits, 16);
    let data_len = u32::from_le_bytes([b[40], b[41], b[42], b[43]]) as usize;
    (rate, data_len / (2 * ch.max(1)))
}

#[test]
fn vst_helper_renders_midi_to_wav() {
    let Some(plugin) = sfizz_vst3() else {
        eprintln!("SKIP vst helper: /usr/lib/vst3/sfizz.vst3 not installed");
        return;
    };
    let Some(ex) = examples_dir() else {
        eprintln!("SKIP vst helper: examples dir not found");
        return;
    };
    let dir = tmpdir("helper");
    let mid = dir.join("tw.mid");
    let o = run(&["midi", ex.join("1-twinkle.rsn").to_str().unwrap(), "-o", mid.to_str().unwrap()]);
    assert!(o.status.success(), "midi gen failed: {}", String::from_utf8_lossy(&o.stderr));
    let wav = dir.join("tw.wav");
    let o = Command::new(helper())
        .args(["--plugin", plugin.to_str().unwrap(), "--midi", mid.to_str().unwrap(),
               "--wav", wav.to_str().unwrap(), "--rate", "48000"])
        .env("RSN_CONFIG", "").output().unwrap();
    assert!(o.status.success(), "helper failed: {}", String::from_utf8_lossy(&o.stderr));
    let (rate, frames) = wav_ok(&wav);
    assert_eq!(rate, 48000);
    assert!(frames > 48000, "expected >1s of audio, got {} frames", frames);
}

#[test]
fn engine_impl_vst_single_and_stems() {
    let Some(plugin) = sfizz_vst3() else {
        eprintln!("SKIP vst engine: /usr/lib/vst3/sfizz.vst3 not installed");
        return;
    };
    let Some(ex) = examples_dir() else {
        eprintln!("SKIP vst engine: examples dir not found");
        return;
    };
    let dir = tmpdir("engine");
    let src = ex.join("1-twinkle.rsn");
    // Explicit --impl vst, helper found via sibling of the rsn binary
    // (cargo places both binaries in the same target dir for tests:
    // pass it explicitly to be location-independent).
    let out = dir.join("mix.wav");
    let o = Command::new(bin())
        .args(["audio", src.to_str().unwrap(), "-o", out.to_str().unwrap(),
               "--soundfont", plugin.to_str().unwrap(), "--impl", "vst"])
        .env("RSN_CONFIG", "").env("RSN_VST_RENDER", helper()).output().unwrap();
    assert!(o.status.success(), "engine vst mix failed: {}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(wav_ok(&out).0, 48000);

    // .vst3 extension inference (no --impl), through stems + mix-out.
    let sdir = dir.join("stems");
    let mix = dir.join("stemmix.wav");
    let o = Command::new(bin())
        .args(["audio", src.to_str().unwrap(), "--stems-dir", sdir.to_str().unwrap(),
               "--soundfont", plugin.to_str().unwrap(), "--mix-out", mix.to_str().unwrap()])
        .env("RSN_CONFIG", "").env("RSN_VST_RENDER", helper()).output().unwrap();
    assert!(o.status.success(), "engine vst stems failed: {}", String::from_utf8_lossy(&o.stderr));
    assert!(sdir.join("main.wav").is_file(), "stem missing");
    assert_eq!(std::fs::read(&mix).unwrap(), std::fs::read(sdir.join("main.wav")).unwrap(),
               "single-stem mix-out must equal the stem");
}