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
    let abc_path = "/home/sayantan/Projects/reson8-studio/songs/anupam-roy-boba-tunnel/abc/anupam-roy-boba-tunnel.abc";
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
    let cand = manifest.join("examples");
    let dir = if cand.is_dir() { cand } else { manifest.parent().unwrap().join("rsn").join("examples") };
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
    for p in [manifest.join("docs").join("RSN-cheatsheet-for-AI.md"), manifest.join("RSN-cheatsheet-for-AI.md"), manifest.parent().unwrap().join("rsn").join("docs").join("RSN-cheatsheet-for-AI.md")] {
        if let Ok(t) = std::fs::read_to_string(&p) { return Some(t); }
    }
    None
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
}// ---- TimingGestures (Python test_rsn2midi.TimingGestures) ----
fn drums(body: &str) -> MidiFile {
    let text = format!("rsn 1.0\n\npart dr \"Drums\"\nstaff dr clef=perc kit=gm\n\ndr: | {} |\n", body);
    let (_, mf) = convert(&text);
    mf
}
#[test]
fn test_grace_acc_app_steal_distinct_amounts_from_main() {
    for (kind, main_start) in [("acc",0.125),("grace",0.25),("app",0.5)] {
        let (_, mf) = convert(&song(&format!(r"| \{}[d4] c4 f4 g4 a4 |", kind)));
        let nn = notes(&mf,None);
        assert_eq!(starts(&mf), vec![0.0,main_start,1.0,2.0,3.0], "kind={}", kind);
        let names: Vec<String> = nn.iter().map(|n| n.2.clone()).collect();
        assert_eq!(names, vec!["D4","C4","F4","G4","A4"]);
        assert_eq!(round_to(nn[0].1,4), round_to(main_start*0.9,4));
        assert_eq!(round_to(nn[1].0 + (1.0-main_start),4), 1.0);
    }
}
#[test]
fn test_grace_before_a_chord_steals_from_the_chord() {
    let (_, mf) = convert(&song(r"| \grace[d4] [c4,e4] c4 c4 |"));
    let nn = notes(&mf,None);
    let first3: Vec<String> = nn[..3].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first3, vec!["D4","C4","E4"]);
    let sts: Vec<f64> = nn[..3].iter().map(|n| round_to(n.0,4)).collect();
    assert_eq!(sts, vec![0.0,0.3333,0.3333]);
}
#[test]
fn test_arpeggio_staggers_low_to_high_and_up_matches() {
    for tok in [r"\arpeggio", r"\arpeggio.up"] {
        let (_, mf) = convert(&song_h(&format!(r"| [c4,e4,g4]{} c4 c4 c4 |", tok), "time 4/4\ntempo 100"));
        let nn = notes(&mf,None);
        let names: Vec<String> = nn.iter().map(|n| n.2.clone()).collect();
        assert_eq!(names, vec!["C4","E4","G4","C4","C4","C4"], "tok={}", tok);
        assert_eq!(&starts(&mf)[..3], &[0.0,0.05,0.1]);
        let vels: Vec<f64> = nn[..3].iter().map(|n| n.3 as f64).collect();
        assert_eq!(vels, vec![80.0,80.0,80.0]);
    }
}
#[test]
fn test_arpeggio_down_reverses_order() {
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\arpeggio.down c4 c4 c4 |", "time 4/4\ntempo 100"));
    let first3: Vec<String> = notes(&mf,None)[..3].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first3, vec!["G4","E4","C4"]);
    assert_eq!(&starts(&mf)[..3], &[0.0,0.05,0.1]);
}
#[test]
fn test_strum_down_and_up_gradient_first_heard_loudest() {
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\strum.down c4 c4 c4 |", "time 4/4\ntempo 100"));
    let nn = notes(&mf,None);
    let first3: Vec<String> = nn[..3].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first3, vec!["C4","E4","G4"]);
    let vels: Vec<i128> = nn[..3].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![80,76,72]);
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\strum.up c4 c4 c4 |", "time 4/4\ntempo 100"));
    let nn = notes(&mf,None);
    let first3: Vec<String> = nn[..3].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first3, vec!["G4","E4","C4"]);
    let vels: Vec<i128> = nn[..3].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![80,76,72]);
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\strum c4 c4 c4 |", "time 4/4\ntempo 100"));
    let first3: Vec<String> = notes(&mf,None)[..3].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first3, vec!["C4","E4","G4"]);
}
#[test]
fn test_trem_repeats_at_denominator_and_takes_one_lyric_slot() {
    let (_, mf) = convert(&song(r"| c4\trem:16 c4 c4 c4 |"));
    let nn = notes(&mf,None);
    assert_eq!(nn.len(), 7);
    assert_eq!(&starts(&mf)[..5], &[0.0,0.25,0.5,0.75,1.0]);
    assert_eq!(round_to(nn[0].1,4), 0.225);
    let (conv, _) = convert("rsn 1.0\ntime 4/4\n\n| c4\\trem:16 c4 c4 c4 |\nly: | la la la la |");
    assert_eq!(conv.warnings, Vec::<String>::new());
}
#[test]
fn test_trem_bad_denominator_is_an_error() {
    let e = err_of(&song(r"| c4\trem:3 c4 c4 c4 |"));
    assert_eq!(e.code, "E303");
}
#[test]
fn test_trem2_alternates_across_both_shares() {
    let (_, mf) = convert(&song(r"| c4\trem2:16 g4 c4 c4 |"));
    let nn = notes(&mf,None);
    assert_eq!(nn.len(), 10);
    let first8: Vec<String> = nn[..8].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first8, vec!["C4","G4","C4","G4","C4","G4","C4","G4"]);
    assert_eq!(&starts(&mf)[..9], &[0.0,0.25,0.5,0.75,1.0,1.25,1.5,1.75,2.0]);
    let e = err_of(&song(r"| c4\trem2:16 r r r |"));
    assert_eq!(e.code, "E303");
}
#[test]
fn test_flam_grace_hit_before_main() {
    let mf = drums(r"sn\flam sn sn sn");
    let nn = notes(&mf,None);
    assert_eq!(&starts(&drums(r"sn\flam sn sn sn"))[..2], &[0.0,0.125]);
    let vels: Vec<i128> = nn[..2].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![56,80]);
    assert_eq!(nn.len(), 5);
}
#[test]
fn test_drag_two_grace_hits_before_main() {
    let mf = drums(r"sn\drag sn sn sn");
    let nn = notes(&mf,None);
    assert_eq!(&starts(&mf)[..4], &[0.0,0.125,0.25,1.0]);
    let vels: Vec<i128> = nn[..3].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![48,64,80]);
    assert_eq!(nn.len(), 6);
}
#[test]
fn test_roll_accelerates_with_crescendo() {
    let mf = drums(r"sn\roll sn sn sn");
    let nn = notes(&mf,None);
    assert_eq!(nn.len(), 10);
    assert_eq!(&starts(&mf)[..8], &[0.0,0.2667,0.5333,0.6667,0.8,0.8667,0.9333,1.0]);
    assert_eq!(nn[0].3, 56);
    assert_eq!(nn[6].3, 92);
}
#[test]
fn test_buzz_constant_32nds() {
    let mf = drums(r"sn\buzz sn sn sn");
    let nn = notes(&mf,None);
    assert_eq!(nn.len(), 11);
    assert_eq!(&starts(&mf)[..9], &[0.0,0.125,0.25,0.375,0.5,0.625,0.75,0.875,1.0]);
    let vels: Vec<i128> = nn[..8].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![80;8]);
}
#[test]
fn test_rasgueado_repeats_down_strums_within_share() {
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\rasgueado c4 c4 c4 |", "time 4/4\ntempo 100"));
    let nn = notes(&mf,None);
    assert_eq!(nn.len(), 12);
    let first9: Vec<String> = nn[..9].iter().map(|n| n.2.clone()).collect();
    assert_eq!(first9, vec!["C4","E4","G4","C4","E4","G4","C4","E4","G4"]);
    assert_eq!(&starts(&mf)[..6], &[0.0,0.05,0.1,0.3333,0.3833,0.4333]);
    let vels: Vec<i128> = nn[..3].iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![80,76,72]);
    let (_, mf) = convert(&song_h(r"| [c4,e4,g4]\rasgueado:2 c4 c4 c4 |", "time 4/4\ntempo 100"));
    assert_eq!(notes(&mf,None).len(), 9);
}
#[test]
fn test_ring_uses_full_gate_on_tab() {
    let text = "rsn 1.0\n\npart g \"G\"\nstaff g clef=tab\n\ng: | 6.3\\ring 6.3 6.3 6.3 |\n";
    let nn = notes(&convert(text).1,None);
    assert_eq!(round_to(nn[0].1,4), 1.0);
    assert_eq!(round_to(nn[1].1,4), 0.9);
}
#[test]
fn test_timing_gestures_are_deterministic() {
    let text = song_h(r"| \app[d4] [c4,e4,g4]\rasgueado:2 c4\trem:16 [e4,g4]\strum.up |", "time 4/4\ntempo 100");
    assert_eq!(convert_bytes(&text), convert_bytes(&text));
}
// ---- TempoDynamicsArticulation (Python test_rsn2midi.TempoDynamicsArticulation) ----
const TAB_HEAD: &str = "rsn 1.0\ntime 4/4\npart gtr \"Gtr\" instrument=guitar\nstaff gtr.tab clef=tab tuning=guitar\n\n";
fn tempos3(mf: &MidiFile) -> Vec<(f64,i128)> { tempos(mf).iter().map(|(b,u)| (round_to(*b,3),*u)).collect() }
fn ccs11_sorted(mf: &MidiFile) -> Vec<(f64,i128)> { let mut v = ccs(mf,11); v.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap()); v }
#[test]
fn test_fermata_tempo_dip_factors() {
    let (conv, mf) = convert(&song(r"| c4\fermata.long d4 e4 f4 | g4 a4 b4 c5 |"));
    assert_eq!(tempos3(&mf), vec![(0.0,1000000),(1.0,500000)]);
    assert_eq!(conv.stats_bars_played, 2);
    assert_eq!(conv.stats_end_tick, 8*960);
    assert!(conv.stats_seconds > 4.0, "seconds={}", conv.stats_seconds);
    let (_, mf) = convert(&song(r"| c4\fermata d4 e4 f4 |"));
    assert_eq!(tempos3(&mf), vec![(0.0,750000),(1.0,500000)]);
    let (_, mf) = convert(&song(r"| r\fermata.short c4@3 | d4@4 |"));
    assert_eq!(tempos3(&mf), vec![(0.0,750000),(1.0,500000)]);
}
#[test]
fn test_fermata_event_and_group() {
    let (_, mf) = convert(&song(r"| \fermata c4 d4 e4 f4 |"));
    assert_eq!(tempos3(&mf), vec![(0.0,750000),(1.0,500000)]);
    let (_, mf) = convert(&song(r"| [c4 e4]\fermata.long d4 e4 f4 |"));
    assert!(tempos3(&mf).contains(&(0.0,1000000)), "{:?}", tempos3(&mf));
    assert!(tempos3(&mf).contains(&(1.0,500000)), "{:?}", tempos3(&mf));
}
#[test]
fn test_rit_with_target_steps_to_next_tempo() {
    let (_, mf) = convert(&song_h(r"| \rit:60 c4@4 | d4@4 | \tempo 120 e4@4 |", "tempo 120"));
    let tp = tempos3(&mf);
    assert_eq!(tp[0], (0.0,500000));
    assert!(tp.contains(&(4.0,666667)), "tp={:?}", tp);
    assert_eq!(*tp.last().unwrap(), (8.0,500000));
    let us: Vec<i128> = tp[1..tp.len()-1].iter().map(|t| t.1).collect();
    let sorted_us: Vec<i128> = { let mut v = us.clone(); v.sort(); v };
    assert_eq!(us, sorted_us);
}
#[test]
fn test_bare_rit_goes_to_next_tempo_else_default() {
    let (_, mf) = convert(&song_h(r"| \rit c4@4 | d4@4 | \tempo 60 e4@4 | f4@4 |", "tempo 120"));
    assert!(tempos3(&mf).contains(&(7.0,888889)), "tp={:?}", tempos3(&mf));
    assert_eq!(*tempos3(&mf).last().unwrap(), (8.0,1000000));
    let (_, mf) = convert(&song_h(r"| \rit c4@4 | d4@4 | e4@4 | f4@4 |", "tempo 120"));
    assert_eq!(*tempos3(&mf).last().unwrap(), (15.0,653061));
    let (_, mf) = convert(&song_h(r"| \accel c4@4 | d4@4 | e4@4 | f4@4 |", "tempo 120"));
    assert_eq!(*tempos3(&mf).last().unwrap(), (15.0,405063));
}
#[test]
fn test_accel_with_atempo_restores() {
    let (_, mf) = convert(&song_h(r"| \accel:160 c4@4 | d4@4 | \atempo e4@4 | f4@4 |", "tempo 120"));
    assert!(tempos3(&mf).contains(&(4.0,428571)), "tp={:?}", tempos3(&mf));
    assert_eq!(*tempos3(&mf).last().unwrap(), (8.0,500000));
}
#[test]
fn test_tempo_curve_bad_target_is_an_error() {
    for body in [r"| \rit:0 c4 d4 e4 f4 |", r"| \accel:9999 c4 d4 e4 f4 |"] {
        let e = err_of(&song(body));
        assert_eq!(e.code, "E303", "body={}", body);
    }
}
#[test]
fn test_pick_direction_subtle_accent() {
    let (_, mf) = convert(&song(r"| c4\pick.down d4\pick.up e4 f4 |"));
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![85,75,80,80]);
    let (_, mf) = convert(&song(r"| \pick.down c4 d4 e4 f4 |"));
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![85,80,80,80]);
}
#[test]
fn test_numeric_velocity_clamps_and_beats_dynamic() {
    let (_, mf) = convert(&song(r"| \vel40 c4 d4\vel100 e4 f4 |"));
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![40,100,80,80]);
    let (_, mf) = convert(&song(r"| c4\vel999 d4\vel0 e4 f4 |"));
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![127,1,80,80]);
    let (_, mf) = convert(&song(r"| \p c4\vel40 d4 e4 f4 |"));
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![40,48,48,48]);
    let e = err_of(&song(r"| c4\velx d4 e4 f4 |"));
    assert_eq!(e.code, "E302");
}
#[test]
fn test_ghost_and_pm_as_events() {
    let (_, mf) = convert(&song(r"| \ghost c4 \pm d4 e4 f4 |"));
    let n = notes(&mf,None);
    assert_eq!((n[0].3, round_to(n[1].1,3)), (40,0.5));
    let vels: Vec<i128> = n[2..].iter().map(|x| x.3).collect();
    assert_eq!(vels, vec![80,80]);
}
#[test]
fn test_chord_member_modifiers_affect_one_note() {
    let (_, mf) = convert(&song(r"| [c4\ghost,e4\vel90,g4\pm]@2 d4@2 |"));
    let n = notes(&mf,None);
    let by = |name: &str| n.iter().find(|x| x.2==name).unwrap().clone();
    assert_eq!(by("C4").3, 40);
    assert_eq!(by("E4").3, 90);
    assert_eq!(round_to(by("G4").1,3), 1.0);
    assert_eq!(by("D4").3, 80);
    let (_, mf) = convert(&song(r"| [c4>,e4,g4]@2 d4@2 |"));
    let n = notes(&mf,None);
    let by2 = |name: &str| n.iter().find(|x| x.2==name).unwrap().clone();
    assert_eq!(by2("C4").3, 95);
    assert_eq!((by2("E4").3, by2("G4").3), (80,80));
}
#[test]
fn test_muted_chunk_chord() {
    let (_, mf) = convert(&song(r"| [c4,e4,g4]\chunk d4 e4 f4 |"));
    let n = notes(&mf,None);
    let vels: Vec<i128> = n[..3].iter().map(|x| x.3).collect();
    assert_eq!(vels, vec![32,32,32]);
    let lens: Vec<f64> = n[..3].iter().map(|x| round_to(x.1,3)).collect();
    assert_eq!(lens, vec![0.25,0.25,0.25]);
    let tab_text = format!("{}gtr.tab: | [6.x,5.x,4.x,3.x]\\chunk 6.3 6.3 6.3 |]", TAB_HEAD);
    let (_, mf) = convert(&tab_text);
    let vels: Vec<i128> = notes(&mf,None)[..4].iter().map(|x| x.3).collect();
    assert_eq!(vels, vec![32,32,32,32]);
}
#[test]
fn test_ring_let_ring_gate() {
    let tab_text = format!("{}gtr.tab: | 6.3\\ring 6.3 6.3 6.3 |]", TAB_HEAD);
    let (_, mf) = convert(&tab_text);
    let n = notes(&mf,None);
    assert_eq!(round_to(n[0].1,3), 1.0);
    assert_eq!(round_to(n[1].1,3), 0.9);
}
#[test]
fn test_swing_any_denominator_and_inline_feel() {
    let (_, mf) = convert(&song_h(r"| [c4 d4] [e4 f4] g4 a4 |", "feel swing4"));
    assert!((starts(&mf)[1] - 2.0/3.0).abs() < 0.001, "{}", starts(&mf)[1]);
    let (_, mf) = convert(&song(r"| [c4 d4] \feel swing8 [e4 f4] g4 a4 |"));
    let s = starts(&mf);
    assert_eq!(s[1], 0.5);
    assert!((s[3] - (1.0 + 2.0/3.0)).abs() < 0.001, "s={:?}", s);
    let (_, mf) = convert(&song_h(r"| [c4 d4] \feel straight [e4 f4] g4 a4 |", "feel swing8"));
    assert!((starts(&mf)[1] - 2.0/3.0).abs() < 0.001, "{}", starts(&mf)[1]);
    assert_eq!(starts(&mf)[3], 1.5);
}
#[test]
fn test_cc11_expression_alongside_velocity() {
    let (_, mf) = convert(&song(r"| \p c4 d4 \< e4 f4 | g4@2 \! \ff a4 b4 |"));
    let cc = ccs11_sorted(&mf);
    let vals: Vec<i128> = cc.iter().map(|x| x.1).collect();
    assert_eq!(cc[0], (0.0,48));
    assert!(vals[1] < vals[2] && vals[2] < vals[3], "vals={:?}", vals);
    assert_eq!(*vals.last().unwrap(), 108);
    let vels: Vec<i128> = notes(&mf,None).iter().map(|n| n.3).collect();
    assert_eq!(vels, vec![48,48,48,53,58,108,108]);
    let (_, mf) = convert(&song("| c4 d4 e4 f4 |"));
    assert_eq!(ccs(&mf,11), Vec::<(f64,i128)>::new());
}
#[test]
fn test_articulation_gate_is_min_in_any_order() {
    let (_, mf) = convert(&song(r"| c4'= d4'> e4^' f4= |"));
    let n = notes(&mf,None);
    let lens: Vec<f64> = n.iter().map(|x| round_to(x.1,3)).collect();
    assert_eq!(lens, vec![0.5,0.5,0.5,1.0]);
    assert_eq!(n[2].3, 105);
}
#[test]
fn test_slur_legato_overlap() {
    let (_, mf) = convert(&song(r"| (c4 d4) e4 f4 |"));
    let n = notes(&mf,None);
    let lens: Vec<f64> = n.iter().map(|x| round_to(x.1,3)).collect();
    assert_eq!(lens, vec![1.05,1.05,0.9,0.9]);
}// ---- PitchOrnamentBend (Python test_rsn2midi.PitchOrnamentBend) ----
fn tab_gtr(body: &str) -> (rsn::convert::Converter, MidiFile) {
    let text = format!("rsn 1.0\ntime 4/4\npart gtr \"Guitar\"\nstaff gtr.tab clef=tab tuning=guitar\ngtr.tab: {}\n", body);
    convert(&text)
}
fn all_ccs(mf: &MidiFile) -> Vec<(f64,i128,i128)> {
    let mut out = vec![];
    for tr in &mf.tracks { for m in tr { if m.typ=="control_change" { out.push((round_to(m.abs_tick as f64 / mf.ticks_per_beat as f64,4), m.control, m.value)); } } }
    out
}
#[test]
fn test_trill_alternates_main_aux_at_32nds() {
    let (_, mf) = convert(&song(r"| c4\trill d4 e4 f4 |"));
    assert_eq!(pitches(&mf), vec!["C4","D4","C4","D4","C4","D4","C4","D4","E4","F4"]);
    assert_eq!(&starts(&mf)[..7], &[0.0,0.125,0.25,0.375,0.5,0.625,0.75]);
}
#[test]
fn test_trill_aux_is_diatonic_in_key_signature() {
    let (_, mf) = convert(&song_h(r"| f4\trill a4 b4 c5 |", "key D time 4/4"));
    assert_eq!(&pitches(&mf)[..3], &["F#4","G4","F#4"]);
}
#[test]
fn test_trill_accidental_overrides_aux_only() {
    let (_, mf) = convert(&song(r"| c4\trill# d4 e4 f4 |"));
    assert_eq!(pitches(&mf), vec!["C4","D#4","C4","D#4","C4","D#4","C4","D4","E4","F4"]);
}
#[test]
fn test_trill_long_note_turn_termination() {
    let (_, mf) = convert(&song(r"| c4@2\trill d4 e4 |"));
    let p = pitches(&mf);
    assert_eq!(&p[p.len()-5..], &["C4","B3","C4","D4","E4"]);
}
#[test]
fn test_trill_does_not_pollute_bar_accidentals_or_lyrics() {
    let (conv, mf) = convert(&song("| c4\\trill# d4\\trill e4 f4 |\nly: | a b c d |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    assert_eq!(pitches(&mf)[7], "D4");
}
#[test]
fn test_mordent_and_prall() {
    let (_, mf) = convert(&song(r"| c4\mordent d4\prall e4 f4 |"));
    assert_eq!(pitches(&mf), vec!["C4","D4","C4","D4","C4","D4","E4","F4"]);
}
#[test]
fn test_turn_between_notes_sits_at_end_of_share() {
    let (_, mf) = convert(&song(r"| c4 d4\turn e4 f4 |"));
    let seg: Vec<(f64,String)> = notes(&mf,None).iter().filter(|x| x.0>=1.0 && x.0<2.0).map(|x| (round_to(x.0,3), x.2.clone())).collect();
    assert_eq!(seg, vec![(1.0,"D4".to_string()),(1.5,"E4".to_string()),(1.625,"D4".to_string()),(1.75,"C4".to_string()),(1.875,"D4".to_string())]);
}
#[test]
fn test_turn_on_last_note_wraps_the_note() {
    let (_, mf) = convert(&song(r"| c4 d4 e4 f4\turn |"));
    let seg: Vec<(f64,String)> = notes(&mf,None).iter().filter(|x| x.0>=3.0).map(|x| (round_to(x.0,3), x.2.clone())).collect();
    assert_eq!(seg, vec![(3.0,"G4".to_string()),(3.125,"F4".to_string()),(3.25,"E4".to_string()),(3.375,"F4".to_string())]);
}
#[test]
fn test_invturn_swaps_upper_and_lower() {
    let (_, mf) = convert(&song(r"| c4 d4 e4 f4\invturn |"));
    assert_eq!(&pitches(&mf)[3..], &["E4","F4","G4","F4"]);
}
#[test]
fn test_ornament_on_tied_into_note_is_suppressed() {
    let (_, mf) = convert(&song(r"| c4~ c4\turn d4 e4 |"));
    assert_eq!(pitches(&mf), vec!["C4","D4","E4"]);
}
#[test]
fn test_gliss_bend_ramp_to_next_note() {
    let (_, mf) = convert(&song(r"| c4\gliss d4 e4 f4 |"));
    let b = bends(&mf);
    let vals: Vec<i128> = b.iter().filter(|(t,_)| *t<1.0).map(|x| x.1).collect();
    assert_eq!(vals[0], 0);
    assert_eq!(vals[vals.len()-2], 8191);
    assert!(vals[..vals.len()-1].windows(2).all(|w| w[0]<=w[1]), "vals={:?}", vals);
    assert_eq!(pitches(&mf), vec!["C4","D4","E4","F4"]);
}
#[test]
fn test_gliss_without_next_note_is_plain() {
    let (_, mf) = convert(&song(r"| c4 d4 e4 f4\gliss |"));
    assert_eq!(bends(&mf), Vec::<(f64,i128)>::new());
}
#[test]
fn test_rpn_bend_range_emitted_once_per_bending_track() {
    let (_, mf) = convert(&song("| c4<+50> d4 e4 f4 |"));
    let rpn: Vec<(i128,i128)> = all_ccs(&mf).iter().map(|x| (x.1,x.2)).collect();
    assert_eq!(rpn, vec![(101,0),(100,1),(6,2)]);
    let (_, mf2) = convert(&song("| c4 d4 e4 f4 |"));
    assert_eq!(all_ccs(&mf2), Vec::<(f64,i128,i128)>::new());
}
#[test]
fn test_tab_bend_amounts_fraction_decimal_negative() {
    for (tok, peak) in [("bend1",4096),("bend1/2",2048),("bend0.5",2048),("bend-1",-4096),("bend-1/2",-2048)] {
        let (_, mf) = tab_gtr(&format!(r"| 2.8\{} 2.10 3.5 3.7 |", tok));
        let vals: Vec<i128> = bends(&mf).iter().map(|x| x.1).collect();
        let got = if peak<0 { *vals.iter().min().unwrap() } else { *vals.iter().max().unwrap() };
        assert_eq!(got, peak, "tok={}", tok);
        assert_eq!(*vals.last().unwrap(), 0, "tok={}", tok);
    }
}
#[test]
fn test_tab_bend_beyond_range_clamps_with_w304() {
    let (conv, mf) = tab_gtr(r"| 2.8\bend3 2.10 3.5 3.7 |");
    assert!(conv.warnings.iter().any(|w| w.contains("W304")), "warnings={:?}", conv.warnings);
    assert_eq!(bends(&mf).iter().map(|x| x.1).max().unwrap(), 8191);
}
#[test]
fn test_prebend_starts_bent_and_release_on_same_note() {
    let (_, mf) = tab_gtr(r"| 2.8\prebend1\release 2.10 3.5 3.7 |");
    let b = bends(&mf);
    let at = |t: f64| b.iter().find(|x| x.0==t).map(|x| x.1);
    assert_eq!(at(0.0), Some(4096));
    assert_eq!(at(0.9), Some(0));
}
#[test]
fn test_prebend_release_on_following_note() {
    let (_, mf) = tab_gtr(r"| 2.8\prebend1 2.10\release 3.5 3.7 |");
    let b = bends(&mf);
    assert!(b.contains(&(1.0,4096)), "b={:?}", b);
    assert!(b.contains(&(1.45,0)), "b={:?}", b);
}
#[test]
fn test_vib_is_quantized_lfo() {
    let (_, mf) = tab_gtr(r"| 2.8\vib 2.10 3.5 3.7 |");
    let vals: Vec<i128> = bends(&mf).iter().filter(|(t,_)| *t<1.0).map(|x| x.1).collect();
    assert!(!vals.is_empty());
    assert!(vals.iter().all(|v| v.abs()<=2048), "vals={:?}", vals);
    assert!(vals.contains(&2048), "vals={:?}", vals);
    assert!(vals.contains(&-2048), "vals={:?}", vals);
}
#[test]
fn test_vib_is_deterministic() {
    let text = song(r"| c4\vib d4 e4 f4 |");
    assert_eq!(convert_bytes(&text), convert_bytes(&text));
}
#[test]
fn test_scoop_and_fall_envelopes() {
    let (_, mf) = tab_gtr(r"| 2.8\scoop 2.10\fall 3.5 3.7 |");
    let b = bends(&mf);
    assert_eq!(b[0], (0.0,-8192));
    assert!(b.contains(&(0.225,0)), "b={:?}", b);
    assert!(b.contains(&(1.9,-8192)), "b={:?}", b);
}
#[test]
fn test_harmonic_partials_sound_at_partial_pitch() {
    for (tok, want) in [("harm","C5"),("harm2","C5"),("harm3","G5"),("harm4","C6")] {
        let (_, mf) = convert(&song(&format!(r"| c4\{} d4 e4 f4 |", tok)));
        assert_eq!(pitches(&mf)[0], want, "tok={}", tok);
        assert_eq!(pitches(&mf)[1], "D4");
    }
}
#[test]
fn test_harmonic_on_tab() {
    let (_, mf) = tab_gtr(r"| 2.8\harm2 2.10 3.5 3.7 |");
    assert_eq!(pitches(&mf)[0], "G5");
}
#[test]
fn test_open_and_stopped_gate_and_velocity() {
    let (_, mf) = convert(&song(r"| c4\open d4\stopped e4 f4 |"));
    let n = notes(&mf,None);
    assert_eq!(round_to(n[0].1,3), 1.0);
    assert_eq!(round_to(n[1].1,3), 0.5);
    assert_eq!(n[1].3, 64);
}
#[test]
fn test_tap_is_accented_legato() {
    let (_, mf) = tab_gtr(r"| 1.12\tap 2.10 3.5 3.7 |");
    let n = notes(&mf,None);
    assert_eq!(n[0].3, 95);
    assert_eq!(round_to(n[0].1,3), 1.0);
}
#[test]
fn test_hammer_on_has_no_reattack() {
    let (_, mf) = tab_gtr("| 3.5h 3.7 3.5 3.7 |");
    let n = notes(&mf,None);
    let sts: Vec<f64> = n.iter().map(|x| round_to(x.0,3)).collect();
    assert_eq!(sts, vec![0.0,2.0,3.0]);
    assert!(bends(&mf).contains(&(1.0,8191)), "b={:?}", bends(&mf));
}
#[test]
fn test_pull_off_and_slide_chain() {
    let (_, mf) = tab_gtr("| 3.5h 3.7p 3.5/ 3.7 |");
    let n = notes(&mf,None);
    let sts: Vec<f64> = n.iter().map(|x| round_to(x.0,3)).collect();
    assert_eq!(sts, vec![0.0,3.0]);
    let b = bends(&mf);
    assert!(b.contains(&(2.0,0)), "b={:?}", b);
    assert_eq!(b[b.len()-2], (3.0,8191));
}
#[test]
fn test_slide_is_a_bend_ramp() {
    let (_, mf) = tab_gtr("| 3.5/ 3.7 3.5 3.7 |");
    let b = bends(&mf);
    assert_eq!(b[0], (0.0,0));
    assert_eq!(b[b.len()-2], (1.0,8191));
    assert_eq!(pitches(&mf), vec!["C4","D4","C4","D4"]);
}
#[test]
fn test_bend_on_chord_applies_one_envelope() {
    let (_, mf) = tab_gtr(r"| [6.3,5.2]\bend1 2.10 3.5 3.7 |");
    let vals: Vec<i128> = bends(&mf).iter().map(|x| x.1).collect();
    assert_eq!(*vals.iter().max().unwrap(), 4096);
}// ---- Regression tests for the former approximated corners (PARITY.md) ----
#[test]
fn test_regression_max_bar_items_e303() {
    // BarParser::expand must raise E303 per-bar (Python rsn2midi.py:990), for both ! and *.
    for body in ["| c4!10001 d4 e4 f4 |", "| c4*10001 d4 e4 f4 |"] {
        let e = err_of(&song(body));
        assert_eq!(e.code, "E303", "body={} err={}", body, e.format());
        assert!(e.message.contains("repeats make more than 10000 items in this bar"), "body={} msg={}", body, e.message);
        assert_eq!((e.line,e.col), (4,3), "body={} err={}", body, e.format());
    }
    // Just under the limit is accepted (see also test_generous_input_is_accepted).
    convert(&song("| c4!9999 d4 e4 f4 |"));
}
#[test]
fn test_regression_tab_harm_range() {
    // Non-spelled (tab) \harmN pitch must be range-checked in make_atoms (E303).
    let e = err_of(&tab_song("| 1.30\\harm8 2.4 3.3 4.2 |"));
    assert_eq!(e.code, "E303", "err={}", e.format());
    assert!(e.message.contains("pitch is outside the MIDI range (note number 130)"), "msg={}", e.message);
    // In-range harmonic on tab still sounds (Python test_harmonic_on_tab).
    let (_, mf) = convert(&tab_song("| 1.24\\harm8 2.4 3.3 4.2 |"));
    assert!(!notes(&mf,None).is_empty());
}
#[test]
fn test_regression_chord_figure_regexes() {
    // Exact Python CHORD/FIGURE fullmatch: bad parenthesised parts and
    // doubled prefixes are W203; the Python `good` sets stay warning-free
    // (also covered by test_unknown_chord_symbols_and_figures / test_chord_suffix_family).
    let w = warned(&song("ch: | C(#x) |\n| c4 |"), "W203");
    assert_eq!(w.len(), 1, "w={:?}", w);
    let w = warned(&song("ch: | Caddno5 |\n| c4 |"), "W203");
    assert_eq!(w.len(), 1, "w={:?}", w);
    let w = warned(&song("ch: | C(7,) |\n| c4 |"), "W203");
    assert_eq!(w.len(), 1, "w={:?}", w);
    // C#no5 / Cbno5 are valid (root accidental + no5 part) in Python too.
    let (conv,_) = convert(&song("ch: | C#no5 Cbno5 C(7,9) |\n| c4 |"));
    assert_eq!(conv.warnings, Vec::<String>::new());
    let w = warned(&song("| c3 g2 |\nfb: | 5nn 6/ |"), "W203");
    assert_eq!(w.len(), 2, "w={:?}", w);
}
// Motif-tail parity is covered by test_malformed_reference above
// ($riff@2, $riff:2, $riff^, $riff^x, $riff^-, $, $5 with exact E303 + position).