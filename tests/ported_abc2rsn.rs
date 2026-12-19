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
    let p = manifest.parent().unwrap().join("rsn").join("examples").join("abc");
    if p.is_dir() { Some(p) } else { None }
}
fn fixture_dir() -> Option<std::path::PathBuf> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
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
}