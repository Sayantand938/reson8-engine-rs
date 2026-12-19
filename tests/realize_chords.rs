use std::path::{Path, PathBuf};
use std::process::Command;
use rsn::convert::Converter;

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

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

fn test_plugin() -> Option<PathBuf> {
    vst_helper()?;
    if let Ok(p) = std::env::var("RSN_TEST_VST3") {
        let pb = PathBuf::from(p);
        if pb.exists() { return Some(pb); }
    }
    let pb = PathBuf::from("/usr/lib/vst3/sfizz.vst3");
    if pb.exists() { Some(pb) } else { None }
}

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rsn-realize-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const SYNTH: &str = "rsn 1.0\ntitle \"Chords Test\"\nkey C time 4/4 tempo 120\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C@4 | F _ C _ |   |\nvocal: | \\f c4 c4 c4 c4 | c4 c4 c4 c4 | R |]\n";
// C@4 = 1 segment x 3 notes; F _ C _ = 2 segments x 3; empty bar = rest.
const SYNTH_CHORD_NOTES: usize = 9;
const SYNTH_VOCAL_NOTES: usize = 8;

fn check_notes(rsn: &Path, realize: bool) -> usize {
    let mut cmd = Command::new(bin());
    cmd.arg("midi").arg(rsn).arg("--check");
    if realize { cmd.arg("--realize-chords"); }
    let o = cmd.output().unwrap();
    assert!(o.status.success(), "midi --check failed: {}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8_lossy(&o.stdout);
    text.split("valid; ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn realize_chords_synthetic_stems() {
    let dir = tmpdir("synth");
    let src = dir.join("t.rsn");
    std::fs::write(&src, SYNTH).unwrap();
    // Flag off (default): only the vocal part/stem exists.
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    let off = conv.convert_stems(false).unwrap();
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].0.part_id, "vocal");
    assert_eq!(off[0].0.notes, SYNTH_VOCAL_NOTES);
    // Flag on: vocal-chords part with the expected notes.
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    conv.set_realize_chords(true);
    let on = conv.convert_stems(false).unwrap();
    assert_eq!(on.len(), 2);
    assert_eq!(on[0].0.part_id, "vocal");
    assert_eq!(on[0].0.notes, SYNTH_VOCAL_NOTES);
    assert_eq!(on[1].0.part_id, "vocal-chords");
    assert_eq!(on[1].0.name, "Chords");
    assert_eq!(on[1].0.notes, SYNTH_CHORD_NOTES);
}

#[test]
fn realize_chords_cli_off_is_byte_identical() {
    let dir = tmpdir("cli");
    let src = dir.join("t.rsn");
    std::fs::write(&src, SYNTH).unwrap();
    let off1 = dir.join("off1.mid");
    let off2 = dir.join("off2.mid");
    let on = dir.join("on.mid");
    for out in [&off1, &off2] {
        let s = Command::new(bin()).args(["midi"]).arg(&src).arg("-o").arg(out).output().unwrap();
        assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
    }
    let s = Command::new(bin()).args(["midi"]).arg(&src).arg("--realize-chords").arg("-o").arg(&on).output().unwrap();
    assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
    let b_off = std::fs::read(&off1).unwrap();
    assert_eq!(b_off, std::fs::read(&off2).unwrap());
    let b_on = std::fs::read(&on).unwrap();
    assert_ne!(b_off, b_on);
    assert!(b_on.windows(6).any(|w| w == b"Chords"), "flag-on MIDI should contain the Chords track name");
    assert_eq!(check_notes(&src, false), SYNTH_VOCAL_NOTES);
    assert_eq!(check_notes(&src, true), SYNTH_VOCAL_NOTES + SYNTH_CHORD_NOTES);
}

#[test]
fn realize_chords_unknown_symbol_skipped_with_w203() {
    let dir = tmpdir("unknown");
    let src = dir.join("u.rsn");
    std::fs::write(&src, "rsn 1.0\nkey C time 4/4 tempo 120\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | Xyz@4 | C@4 |\nvocal: | c4 c4 c4 c4 | c4 c4 c4 c4 |]\n").unwrap();
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    conv.set_realize_chords(true);
    let on = conv.convert_stems(false).unwrap();
    assert_eq!(on.len(), 2);
    assert_eq!(on[1].0.part_id, "vocal-chords");
    assert_eq!(on[1].0.notes, 3); // only the C segment sounds
    assert!(conv.warnings.iter().any(|w| w.contains("RSN-W203") && w.contains("Xyz")), "warnings: {:?}", conv.warnings);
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

#[test]
fn realize_chords_twinkle_delta_and_golden_off() {
    let Some(dir) = examples_dir() else {
        eprintln!("SKIP twinkle realize: examples dir not found");
        return;
    };
    let src = dir.join("1-twinkle.rsn");
    if !src.is_file() { eprintln!("SKIP twinkle realize: no 1-twinkle.rsn"); return; }
    let tmp = tmpdir("twinkle");
    let out = tmp.join("off.mid");
    let s = Command::new(bin()).args(["midi"]).arg(&src).arg("-o").arg(&out).output().unwrap();
    assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
    let golden = dir.join("1-twinkle.mid");
    if golden.is_file() {
        assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(&golden).unwrap(), "flag-off twinkle must stay byte-identical to the golden");
    }
    let off = check_notes(&src, false);
    let on = check_notes(&src, true);
    // 7 segments (C@4; F/C; F/C; G/C with `_` holds merging weights), all triads.
    assert_eq!(on - off, 21, "twinkle flag-on delta off={} on={}", off, on);
}

#[test]
fn realize_chords_audio_stem_vst() {
    // Guarded like tests/audio_stems.rs: only when the sfizz.vst3
    // plugin and rsn-vst-render helper are present (runtime guard,
    // works in default builds via helper discovery; renders take secs).
    let Some(sf) = test_plugin() else {
        eprintln!("SKIP audio realize stem: sfizz.vst3 plugin / rsn-vst-render helper not available");
        return;
    };
    let helper = vst_helper().unwrap();
    let dir = tmpdir("audio");
    let src = dir.join("t.rsn");
    std::fs::write(&src, SYNTH).unwrap();
    let stems = dir.join("stems");
    let o = Command::new(bin()).args(["audio"]).arg(&src).env("RSN_VST_RENDER", &helper)
        .args(["--realize-chords", "--stems-dir"]).arg(&stems)
        .args(["--soundfont"]).arg(&sf).args(["--impl", "vst"])
        .output().unwrap();
    assert!(o.status.success(), "audio stems failed: {}", String::from_utf8_lossy(&o.stderr));
    let stdout = String::from_utf8_lossy(&o.stdout);
    let chords_wav = stems.join("vocal-chords.wav");
    assert!(chords_wav.is_file(), "vocal-chords.wav missing; stdout: {}", stdout);
    assert!(stdout.contains("stem\tvocal-chords\tnotes=9\t"), "manifest: {}", stdout);
    let bytes = std::fs::read(&chords_wav).unwrap();
    assert!(bytes.len() > 10_000 && &bytes[0..4] == b"RIFF", "vocal-chords.wav too small/not WAV: {} bytes", bytes.len());
    // Flag off: no chords stem.
    let stems_off = dir.join("stems-off");
    let o = Command::new(bin()).args(["audio"]).arg(&src).env("RSN_VST_RENDER", &helper)
        .args(["--stems-dir"]).arg(&stems_off)
        .args(["--soundfont"]).arg(&sf).args(["--impl", "vst"])
        .output().unwrap();
    assert!(o.status.success(), "audio stems (off) failed: {}", String::from_utf8_lossy(&o.stderr));
    assert!(!stems_off.join("vocal-chords.wav").exists());
}
const GCHORD_FRONTMATTER: &str = "rsn 1.0\n---\nmidi.gchord: bzzczz\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C | G |]\nvocal: | c4 c4 c4 | c4 c4 c4 |]\n";
// bzzczz per 6/8 bar: b = triad (3 notes), c at eighth 4 = chord without
// bass pitch (2 notes) => 5 per bar, 10 over C+G bars.
const GCHORD_DIRECTIVE: &str = "rsn 1.0\nkey C time 6/8 tempo 93\nmidi.gchord bzzczz\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C | G |]\nvocal: | c4 c4 c4 | c4 c4 c4 |]\n";

fn gchord_stem_notes(dir_name: &str, text: &str) -> usize {
    let dir = tmpdir(dir_name);
    let src = dir.join("g.rsn");
    std::fs::write(&src, text).unwrap();
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    conv.set_realize_chords(true);
    let stems = conv.convert_stems(false).unwrap();
    let chords = stems.iter().find(|(info, _)| info.part_id == "vocal-chords")
        .unwrap_or_else(|| panic!("no vocal-chords stem"));
    chords.0.notes
}

#[test]
fn gchord_frontmatter_pattern() {
    assert_eq!(gchord_stem_notes("gfront", GCHORD_FRONTMATTER), 10);
    let dir = tmpdir("gfrontcli");
    let src = dir.join("g.rsn");
    std::fs::write(&src, GCHORD_FRONTMATTER).unwrap();
    assert_eq!(check_notes(&src, true), 16);
}

#[test]
fn gchord_directive_pattern() {
    assert_eq!(gchord_stem_notes("gdirective", GCHORD_DIRECTIVE), 10);
}

#[test]
fn gchord_bass_only_and_cycling() {
    let f_song = "rsn 1.0\n---\nmidi.gchord: fzzzzz\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C |]\nvocal: | c4 c4 c4 |]\n";
    assert_eq!(gchord_stem_notes("gbass", f_song), 1);
    let cycle_song = "rsn 1.0\n---\nmidi.gchord: bz\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C |]\nvocal: | c4 c4 c4 |]\n";
    assert_eq!(gchord_stem_notes("gcycle", cycle_song), 9);
}

#[test]
fn gchord_invalid_pattern_is_e303() {
    let dir = tmpdir("gbad");
    let src = dir.join("bad.rsn");
    std::fs::write(&src, "rsn 1.0\n---\nmidi.gchord: bxq\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C |]\nvocal: | c4 c4 c4 |]\n").unwrap();
    let result = Converter::from_path(src.to_str().unwrap());
    let err = match result { Ok(_) => panic!("invalid midi.gchord must fail"), Err(e) => e };
    let text = err.format();
    assert!(text.contains("RSN-E303") && text.contains("midi.gchord"), "error: {}", text);
}
#[test]
fn gchord_degenerate_chord_is_e303_not_panic() {
    // Cno1no3no5 realizes to an empty pitch list: a coded RSN-E303
    // error naming the symbol, in both pattern and default realization.
    let dir = tmpdir("gdegen");
    let src = dir.join("d.rsn");
    std::fs::write(&src, "rsn 1.0\n---\nmidi.gchord: fczzzz\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | Cno1no3no5 Cno3no5 |]\nvocal: | c4 c4 c4 |]\n").unwrap();
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    conv.set_realize_chords(true);
    let err = match conv.convert_stems(false) { Ok(_) => panic!("degenerate chord must error"), Err(e) => e };
    let text = err.format();
    assert!(text.contains("RSN-E303") && text.contains("Cno1no3no5"), "error: {}", text);
    // CLI: exit 1 with the coded error, never a panic (101).
    let o = Command::new(bin()).args(["midi", src.to_str().unwrap(), "--check", "--realize-chords"]).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "stderr: {}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stderr).contains("RSN-E303"));
}

#[test]
fn gchord_single_pitch_c_stroke_is_silent_not_error() {
    // Cno3no5 = one pitch; a c stroke (chord without bass) leaves
    // nothing to play: silence for that stroke, no error, no panic.
    let dir = tmpdir("gsingle");
    let src = dir.join("s.rsn");
    std::fs::write(&src, "rsn 1.0\n---\nmidi.gchord: czzzzz\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | Cno3no5 |]\nvocal: | c4 c4 c4 |]\n").unwrap();
    let mut conv = Converter::from_path(src.to_str().unwrap()).unwrap();
    conv.set_realize_chords(true);
    let stems = conv.convert_stems(false).unwrap();
    let chords_notes: usize = stems.iter()
        .filter(|(info, _)| info.part_id == "vocal-chords")
        .map(|(info, _)| info.notes)
        .sum();
    assert_eq!(chords_notes, 0);
}
#[test]
fn gchord_none_restores_default_realization() {
    assert_eq!(gchord_stem_notes("gnone", "rsn 1.0\n---\nmidi.gchord: none\n---\nkey C time 6/8 tempo 93\npart vocal \"Vocal\"\nstaff vocal clef=treble\nvocal.ch: | C |]\nvocal: | c4 c4 c4 |]\n"), 3);
}