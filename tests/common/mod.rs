#![allow(dead_code)]
use rsn::convert::Converter;
use rsn::model::RSNError;
use std::collections::HashMap;

pub const NAMES: [&str; 12] = ["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"];
pub fn note_name(n: i128) -> String { format!("{}{}", NAMES[(n.rem_euclid(12)) as usize], n.div_euclid(12) - 1) }

#[derive(Clone, Debug)]
pub struct Msg {
    pub typ: String,
    pub abs_tick: i128,
    pub note: i128,
    pub vel: i128,
    pub channel: i128,
    pub control: i128,
    pub value: i128,
    pub pitch: i128,
    pub program: i128,
    pub tempo: i128,
    pub name: String,
}
impl Msg {
    fn new(typ: &str, abs_tick: i128) -> Self {
        Msg { typ: typ.to_string(), abs_tick, note: 0, vel: 0, channel: 0, control: 0, value: 0, pitch: 0, program: 0, tempo: 0, name: String::new() }
    }
}
#[derive(Clone, Debug)]
pub struct MidiFile {
    pub ticks_per_beat: i128,
    pub tracks: Vec<Vec<Msg>>,
}
fn varlen(data: &[u8], pos: &mut usize) -> i128 {
    let mut v: i128 = 0;
    loop {
        let b = data[*pos]; *pos += 1;
        v = (v << 7) | (b & 0x7f) as i128;
        if b & 0x80 == 0 { break; }
    }
    v
}
pub fn parse_midi(data: &[u8]) -> MidiFile {
    assert!(data.len() >= 14 && &data[0..4] == b"MThd", "not a MIDI file");
    let hlen = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let ntrks = u16::from_be_bytes([data[10], data[11]]) as usize;
    let division = u16::from_be_bytes([data[12], data[13]]) as i128;
    let mut pos = 8 + hlen;
    let mut tracks = Vec::new();
    for _ in 0..ntrks {
        assert!(&data[pos..pos + 4] == b"MTrk", "expected MTrk at {}", pos);
        let tlen = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        let tstart = pos + 8;
        let tend = tstart + tlen;
        let mut p = tstart;
        let mut tick: i128 = 0;
        let mut running: u8 = 0;
        let mut msgs: Vec<Msg> = Vec::new();
        while p < tend {
            tick += varlen(data, &mut p);
            let b = data[p];
            let (status, first_data): (u8, Option<u8>) = if b & 0x80 != 0 {
                p += 1;
                if b < 0xF0 { running = b; }
                (b, None)
            } else {
                (running, Some(b))
            };
            if status == 0xFF {
                let mtype = data[p]; p += 1;
                let mlen = varlen(data, &mut p) as usize;
                if mtype == 0x51 {
                    let mut tempo: i128 = 0;
                    for i in 0..mlen { tempo = (tempo << 8) | data[p + i] as i128; }
                    let mut m = Msg::new("set_tempo", tick); m.tempo = tempo; msgs.push(m);
                } else if mtype == 0x03 {
                    let mut m = Msg::new("track_name", tick); m.name = String::from_utf8_lossy(&data[p..p + mlen]).to_string(); msgs.push(m);
                } else if mtype == 0x2F {
                    msgs.push(Msg::new("end_of_track", tick));
                }
                p += mlen;
                continue;
            }
            if status == 0xF0 || status == 0xF7 {
                let slen = varlen(data, &mut p) as usize;
                p += slen;
                continue;
            }
            let hi = status & 0xF0;
            let ch = (status & 0x0F) as i128;
            let mut d1: u8;
            let mut d2: u8 = 0;
            if let Some(f) = first_data { d1 = f; p += 1; } else { d1 = data[p]; p += 1; }
            let need2 = !(hi == 0xC0 || hi == 0xD0);
            if need2 { d2 = data[p]; p += 1; }
            let _ = &mut d1;
            match hi {
                0x90 => { let mut m = Msg::new("note_on", tick); m.channel = ch; m.note = d1 as i128; m.vel = d2 as i128; msgs.push(m); }
                0x80 => { let mut m = Msg::new("note_off", tick); m.channel = ch; m.note = d1 as i128; m.vel = d2 as i128; msgs.push(m); }
                0xB0 => { let mut m = Msg::new("control_change", tick); m.channel = ch; m.control = d1 as i128; m.value = d2 as i128; msgs.push(m); }
                0xE0 => { let mut m = Msg::new("pitchwheel", tick); m.channel = ch; m.pitch = (((d2 as i128) << 7) | d1 as i128) - 8192; msgs.push(m); }
                0xC0 => { let mut m = Msg::new("program_change", tick); m.channel = ch; m.program = d1 as i128; msgs.push(m); }
                _ => {}
            }
        }
        tracks.push(msgs);
        pos = tend;
    }
    MidiFile { ticks_per_beat: if division == 0 { 960 } else { division }, tracks }
}
pub fn midi_end_tick(mf: &MidiFile) -> i128 {
    mf.tracks.iter().flatten().map(|m| m.abs_tick).max().unwrap_or(0)
}

/// notes(mf): (start_beats, length_beats, name, velocity, channel) sorted, like Python helper.
pub fn notes(mf: &MidiFile, channel: Option<i128>) -> Vec<(f64, f64, String, i128, i128)> {
    let mut out: Vec<(f64, f64, String, i128, i128)> = Vec::new();
    for tr in &mf.tracks {
        let mut on: HashMap<(i128, i128), (i128, i128)> = HashMap::new();
        for m in tr {
            if m.typ == "note_on" && m.vel != 0 {
                on.insert((m.channel, m.note), (m.abs_tick, m.vel));
            } else if m.typ == "note_on" || m.typ == "note_off" {
                if let Some((s, v)) = on.remove(&(m.channel, m.note)) {
                    out.push((
                        s as f64 / mf.ticks_per_beat as f64,
                        (m.abs_tick - s) as f64 / mf.ticks_per_beat as f64,
                        note_name(m.note),
                        v,
                        m.channel,
                    ));
                }
            }
        }
        assert!(on.is_empty(), "notes left hanging: {:?}", on);
    }
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)).then(a.4.cmp(&b.4)));
    out.into_iter().filter(|n| channel.is_none() || n.4 == channel.unwrap()).collect()
}
pub fn pitches(mf: &MidiFile) -> Vec<String> { notes(mf, None).iter().map(|n| n.2.clone()).collect() }
pub fn round_to(x: f64, places: i32) -> f64 {
    let f = 10f64.powi(places);
    (x * f).round() / f
}
pub fn starts(mf: &MidiFile) -> Vec<f64> { notes(mf, None).iter().map(|n| round_to(n.0, 4)).collect() }
/// note numbers of all note_on (vel>0), in track order (Python `played` helper).
pub fn played_notes(mf: &MidiFile) -> Vec<i128> {
    mf.tracks.iter().flat_map(|tr| tr.iter()).filter(|m| m.typ == "note_on" && m.vel != 0).map(|m| m.note).collect()
}
/// (beat, pitchwheel value) like Python bends().
pub fn bends(mf: &MidiFile) -> Vec<(f64, i128)> {
    let mut out = Vec::new();
    for tr in &mf.tracks {
        for m in tr { if m.typ == "pitchwheel" { out.push((round_to(m.abs_tick as f64 / mf.ticks_per_beat as f64, 4), m.pitch)); } }
    }
    out
}
pub fn bend_values(mf: &MidiFile) -> Vec<i128> {
    mf.tracks.iter().flat_map(|tr| tr.iter()).filter(|m| m.typ == "pitchwheel").map(|m| m.pitch).collect()
}
pub fn ccs(mf: &MidiFile, control: i128) -> Vec<(f64, i128)> {
    let mut out = Vec::new();
    for tr in &mf.tracks {
        for m in tr { if m.typ == "control_change" && m.control == control { out.push((round_to(m.abs_tick as f64 / mf.ticks_per_beat as f64, 4), m.value)); } }
    }
    out
}
pub fn tempos(mf: &MidiFile) -> Vec<(f64, i128)> {
    if mf.tracks.is_empty() { return vec![]; }
    mf.tracks[0].iter().filter(|m| m.typ == "set_tempo").map(|m| (round_to(m.abs_tick as f64 / mf.ticks_per_beat as f64, 4), m.tempo)).collect()
}
pub fn programs(mf: &MidiFile) -> Vec<i128> {
    mf.tracks.iter().flat_map(|tr| tr.iter()).filter(|m| m.typ == "program_change").map(|m| m.program).collect()
}

pub fn convert_result(text: &str) -> Result<(Converter, MidiFile), RSNError> {
    convert_named("test.rsn", text)
}
pub fn convert_named(path: &str, text: &str) -> Result<(Converter, MidiFile), RSNError> {
    let mut conv = Converter::from_text(path, text)?;
    let data = conv.convert()?;
    Ok((conv, parse_midi(&data)))
}
pub fn convert(text: &str) -> (Converter, MidiFile) {
    match convert_result(text) {
        Ok(v) => v,
        Err(e) => panic!("conversion failed: {}", e.format()),
    }
}
pub fn convert_bytes(text: &str) -> Vec<u8> {
    let mut conv = Converter::from_text("test.rsn", text).expect("from_text");
    conv.convert().expect("convert")
}
pub fn song(body: &str) -> String { song_h(body, "time 4/4") }
pub fn song_h(body: &str, header: &str) -> String { format!("rsn 1.0\n{}\n\n{}\n", header, body) }
pub fn fails(text: &str, code: &str) {
    match convert_result(text) {
        Ok(_) => panic!("expected RSN-{} failure but conversion succeeded", code),
        Err(e) => assert_eq!(e.code, code, "error: {}", e.format()),
    }
}
pub fn fails_at(text: &str, code: &str, line: i128, col: i128) {
    match convert_result(text) {
        Ok(_) => panic!("expected RSN-{} failure but conversion succeeded", code),
        Err(e) => {
            assert_eq!(e.code, code, "error: {}", e.format());
            assert_eq!((e.line, e.col), (line, col), "error: {}", e.format());
        }
    }
}
pub fn err_of(text: &str) -> RSNError {
    match convert_result(text) {
        Ok(_) => panic!("expected failure but conversion succeeded"),
        Err(e) => e,
    }
}
pub fn warned(text: &str, code: &str) -> Vec<String> {
    let (conv, _) = convert(text);
    conv.warnings.iter().filter(|w| w.contains(&format!("RSN-{}:", code))).cloned().collect()
}
pub fn norm(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
pub fn tokens(s: &str) -> Vec<String> { norm(s).split(' ').filter(|t| !t.is_empty()).map(|t| t.to_string()).collect() }
pub fn track_name(mf: &MidiFile, track: usize) -> String { mf.tracks.get(track).and_then(|tr| tr.iter().find(|m| m.typ == "track_name").map(|m| m.name.clone())).unwrap_or_default() }
