#[allow(unused_imports)]
use std::collections::HashMap;
mod common;
use common::*;
use rsn::convert::Converter;

fn piano(body: &str) -> String {
    format!("rsn 1.0\npart pno \"Piano\" instrument=piano\nstaff pno.rh clef=treble\nstaff pno.lh clef=bass\npart vln \"Violin\" instrument=violin\n\n{}\n", body)
}
fn tab_song(body: &str) -> String {
    format!("rsn 1.0\n\npart g \"G\"\nstaff g clef=tab\n\ng: {}\n", body)
}

// ---- Rhythm (Python test_rsn2midi.Rhythm) ----
#[test]
fn test_even_split_groups_weights_holds() {
    let (_, mf) = convert(&song("| c4 d4 [e4 f4] g4 | c4@2 d4 e4 | c4 _ d4 e4 | c4:4. d4:8 e4 |"));
    assert_eq!(starts(&mf), vec![0.0,1.0,2.0,2.5,3.0,4.0,6.0,7.0,8.0,10.0,11.0,12.0,13.5,14.0]);
}
#[test]
fn test_triplet_and_repeat_operators() {
    let (_, mf) = convert(&song("| c4 [d4 e4 f4] g4 a4 | c4*4 d4 e4 f4 | c4!2 d4@2 |"));
    let s = starts(&mf);
    assert!((s[2] - (1.0 + 1.0/3.0)).abs() < 0.001, "s[2]={}", s[2]);
    assert_eq!(&s[6..10], &[4.0,4.25,4.5,4.75]);
    assert_eq!(&s[13..], &[8.0,9.0,10.0]);
}
#[test]
fn test_six_eight_and_weights_as_fractions() {
    let (_, mf) = convert(&song_h("| c4 d4 | c4@3/2 d4@1/2 |", "time 6/8"));
    assert_eq!(starts(&mf), vec![0.0,1.5,3.0,5.25]);
}
#[test]
fn test_tie_across_bar_and_hold_at_bar_start() {
    let (_, mf) = convert(&song("| c4 d4 e4 f4~ | f4@2 g4 a4 | b4@3 c5 | _ d5 e5 f5 |"));
    let n = notes(&mf, None);
    let f = n.iter().find(|x| x.2=="F4").unwrap();
    assert_eq!((f.0, round_to(f.1,3)), (3.0, 2.8));
    let c5 = n.iter().find(|x| x.2=="C5").unwrap();
    assert_eq!((c5.0, round_to(c5.1,3)), (11.0, 1.9));
}
#[test]
fn test_tie_after_chord_and_group() {
    let (_, mf) = convert(&song("| [c4,e4,g4]@2~ [c4,e4,g4]@2 | [d4 e4]~ e4@3 |"));
    let n = notes(&mf, None);
    assert_eq!(n.len(), 3+2);
    assert_eq!(round_to(n[n.len()-1].1,3), round_to(0.5 + 3.0*0.9, 3));
}
#[test]
fn test_free_time_and_len() {
    let (_, mf) = convert(&song_h(r"| c4:4 d4:4 e4:2 f4:4 | \len 3/4 c4 d4 e4 |", "time none"));
    assert_eq!(starts(&mf), vec![0.0,1.0,2.0,4.0,5.0,6.0,7.0]);
}
#[test]
fn test_pickup_and_short_final_bar() {
    let (conv, mf) = convert(&song_h("| g3:4 | c4 d4 e4 f4 | g4 a4 b4:2 |", "pickup 1/4"));
    assert_eq!(&starts(&mf)[..3], &[0.0,1.0,2.0]);
    assert_eq!(conv.stats_bars_played, 3);
}
#[test]
fn test_swing() {
    let (_, mf) = convert(&song_h("| [c4 d4] [e4 f4] g4 a4 |", "feel swing8"));
    assert!((starts(&mf)[1] - 2.0/3.0).abs() < 0.001, "{}", starts(&mf)[1]);
}

// ---- Pitch (Python test_rsn2midi.Pitch) ----
#[test]
fn test_octave_numbers() {
    let (_, mf) = convert(&song("| c4 g3 c5 f5 | b4 e4 a0 c8 |"));
    assert_eq!(pitches(&mf), vec!["C4","G3","C5","F5","B4","E4","A0","C8"]);
}
#[test]
fn test_every_note_needs_an_octave() {
    for (body, hint) in [("| c4 d e4 f4 |","needs an octave number"),("| c4 d+ e4 f4 |","octave marks"),("| [c4,e,g4] |","needs an octave number"),(r"| \grace[d] c4 d4 e4 f4 |","needs an octave number")] {
        let e = err_of(&song(body));
        assert_eq!(e.code, "E308", "body={} err={}", body, e.format());
        assert!(e.message.contains(hint), "body={} msg={}", body, e.message);
    }
}
#[test]
fn test_old_octave_settings_are_rejected() {
    for header in ["octave 4", "pitchmode fixed"] {
        let e = err_of(&song_h("| c4 |", header));
        assert_eq!(e.code, "E301", "header={}", header);
    }
    let e = err_of("rsn 1.0\npart a \"A\"\nstaff a octave=3\n\na: | c4 |\n");
    assert!(!e.code.is_empty(), "expected RSNError, got code {:?}", e.code);
}
#[test]
fn test_key_signature_and_bar_accidentals() {
    let (_, mf) = convert(&song_h("| f4 c4 fn4 f4 | f4 f#?4 b4 bb4 |", "key D"));
    assert_eq!(pitches(&mf), vec!["F#4","C#4","F4","F4","F#4","F#4","B4","A#4"]);
}
#[test]
fn test_modes_and_custom_key() {
    let (_, mf) = convert(&song_h("| b3 e4 |", "key D dorian"));
    assert_eq!(pitches(&mf), vec!["B3","E4"]);
    let (_, mf) = convert(&song_h("| f4 c4 g3 |", "key [f# c# g#]"));
    assert_eq!(pitches(&mf), vec!["F#4","C#4","G#3"]);
}
#[test]
fn test_double_accidentals_and_flat_b() {
    let (_, mf) = convert(&song("| bb3 bbb3 c##4 ebb4 |"));
    assert_eq!(pitches(&mf), vec!["A#3","A3","D4","D4"]);
}
#[test]
fn test_microtone_pitch_bend() {
    let (_, mf) = convert(&song("| c4<+50> d4 |"));
    let bends = bend_values(&mf);
    assert_eq!(bends[0], 2048);
}
#[test]
fn test_transpose_and_ottava() {
    let (_, mf) = convert(&song_h(r"| c4 \8va c4 \loco c4 c4 |", "transpose -2"));
    assert_eq!(pitches(&mf), vec!["A#3","A#4","A#3","A#3"]);
}

// ---- Score (Python test_rsn2midi.Score) ----
#[test]
fn test_staves_voices_and_parts() {
    let body = "vln:       | g4@2 a4 b4 | c5@4 |\npno.rh:    | [g5,b5,d6]@4 | [c5,e5,g5]@4 |\npno.lh:    | g1@2 d2 | c2@4 |\npno.lh.v2: | s@4 | g1@4 |";
    let (_, mf) = convert(&piano(body));
    assert_eq!(programs(&mf), vec![0,40]);
    assert_eq!(notes(&mf, Some(1)).len(), 4);
    assert!(notes(&mf, Some(0)).iter().any(|n| n.0==4.0 && n.2=="G1"), "notes ch0 at 4: {:?}", notes(&mf,Some(0)));
}
#[test]
fn test_in_bar_voices() {
    let (_, mf) = convert(&song("| [e4 f4 g4 a4, c4@4] |"));
    let n = notes(&mf, None);
    assert_eq!(n.len(), 5);
    assert_eq!(round_to(n.iter().map(|x| x.1).fold(0.0f64, f64::max),3), 3.6);
}
#[test]
fn test_missing_staff_rests() {
    let body = "vln: | c4 d4 e4 f4 |\n\npno.rh: | c5@4 |";
    let (_, mf) = convert(&piano(body));
    assert_eq!(notes(&mf, Some(0))[0].0, 4.0);
}
#[test]
fn test_multirest_counts_as_bars() {
    let body = "vln: | R*3 | c4@4 |\npno.rh: | c5 | d5 | e5 | f5 |";
    let (_, mf) = convert(&piano(body));
    assert_eq!(notes(&mf, Some(1))[0].0, 12.0);
}
#[test]
fn test_percussion_and_tab() {
    let text = "rsn 1.0\npart dr \"Drums\"\nstaff dr clef=perc kit=gm\npart gtr \"Guitar\"\nstaff gtr.tab clef=tab tuning=guitar capo=2\n\ndr:      | [hh*2!4, bd sn bd sn] |\ngtr.tab: | 6.0 6.3h 6.5 [5.2,4.2] |\n";
    let (_, mf) = convert(text);
    assert_eq!(notes(&mf, Some(9)).len(), 12);
    let ch0: Vec<String> = notes(&mf, Some(0)).iter().map(|n| n.2.clone()).collect();
    assert_eq!(ch0, vec!["F#2","A2","C#3","F#3"]);
}
#[test]
fn test_polymeter() {
    let text = "rsn 1.0\npart a \"A\"\nstaff a time=3/4\npart b \"B\"\n\na: | c4 d4 e4 | c4 d4 e4 |\nb: | c4 d4 e4 f4 | c4 d4 e4 f4 |\n";
    let (_, mf) = convert(text);
    assert_eq!(notes(&mf, Some(0))[3].0, 3.0);
    assert_eq!(notes(&mf, Some(1))[4].0, 4.0);
}

// ---- Form (Python test_rsn2midi.Form) ----
#[test]
fn test_repeat_with_voltas() {
    let (_, mf) = convert(&song("|: c4 d4 e4 f4 |1 g4@4 :|2 a4@4 |]"));
    let mut want = vec!["C4","D4","E4","F4","G4"];
    want.extend(["C4","D4","E4","F4","A4"]);
    assert_eq!(pitches(&mf), want);
}
#[test]
fn test_combined_volta_token_and_three_passes() {
    let (_, mf) = convert(&song("|: c4@4 :|x3 d4@4 |]"));
    assert_eq!(pitches(&mf), vec!["C4","C4","C4","D4"]);
    let (_, mf) = convert(&song("|: c4@4 |1,2 d4@4 :|3 e4@4 |]"));
    assert_eq!(pitches(&mf), vec!["C4","D4","C4","D4","C4","E4"]);
}
#[test]
fn test_dc_al_fine() {
    let (_, mf) = convert(&song(r"| c4@4 | d4@4 \fine || e4@4 | f4@4 \dc.alfine |]"));
    assert_eq!(pitches(&mf), vec!["C4","D4","E4","F4","C4","D4"]);
}
#[test]
fn test_ds_al_coda() {
    let (_, mf) = convert(&song(r"| c4@4 | \segno d4@4 | e4@4 \tocoda | f4@4 \ds.alcoda || \coda g4@4 |]"));
    assert_eq!(pitches(&mf), vec!["C4","D4","E4","F4","D4","E4","G4"]);
}
#[test]
fn test_tempo_change_and_dynamics() {
    let (_, mf) = convert(&song_h(r"| \p c4 d4 \< e4 f4 | g4@2 \! \ff a4 b4 | \tempo 60 c5@4 |", "tempo 120"));
    let vel: Vec<i128> = notes(&mf, None).iter().map(|n| n.3).collect();
    assert_eq!(vel[0], 48);
    assert!(vel[2] < vel[3] && vel[3] < vel[4], "vel={:?}", vel);
    assert_eq!(vel[5], 108);
    let tempos: Vec<i128> = tempos(&mf).iter().map(|t| t.1).collect();
    assert_eq!(tempos, vec![500000,1000000]);
}
#[test]
fn test_articulations_and_slur() {
    let (_, mf) = convert(&song("| c4' d4> (e4 f4) |"));
    let n = notes(&mf, None);
    assert_eq!(round_to(n[0].1,3), 0.5);
    assert!(n[1].3 > n[0].3);
    assert_eq!(round_to(n[2].1,3), 1.05);
}
#[test]
fn test_motifs_and_transposition() {
    let text = song("let riff = | c4 d4 e4 f4 |\nlet fill = [g4 a4]\n\n| $riff | $riff^5 | c4@3 $fill |");
    let (_, mf) = convert(&text);
    assert_eq!(&pitches(&mf)[..8], &["C4","D4","E4","F4","F4","G4","A4","A#4"]);
    let s = starts(&mf);
    assert_eq!(&s[s.len()-2..], &[11.0,11.5]);
}
#[test]
fn test_comments_frontmatter_and_continuation() {
    let text = "rsn 1.0\n---\ntitle: Test\n---\n// comment\nkey G /* block */\n\n| c4 d4 e4 f4 | // first half\n| g4 a4 b4 c5 |]\n";
    let (_, mf) = convert(text);
    assert_eq!(notes(&mf, None).len(), 8);
    assert_eq!(track_name(&mf,0), "Test");
}
#[test]
fn test_includes() {
    let dir = std::env::temp_dir().join(format!("rsn-port-inc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("part2.rsn"), "let tune = | e4 f4 g4 a4 |\n").unwrap();
    let main = dir.join("main.rsn");
    std::fs::write(&main, "rsn 1.0\ninclude \"part2.rsn\"\n\n| $tune |\n").unwrap();
    let mut conv = Converter::from_path(main.to_str().unwrap()).unwrap();
    let data = conv.convert().unwrap();
    let mf = parse_midi(&data);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(pitches(&mf), vec!["E4","F4","G4","A4"]);
}// ---- Errors (Python test_rsn2midi.Errors) ----
#[test]
fn test_error_codes() {
    let cases: Vec<(&str,String)> = vec![
        ("E101", song("| c4:2 d4:2 e4:4 |")),
        ("E102", song("| c4:4 d4:4 |")),
        ("E103", song("| c4:4@2 d4 e4 |")),
        ("E106", song_h("| c4 d4 |", "time none")),
        ("E201", song("part a \"A\"\npart b \"B\"\n\na: | c4 | d4 |\nb: | c4 |")),
        ("E202", song("part a \"A\"\npart b \"B\"\n\na: |: c4 :|\nb: | c4 |")),
        ("E203", song("|: c |1 d :|3 e |]")),
        ("E204", song(r"| c4 \ds |")),
        ("E301", song("| c4 ~ d4 e4 |")),
        ("E302", song(r"| c4 \nonsense d4 e4 f4 |")),
        ("E305", song("| c4 d4) e4 f4 |")),
        ("E401", song("| c4 |\n\nvln: | d4 |")),
        ("E402", song("let a = | $a |\n\n| $a |")),
        ("E403", song("let a = c4\nlet a = d4\n\n| $a |")),
        ("E405", "rsn 2.0\n\n| c4 |\n".to_string()),
        ("E308", song("| c4 d e4 f4 |")),
    ];
    for (want, text) in &cases {
        let e = err_of(text);
        assert_eq!(&e.code, want, "text={:?} err={}", text, e.format());
    }
}
#[test]
fn test_error_message_format() {
    let e = match convert_named("song.rsn", &song("| c4 d4 e4 f4 |\n| c4:2 d4:2 e4:4 |")) {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    };
    let msg = e.format();
    assert!(msg.starts_with("song.rsn:"), "msg={}", msg);
    assert!(msg.contains(" error RSN-E101: "), "msg={}", msg);
}
// ---- AccidentalOrder (Python test_rsn2midi.AccidentalOrder) ----
fn voices(lines: &[&str]) -> Vec<String> { voices_h(lines, "time 4/4") }
fn voices_h(lines: &[&str], header: &str) -> Vec<String> {
    let text = format!("rsn 1.0\n{}\n\npart a \"A\"\n\n{}\n", header, lines.join("\n"));
    let (_, mf) = convert(&text);
    pitches(&mf)
}
#[test]
fn test_tied_accidental_crosses_the_bar_line() {
    let (_, mf) = convert(&song("| f#4@4~ | f4@4 |"));
    let got: Vec<(String,f64)> = notes(&mf,None).iter().map(|n| (n.2.clone(), round_to(n.1,2))).collect();
    assert_eq!(got, vec![("F#4".to_string(),7.6)]);
    let (_, mf) = convert(&song("| f#4@4~ | f4@4~ | f4@4 |"));
    assert_eq!(pitches(&mf), vec!["F#4"]);
    let (_, mf) = convert(&song("| [c#4,f#4]@4~ | [c4,f4]@4 |"));
    assert_eq!(pitches(&mf), vec!["C#4","F#4"]);
}
#[test]
fn test_tied_accidental_carries_only_to_the_tied_into_note() {
    let (_, mf) = convert(&song("| f#4@4~ | f4 f4 f5 r |"));
    assert_eq!(pitches(&mf), vec!["F#4","F4","F5"]);
    let (_, mf) = convert(&song("| f#4@4 | f4@4 |"));
    assert_eq!(pitches(&mf), vec!["F#4","F4"]);
}
#[test]
fn test_tied_accidental_is_kept_per_voice() {
    assert_eq!(voices(&["a:    | f#4@4~ | f4@4 |", "a.v2: | c4@4   | r f4@3 |"]), vec!["C4","F#4","F4"]);
}
#[test]
fn test_tie_into_both_endings() {
    let (_, mf) = convert(&song("|: c4@2 f#4@2~ |1 f4@4 :|2 f4@4 |]"));
    let got: Vec<(String,f64)> = notes(&mf,None).iter().map(|n| (n.2.clone(), round_to(n.1,2))).collect();
    assert_eq!(got, vec![("C4".to_string(),1.8),("F#4".to_string(),5.6),("C4".to_string(),1.8),("F#4".to_string(),5.6)]);
}
#[test]
fn test_tie_inside_an_ending_does_not_reach_the_next_ending() {
    let played = |body: &str| -> Vec<i128> {
        let (_, mf) = convert(&song_h(body, "time 1/4"));
        played_notes(&mf)
    };
    let heard = played("|: c5 |1 fb5~ | fb5 :|2 g5 | f5 |]");
    assert_eq!(*heard.last().unwrap(), 77);
    assert_eq!(heard, vec![72,76,72,79,77]);
    assert_eq!(played("|: c5 |1 g5 :|2 fb5~ | fb5 :|3 g5 | f5 |]"), vec![72,79,72,76,72,79,77]);
}
#[test]
fn test_later_sharp_in_an_earlier_voice_does_not_reach_back() {
    assert_eq!(voices(&["a:    | c4 d4 e4 f#4 |", "a.v2: | f#4 r r r |".replace("f#4","f4").as_str()]), vec!["C4","F4","D4","E4","F#4"]);
    let (_, mf) = convert(&song("| [c5 d5 e5 f#4, f4 r r r]@4 |"));
    let got: Vec<String> = notes(&mf,None).iter().filter(|n| n.2.starts_with('F')).map(|n| n.2.clone()).collect();
    assert_eq!(got, vec!["F4","F#4"]);
}
#[test]
fn test_earlier_sharp_in_a_later_voice_applies() {
    assert_eq!(voices(&["a:    | r r r f4 |", "a.v2: | f#4 r r r |"]), vec!["F#4","F#4"]);
}
#[test]
fn test_mid_bar_key_change_applies_by_time() {
    assert_eq!(voices_h(&[r"a:    | c5@2 \key D c5@2 |", "a.v2: | f4@2 f4@2 |"], "time 4/4"), vec!["C5","F4","C#5","F#4"]);
}
#[test]
fn test_accidental_on_a_grace_note_comes_before_its_main_note() {
    let (_, mf) = convert(&song(r"| \grace[g4 f#4] f4 f4 r r |"));
    assert_eq!(pitches(&mf), vec!["G4","F#4","F#4","F#4"]);
}
// ---- Motifs (Python test_rsn2midi.Motifs) ----
#[test]
fn test_dollar_in_text_and_lyrics_is_not_a_motif() {
    let text = song("let a = | c4^\"$a $5\" d4 e4 f4 |\n\n| $a |\nly: | $a costs $5 now |");
    let (conv, mf) = convert(&text);
    assert_eq!(pitches(&mf), vec!["C4","D4","E4","F4"]);
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_malformed_reference() {
    for refr in ["$5","$","$riff^","$riff^x","$riff^-","$riff@2","$riff:2"] {
        let text = song(&format!("let riff = [c4 d4]\n\n| c4 {} |", refr));
        let e = err_of(&text);
        assert_eq!(e.code, "E303", "ref={} err={}", refr, e.format());
        assert!(e.message.contains("malformed motif reference"), "ref={} msg={}", refr, e.message);
        assert!(e.message.contains(refr), "ref={} msg={}", refr, e.message);
        assert_eq!((e.line,e.col), (6,6), "ref={} err={}", refr, e.format());
    }
}
#[test]
fn test_nested_and_circular_motifs() {
    let (_, mf) = convert(&song("let a = c4 d4\nlet b = $a $a^12\n\n| $b |"));
    assert_eq!(pitches(&mf), vec!["C4","D4","C5","D5"]);
    let e = err_of(&song("let a = $b\nlet b = $a\n\n| $a |"));
    assert_eq!(e.code, "E402");
}// ---- Validation (Python test_rsn2midi.Validation) ----
#[test]
fn test_unmatched_tie_is_an_error_with_a_position() {
    fails_at(&song("| c4 d4 e4 f4 | c4 d4~ e4 f4 |"), "E105", 4, 20);
    fails_at(&song("| c4@4~ |]"), "E105", 4, 3);
    fails_at(&song("| [c4,e4]@4~ |\n| [c4,f4]@4 |"), "E105", 4, 7);
}
#[test]
fn test_tie_that_matches_in_one_pass_is_valid() {
    for body in ["|: d4@2 c4@2~ |1 c4@4 :|2 d4@4 |]", "|: d4@2 c4@2~ :| c4@4 |]", "|: c4@2 c4@2~ :|"] {
        let (conv, _) = convert(&song(body));
        assert_eq!(conv.warnings, Vec::<String>::new(), "body={}", body);
    }
}
#[test]
fn test_open_hairpin_is_an_error_with_a_position() {
    fails_at(&song(r"| c4 d4 \< e4 f4 |"), "E306", 4, 9);
    fails_at(&song(r"| c4 d4 e4\dim f4 | c4@4 |"), "E306", 4, 11);
    convert(&song(r"| c4 d4 \< e4 f4 | c4@4\f |"));
    convert(&song(r"| c4\< d4 e4 f4 \fine | c4\! d4 e4 f4 \dc.alfine |]"));
}
#[test]
fn test_unclosed_slur_is_an_error_with_a_position() {
    fails_at(&song("| c4 (d4 e4 f4 | c4@4 |"), "E305", 4, 7);
    fails_at(&song(r"| c4 \(d4 e4 f4 |"), "E305", 4, 6);
    fails_at(&song(r"| c4 d4\) e4 f4 |"), "E305", 4, 8);
    convert(&song(r"| c4 \((d4 e4) f4 | c4@4\) |"));
    convert(&song("|: c4 (d4 e4 f4 |1 c4@4) :|2 d4@4) |]"));
    convert(&song(r"| \grace[(d4] c4) d4 e4 f4 |"));
}
#[test]
fn test_tab_technique_needs_a_next_note() {
    for body in ["| 3.5h 2.7 |", "| 3.5 3.7/ |"] {
        fails(&tab_song(body), "E307");
    }
    convert(&tab_song("| 3.5h 3.7 | 3.7p r | 3.5 r |"));
    convert(&tab_song("|: 3.5 3.7p :|"));
}
#[test]
fn test_musical_settings_in_frontmatter() {
    for field in ["key: G","time: 3/4","tempo: 90","parts: [a]","\"staves\": 2"] {
        fails_at(&format!("rsn 1.0\n---\ntitle: T\n{}\n---\n| c4 |\n", field), "E406", 4, 1);
    }
    convert("rsn 1.0\n---\ntitle: T\nyear: \"1824\"\nx-abc: {key: G}\n  key: nested\n---\n| c4 |\n");
}
#[test]
fn test_field_in_frontmatter_and_directive() {
    let text = "rsn 1.0\n---\ntitle: Front\n---\ntitle \"Directive\"\ncomposer \"C\"\n\n| c4 |\n";
    assert_eq!(warned(text,"W301").len(), 1);
    let (_, mf) = convert(text);
    assert_eq!(track_name(&mf,0), "Front");
}
#[test]
fn test_bar_number_check() {
    let (conv,_) = convert(&song("1| c4@4 | R*2 |\n4| d4@4 |\n\n5| e4@4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let (conv,_) = convert(&song_h("0| c4 |\n1| d4@4 |", "pickup 1/4"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let w = warned(&song("| c4@4 |\n17| d4@4 |"), "W202");
    assert_eq!(w.len(), 1);
    assert!(w[0].contains("numbered 17 but starts at bar 2"), "w={}", w[0]);
}
#[test]
fn test_unknown_chord_symbols_and_figures() {
    let good = "ch: | C F#m7 | Bbmaj7@2 G7(b9,#11) | [C/E Dsus4]@4 | _ Cm7b5:2 Edim7:2 |";
    let (conv,_) = convert(&song(&format!("{}\n| c4 | c4 | c4 | c4 |", good)));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let w = warned(&song("ch: | C Hm7 | ??? |\n| c4 | c4 |"), "W203");
    let prefixes: Vec<String> = w.iter().map(|x| x.split(' ').next().unwrap().to_string()).collect();
    assert_eq!(prefixes, vec!["test.rsn:4:9","test.rsn:4:15"]);
    let (conv,_) = convert(&song("| c3 g2 a2 e2 |\nfb: | 5/3 6 6/4 # |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    assert_eq!(warned(&song("| c3 g2 |\nfb: | 5/x 6 |"), "W203").len(), 1);
}
#[test]
fn test_chord_suffix_family() {
    let good = "E7sus4 Csus4 Gadd9 Fmaj7#5 Csus2 A7sus2 C9sus4 D7sus4add9 Em7b5 G6add9 Cadd9#5 F#dim7 Bbmaj7#11 G7(b9) C7sus4(add9) E7/B";
    let body = format!("ch: | {} |\n| c4 |", good);
    let (conv,_) = convert(&song(&body));
    assert_eq!(conv.warnings, Vec::<String>::new());
    for bad in ["Hxyz","Cxyz","E7foo","Cx9z"] {
        assert_eq!(warned(&song(&format!("ch: | {} |\n| c4 |", bad)), "W203").len(), 1, "bad={}", bad);
    }
}
#[test]
fn test_boba_tunnel_converts_warning_free() {
    let abc_path = "/home/sayantan/Projects/reson8/songs/anupam-roy-boba-tunnel/abc/anupam-roy-boba-tunnel.abc";
    if !std::path::Path::new(abc_path).exists() { return; }
    let bin = env!("CARGO_BIN_EXE_rsn");
    let dir = std::env::temp_dir().join(format!("rsn-boba-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rsn_path = dir.join("boba.rsn");
    let mid_path = dir.join("boba.mid");
    let r = std::process::Command::new(bin).args(["abc", abc_path, "-o"]).arg(&rsn_path).output().unwrap();
    assert!(r.status.success(), "abc: {}", String::from_utf8_lossy(&r.stderr));
    let r2 = std::process::Command::new(bin).args(["midi"]).arg(&rsn_path).arg("-o").arg(&mid_path).output().unwrap();
    let err2 = String::from_utf8_lossy(&r2.stderr).to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(r2.status.success(), "midi: {}", err2);
    assert!(!err2.contains("W203"), "stderr={}", err2);
    assert!(!err2.to_lowercase().contains("warning"), "stderr={}", err2);
}
#[test]
fn test_inline_time_staff_desync_w305() {
    let hdr = "rsn 1.0\ntime 4/4\n\npart a \"A\"\npart b \"B\"\n\n";
    let w = warned(&format!("{}a: | c4 c4 c4 c4 | \\time 3/4 c4 c4 c4 |\nb: | c4 c4 c4 c4 | c4 c4 c4 c4 |\n", hdr), "W305");
    assert_eq!(w.len(), 1);
    let t = "rsn 1.0\ntime 4/4\n\npart a \"A\"\npart b \"B\"\n\na: | c4 c4 c4 c4 | \\time 3/4 c4 c4 c4 |\nb: | c4 c4 c4 c4 | \\time 3/4 c4 c4 c4 |\n";
    let (conv,_) = convert(t);
    assert_eq!(conv.warnings, Vec::<String>::new());
    let (conv,_) = convert(&song(r"| c4 c4 c4 c4 | \time 3/4 c4 c4 c4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_chord_figure_rhythm_w306() {
    let (conv,_) = convert(&song("ch: | C@4 | D:2 E:2 |\n| c4 c4 c4 c4 | c4 c4 c4 c4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let (conv,_) = convert(&song_h("| c3 c3 c3 |\nfb: | 5/3:4 6:2 |", "time 3/4"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    assert_eq!(warned(&song_h("ch: | C@2 D@2 |\n| c3 c3 c3 |", "time 3/4"), "W306").len(), 1);
    assert_eq!(warned(&song("| c4 c4 c4 c4 |\nfb: | 5/3:2 6:4 |"), "W306").len(), 1);
    let (conv,_) = convert(&song("ch: | C D |\n| c4 c4 c4 c4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let (conv,_) = convert(&song("ch: | C:2 D |\n| c4 c4 c4 c4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_redundant_accidental() {
    assert_eq!(warned(&song("| f#4 f#4 |"), "W302").len(), 1);
    let (conv,_) = convert(&song_h("| f#4 f4 | fn4 g4 |", "key G"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    for body in ["| f#4 fn4 f#4 f#?4 |", "| f#4@4~ | f#4 fn4 |", "| c4<+50> cn4 |"] {
        let (conv,_) = convert(&song(body));
        assert_eq!(conv.warnings, Vec::<String>::new(), "body={}", body);
    }
}
#[test]
fn test_lyric_count() {
    for (ly, music) in [("Twin-kle twin-kle","c4 c4 g4 g4"),("la _ * the~ar","c4 c4 g4 g4"),("\"two words\" b","c4 r g4"),("la la","c4~ c4 d4"),("la +la la","c4~ c4 d4"),("a b",r"\grace[e4] c4@2 _ [d4,f4]"),("","c4 d4"),("a b","[c4 d4, g3@2]")] {
        let (conv,_) = convert(&song(&format!("| {} |\nly: | {} |", music, ly)));
        assert_eq!(conv.warnings, Vec::<String>::new(), "ly={:?} music={}", ly, music);
    }
    let w = warned(&song("| c4 d4 | c4 d4 e4 r |\nly: | a b | one two three four |\nly2: | a | a b c |"), "W201");
    assert_eq!(w.len(), 2);
    assert!(w.iter().any(|x| x.contains("test.rsn:5:12 warning RSN-W201: lyric bar 2 has 4 syllables, holds and skips for 3 notes")), "w={:?}", w);
}
#[test]
fn test_text_lines_need_a_staff() {
    fails(&song("| c4 |\nvln.ly: | a |"), "E401");
    let two = parts2("p.a: | c4 |\np.b: | c3 |\nly: | a |");
    assert_eq!(warned(&two, "W204").len(), 1);
    let two2 = two.replace("\nly:", "\np.b.ly:");
    let (conv,_) = convert(&two2);
    assert_eq!(conv.warnings, Vec::<String>::new());
}
fn parts2(body: &str) -> String {
    format!("rsn 1.0\ntime 4/4\n\npart p \"P\"\nstaff p.a clef=treble\nstaff p.b clef=bass\n\n{}\n", body)
}
#[test]
fn test_microtone_clamp_is_reported() {
    let (conv, mf) = convert(&song("| c4 d#4<+350> e4<-200> f4 |"));
    assert_eq!(conv.warnings.len(), 1, "warnings={:?}", conv.warnings);
    let w = &conv.warnings[0];
    assert!(w.starts_with("test.rsn:4:6 warning RSN-W304: d#4 is +350 cents"), "w={}", w);
    assert!(w.contains("+200 cents"), "w={}", w);
    assert!(bend_values(&mf).contains(&-8192));
}
// ---- Declarations (Python test_rsn2midi.Declarations) ----
fn decl_error(decls: &[&str]) -> rsn::model::RSNError {
    let text = format!("rsn 1.0\n{}\n\na: | c4 |\n", decls.join("\n"));
    err_of(&text)
}
#[test]
fn test_unknown_options_and_values() {
    let part = "part a \"A\"";
    let cases: Vec<(Vec<String>,&str,&str)> = vec![
        (vec![format!("{} instrumnt=violin", part)], "E301", "did you mean 'instrument'?"),
        (vec![part.to_string(), "staff a clefs=bass".to_string()], "E301", "did you mean 'clef'?"),
        (vec![part.to_string(), "staff a clef=bogus".to_string()], "E303", "unknown clef 'bogus'"),
        (vec![part.to_string(), "staff a clef=perc kit=bogus".to_string()], "E303", "unknown kit 'bogus'"),
        (vec![part.to_string(), "staff a clef=tab of=b".to_string()], "E401", "'b', which is not declared"),
    ];
    for (decls, code, hint) in &cases {
        let refs: Vec<&str> = decls.iter().map(|s| s.as_str()).collect();
        let e = decl_error(&refs);
        assert_eq!((e.code.as_str(), e.line), (*code, 1 + decls.len() as i128), "decls={:?} err={}", decls, e.format());
        assert!(e.message.replace(['"','\''],"").contains(&hint.replace(['"','\''],"")), "decls={:?} msg={}", decls, e.message);
    }
    let _ = err_of(&song(r"| \clef bogus c4 |"));
}
#[test]
fn test_all_spec_options_are_accepted() {
    convert("rsn 1.0\npart a \"A\" short=\"A.\" instrument=violin transpose=0 group=brace x-acme.id=1\nstaff a.x clef=treble8vb lines=5 key=G time=4/4 from=1 to=2 x-acme.color=blue\nstaff a.t clef=tab tuning=guitar capo=1 of=a.x\n\na.x: | c4 |\n");
}
#[test]
fn test_duplicates() {
    assert_eq!(decl_error(&["part a \"A\"", "part a \"B\""]).code, "E401");
    let e = decl_error(&["part a \"A\"", "staff a", "staff a clef=bass"]);
    assert_eq!((e.code.as_str(), e.line), ("E401", 4));
    assert!(e.message.contains("declared twice"), "msg={}", e.message);
}
#[test]
fn test_reserved_ids() {
    for decls in [vec!["part ly \"L\""], vec!["part v2 \"V\""], vec!["part a \"A\"", "staff a.ch"]] {
        let e = decl_error(&decls);
        assert_eq!(e.code, "E401", "decls={:?} err={}", decls, e.format());
        assert!(e.message.contains("is reserved"), "msg={}", e.message);
    }
}
#[test]
fn test_kit_and_tuning_pitches() {
    for line in ["kit foo=c-3", "kit foo=c12", "kit toolong=c4", "part b \"B\"\nstaff b clef=tab tuning=c-3,a2"] {
        let e = decl_error(&[line]);
        assert_eq!(e.code, "E303", "line={} err={}", line, e.format());
    }
}
#[test]
fn test_titles() {
    let cases: Vec<(String,String)> = vec![
        ("title: Plain # note".to_string(), "Plain".to_string()),
        ("title: \"Quoted\"".to_string(), "Quoted".to_string()),
        ("title: \"Say \\\"Hi\\\" \\\\ \\u00e9\"".to_string(), "Say \"Hi\" \\ \u{e9}".to_string()),
        ("title: 'It''s'".to_string(), "It's".to_string()),
        ("title: The \"Best\"".to_string(), "The \"Best\"".to_string()),
    ];
    for (field, want) in &cases {
        let text = format!("rsn 1.0\n---\n{}\n---\n\n| c4 |\n", field);
        let (_, mf) = convert(&text);
        assert_eq!(track_name(&mf,0), *want, "field={}", field);
    }
    let (_, mf) = convert(&song_h("| c4 |", "title \"A \\\"B\\\" \\\\ C\""));
    assert_eq!(track_name(&mf,0), "A \"B\" \\ C");
}
// ---- Limits (Python test_rsn2midi.Limits) ----
#[test]
fn test_runaway_input_is_a_clean_error() {
    let mut bomb = "let m0 = c4 d4\n".to_string();
    for i in 1..31 { bomb.push_str(&format!("let m{} = $m{} $m{}\n", i, i-1, i-1)); }
    let cases: Vec<(String,String)> = vec![
        ("nesting".into(), format!("| {}c4{} |", "[".repeat(2000), "]".repeat(2000))),
        ("beams".into(), format!("| {}c4 |", "{".repeat(2000))),
        ("rest".into(), "| R*100000 |".into()),
        ("no rest".into(), "| R*0 |".into()),
        ("items".into(), "| c4!100000 |".into()),
        ("product".into(), "| [[c4!1000]!1000]*1000 |".into()),
        ("motifs".into(), format!("{}\n\n| $m30 |", bomb)),
        ("digits".into(), format!("| c4@{} |", "9".repeat(5000))),
        ("fraction".into(), r"| \len 1e999999999 c4 |".into()),
        ("superscript".into(), "| c4:\u{b2} |".into()),
        ("volta".into(), "|: c4 |1 d4 :|999999999 e4 |".into()),
        ("file".into(), format!("| {} |", vec!["c4!9999";11].join(" | "))),
        ("played".into(), "|: c4!999 :|x9999 c4 |".into()),
        ("bars".into(), "|: c4 :|x999999 c4 |".into()),
        ("marker".into(), r"| \rsntrpush:x c4 |".into()),
        ("pitch".into(), "| c99999 |".into()),
    ];
    for (what, body) in &cases {
        let e = err_of(&song(body));
        assert!(e.message.chars().count() < 300, "what={} err={}", what, e.format());
    }
    let e = err_of("rsn 1.0\npart g \"G\"\nstaff g clef=tab\n\ng: | 6.200 |\n");
    assert!(!e.code.is_empty());
}
#[test]
fn test_generous_input_is_accepted() {
    let handle = std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let body = format!("| {}c4{} | c4!3840 | R*500 |", "[".repeat(90), "]".repeat(90));
        let (_, mf) = convert(&song(&body));
        assert_eq!(notes(&mf,None).len(), 3841);
    }).unwrap();
    if let Err(e) = handle.join() { std::panic::resume_unwind(e); }
}
// ---- CommandLine (Python test_rsn2midi.CommandLine) ----
#[test]
fn test_errors_give_a_message_and_a_status() {
    let bin = env!("CARGO_BIN_EXE_rsn");
    let run_check = |data: &[u8]| -> (i32,String) {
        let dir = std::env::temp_dir().join(format!("rsn-port-cli2-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.rsn");
        std::fs::write(&path, data).unwrap();
        let out = std::process::Command::new(bin).args(["midi", "--check"]).arg(&path).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        let _ = std::fs::remove_dir_all(&dir);
        (out.status.code().unwrap_or(-1), err)
    };
    let (status, err) = run_check(b"rsn 1.0\n\n| c4 | // caf\xe9\n");
    assert_eq!(status, 1, "err={}", err);
    assert!(err.contains("t.rsn:3:14 error RSN-E301: the file is not UTF-8 text (byte 0xe9)"), "err={}", err);
    let dir = std::env::temp_dir().join(format!("rsn-port-cli3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.rsn");
    std::fs::write(&path, b"rsn 1.0\n\n| c4 |\n").unwrap();
    let out = std::process::Command::new(bin).args(["midi"]).arg(&path).arg("-o").arg(dir.join("none").join("out.mid")).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(2), "err={}", err);
    assert!(err.contains("cannot write the MIDI file"), "err={}", err);
    assert_eq!(run_check(b"rsn 1.0\n\n| c4@4~ |\n").0, 1);
    assert_eq!(run_check(b"rsn 1.0\r\n\r\n| c4 |\r\n"), (0, String::new()));
}
// ---- SpecExamples (Python test_rsn2midi.SpecExamples) ----
#[test]
fn test_all_examples_convert_cleanly() {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cand = manifest.parent().unwrap().join("rsn").join("examples");
    let dir = if cand.is_dir() { cand } else { manifest.join("examples") };
    if !dir.is_dir() { return; }
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x=="rsn").unwrap_or(false)).collect();
    files.sort();
    assert_eq!(files.len(), 5, "files={:?}", files);
    for f in &files {
        let mut conv = Converter::from_path(f.to_str().unwrap()).unwrap();
        let data = conv.convert().unwrap();
        let _ = parse_midi(&data);
        assert_eq!(conv.warnings, Vec::<String>::new(), "file={:?}", f);
    }
}
// ---- CheatSheet (Python test_rsn2midi.CheatSheet) ----
fn cheat_sheet_text() -> Option<String> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let p = manifest.parent().unwrap().join("rsn").join("docs").join("RSN-cheatsheet-for-AI.md");
    std::fs::read_to_string(p).ok()
}
#[test]
fn test_complete_files_compile() {
    let Some(text) = cheat_sheet_text() else { return; };
    let mut blocks: Vec<String> = vec![];
    let mut rest = text.as_str();
    while let Some(i) = rest.find("```rsn\n") {
        let after = &rest[i + "```rsn\n".len()..];
        if let Some(j) = after.find("```") { blocks.push(after[..j].to_string()); rest = &after[j + 3..]; } else { break; }
    }
    assert!(blocks.len() >= 5, "blocks={}", blocks.len());
    for b in &blocks {
        let (conv, _) = convert(b);
        assert_eq!(conv.warnings, Vec::<String>::new(), "block starts: {:?}", b.lines().nth(1));
    }
}
#[test]
fn test_bar_snippets_compile() {
    let Some(text) = cheat_sheet_text() else { return; };
    let body = text.split("## Common mistakes").next().unwrap_or(&text);
    let lone_t: Vec<&str> = vec!["|","||","|]","|:",":|",":|:","|:x3","|1",":|2","|1,2"];
    let mut rest = body;
    while let Some(i) = rest.find("`\\|") {
        let after = &rest[i + 1..];
        if let Some(j) = after.find('`') {
            let span = &after[..j];
            let snippet = span.replace("\\|", "|");
            if !lone_t.contains(&snippet.trim()) {
                convert(&song(&snippet));
            }
            rest = &after[j + 1..];
        } else { break; }
    }
}
#[test]
fn test_mistakes_table() {
    let Some(text) = cheat_sheet_text() else { return; };
    let part = text.split("## Common mistakes").nth(1).unwrap_or("");
    let mut rows: Vec<(String,String,String)> = vec![];
    for line in part.lines() {
        if !line.starts_with("| `") { continue; }
        let mut spans: Vec<String> = vec![];
        let mut rest = line;
        while let Some(i) = rest.find('`') {
            let after = &rest[i + 1..];
            if let Some(j) = after.find('`') { spans.push(after[..j].to_string()); rest = &after[j + 1..]; } else { break; }
        }
        if spans.len() < 3 { continue; }
        let Some(cs) = spans.iter().find(|s| s.starts_with("RSN-E")) else { continue; };
        let code = cs.strip_prefix("RSN-").unwrap_or(cs).to_string();
        let wrong = spans[0].clone();
        let right = spans[spans.len() - 1].clone();
        if code.starts_with('E') && !wrong.is_empty() && !right.is_empty() {
            rows.push((wrong, code, right));
        }
    }
    assert!(rows.len() >= 8, "rows={} {:?}", rows.len(), rows);
    for (wrong, code, right) in &rows {
        let e = err_of(&song(&wrong.replace("\\|","|")));
        assert_eq!(&e.code, code, "wrong={:?} err={}", wrong, e.format());
        convert(&song(&right.replace("\\|","|")));
    }
}