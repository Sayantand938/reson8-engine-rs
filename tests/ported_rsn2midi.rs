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
}