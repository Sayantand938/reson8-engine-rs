//! rsn-vst-render: offline MIDI -> WAV rendering through a VST3 plugin.
//!
//! The `rsn` engine shells out to this helper for `--impl vst`, the
//! same way it shells out to `sfizz_render` / `fluidsynth`. Keeping
//! the host in a separate binary keeps the core engine's dependency
//! footprint at zero: it is only built with `--features vst`.
//!
//! Usage: rsn-vst-render --plugin Music.vst3 --midi song.mid
//!        --wav out.wav [--rate 48000] [--preset state.vstpreset]

use std::io::{BufWriter, Write};
use std::path::Path;

use vst3_host::{
    midi::{MidiChannel, MidiEvent},
    simple, AudioBuffers,
};

#[derive(Debug, Clone, PartialEq)]
enum RawEv {
    NoteOn { ch: u8, note: u8, vel: u8 },
    NoteOff { ch: u8, note: u8, vel: u8 },
    Cc { ch: u8, ctrl: u8, val: u8 },
    Bend { ch: u8, val: u16 },
    Program { ch: u8, prog: u8 },
}

#[derive(Debug)]
struct Parsed {
    ppq: u64,
    events: Vec<(u64, RawEv)>, // (tick, event), sorted by tick
    tempos: Vec<(u64, u32)>,   // (tick, microseconds per quarter)
    end_tick: u64,
}

fn rd_u16(b: &[u8], i: &mut usize) -> Result<u16, String> {
    if *i + 2 > b.len() { return Err("unexpected end of MIDI file".into()); }
    let v = u16::from_be_bytes([b[*i], b[*i + 1]]);
    *i += 2;
    Ok(v)
}
fn rd_u32(b: &[u8], i: &mut usize) -> Result<u32, String> {
    if *i + 4 > b.len() { return Err("unexpected end of MIDI file".into()); }
    let v = u32::from_be_bytes([b[*i], b[*i + 1], b[*i + 2], b[*i + 3]]);
    *i += 4;
    Ok(v)
}
fn rd_vlq(b: &[u8], i: &mut usize) -> Result<u64, String> {
    let mut v: u64 = 0;
    for _ in 0..5 {
        if *i >= b.len() { return Err("unexpected end of MIDI file".into()); }
        let x = b[*i];
        *i += 1;
        v = (v << 7) | (x & 0x7f) as u64;
        if x & 0x80 == 0 { return Ok(v); }
    }
    Err("variable-length quantity too long".into())
}

fn parse_smf(b: &[u8]) -> Result<Parsed, String> {
    if b.len() < 14 || &b[0..4] != b"MThd" {
        return Err("not a Standard MIDI File".into());
    }
    let mut i = 4usize;
    let hlen = rd_u32(b, &mut i)? as usize;
    if hlen < 6 || i + hlen > b.len() {
        return Err("truncated MIDI header".into());
    }
    let _format = rd_u16(b, &mut i)?;
    let ntrk = rd_u16(b, &mut i)?;
    let division = rd_u16(b, &mut i)?;
    if division & 0x8000 != 0 {
        return Err("SMPTE time division is not supported".into());
    }
    let ppq = division as u64;
    if ppq == 0 {
        return Err("zero PPQ division".into());
    }
    i += hlen - 6;
    let mut events: Vec<(u64, RawEv)> = vec![];
    let mut tempos: Vec<(u64, u32)> = vec![];
    let mut end_tick: u64 = 0;
    for _ in 0..ntrk {
        if i + 8 > b.len() {
            return Err("unexpected end of MIDI file (missing track)".into());
        }
        if &b[i..i + 4] != b"MTrk" {
            return Err("expected MTrk chunk".into());
        }
        i += 4;
        let tlen = rd_u32(b, &mut i)? as usize;
        let tend = (i + tlen).min(b.len());
        let mut tick: u64 = 0;
        let mut running: u8 = 0;
        while i < tend {
            let delta = rd_vlq(b, &mut i)?;
            tick += delta;
            if i >= tend { break; }
            let mut status = b[i];
            if status & 0x80 != 0 {
                i += 1;
                if status < 0xF0 { running = status; }
            } else {
                status = running;
                if status == 0 { return Err("running status without a status byte".into()); }
            }
            match status {
                0xFF => {
                    if i >= tend { break; }
                    let mtype = b[i]; i += 1;
                    let mlen = rd_vlq(b, &mut i)? as usize;
                    if mtype == 0x51 && mlen == 3 && i + 3 <= tend {
                        let us = ((b[i] as u32) << 16) | ((b[i + 1] as u32) << 8) | b[i + 2] as u32;
                        tempos.push((tick, us));
                    }
                    i = (i + mlen).min(tend);
                    running = 0;
                }
                0xF0 | 0xF7 => {
                    let mlen = rd_vlq(b, &mut i)? as usize;
                    i = (i + mlen).min(tend);
                    running = 0;
                }
                0x80..=0xEF => {
                    let hi = status & 0xF0;
                    let ch = status & 0x0F;
                    let n_data = [2usize, 2, 2, 2, 1, 1].get(((hi - 0x80) / 0x10) as usize).copied().unwrap_or(2);
                    if i + n_data > tend { return Err("truncated channel event".into()); }
                    let d1 = b[i];
                    let d2 = if n_data > 1 { b[i + 1] } else { 0 };
                    i += n_data;
                    let ev = match hi {
                        0x90 if d2 == 0 => Some(RawEv::NoteOff { ch, note: d1, vel: 64 }),
                        0x90 => Some(RawEv::NoteOn { ch, note: d1, vel: d2 }),
                        0x80 => Some(RawEv::NoteOff { ch, note: d1, vel: d2 }),
                        0xB0 => Some(RawEv::Cc { ch, ctrl: d1, val: d2 }),
                        0xC0 => Some(RawEv::Program { ch, prog: d1 }),
                        0xE0 => Some(RawEv::Bend { ch, val: ((d2 as u16) << 7) | (d1 as u16) }),
                        _ => None, // aftertouch etc: not forwarded
                    };
                    if let Some(ev) = ev {
                        events.push((tick, ev));
                    }
                }
                _ => return Err(format!("unsupported MIDI status byte 0x{:02x}", status)),
            }
            end_tick = end_tick.max(tick);
        }
        i = tend;
    }
    events.sort_by_key(|(t, _)| *t);
    tempos.sort_by_key(|(t, _)| *t);
    // Same-tick tempo events: the last one wins.
    let mut deduped: Vec<(u64, u32)> = vec![];
    for t in tempos {
        if deduped.last().map(|l: &(u64, u32)| l.0 == t.0).unwrap_or(false) {
            *deduped.last_mut().unwrap() = t;
        } else {
            deduped.push(t);
        }
    }
    let tempos = deduped;
    Ok(Parsed { ppq, events, tempos, end_tick })
}

fn tick_to_seconds(parsed: &Parsed, tick: u64) -> f64 {
    let mut secs = 0.0f64;
    let mut prev_tick = 0u64;
    let mut prev_us = 500_000.0f64;
    for &(tt, us) in &parsed.tempos {
        if tt >= tick { break; }
        if tt > prev_tick {
            secs += (tt - prev_tick) as f64 * prev_us / 1_000_000.0 / parsed.ppq as f64;
            prev_tick = tt;
        }
        prev_us = us as f64;
    }
    secs += (tick - prev_tick) as f64 * prev_us / 1_000_000.0 / parsed.ppq as f64;
    secs
}

fn to_midi_event(ev: &RawEv) -> Option<MidiEvent> {
    let channels = [
        MidiChannel::Ch1, MidiChannel::Ch2, MidiChannel::Ch3, MidiChannel::Ch4,
        MidiChannel::Ch5, MidiChannel::Ch6, MidiChannel::Ch7, MidiChannel::Ch8,
        MidiChannel::Ch9, MidiChannel::Ch10, MidiChannel::Ch11, MidiChannel::Ch12,
        MidiChannel::Ch13, MidiChannel::Ch14, MidiChannel::Ch15, MidiChannel::Ch16,
    ];
    let ch = channels.get(ev_ch(ev) as usize).copied()?;
    Some(match ev {
        RawEv::NoteOn { note, vel, .. } => MidiEvent::NoteOn { channel: ch, note: *note, velocity: *vel },
        RawEv::NoteOff { note, vel, .. } => MidiEvent::NoteOff { channel: ch, note: *note, velocity: *vel },
        RawEv::Cc { ctrl, val, .. } => MidiEvent::ControlChange { channel: ch, controller: *ctrl, value: *val },
        RawEv::Bend { val, .. } => MidiEvent::PitchBend { channel: ch, value: *val },
        RawEv::Program { prog, .. } => MidiEvent::ProgramChange { channel: ch, program: *prog },
    })
}
fn ev_ch(ev: &RawEv) -> u8 {
    match ev {
        RawEv::NoteOn { ch, .. } | RawEv::NoteOff { ch, .. } | RawEv::Cc { ch, .. }
        | RawEv::Bend { ch, .. } | RawEv::Program { ch, .. } => *ch,
    }
}

fn fail(msg: String, code: i32) -> ! {
    eprintln!("rsn-vst-render: {}", msg);
    std::process::exit(code);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut plugin_path, mut midi_path, mut wav_path, mut preset_path) = (None, None, None, None);
    let mut rate: u32 = 48000;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let mut take = |flag: &str| -> String {
            i += 1;
            if i >= args.len() { fail(format!("argument {}: expected one argument", flag), 2); }
            args[i].clone()
        };
        match a.as_str() {
            "--plugin" => plugin_path = Some(take("--plugin")),
            "--midi" => midi_path = Some(take("--midi")),
            "--wav" => wav_path = Some(take("--wav")),
            "--preset" => preset_path = Some(take("--preset")),
            "--rate" => {
                let v = take("--rate");
                rate = v.parse().unwrap_or_else(|_| fail(format!("--rate: invalid value {:?}", v), 2));
                if rate == 0 { fail("--rate: must be positive".into(), 2); }
            }
            "-h" | "--help" => {
                eprintln!("usage: rsn-vst-render --plugin <plugin.vst3> --midi <in.mid> --wav <out.wav> [--rate 48000] [--preset <state.vstpreset>]");
                std::process::exit(0);
            }
            s if s.starts_with("--plugin=") => plugin_path = Some(s["--plugin=".len()..].to_string()),
            s if s.starts_with("--midi=") => midi_path = Some(s["--midi=".len()..].to_string()),
            s if s.starts_with("--wav=") => wav_path = Some(s["--wav=".len()..].to_string()),
            s if s.starts_with("--preset=") => preset_path = Some(s["--preset=".len()..].to_string()),
            s if s.starts_with("--rate=") => {
                let v = &s["--rate=".len()..];
                rate = v.parse().unwrap_or_else(|_| fail(format!("--rate: invalid value {:?}", v), 2));
            }
            s => fail(format!("unrecognized argument {:?}", s), 2),
        }
        i += 1;
    }
    let (plugin_path, midi_path, wav_path) = match (plugin_path, midi_path, wav_path) {
        (Some(p), Some(m), Some(w)) => (p, m, w),
        _ => fail("usage: rsn-vst-render --plugin <plugin.vst3> --midi <in.mid> --wav <out.wav> [--rate 48000] [--preset <state.vstpreset>]".into(), 2),
    };

    let midi_bytes = std::fs::read(&midi_path)
        .unwrap_or_else(|e| fail(format!("{}: {}", midi_path, e), 1));
    let parsed = parse_smf(&midi_bytes).unwrap_or_else(|e| fail(format!("{}: {}", midi_path, e), 1));

    let mut plugin = simple::load_plugin(&plugin_path)
        .unwrap_or_else(|e| fail(format!("{}: {}", plugin_path, e), 1));
    if let Some(preset) = &preset_path {
        let r = if preset.ends_with(".vstpreset") {
            plugin.load_vstpreset(preset)
        } else {
            match std::fs::read(preset) {
                Ok(bytes) => plugin.load_state(&bytes),
                Err(e) => fail(format!("{}: {}", preset, e), 1),
            }
        };
        if let Err(e) = r {
            fail(format!("{}: {}", preset, e), 1);
        }
    }
    if preset_path.is_some() {
        // Some plugins (Decent Sampler) stream samples asynchronously
        // after a state/preset load and only finish while idle;
        // loading also stalls while the plugin is processing, so
        // notes rendered too early are silently lost. Poll the
        // saved state until it stabilizes (sampled plugins gain
        // _fileLength markers as samples register; the pre-load
        // state is stable-but-empty, hence the marker guard), with
        // time-based fallbacks for non-sampling plugins.
        let start = std::time::Instant::now();
        let mut last: Vec<u8> = vec![];
        let mut stable = 0usize;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let elapsed = start.elapsed();
            match plugin.save_state() {
                Ok(state) => {
                    let markers = state.windows(11).filter(|w| *w == b"_fileLength").count();
                    if state == last {
                        stable += 1;
                    } else {
                        stable = 0;
                        last = state;
                    }
                    let ready_sampled = markers > 0 && stable >= 3;
                    let ready_plain = stable >= 3 && elapsed >= std::time::Duration::from_millis(3000);
                    if ready_sampled || ready_plain || elapsed >= std::time::Duration::from_secs(15) {
                        break;
                    }
                }
                Err(_) => {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    break;
                }
            }
        }
    }
    // Prefer the requested rate; keep the plugin's own rate if it refuses.
    if (plugin.sample_rate() - rate as f64).abs() > 1.0 {
        let _ = plugin.reconfigure(rate as f64, 512);
    }
    let sample_rate = plugin.sample_rate();
    let channels = plugin.output_channel_count().max(1);
    let block_size = 512usize;

    let duration_secs = tick_to_seconds(&parsed, parsed.end_tick);
    let total_frames = (duration_secs * sample_rate).ceil() as usize;
    let mut timed: Vec<(usize, MidiEvent)> = parsed.events.iter().filter_map(|(tick, ev)| {
        let s = (tick_to_seconds(&parsed, *tick) * sample_rate).round() as usize;
        to_midi_event(ev).map(|me| (s, me))
    }).collect();
    timed.sort_by_key(|(s, _)| *s);

    let mut file = BufWriter::new(std::fs::File::create(&wav_path)
        .unwrap_or_else(|e| fail(format!("{}: {}", wav_path, e), 1)));
    let data_len = (total_frames * channels * 2) as u32;
    let mut hdr: Vec<u8> = Vec::with_capacity(44);
    hdr.extend_from_slice(b"RIFF");
    hdr.extend_from_slice(&36u32.wrapping_add(data_len).to_le_bytes());
    hdr.extend_from_slice(b"WAVEfmt ");
    hdr.extend_from_slice(&16u32.to_le_bytes());
    hdr.extend_from_slice(&1u16.to_le_bytes());
    hdr.extend_from_slice(&(channels as u16).to_le_bytes());
    hdr.extend_from_slice(&(sample_rate as u32).to_le_bytes());
    hdr.extend_from_slice(&(sample_rate as u32 * channels as u32 * 2).to_le_bytes());
    hdr.extend_from_slice(&(channels as u16 * 2).to_le_bytes());
    hdr.extend_from_slice(&16u16.to_le_bytes());
    hdr.extend_from_slice(b"data");
    hdr.extend_from_slice(&data_len.to_le_bytes());
    if let Err(e) = file.write_all(&hdr) { fail(format!("{}: {}", wav_path, e), 1); }

    if let Err(e) = plugin.start_processing() {
        fail(format!("{}: {}", plugin_path, e), 1);
    }
    let mut buffers = AudioBuffers::new(0, channels, block_size, sample_rate);
    // Preload preroll: some plugins (Decent Sampler) stream samples
    // asynchronously after a state/preset load; process ~1s of
    // silence (discarded) so the first MIDI notes are not lost
    // while samples are still loading.
    {
        let preroll_frames = sample_rate as usize;
        let mut done = 0usize;
        while done < preroll_frames {
            if let Err(e) = plugin.process_audio(&mut buffers) {
                let _ = plugin.stop_processing();
                fail(format!("{}: {}", plugin_path, e), 1);
            }
            done += block_size;
        }
    }
    let mut ev_idx = 0usize;
    let mut frame0 = 0usize;
    let mut out_buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    while frame0 < total_frames {
        let frames = block_size.min(total_frames - frame0);
        while ev_idx < timed.len() && timed[ev_idx].0 < frame0 + frames {
            let (s, ev) = &timed[ev_idx];
            let off = s.saturating_sub(frame0) as i32;
            if let Err(e) = plugin.send_midi_event_at(ev.clone(), off) {
                let _ = plugin.stop_processing();
                fail(format!("{}: {}", plugin_path, e), 1);
            }
            ev_idx += 1;
        }
        if let Err(e) = plugin.process_audio(&mut buffers) {
            let _ = plugin.stop_processing();
            fail(format!("{}: {}", plugin_path, e), 1);
        }
        for f in 0..frames {
            for c in 0..channels {
                let v = buffers.outputs.get(c).and_then(|ch| ch.get(f)).copied().unwrap_or(0.0);
                let s16 = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
                out_buf.extend_from_slice(&s16.to_le_bytes());
            }
            if out_buf.len() >= 64 * 1024 {
                if let Err(e) = file.write_all(&out_buf) { fail(format!("{}: {}", wav_path, e), 1); }
                out_buf.clear();
            }
        }
        frame0 += frames;
    }
    if !out_buf.is_empty() {
        if let Err(e) = file.write_all(&out_buf) { fail(format!("{}: {}", wav_path, e), 1); }
    }
    let _ = plugin.stop_processing();
    if let Err(e) = file.flush() { fail(format!("{}: {}", wav_path, e), 1); }
    let _ = Path::new(&wav_path);
    println!("Wrote {}", wav_path);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vlq_bytes(mut v: u64) -> Vec<u8> {
        let mut tmp = vec![(v & 0x7f) as u8];
        v >>= 7;
        while v > 0 {
            tmp.push(((v & 0x7f) as u8) | 0x80);
            v >>= 7;
        }
        tmp.reverse();
        tmp
    }

    #[test]
    fn parses_tempo_and_notes() {
        let mut trk: Vec<u8> = vec![];
        trk.extend(vlq_bytes(0));
        trk.extend([0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20]); // 500000 us = 120bpm
        trk.extend(vlq_bytes(0));
        trk.extend([0x90, 60, 100]);
        trk.extend(vlq_bytes(480));
        trk.extend([0x80, 60, 64]);
        trk.extend(vlq_bytes(0));
        trk.extend([0xFF, 0x2F, 0x00]);
        let mut bytes: Vec<u8> = vec![];
        bytes.extend(b"MThd");
        bytes.extend(6u32.to_be_bytes());
        bytes.extend(0u16.to_be_bytes());
        bytes.extend(1u16.to_be_bytes());
        bytes.extend(480u16.to_be_bytes());
        bytes.extend(b"MTrk");
        bytes.extend((trk.len() as u32).to_be_bytes());
        bytes.extend(&trk);
        let p = parse_smf(&bytes).unwrap();
        assert_eq!(p.ppq, 480);
        assert_eq!(p.tempos, vec![(0, 500000)]);
        assert_eq!(p.events.len(), 2);
        assert_eq!(p.end_tick, 480);
        assert!((tick_to_seconds(&p, 480) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_smf(b"not midi at all").is_err());
        assert!(parse_smf(&[]).is_err());
    }
}