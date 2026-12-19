mod common;
use common::*;
use rsn::abc::{convert_abc, TuneRes};

fn tune(body: &str) -> String { tune_h(body, "M:4/4\nL:1/4\nK:C") }
fn tune_h(body: &str, header: &str) -> String { format!("X:1\nT:Test\n{}\n{}\n", header, body) }
fn abc_convert(abc: &str) -> TuneRes {
    let mut tunes = convert_abc(abc, "test.abc", None);
    assert!(!tunes.is_empty(), "no tune converted from {:?}", abc);
    tunes.remove(0)
}
fn abc_convert_named(abc: &str, name: &str) -> Vec<TuneRes> { convert_abc(abc, name, None) }
/// (onset, length, midi, track) after ties merged, tracks[1:], like Python midi_notes.
fn abc_midi_notes(rsn: &str) -> Vec<(f64,f64,i128,usize)> {
    let (_, mf) = convert_named("t.rsn", rsn).expect("rsn compiles");
    let mut out: Vec<(f64,f64,i128,usize)> = vec![];
    for (ti, tr) in mf.tracks.iter().skip(1).enumerate() {
        let mut on: std::collections::HashMap<i128,i128> = std::collections::HashMap::new();
        for m in tr {
            if m.typ=="note_on" && m.vel!=0 { on.insert(m.note, m.abs_tick); }
            else if (m.typ=="note_on"||m.typ=="note_off") && on.contains_key(&m.note) {
                let s = on.remove(&m.note).unwrap();
                out.push((round_to(s as f64 / mf.ticks_per_beat as f64,3), round_to((m.abs_tick-s) as f64 / mf.ticks_per_beat as f64,3), m.note, ti));
            }
        }
    }
    out.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
    out
}
fn abc_pitches(abc: &str) -> Vec<i128> { abc_midi_notes(&abc_convert(abc).rsn).iter().map(|n| n.2).collect() }
fn abc_onsets(abc: &str) -> Vec<f64> { abc_midi_notes(&abc_convert(abc).rsn).iter().map(|n| n.0).collect() }
fn onsets_of_rsn(rsn: &str) -> Vec<f64> { abc_midi_notes(rsn).iter().map(|n| n.0).collect() }
fn check_repair(body: &str, expected: &str, messages: &[&str]) -> Vec<(f64,f64,i128,usize)> {
    let t = abc_convert(&tune(body));
    let collapsed = t.rsn.split_whitespace().collect::<Vec<_>>().join(" ");
    let exp_collapsed = expected.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(collapsed.contains(&exp_collapsed), "body={} rsn={:?} expected={:?}", body, t.rsn, expected);
    assert_eq!(t.warnings.len(), messages.len(), "body={} warnings={:?}", body, t.warnings);
    for message in messages {
        assert!(t.warnings.iter().any(|w| w.contains(message)), "body={} warnings={:?} missing {:?}", body, t.warnings, message);
    }
    abc_midi_notes(&t.rsn)
}
fn corpus_dir() -> Option<std::path::PathBuf> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let local = manifest.join("examples").join("abc");
    if local.is_dir() { return Some(local); }
    let p = manifest.parent().unwrap().join("rsn").join("examples").join("abc");
    if p.is_dir() { Some(p) } else { None }
}
fn fixture_dir() -> Option<std::path::PathBuf> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let local = manifest.join("tests").join("fixtures").join("abc");
    if local.is_dir() { return Some(local); }
    let p = manifest.parent().unwrap().join("rsn").join("tests").join("fixtures").join("abc");
    if p.is_dir() { Some(p) } else { None }
}

// ---- Pitch (Python test_abc2rsn.Pitch) ----
#[test]
fn test_octaves() {
    assert_eq!(abc_pitches(&tune("C c c' C,|")), vec![60,72,84,48]);
}
#[test]
fn test_every_note_has_its_octave() {
    let rsn = abc_convert(&tune("C c c' C,|")).rsn;
    assert!(rsn.contains("| c4 c5 c6 c3 |"), "rsn={}", rsn);
    assert!(!rsn.contains("octave"), "rsn={}", rsn);
}
#[test]
fn test_wide_leaps() {
    assert_eq!(abc_pitches(&tune("C,, c'' C,, c''|")), vec![36,96,36,96]);
}
#[test]
fn test_bar_accidentals() {
    assert_eq!(abc_pitches(&tune("^F F G A|F =F ^F F|")), vec![66,66,67,69,65,65,66,66]);
}
#[test]
fn test_accidental_carried_by_tie() {
    let n = abc_midi_notes(&abc_convert(&tune("^F4-|F4|")).rsn);
    let got: Vec<(f64,i128)> = n.iter().map(|x| (x.0,x.2)).collect();
    assert_eq!(got, vec![(0.0,66)]);
}
#[test]
fn test_key_signatures_and_modes() {
    assert_eq!(abc_pitches(&tune_h("F c f b|", "M:4/4\nL:1/4\nK:D")), vec![66,73,78,83]);
    assert_eq!(abc_pitches(&tune_h("F c f b|", "M:4/4\nL:1/4\nK:Ador")), vec![66,72,78,83]);
    assert_eq!(abc_pitches(&tune_h("F c B b|", "M:4/4\nL:1/4\nK:Bb")), vec![65,72,70,82]);
    assert_eq!(abc_pitches(&tune_h("F c B e|", "M:4/4\nL:1/4\nK:F#m")), vec![66,73,71,76]);
}
#[test]
fn test_explicit_and_extra_key_accidentals() {
    assert_eq!(abc_pitches(&tune_h("f b c d|", "M:4/4\nL:1/4\nK:C exp ^f _b")), vec![78,82,72,74]);
    assert_eq!(abc_pitches(&tune_h("F G c d|", "M:4/4\nL:1/4\nK:D ^g")), vec![66,68,73,74]);
}
#[test]
fn test_inline_key_change() {
    assert_eq!(abc_pitches(&tune("B c d B|[K:Bb]B c d B|")), vec![71,72,74,71,70,72,74,70]);
}
#[test]
fn test_quarter_tone() {
    let rsn = abc_convert(&tune("^/C D E F|")).rsn;
    assert!(rsn.contains("c4<+50>"), "rsn={}", rsn);
}
// ---- Rhythm (Python test_abc2rsn.Rhythm) ----
#[test]
fn test_default_unit_from_meter() {
    assert_eq!(abc_onsets(&tune_h("CDEF CDEF|", "M:2/4\nK:C")), vec![0.0,0.25,0.5,0.75,1.0,1.25,1.5,1.75]);
}
#[test]
fn test_lengths() {
    assert_eq!(abc_onsets(&tune_h("C2 D/2 E/ F// G//|", "M:2/4\nL:1/8\nK:C")), vec![0.0,1.0,1.25,1.5,1.625]);
}
#[test]
fn test_broken_rhythm() {
    assert_eq!(abc_onsets(&tune_h("A>B A<B|", "M:2/4\nL:1/8\nK:C")), vec![0.0,0.75,1.0,1.25]);
    assert_eq!(abc_onsets(&tune_h("A>>B A2|", "M:2/4\nL:1/8\nK:C")), vec![0.0,0.875,1.0]);
}
#[test]
fn test_tuplets() {
    assert_eq!(abc_onsets(&tune_h("(3CDE F G|", "M:2/4\nL:1/8\nK:C")), vec![0.0,0.333,0.667,1.0,1.5]);
    assert_eq!(abc_onsets(&tune_h("(3:2:3C2D2E2 F2 G2|", "M:4/4\nL:1/8\nK:C")), vec![0.0,0.667,1.333,2.0,3.0]);
}
#[test]
fn test_chords_rests_and_spacers() {
    let n = abc_midi_notes(&abc_convert(&tune_h("[CEG]2 z x C2 D2|", "M:4/4\nL:1/8\nK:C")).rsn);
    let sts: Vec<f64> = n.iter().map(|x| x.0).collect();
    assert_eq!(sts, vec![0.0,0.0,0.0,2.0,3.0]);
}
#[test]
fn test_multibar_rest() {
    assert_eq!(abc_onsets(&tune("Z2|C D E F|")), vec![8.0,9.0,10.0,11.0]);
}
#[test]
fn test_pickup_and_short_final_bar() {
    let t = abc_convert(&tune_h("A|d2f a2f|d3 d2|]", "M:6/8\nL:1/8\nK:D"));
    assert!(t.rsn.contains("pickup 1/8"), "rsn={}", t.rsn);
    assert!(t.rsn.contains("d5:4. d5:4"), "rsn={}", t.rsn);
    assert_eq!(abc_onsets(&tune_h("A|d2f a2f|d3 d2|]", "M:6/8\nL:1/8\nK:D")), vec![0.0,0.5,1.5,2.0,3.0,3.5,5.0]);
}
#[test]
fn test_irregular_bar_becomes_time_change() {
    let t = abc_convert(&tune("C D E F|G A B|c4|"));
    assert!(t.rsn.contains("\\time 3/4"), "rsn={}", t.rsn);
    assert!(t.rsn.contains("\\time 4/4"), "rsn={}", t.rsn);
    assert_eq!(abc_onsets(&tune("C D E F|G A B|c4|")), vec![0.0,1.0,2.0,3.0,4.0,5.0,6.0,7.0]);
}
#[test]
fn test_free_meter() {
    let t = abc_convert(&tune_h("D2 F G A2|E D C D4|]", "M:none\nL:1/8\nK:Dm"));
    assert!(t.rsn.contains("\\len"), "rsn={}", t.rsn);
    assert_eq!(abc_midi_notes(&t.rsn).len(), 8);
}
#[test]
fn test_meter_and_unit_changes() {
    let abc = tune("C D E F|\nM:3/4\nL:1/8\nC2 D2 E2|");
    assert_eq!(abc_onsets(&abc), vec![0.0,1.0,2.0,3.0,4.0,5.0,6.0]);
}
#[test]
fn test_weights_are_readable() {
    let rsn = abc_convert(&tune_h("c2A2 A2BA|d3 d2 c3|", "M:4/4\nL:1/8\nK:C")).rsn;
    assert!(rsn.contains("c5@2 a4@2 a4@2 b4 a4"), "rsn={}", rsn);
}
// ---- Structure (Python test_abc2rsn.Structure) ----
#[test]
fn test_repeats_and_voltas() {
    let abc = tune("|:C D E F|1 G4:|2 A4|]");
    assert_eq!(abc_pitches(&abc), vec![60,62,64,65,67,60,62,64,65,69]);
    assert!(abc_convert(&abc).rsn.contains(":|2"));
}
#[test]
fn test_start_and_end_repeat_together() {
    assert_eq!(abc_pitches(&tune("|:C4::D4:|")), vec![60,60,62,62]);
}
#[test]
fn test_incomplete_voltas_become_plain_bars() {
    let t = abc_convert(&tune("|:C4|1 D4:|3 E4|]"));
    assert!(t.warnings.iter().any(|w| w.contains("incomplete")), "warnings={:?}", t.warnings);
    abc_midi_notes(&t.rsn);
}
#[test]
fn test_lone_first_ending_is_valid() {
    assert_eq!(abc_pitches(&tune("|:C4|1 D4:|E4|]")), vec![60,62,60,64]);
}
#[test]
fn test_decorations() {
    let rsn = abc_convert(&tune("!p!C !<(!D E !<)!!f!F|.G TA HB !fermata!c|")).rsn;
    for frag in ["c4\\p","d4\\<","f4\\!\\f","g4'","a4\\trill","b4\\fermata","c5\\fermata"] {
        assert!(rsn.contains(frag), "frag={} rsn={}", frag, rsn);
    }
}
#[test]
fn test_slurs_and_graces() {
    let rsn = abc_convert(&tune("(C D) {E}F {/G}A|")).rsn;
    assert!(rsn.contains("(c4 d4)"), "rsn={}", rsn);
    assert!(rsn.contains("\\grace[e4] f4"), "rsn={}", rsn);
    assert!(rsn.contains("\\acc[g4] a4"), "rsn={}", rsn);
}
#[test]
fn test_unbalanced_slur_is_dropped() {
    let t = abc_convert(&tune("C D) E F|"));
    assert!(t.warnings.iter().any(|w| w.contains("slur")), "warnings={:?}", t.warnings);
    abc_midi_notes(&t.rsn);
}
#[test]
fn test_chord_symbols_and_annotations() {
    let rsn = abc_convert(&tune("\"G\"G2 \"D7\"A2|\"^dolce\"B4|")).rsn;
    assert!(norm(&rsn).contains("ch: | G D7 |"), "rsn={}", rsn);
    assert!(rsn.contains("b4^\"dolce\""), "rsn={}", rsn);
}
#[test]
fn test_lyrics() {
    let abc = tune("C D E F|G2 G2|A A A A|G4|\nw:Twin-kle twin-kle lit-tle star how I won-der what");
    let rsn = abc_convert(&abc).rsn;
    assert!(norm(&rsn).contains("ly: | Twin-kle twin-kle | lit-tle | star how I won- | der |"), "rsn={}", rsn);
}
#[test]
fn test_lyrics_holds_skips_and_bar_jumps() {
    let abc = tune("C D E F|G A B c|\nw:one two | three _ * four");
    let rsn = abc_convert(&abc).rsn;
    assert!(norm(&rsn).contains("ly: | one two | three _ * four |"), "rsn={}", rsn);
}
#[test]
fn test_voices() {
    let abc = "X:1\nT:V\nM:3/4\nL:1/4\nV:S name=\"Soprano\"\nV:B name=\"Bass\" clef=bass\nK:G\nV:S\n%%MIDI program 52\nG A B|c3|]\nV:B\n%%MIDI program 32\nG,, D, G,|C,3|]\n";
    let rsn = abc_convert(abc).rsn;
    assert!(rsn.contains("part soprano \"Soprano\" instrument=53"), "rsn={}", rsn);
    assert!(rsn.contains("staff bass clef=bass"), "rsn={}", rsn);
    let n = abc_midi_notes(&rsn);
    let mut tracks: Vec<usize> = n.iter().map(|x| x.3).collect();
    tracks.sort(); tracks.dedup();
    assert_eq!(tracks, vec![0,1]);
    let bass: Vec<i128> = n.iter().filter(|x| x.3==1).map(|x| x.2).collect();
    assert_eq!(bass, vec![43,50,55,48]);
}
#[test]
fn test_metadata() {
    let abc = "X:3\nT:Main\nT:Other\nC:Someone\nO:Ireland\nR:reel\nN:a note\nM:4/4\nL:1/4\nQ:1/4=96\nK:G\nG A B c|]\n";
    let rsn = abc_convert(abc).rsn;
    for frag in ["title: \"Main\"","subtitle: \"Other\"","composer: \"Someone\"","source: \"Ireland\"","notes: \"a note\"","X: \"3\"","R: \"reel\"","tempo 96"] {
        assert!(rsn.contains(frag), "frag={} rsn={}", frag, rsn);
    }
}
#[test]
fn test_tempo_forms() {
    assert!(abc_convert(&tune_h("C3 D3|", "M:6/8\nL:1/8\nQ:3/8=60\nK:C")).rsn.contains("tempo q.=60"));
    assert!(abc_convert(&tune_h("C D E F|", "M:4/4\nL:1/4\nQ:\"Andante\" 1/4=80\nK:C")).rsn.contains("tempo 80 \"Andante\""));
}
#[test]
fn test_multiple_tunes_and_selection() {
    let Some(dir) = corpus_dir() else { return; };
    let text = std::fs::read_to_string(dir.join("multi.abc")).unwrap();
    let tunes = abc_convert_named(&text, "multi.abc");
    let numbers: Vec<String> = tunes.iter().map(|t| t.number.clone()).collect();
    assert_eq!(numbers, vec!["7","8","9"]);
    let only = convert_abc(&text, "multi.abc", Some("8"));
    let titles: Vec<String> = only.iter().map(|t| t.title.clone()).collect();
    assert_eq!(titles, vec!["Second Short Tune"]);
}// ---- FormerLimits (Python test_abc2rsn.FormerLimits) ----
#[test]
fn test_voice_overlay_becomes_second_voice() {
    let abc = tune("c d e f & C2 G,2|g4|]");
    let rsn = abc_convert(&abc).rsn;
    assert!(norm(&rsn).contains(".v2: | c4 g3 | s |]"), "rsn={}", rsn);
    let n = abc_midi_notes(&rsn);
    assert!(n.iter().any(|x| x.0==0.0 && x.2==60), "n={:?}", n);
    assert!(n.iter().any(|x| x.0==2.0 && x.2==55), "n={:?}", n);
    assert_eq!(n.len(), 7);
}
#[test]
fn test_short_overlay_is_padded_and_two_overlays() {
    let abc = tune("c4 & E & G,2|]");
    let rsn = abc_convert(&abc).rsn;
    assert!(rsn.contains(".v2:"), "rsn={}", rsn);
    assert!(rsn.contains(".v3:"), "rsn={}", rsn);
    let mut ps: Vec<i128> = abc_midi_notes(&rsn).iter().map(|x| x.2).collect();
    ps.sort();
    assert_eq!(ps, vec![55,64,72]);
}
#[test]
fn test_overlay_shares_bar_accidentals() {
    let rsn = abc_convert(&tune("^F G A B & F4|]")).rsn;
    assert!(norm(&rsn).contains(".v2: | f4 |"), "rsn={}", rsn);
    let n = abc_midi_notes(&rsn);
    assert!(!n.iter().any(|x| x.2==65), "n={:?}", n);
}
#[test]
fn test_user_decorations() {
    let abc = tune_h("WC tD E F|", "M:4/4\nL:1/4\nU:W=!fermata!\nU:t=!accent!\nK:C");
    let rsn = abc_convert(&abc).rsn;
    assert!(rsn.contains("c4\\fermata"), "rsn={}", rsn);
    assert!(rsn.contains("d4>"), "rsn={}", rsn);
}
#[test]
fn test_static_and_transposing_macros() {
    let abc = tune_h("~B2 ~d2|!fill!c4|", "M:4/4\nL:1/4\nm: ~n2 = (3o/n/m/ n\nm: !fill! = {AG}\nK:C");
    assert_eq!(abc_pitches(&abc), vec![72,71,69,71,76,74,72,74,69,67,72]);
    assert!(abc_convert(&abc).rsn.contains("\\grace[a4 g4] c5"), "rsn={}", abc_convert(&abc).rsn);
}
#[test]
fn test_microtones_any_size_and_bar_persistence() {
    let abc = tune("^3/4C C =C ^/D|_1/4E E E F|");
    let rsn = abc_convert(&abc).rsn;
    assert!(rsn.contains("c4<+75> c4<+75> cn4 d4<+50>"), "rsn={}", rsn);
    assert!(rsn.contains("e4<-25> e4<-25> e4<-25> f4"), "rsn={}", rsn);
    let data = convert_bytes(&rsn);
    let mf = parse_midi(&data);
    let bends: Vec<i128> = bend_values(&mf).into_iter().filter(|v| *v!=0).collect();
    assert_eq!(bends, vec![3072,3072,2048,-1024,-1024,-1024]);
}
#[test]
fn test_syllable_on_tied_note_is_kept_with_plus() {
    let abc = tune("C2- C2|D4|\nw:la la so");
    let t = abc_convert(&abc);
    assert!(norm(&t.rsn).contains("ly: | la +la | so |"), "rsn={}", t.rsn);
    assert_eq!(t.warnings, Vec::<String>::new());
}
#[test]
fn test_hold_on_tied_note_needs_no_plus() {
    let rsn = abc_convert(&tune("C2- C2|D4|\nw:la _ so")).rsn;
    assert!(norm(&rsn).contains("ly: | la | so |"), "rsn={}", rsn);
}
// ---- Regressions (Python test_abc2rsn.Regressions) ----
#[test]
fn test_key_change_at_bar_start_applies_to_that_bar() {
    let t = abc_convert(&tune("[K:D]=F4-|F4|"));
    assert!(t.rsn.contains("\\key D fn4~ | fn4 |"), "rsn={}", t.rsn);
    let got: Vec<(f64,bool,i128)> = abc_midi_notes(&t.rsn).iter().map(|n| (n.0, n.1>4.0, n.2)).collect();
    assert_eq!(got, vec![(0.0,true,65)]);
    assert!(abc_convert(&tune("[K:D]^/F4|F4|")).rsn.contains("\\key D fn4<+50> | f4 |"), "rsn={}", abc_convert(&tune("[K:D]^/F4|F4|")).rsn);
    assert_eq!(abc_pitches(&tune("C4|[K:D]Z|=F2 F2|F4|")), vec![60,65,65,66]);
}
#[test]
fn test_text_below_staff_after_a_command() {
    let rsn = abc_convert(&tune("!p!\"_soft\"C !trill!\"_x\"\"^y\"(D E) F|")).rsn;
    assert!(rsn.contains("c4_\"soft\"\\p"), "rsn={}", rsn);
    assert!(rsn.contains("(d4_\"x\"^\"y\"\\trill e4)"), "rsn={}", rsn);
    assert_eq!(abc_midi_notes(&rsn).len(), 10);
}
#[test]
fn test_marks_before_a_bar_line_stay_in_their_bar() {
    let abc = tune("C D E F !fine!|G4|A4 !D.C.alfine!|]");
    let t = abc_convert(&abc);
    assert!(t.rsn.contains("f4\\fine | g4 | a4\\dc.alfine |]"), "rsn={}", t.rsn);
    assert_eq!(t.warnings, Vec::<String>::new());
    assert_eq!(abc_pitches(&abc), vec![60,62,64,65,67,69,60,62,64,65]);
    assert!(abc_convert(&tune("C4|] !D.C.!")).rsn.contains("c4\\dc |]"), "rsn={}", abc_convert(&tune("C4|] !D.C.!")).rsn);
    assert!(abc_convert(&tune("Z2!fine!|D4|")).rsn.contains("| R | R\\fine | d4 |"), "rsn={}", abc_convert(&tune("Z2!fine!|D4|")).rsn);
    assert!(abc_convert(&tune("C4!segno!|D4|")).rsn.contains("| c4 | d4\\segno |"), "rsn={}", abc_convert(&tune("C4!segno!|D4|")).rsn);
}
#[test]
fn test_leftover_marks_are_warned() {
    let t = abc_convert(&tune("C4!segno!\"^end\"|]"));
    assert!(t.warnings.iter().any(|w| w.contains("no note after \\segno, ^\"end\"")), "warnings={:?}", t.warnings);
}
#[test]
fn test_jump_without_target_is_dropped_with_warning() {
    for mark in ["D.S.", "dacoda"] {
        let t = abc_convert(&tune(&format!("C4!{}!|D4|", mark)));
        assert!(t.warnings.iter().any(|w| w.contains("to go with it; dropped")), "mark={} warnings={:?}", mark, t.warnings);
        abc_midi_notes(&t.rsn);
    }
}
#[test]
fn test_duplicate_and_unsafe_tune_numbers_get_their_own_files() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-abc-dup-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("s.abc");
    let body: Vec<String> = [("1","A"),("1","B"),("1/2","C"),("../x","D"),("1-2","E")].iter().map(|(x,t)| format!("X:{}\nT:{}\nK:C\nC8|\n", x, t)).collect();
    std::fs::write(&src, body.join("\n")).unwrap();
    let out = std::process::Command::new(bin).arg("abc").arg(&src).current_dir(&dir).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(out.status.code(), Some(0), "err={}", err);
    let mut titles: std::collections::BTreeMap<String,String> = std::collections::BTreeMap::new();
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        let p = e.path();
        if p.extension().map(|x| x=="rsn").unwrap_or(false) {
            let content = std::fs::read_to_string(&p).unwrap();
            if let Some(i) = content.find("title: \"") {
                let rest = &content[i + "title: \"".len()..];
                let first = rest.chars().next().unwrap().to_string();
                titles.insert(p.file_name().unwrap().to_string_lossy().to_string(), first);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    let want: std::collections::BTreeMap<String,String> = [("s-1.rsn","A"),("s-1-2.rsn","B"),("s-1_2.rsn","C"),("s-x.rsn","D"),("s-1-2-2.rsn","E")].iter().map(|(k,v)| (k.to_string(), v.to_string())).collect();
    assert_eq!(titles, want);
    assert!(err.contains("X:1 is repeated"), "err={}", err);
}
#[test]
fn test_music_line_starting_with_note_and_repeat() {
    assert_eq!(abc_pitches(&tune("|:C D E F|\nE:|")), vec![60,62,64,65,64,60,62,64,65,64].into_iter().collect::<Vec<_>>().into_iter().take(10).collect::<Vec<_>>());
    assert_eq!(abc_pitches(&tune("C4|\nE::F|")), vec![60,64,60,64,65]);
    assert!(abc_convert(&tune("C4|\nN:x")).rsn.contains("notes: \"x\""), "rsn={}", abc_convert(&tune("C4|\nN:x")).rsn);
}
#[test]
fn test_repeat_count_from_colons() {
    assert_eq!(abc_pitches(&tune("|::C4::|D4|")), vec![60,60,60,62]);
    assert!(abc_convert(&tune("|:::C4:::|D4|")).rsn.contains(":|x4"), "rsn={}", abc_convert(&tune("|:::C4:::|D4|")).rsn);
    assert_eq!(abc_pitches(&tune("|:C4:::D4:|")), vec![60,60,60,62,62]);
    let t = abc_convert(&tune("|::C4:|"));
    assert!(t.warnings.iter().any(|w| w.contains("start repeat asks for 3")), "warnings={:?}", t.warnings);
    assert_eq!(abc_pitches(&tune("|::C4:|")), vec![60,60,60]);
}
#[test]
fn test_repeat_count_with_endings() {
    let abc = tune("|::C4|1,2 D4::|3 E4|]");
    assert_eq!(abc_pitches(&abc), vec![60,62,60,62,60,64]);
    assert_eq!(abc_convert(&abc).warnings, Vec::<String>::new());
    let t = abc_convert(&tune("|:C4|1 D4::|\n|2 E4|]"));
    assert!(t.warnings.iter().any(|w| w.contains("endings are used")), "warnings={:?}", t.warnings);
    let ps: Vec<i128> = abc_midi_notes(&t.rsn).iter().map(|x| x.2).collect();
    assert_eq!(ps, vec![60,62,60,64]);
}
#[test]
fn test_file_header_fields_apply_to_every_tune() {
    let text = "L:1/16\nC:File\nU:W=!fermata!\nV:9\n\nX:1\nT:A\nM:1/4\nK:C\nWCDEF|\n\nL:1/2\n\nX:2\nT:B\nC:Own\nL:1/8\nM:2/4\nK:C\nCDEF|\n";
    let tunes = convert_abc(text, "test.abc", None);
    assert_eq!(tunes.len(), 2);
    let a = &tunes[0]; let b = &tunes[1];
    assert!(a.rsn.contains("| c4\\fermata d4 e4 f4 |"), "a.rsn={}", a.rsn);
    assert_eq!(onsets_of_rsn(&a.rsn), vec![0.0,0.25,0.5,0.75]);
    assert!(a.rsn.contains("composer: \"File\""), "a.rsn={}", a.rsn);
    assert!(a.warnings.iter().any(|w| w.contains("V: field in the file header")), "a.warnings={:?}", a.warnings);
    assert!(b.rsn.contains("composer: \"Own\""), "b.rsn={}", b.rsn);
    assert_eq!(onsets_of_rsn(&b.rsn), vec![0.0,0.5,1.0,1.5]);
}
#[test]
fn test_lyrics_and_text_with_rsn_syntax() {
    let t = abc_convert(&tune("C D E F|\nw:a//b c\\d //e f"));
    assert!(t.rsn.contains("ly: | \"a//b\" \"c\\\\d\" \"//e\" f |"), "rsn={}", t.rsn);
    assert_eq!(abc_midi_notes(&t.rsn).len(), 4);
    let t = abc_convert(&tune("\"C//E\"C \"^$a\"D \"$b\"E F|\nw:$5 y"));
    assert!(t.warnings.iter().any(|w| w.contains("motif")), "warnings={:?}", t.warnings);
    assert_eq!(abc_midi_notes(&t.rsn).len(), 4);
    abc_midi_notes(&abc_convert(&tune_h("C4|", "M:4/4\nL:1/4\nQ:\"a\\\\\" 1/4=90\nK:C")).rsn);
}
#[test]
fn test_title_reaches_midi_unchanged() {
    // Python: Converter(title from RSN frontmatter).convert(); conv.title == title
    for title in ["The \"Lark", "\"Quoted\"", "'Twas", "Rock 'n'", "back \\ slash", "a // b", "Plain"] {
        let abc = format!("X:1\nT:{}\nK:C\nC8|\n", title);
        let rsn = abc_convert(&abc).rsn;
        let mut conv = rsn::convert::Converter::from_text("t.rsn", &rsn).unwrap();
        conv.convert().unwrap();
        assert_eq!(conv.title.as_deref(), Some(title), "title={:?} rsn={}", title, rsn);
    }
}
#[test]
fn test_pitches_outside_the_range_are_moved_with_warning() {
    let t = abc_convert(&tune("C,,,,, C,,,, c''''' ^g''''|"));
    assert!(t.rsn.contains("| c0 c0 c9 g#8 |"), "rsn={}", t.rsn);
    assert_eq!(t.warnings.iter().filter(|w| w.contains("outside the range")).count(), 3, "warnings={:?}", t.warnings);
    let ps: Vec<i128> = abc_midi_notes(&t.rsn).iter().map(|x| x.2).collect();
    assert_eq!(ps, vec![12,12,120,116]);
    assert_eq!(abc_convert(&tune("C,,,, g''''|")).warnings, Vec::<String>::new());
}
#[test]
fn test_large_microtones_are_warned() {
    let t = abc_convert(&tune("^5/2C _2/1D ^30/1E F|"));
    assert!(t.rsn.contains("| c4<+250> d4<-200> e4<+1200> f4 |"), "rsn={}", t.rsn);
    assert_eq!(t.warnings.iter().filter(|w| w.contains("plays at most 200")).count(), 2, "warnings={:?}", t.warnings);
    assert_eq!(t.warnings.iter().filter(|w| w.contains("limited to 1200")).count(), 1, "warnings={:?}", t.warnings);
}
#[test]
fn test_tie_without_a_target_is_dropped_with_warning() {
    let lost = "reaches no note of the same pitch; dropped";
    check_repair("C4-|D4|", "| c4 | d4 |", &["test.abc:6: warning: tie after c4 reaches no note of the same pitch; dropped"]);
    check_repair("C4-|]", "| c4 |]", &[lost]);
    check_repair("C2- z2|C4|", "| c4 r | c4 |", &[lost]);
    check_repair("^F4-|=F4|", "| f#4 | fn4 |", &[lost]);
    check_repair("[CEG]4-|[CE]4|", "| [c4~,e4~,g4] | [c4,e4] |", &["tie after g4 reaches no note of the same pitch; dropped"]);
    check_repair("C4 & E4-|C4|", ".v2: | e4 | s |", &["tie after e4 reaches no note of the same pitch; dropped"]);
}
#[test]
fn test_tie_is_checked_in_play_order() {
    let lost = "reaches no note of the same pitch; dropped";
    check_repair("|:D4|1 C4-:|2 C4|]", "|: d4 |1 c4 :|2 c4 |]", &[lost]);
    check_repair("|:C4|1 C4-:|2 C4|]", "|: c4 |1 c4~ :|2 c4 |]", &[]);
    check_repair("|:D4|C4-|1 E4:|2 C4|]", "| c4~ |1 e4 :|2 c4 |]", &[]);
    let n = check_repair("|:D4|1 ^F4-:|2 F4|]", "|1 f#4 :|2 f4 |]", &[lost]);
    let ps: Vec<i128> = n.iter().map(|x| x.2).collect();
    assert_eq!(ps, vec![62,66,62,65]);
}
#[test]
fn test_lyrics_follow_a_dropped_tie() {
    let t = abc_convert(&tune("|:D4|1 C4-:|2 C4|]\nw:a b _"));
    assert!(norm(&t.rsn).contains("ly: | a | b | _ |"), "rsn={}", t.rsn);
    let (conv, _) = convert(&t.rsn);
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_unclosed_slur_is_dropped_with_warning() {
    let lost = "slur start without a slur end; dropped";
    check_repair("(C D E F|G4|]", "| c4 d4 e4 f4 | g4 |]", &[lost]);
    check_repair("(C (D E) F|G4|]", "| c4 (d4 e4) f4 | g4 |]", &[lost]);
    check_repair("(C D E F & G,4)|]", "| c4 d4 e4 f4 |]", &[lost, "slur end without a slur start"]);
    check_repair("|:(C4|1 D4):|2 E4)|]", "|: (c4 |1 d4) :|2 e4) |]", &[]);
    check_repair("|:C4|1 (D4:|2 E4)|]", "|: c4 |1 d4 :|2 e4 |]", &[lost, "slur end without a slur start"]);
}
#[test]
fn test_open_hairpin_is_dropped_with_warning() {
    let lost = "is never ended; dropped";
    check_repair("!<(!C D E F|G4|]", "| c4 d4 e4 f4 | g4 |]", &[&format!("hairpin \\< {}", lost)]);
    check_repair("!<(!C !>(!D E F|]", "| c4 d4 e4 f4 |]", &[&format!("hairpin \\< {}", lost), &format!("hairpin \\> {}", lost)]);
    check_repair("!<(!C D !<)!E !>(!F|]", "| c4\\< d4 e4\\! f4 |]", &[&format!("hairpin \\> {}", lost)]);
    check_repair("!<(!C D E F|!f!G4|]", "| c4\\< d4 e4 f4 | g4\\f |]", &[]);
    check_repair("C D E !<(!F & !<)!C4|]", "| c4 d4 e4 f4 |]", &[&format!("hairpin \\< {}", lost)]);
}
#[test]
fn test_overlay_accidentals_are_resolved_by_time() {
    let t = abc_convert(&tune("c d e ^f & f4|]"));
    assert!(t.rsn.contains("| c5 d5 e5 f#5 |]"), "rsn={}", t.rsn);
    assert!(norm(&t.rsn).contains(".v2: | fn5 |]"), "rsn={}", t.rsn);
    let got: Vec<(f64,i128)> = abc_midi_notes(&t.rsn).iter().map(|x| (x.0,x.2)).collect();
    assert_eq!(got, vec![(0.0,72),(0.0,77),(1.0,74),(2.0,76),(3.0,78)]);
    let t = abc_convert(&tune("c d e f & ^f2 z2|]"));
    assert!(t.rsn.contains("| c5 d5 e5 f#?5 |]"), "rsn={}", t.rsn);
    assert_eq!(abc_midi_notes(&t.rsn).iter().map(|x| (x.0,x.2)).collect::<Vec<_>>(), vec![(0.0,72),(0.0,78),(1.0,74),(2.0,76),(3.0,78)]);
    let (conv, _) = convert(&t.rsn);
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_bad_tuplet_is_ignored_with_warning() {
    for bad in ["(0","(00","(0:2:3","(3:0","(3:0:3","(3:2:0","(1","(999999999","(3:999999999"] {
        let t = abc_convert(&tune(&format!("{} C D E F|G4|]", bad)));
        assert_eq!(t.warnings.len(), 1, "bad={} warnings={:?}", bad, t.warnings);
        assert!(t.rsn.contains("| c4 d4 e4 f4 | g4 |]"), "bad={} rsn={}", bad, t.rsn);
        let sts: Vec<f64> = abc_midi_notes(&t.rsn).iter().map(|x| x.0).collect();
        assert_eq!(sts, vec![0.0,1.0,2.0,3.0,4.0], "bad={}", bad);
    }
    let big = format!("({} C D E F|G4|]", "9".repeat(5000));
    let t = abc_convert(&tune(&big));
    assert_eq!(t.warnings.len(), 1, "warnings={:?}", t.warnings);
    assert!(t.rsn.contains("| c4 d4 e4 f4 | g4 |]"), "rsn={}", t.rsn);
    for good in ["(4:4","(3:3:9","(1:1"] {
        assert_eq!(abc_convert(&tune(&format!("{} C D E F|G4|]", good))).warnings, Vec::<String>::new(), "good={}", good);
    }
}
#[test]
fn test_malformed_tempo_is_skipped_with_warning() {
    for value in ["9/21/4=60","1/0=60"] {
        for abc in [tune_h("C4|", &format!("M:4/4\nL:1/4\nQ:{}\nK:C", value)), tune(&format!("C4|[Q:{}]D4|", value))] {
            let t = abc_convert(&abc);
            assert!(t.warnings.iter().any(|w| w.contains("unsupported tempo")), "value={} warnings={:?}", value, t.warnings);
            assert!(!t.rsn.contains("tempo"), "rsn={}", t.rsn);
            abc_midi_notes(&t.rsn);
        }
    }
    let big = format!("{}/4=60", "1".repeat(400));
    for abc in [tune_h("C4|", &format!("M:4/4\nL:1/4\nQ:{}\nK:C", big)), tune(&format!("C4|[Q:{}]D4|", big))] {
        let t = abc_convert(&abc);
        assert!(t.warnings.iter().any(|w| w.contains("unsupported tempo")), "warnings={:?}", t.warnings);
        assert!(!t.rsn.contains("tempo"), "rsn={}", t.rsn);
        abc_midi_notes(&t.rsn);
    }
    let quoted = "\"Fast\" 9/21/4=60";
    for abc in [tune_h("C4|", &format!("M:4/4\nL:1/4\nQ:{}\nK:C", quoted)), tune(&format!("C4|[Q:{}]D4|", quoted))] {
        let t = abc_convert(&abc);
        assert!(t.warnings.iter().any(|w| w.contains("unsupported tempo")), "warnings={:?}", t.warnings);
        assert!(!t.rsn.contains("tempo"), "rsn={}", t.rsn);
        abc_midi_notes(&t.rsn);
    }
    assert!(abc_convert(&tune_h("C4|", "M:4/4\nL:1/4\nQ:1/8 1/8=120\nK:C")).rsn.contains("tempo 120"));
}// ---- Corpus (Python test_abc2rsn.Corpus) ----
#[test]
fn test_every_corpus_tune_compiles() {
    let Some(dir) = corpus_dir() else { return; };
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x=="abc").unwrap_or(false)).collect();
    files.sort();
    assert!(files.len() >= 10, "files={:?}", files);
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let fname = f.file_name().unwrap().to_string_lossy().to_string();
        for t in convert_abc(&text, &fname, None) {
            let (conv, _) = convert(&t.rsn);
            assert_eq!(conv.warnings, Vec::<String>::new(), "file={} tune={} rsn={}", fname, t.number, t.rsn);
        }
    }
}
fn notes_from_mid_bytes(data: &[u8]) -> Vec<(f64,i128)> {
    let mf = parse_midi(data);
    let mut out: Vec<(f64,i128)> = vec![];
    for tr in mf.tracks.iter().skip(1) {
        let mut on: std::collections::HashMap<i128,i128> = std::collections::HashMap::new();
        for m in tr {
            if m.typ=="note_on" && m.vel!=0 { on.insert(m.note, m.abs_tick); }
            else if (m.typ=="note_on"||m.typ=="note_off") && on.contains_key(&m.note) {
                let s = on.remove(&m.note).unwrap();
                out.push((round_to(s as f64 / mf.ticks_per_beat as f64,3), m.note));
            }
        }
    }
    out.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
    out
}
#[test]
fn test_matches_music21() {
    // Ported without music21 (test-only oracle): expected (onset,pitch) lists
    // come from the committed .mid goldens next to each corpus .abc.
    let Some(dir) = corpus_dir() else { return; };
    let skip = ["irregular.abc","waltz.abc","voices.abc","overlays.abc"];
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x=="abc").unwrap_or(false)).collect();
    files.sort();
    for f in &files {
        let fname = f.file_name().unwrap().to_string_lossy().to_string();
        if skip.contains(&fname.as_str()) { continue; }
        let text = std::fs::read_to_string(f).unwrap();
        let tunes = convert_abc(&text, &fname, None);
        let stem = fname.trim_end_matches(".abc").to_string();
        for t in &tunes {
            let mid_path = if tunes.len() > 1 { dir.join(format!("{}-{}.mid", stem, t.number)) } else { dir.join(format!("{}.mid", stem)) };
            if !mid_path.is_file() { continue; }
            let expected = notes_from_mid_bytes(&std::fs::read(&mid_path).unwrap());
            let mut ours: Vec<(f64,i128)> = abc_midi_notes(&t.rsn).iter().map(|n| (n.0,n.2)).collect();
            ours.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
            assert_eq!(ours, expected, "file={} tune={}", fname, t.number);
        }
    }
}
// ---- Robustness (Python test_abc2rsn.Robustness) ----
// Python uses random.Random(seed); ported with a local xorshift64 PRNG:
// same properties asserted (no crash, output compiles / warned), different draws.
struct XorShift(u64);
impl XorShift {
    fn next_u64(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x }
    fn below(&mut self, n: usize) -> usize { (self.next_u64() % n as u64) as usize }
    fn chance(&mut self, p: f64) -> bool { (self.next_u64() % 10000) as f64 / 10000.0 < p }
}
fn corpus_texts() -> Vec<String> {
    let Some(dir) = corpus_dir() else { return vec![]; };
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x=="abc").unwrap_or(false)).collect();
    files.sort();
    files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect()
}
#[test]
fn test_corrupted_input_never_crashes_and_output_compiles() {
    let texts = corpus_texts();
    if texts.is_empty() { return; }
    let mut rng = XorShift(3);
    let alphabet: Vec<char> = "ABCDEFGabcdefgzxZ[]|:()-<>/2348,'^_=!{}\"~.HTK:LMV&w \n".chars().collect();
    for _ in 0..300 {
        let mut s: Vec<char> = rng_choice(&texts, &mut rng).chars().collect();
        if s.is_empty() { continue; }
        let edits = 1 + rng.below(5);
        for _ in 0..edits {
            if s.is_empty() { break; }
            let i = rng.below(s.len());
            let r = rng.next_u64() as f64 / u64::MAX as f64;
            if r < 0.4 { s[i] = alphabet[rng.below(alphabet.len())]; }
            else if r < 0.7 { s.insert(i, alphabet[rng.below(alphabet.len())]); }
            else { s.remove(i); }
        }
        let mutated: String = s.into_iter().collect();
        for t in convert_abc(&mutated, "test.abc", None) {
            match convert_named("t.rsn", &t.rsn) {
                Ok(_) => {}
                Err(e) => panic!("corrupted input produced uncompiling RSN: {}\nmutated={:?}\nrsn={}", e.format(), mutated, t.rsn),
            }
        }
    }
}
fn rng_choice<'a>(texts: &'a [String], rng: &mut XorShift) -> &'a String { &texts[rng.below(texts.len())] }
#[test]
fn test_mutated_input_is_valid_or_warned() {
    let texts = corpus_texts();
    if texts.is_empty() { return; }
    let mut rng = XorShift(11);
    let bits = ["!p!\"_low\"","!fine!|","!D.S.!","!D.C.!|","!dacoda!|","!segno!","!coda!","::|","|::",":::","[K:D]","[K:Eb]=F-|","C,,,,,,","^g''''","^9/2","\nE:|\n","\nw:a//b /*c $d \\e\n","\"^$a//\"","\"C//E\"","Z3","-","&","|1",":|2","\nK:F\n","\nM:3/4\n"];
    for _ in 0..400 {
        let mut s = rng_choice(&texts, &mut rng).clone();
        let edits = 1 + rng.below(4);
        for _ in 0..edits {
            if s.is_empty() { break; }
            let byte_idx: Vec<usize> = s.char_indices().map(|(i,_)| i).collect();
            let ci = rng.below(byte_idx.len());
            let i = byte_idx[ci];
            let offset = if rng.chance(0.0) { 0 } else if rng.below(2) == 0 { 0 } else { 1 };
            let inj = bits[rng.below(bits.len())];
            if offset == 0 { s.insert_str(i, inj); } else {
                let next = byte_idx.get(ci + 1).copied().unwrap_or(s.len());
                s.insert_str(next, inj);
            }
        }
        for t in convert_abc(&s, "test.abc", None) {
            if let Err(e) = convert_named("t.rsn", &t.rsn) {
                assert!(!t.warnings.is_empty(), "silent bad RSN: {}\ninput={:?}\nrsn={}", e.format(), s, t.rsn);
            }
        }
    }
}
#[test]
fn test_command_line() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-abc-cli-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("song.abc");
    std::fs::write(&src, tune("C D E F|G4|]")).unwrap();
    let out = std::process::Command::new(bin).args(["abc", "--midi"]).arg(&src).current_dir(&dir).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    let ok_rsn = dir.join("song.rsn").is_file();
    let ok_mid = dir.join("song.mid").is_file();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "err={}", err);
    assert!(ok_rsn, "song.rsn missing");
    assert!(ok_mid, "song.mid missing");
}
// ---- FeatureFixtures (Python test_abc2rsn.FeatureFixtures) ----
// music21 cross-checks replaced by the committed expected (onset,pitch) lists.
fn fixture_ours(name: &str) -> (TuneRes, Vec<(f64,i128)>) { fixture_ours_idx(name, 0) }
fn fixture_ours_idx(name: &str, idx: usize) -> (TuneRes, Vec<(f64,i128)>) {
    let Some(dir) = fixture_dir() else { panic!("fixtures dir not found"); };
    let text = std::fs::read_to_string(dir.join(name)).unwrap();
    let tunes = convert_abc(&text, name, None);
    let t = &tunes[idx];
    let (conv, _) = convert(&t.rsn);
    assert_eq!(conv.warnings, Vec::<String>::new(), "fixture {} rsn warnings", name);
    let mut got: Vec<(f64,i128)> = abc_midi_notes(&t.rsn).iter().map(|n| (n.0,n.2)).collect();
    got.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
    (tunes.into_iter().nth(idx).unwrap(), got)
}
fn check_cli_rust(t: &TuneRes) {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-fixture-cli-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&dir).unwrap();
    let rsn_path = dir.join("f.rsn");
    std::fs::write(&rsn_path, &t.rsn).unwrap();
    let out = std::process::Command::new(bin).args(["midi", "--check"]).arg(&rsn_path).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stderr={} stdout={}", err, String::from_utf8_lossy(&out.stdout));
    assert!(!err.to_lowercase().contains("warning"), "stderr={}", err);
}
#[test]
fn test_tuplets_incl_compound() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("tuplets.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,60),(0.333,62),(0.667,64),(1.0,65),(2.0,67),(3.0,69),(4.0,60),(4.667,62),(5.333,64),(6.0,65),(7.0,67)];
    assert_eq!(got, exp);
    assert_eq!(got.len(), 11);
    assert_eq!(got.last().unwrap().0 + 1.0, 8.0);
    check_cli_rust(&t);
}
#[test]
fn test_repeats_voltas_tie_into_ending2() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("repeats-voltas-tie.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,62),(4.0,66),(8.0,62),(12.0,65)];
    assert_eq!(got, exp);
    assert_eq!(got.len(), 4);
    assert_eq!(got.last().unwrap().0 + 4.0, 16.0);
    assert!(t.warnings.iter().any(|w| w.contains("tie")), "warnings={:?}", t.warnings);
    check_cli_rust(&t);
}
#[test]
fn test_grace_notes() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("grace-notes.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,67),(0.25,69),(1.0,71),(2.0,65),(2.125,64),(2.25,65),(3.0,67)];
    assert_eq!(got, exp);
    assert!(t.rsn.contains("\\grace[g4] a4"), "rsn={}", t.rsn);
    assert!(t.rsn.contains("\\grace[f4 e4] f4"), "rsn={}", t.rsn);
    assert_eq!(got.last().unwrap().0 + 1.0, 4.0);
    check_cli_rust(&t);
}
#[test]
fn test_lyrics_fixture() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("lyrics.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,60),(1.0,62),(2.0,64),(3.0,65),(4.0,67),(6.0,69)];
    assert_eq!(got, exp);
    assert!(t.rsn.contains("ly: | One two three four | Five six |"), "rsn={}", t.rsn);
    assert_eq!(got.last().unwrap().0 + 2.0, 8.0);
    check_cli_rust(&t);
}
#[test]
fn test_multi_tune() {
    let Some(dir) = fixture_dir() else { return; };
    let text = std::fs::read_to_string(dir.join("multi-tune.abc")).unwrap();
    let tunes = convert_abc(&text, "multi-tune.abc", None);
    assert_eq!(tunes.len(), 2);
    let exps: Vec<Vec<(f64,i128)>> = vec![
        vec![(0.0,60),(1.0,62),(2.0,64)],
        vec![(0.0,59),(1.0,69),(2.0,67),(3.0,59),(5.0,69)],
    ];
    for (i, t) in tunes.iter().enumerate() {
        let (conv, _) = convert(&t.rsn);
        assert_eq!(conv.warnings, Vec::<String>::new(), "tune {}", i);
        let mut got: Vec<(f64,i128)> = abc_midi_notes(&t.rsn).iter().map(|n| (n.0,n.2)).collect();
        got.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
        assert_eq!(got, exps[i], "tune {}", i);
        check_cli_rust(t);
    }
}
#[test]
fn test_broken_rhythm_fixture() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("broken-rhythm.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,69),(0.75,71),(1.0,69),(1.25,71),(2.0,69),(2.875,71),(3.0,69),(3.125,71)];
    assert_eq!(got, exp);
    assert_eq!(got.len(), 8);
    check_cli_rust(&t);
}
#[test]
fn test_mid_tune_key_and_meter_change() {
    if fixture_dir().is_none() { return; }
    let (t, got) = fixture_ours("key-meter-change.abc");
    let exp: Vec<(f64,i128)> = vec![(0.0,60),(1.0,62),(2.0,64),(3.0,65),(4.0,71),(5.0,72),(6.0,74),(7.0,76),(9.0,66)];
    assert_eq!(got, exp);
    assert!(t.rsn.contains("\\time 3/4"), "rsn={}", t.rsn);
    assert!(t.rsn.contains("\\key G"), "rsn={}", t.rsn);
    assert_eq!(got.last().unwrap().0 + 2.0, 11.0);
    check_cli_rust(&t);
}