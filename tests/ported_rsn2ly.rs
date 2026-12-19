mod common;
use common::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn ly_conv(text: &str) -> (String, Vec<String>) { ly_conv_paper(text, "a4") }
fn ly_conv_paper(text: &str, paper: &str) -> (String, Vec<String>) {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("rsn-ly-port-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(), n));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.rsn");
    std::fs::write(&path, text).unwrap();
    let res = rsn::ly::convert(path.to_str().unwrap(), paper);
    let _ = std::fs::remove_dir_all(&dir);
    match res {
        Ok(v) => v,
        Err(e) => panic!("ly convert failed: {:?}", e),
    }
}
fn ly_tokens(s: &str) -> Vec<String> { tokens(s) }

#[test]
fn test_pitch_octaves_and_accidentals() {
    let (ly, _) = ly_conv("rsn 1.0\ntime 4/4\n| c2:4 c3:4 c4:4 c5:4 | c6:4 c#4:4 db4:4 c##4:4 | dbb4@2 r@2 |]\n");
    let toks = ly_tokens(&ly);
    for tok in ["c,4","c4","c'4","c''4","c'''4","cs'4","df'4","css'4","dff'2"] {
        assert!(toks.iter().any(|t| t==tok), "tok={} toks={:?}", tok, toks);
    }
}
#[test]
fn test_key_signature_pitch_written_explicitly() {
    let (ly, _) = ly_conv("rsn 1.0\nkey G  time 4/4\n| f4@4 |\n");
    assert!(ly_tokens(&ly).iter().any(|t| t=="fs'1"), "ly={}", ly);
    assert!(norm(&ly).contains("\\key g \\major"), "ly={}", ly);
}
#[test]
fn test_dotted_and_plain_durations() {
    let (ly, _) = ly_conv("rsn 1.0\ntime 4/4\n| c4:4. d4:8 c4@2 |]\n");
    let toks = ly_tokens(&ly);
    assert!(toks.iter().any(|t| t=="c'4."), "toks={:?}", toks);
    assert!(toks.iter().any(|t| t=="d'8"), "toks={:?}", toks);
    assert!(toks.iter().any(|t| t=="c'2"), "toks={:?}", toks);
}
#[test]
fn test_tuplet_group_duration() {
    let (ly, _) = ly_conv("rsn 1.0\ntime 4/4\n| 3:2[c4 d4 e4] f4 g4 a4 |]\n");
    let s = norm(&ly);
    assert!(s.contains("\\tuplet 3/2 { c'8 d'8 e'8 }"), "s={}", s);
}
#[test]
fn test_tie_across_barline() {
    let (ly, _) = ly_conv("rsn 1.0\ntime 4/4\n| c4~ d4@3 | c4@4 |]\n");
    let toks = ly_tokens(&ly);
    assert!(toks.iter().any(|t| t=="c'4~"), "toks={:?}", toks);
    assert!(toks.iter().any(|t| t=="c'1"), "toks={:?}", toks);
}
#[test]
fn test_grace_kinds() {
    let text = "rsn 1.0\ntime 4/4\n| \\grace[d4:16] c4:4 d4:4 e4:4 f4:4 | \\acc[d4:16] c4:4 d4:4 e4:4 f4:4 | \\app[d4:8] c4:4 d4:4 e4:4 f4:4 |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    assert!(s.contains("\\grace { d'16 }"), "s={}", s);
    assert!(s.contains("\\acciaccatura { d'16 }"), "s={}", s);
    assert!(s.contains("\\appoggiatura { d'8 }"), "s={}", s);
}
#[test]
fn test_volta_repeat_structure() {
    let text = "rsn 1.0\ntime 4/4\n|: c4 d4 e4 f4 |1 g4:4. a8 g2 :|2 f4@4 |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    assert!(s.contains("\\repeat volta 2 {"), "s={}", s);
    assert!(s.contains("\\alternative {"), "s={}", s);
    let main_pos = s.find("c'4 d'4 e'4 f'4").unwrap();
    let alt_pos = s.find("\\alternative").unwrap();
    let first_end = s.find("g'4.").unwrap();
    let second_end = s.find("f'1").unwrap();
    assert!(main_pos < alt_pos && alt_pos < first_end && first_end < second_end, "s={}", s);
}
#[test]
fn test_lyric_tokens() {
    assert_eq!(rsn::ly::lyric_tokens_for_bar("Twin-kle * _ +la \"two words\""), vec!["Twin","--","kle","\"\"","_","la","\"two words\""]);
}
#[test]
fn test_lyrics_alignment_grace_takes_no_syllable() {
    let text = "rsn 1.0\ntime 4/4\n| \\grace[d4:16] c4:4 c4:4 c4:4 c4:4 |\nly: | Twin-kle twin-kle |\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    assert!(s.contains("\\lyricsto"), "s={}", s);
    assert!(s.contains("Twin -- kle twin -- kle"), "s={}", s);
}
#[test]
fn test_chord_symbol_mapping() {
    let cases: Vec<(&str, Option<(&str, Option<&str>)>)> = vec![
        ("C", Some(("c", None))), ("Am", Some(("a:m", None))), ("G7", Some(("g:7", None))),
        ("Bb", Some(("bf", None))), ("C/E", Some(("c", Some("e")))), ("Cm7b5", Some(("c:m7.5-", None))),
        ("F#dim7", Some(("fs:dim7", None))), ("Csus4", Some(("c:sus4", None))),
        ("G/B", Some(("g", Some("b")))), ("Dm9", Some(("d:m.9", None))), ("N.C.", None),
    ];
    for (tok, want) in &cases {
        let got = rsn::ly::chord_base_for_token(tok);
        let want_owned: Option<(String, Option<String>)> = want.map(|(a,b)| (a.to_string(), b.map(|x| x.to_string())));
        assert_eq!(got, want_owned, "tok={}", tok);
    }
}
#[test]
fn test_chordmode_integration() {
    let text = "rsn 1.0\ntitle \"T\"\ntime 4/4\nch: | C@2 G7@2 |\n| c4@4 |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    assert!(s.contains("\\chordmode { <c e g> 2 <g b d' f'> 2"), "s={}", s);
}
#[test]
fn test_dynamics_articulations_slurs() {
    let text = "rsn 1.0\ntime 4/4\n| \\p (c4' d4= e4> f4^) | \\< g4 a4 \\! \\ff b4@2 |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    for frag in ["\\p","-.","-\\tenuto","->","-\\marcato","\\<","\\!","\\ff"] {
        assert!(s.contains(frag), "frag={} s={}", frag, s);
    }
    assert!(s.contains('(') && s.contains(')'), "s={}", s);
}
#[test]
fn test_ornaments_and_marks() {
    let text = "rsn 1.0\ntime 4/4\n| c4\\trill d4\\mordent e4\\prall f4\\turn | g4\\invturn a4\\fermata [c5,e5,g5]\\arpeggio b4\\gliss |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    for frag in ["-\\trill","-\\mordent","-\\prall","-\\turn","scripts.turn.inverted","-\\fermata","-\\arpeggio","-\\glissando"] {
        assert!(s.contains(frag), "frag={} s={}", frag, s);
    }
}
#[test]
fn test_tremolo_duration() {
    let (ly, _) = ly_conv("rsn 1.0\ntime 4/4\n| c4\\trem:16 d4 e4 f4 |]\n");
    assert!(ly_tokens(&ly).iter().any(|t| t=="c'4:16"), "ly={}", ly);
}
#[test]
fn test_grand_staff_and_header() {
    let text = "rsn 1.0\n---\ntitle: Little Waltz\ncomposer: RSN Examples\n---\nkey C  time 3/4  tempo 108\npart pno \"Piano\" instrument=piano group=brace\nstaff pno.rh clef=treble\nstaff pno.lh clef=bass\npno.rh: | e5@3 |]\npno.lh: | c3@3 |]\n";
    let (ly, _) = ly_conv(text);
    let s = norm(&ly);
    assert!(s.contains("\\new PianoStaff"), "s={}", s);
    assert!(s.contains("title = \"Little Waltz\""), "s={}", s);
    assert!(s.contains("composer = \"RSN Examples\""), "s={}", s);
}
#[test]
fn test_paper_presets() {
    let text = "rsn 1.0\ntime 4/4\n| c4@4 |]\n";
    let (ly_a5, _) = ly_conv_paper(text, "a5");
    assert!(ly_a5.contains("paper-width = 148\\mm") && ly_a5.contains("paper-height = 210\\mm"), "ly={}", ly_a5);
    let (ly_letter, _) = ly_conv_paper(text, "letter");
    assert!(ly_letter.contains("paper-width = 215.9\\mm"), "ly={}", ly_letter);
    let (ly_screen, warns) = ly_conv_paper(text, "screen");
    assert!(ly_screen.contains("paper-width = 210\\mm"), "ly={}", ly_screen);
    assert!(warns.iter().any(|w| w.contains("screen paper preset")), "warns={:?}", warns);
    // tabloid: Python raises ValueError; Rust LyError::BadPaper
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("rsn-ly-paper-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.rsn");
    std::fs::write(&path, text).unwrap();
    let res = rsn::ly::convert(path.to_str().unwrap(), "tabloid");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(matches!(res, Err(rsn::ly::LyError::BadPaper(_))), "res={:?}", res);
}
#[test]
fn test_tab_deferred_warning() {
    let text = "rsn 1.0\ntime 4/4\npart gtr \"Guitar\"\nstaff gtr.std clef=treble8vb\nstaff gtr.tab clef=tab tuning=guitar of=gtr.std\ngtr.std: | e3@4 |]\ngtr.tab: | s@4 |]\n";
    let (_ly, warns) = ly_conv(text);
    assert!(warns.iter().any(|w| w.contains("tab/drums notation deferred") && w.contains("gtr.tab")), "warns={:?}", warns);
}
#[test]
fn test_rsn2ly_main_writes_file() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-ly-main-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("tune.rsn");
    std::fs::write(&src, "rsn 1.0\ntime 4/4\n| c4@4 |]\n").unwrap();
    let out = dir.join("tune.ly");
    let r = std::process::Command::new(bin).args(["ly"]).arg(&src).arg("-o").arg(&out).output().unwrap();
    let contents = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.status.code(), Some(0), "stderr={}", String::from_utf8_lossy(&r.stderr));
    assert!(contents.starts_with("\\version"), "contents start: {:.40}", contents);
}
#[test]
fn test_rsn2ly_main_invalid_input() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-ly-bad-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("bad.rsn");
    std::fs::write(&src, "rsn 1.0\ntime 4/4\n| c4:4 c4:4 c4:4 c4:4 c4:4 |]\n").unwrap();
    let out = dir.join("x.ly");
    let r = std::process::Command::new(bin).args(["ly"]).arg(&src).arg("-o").arg(&out).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.status.code(), Some(1), "stderr={}", String::from_utf8_lossy(&r.stderr));
    // direct API raises the RSN error (Python pytest.raises(RSNError))
    let dir2 = std::env::temp_dir().join(format!("rsn-ly-bad2-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir2).unwrap();
    let src2 = dir2.join("bad.rsn");
    std::fs::write(&src2, "rsn 1.0\ntime 4/4\n| c4:4 c4:4 c4:4 c4:4 c4:4 |]\n").unwrap();
    let res = rsn::ly::convert(src2.to_str().unwrap(), "a4");
    let _ = std::fs::remove_dir_all(&dir2);
    assert!(matches!(res, Err(rsn::ly::LyError::Rsn(_))), "res={:?}", res);
}
#[test]
fn test_rsn2pdf_missing_lilypond() {
    // Python monkeypatches shutil.which; Rust port clears PATH for the child.
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-pdf-nolily-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("tune.rsn");
    std::fs::write(&src, "rsn 1.0\ntime 4/4\n| c4@4 |]\n").unwrap();
    let out = dir.join("tune.pdf");
    let empty_bin = dir.join("emptybin");
    std::fs::create_dir_all(&empty_bin).unwrap();
    let r = std::process::Command::new(bin).args(["pdf"]).arg(&src).arg("-o").arg(&out).env("PATH", &empty_bin).output().unwrap();
    let err = String::from_utf8_lossy(&r.stderr).to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(err.contains("lilypond not found"), "status={:?} err={}", r.status, err);
}
#[test]
fn test_rsn2pdf_renders_twinkle() {
    let has_lilypond = std::path::Path::new("/usr/bin/lilypond").exists() || std::process::Command::new("which").arg("lilypond").output().map(|o| o.status.success()).unwrap_or(false);
    if !has_lilypond { return; }
    let bin = env!("CARGO_BIN_EXE_rsn");
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let local = manifest.join("examples").join("1-twinkle.rsn");
    let src = if local.is_file() { local } else { manifest.parent().unwrap().join("rsn").join("examples").join("1-twinkle.rsn") };
    if !src.is_file() { return; }
    let dir = std::env::temp_dir().join(format!("rsn-pdf-twinkle-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("1-twinkle.pdf");
    let r = std::process::Command::new(bin).args(["pdf"]).arg(&src).arg("-o").arg(&out).output().unwrap();
    let ok = out.is_file();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.status.code(), Some(0), "stderr={}", String::from_utf8_lossy(&r.stderr));
    assert!(ok, "pdf not created");
}