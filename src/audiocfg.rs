//! Audio rendering configuration and in-engine stem mixing.
//!
//! Configuration is layered (highest precedence first):
//! CLI flags > RSN header (`audio.<part>.…`) > global config file > inference.
//! The global config lives at `$XDG_CONFIG_HOME/reson8/config.toml`
//! (default `~/.config/reson8/config.toml`), can be overridden with
//! `--config PATH` / `$RSN_CONFIG`, and is parsed as a small TOML subset
//! (sections, `key = value`, `#` comments, quoted strings) so the engine
//! stays dependency-free:
//!
//! ```toml
//! [defaults]
//! soundfont = "/path/to/default.sfz"
//! impl = "sfizz"            # or "fluidsynth"
//!
//! [instruments.piano]
//! impl = "sfizz"
//! soundfont = "/path/to/piano.sfz"
//!
//! [parts]
//! ins = "piano"             # part id -> reusable instrument profile
//!
//! [gains]
//! vocal = 1.2               # per-part linear gain used by --mix-out
//! ```

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct AudioCfg {
    map: HashMap<String, String>,
    pub source: PathBuf,
}

fn strip_comment(line: &str) -> &str {
    let mut in_dq = false;
    let mut in_sq = false;
    let mut prev = '\0';
    for (i, c) in line.char_indices() {
        match c {
            '"' if prev != '\\' && !in_sq => in_dq = !in_dq,
            '\'' if prev != '\\' && !in_dq => in_sq = !in_sq,
            '#' if !in_dq && !in_sq => return &line[..i],
            _ => {}
        }
        prev = c;
    }
    line
}

fn valid_key(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

fn unquote_value(v: &str, ctx: &str) -> Result<String, String> {
    let v = v.trim();
    if let Some(rest) = v.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    let tail: String = chars.collect();
                    if !tail.trim().is_empty() {
                        return Err(format!("{}: trailing characters after quoted value", ctx));
                    }
                    return Ok(out);
                }
                '\\' => match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => out.push(other),
                    None => return Err(format!("{}: unterminated quoted value", ctx)),
                },
                other => out.push(other),
            }
        }
        Err(format!("{}: unterminated quoted value", ctx))
    } else if let Some(rest) = v.strip_prefix('\'') {
        match rest.find('\'') {
            Some(end) => {
                if !rest[end + 1..].trim().is_empty() {
                    return Err(format!("{}: trailing characters after quoted value", ctx));
                }
                Ok(rest[..end].to_string())
            }
            None => Err(format!("{}: unterminated quoted value", ctx)),
        }
    } else {
        Ok(v.to_string())
    }
}

impl AudioCfg {
    pub fn parse(text: &str, source: &Path) -> Result<AudioCfg, String> {
        let mut map: HashMap<String, String> = HashMap::new();
        let mut section = String::new();
        for (idx, raw) in text.lines().enumerate() {
            let ctx = format!("{}:{}", source.display(), idx + 1);
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') {
                if !line.ends_with(']') {
                    return Err(format!("{}: malformed section header {:?}", ctx, line));
                }
                let name = line[1..line.len() - 1].trim();
                if !valid_key(name) {
                    return Err(format!("{}: invalid section name {:?}", ctx, name));
                }
                section = name.to_string();
                continue;
            }
            let (key, val) = match line.split_once('=') {
                Some(pair) => pair,
                None => {
                    return Err(format!(
                        "{}: expected `key = value` or `[section]`, got {:?}",
                        ctx, line
                    ))
                }
            };
            let key = key.trim();
            if !valid_key(key) {
                return Err(format!("{}: invalid key {:?}", ctx, key));
            }
            let full = if section.is_empty() {
                key.to_string()
            } else {
                format!("{}.{}", section, key)
            };
            let value = unquote_value(val, &ctx)?;
            if map.insert(full.clone(), value).is_some() {
                return Err(format!("{}: duplicate key {:?}", ctx, full));
            }
        }
        Ok(AudioCfg {
            map,
            source: source.to_path_buf(),
        })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str())
    }

    pub fn defaults_soundfont(&self) -> Option<String> {
        self.get("defaults.soundfont").map(expand_home)
    }
    pub fn defaults_impl(&self) -> Option<String> {
        self.get("defaults.impl").map(|s| s.to_string())
    }
    pub fn defaults_preset(&self) -> Option<String> {
        self.get("defaults.preset").map(expand_home)
    }
    pub fn instrument_preset(&self, name: &str) -> Option<String> {
        self.get(&format!("instruments.{}.preset", name))
            .map(expand_home)
    }
    pub fn part_instrument(&self, part: &str) -> Option<String> {
        self.get(&format!("parts.{}", part)).map(|s| s.to_string())
    }
    pub fn instrument(&self, name: &str) -> (Option<String>, Option<String>) {
        (
            self.get(&format!("instruments.{}.impl", name))
                .map(|s| s.to_string()),
            self.get(&format!("instruments.{}.soundfont", name))
                .map(expand_home),
        )
    }
    pub fn instrument_gain(&self, name: &str) -> Option<f64> {
        self.get(&format!("instruments.{}.gain", name))
            .and_then(|s| s.parse::<f64>().ok())
    }
    pub fn part_gain_raw(&self, part: &str) -> Option<String> {
        self.get(&format!("gains.{}", part)).map(|s| s.to_string())
    }
}

pub fn expand_home(s: &str) -> String {
    if s == "~" {
        if let Some(h) = std::env::var_os("HOME") {
            return h.to_string_lossy().to_string();
        }
    } else if let Some(rest) = s.strip_prefix("~/") {
        if let Some(h) = std::env::var_os("HOME") {
            return format!("{}/{}", h.to_string_lossy(), rest);
        }
    }
    s.to_string()
}

pub fn global_config_path() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("reson8").join("config.toml");
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));
    home.join(".config").join("reson8").join("config.toml")
}

/// Load the audio config: explicit `--config` path wins, then `$RSN_CONFIG`
/// (empty string disables config entirely — used by tests for isolation),
/// then the global config file if it exists.
pub fn load_config(explicit: Option<&str>) -> Result<Option<AudioCfg>, String> {
    let load = |p: PathBuf| -> Result<Option<AudioCfg>, String> {
        let text = std::fs::read_to_string(&p)
            .map_err(|e| format!("rsn audio: cannot read config {}: {}", p.display(), e))?;
        AudioCfg::parse(&text, &p).map(Some).map_err(|m| format!("rsn audio: {}", m))
    };
    if let Some(p) = explicit {
        return load(PathBuf::from(expand_home(p)));
    }
    if let Ok(v) = std::env::var("RSN_CONFIG") {
        if v.is_empty() {
            return Ok(None);
        }
        return load(PathBuf::from(expand_home(&v)));
    }
    let gp = global_config_path();
    if gp.is_file() {
        load(gp)
    } else {
        Ok(None)
    }
}

pub fn any_config_available(explicit: Option<&str>) -> bool {
    if explicit.is_some() {
        return true;
    }
    if let Ok(v) = std::env::var("RSN_CONFIG") {
        return !v.is_empty();
    }
    global_config_path().is_file()
}

// ---- in-engine WAV mixing ----

pub struct MixInfo {
    pub frames: usize,
    pub peak: f64,
    pub scale: f64,
}

fn parse_wav(bytes: &[u8], display: &str) -> Result<(u32, u16, usize, usize), String> {
    let err = |m: &str| format!("rsn audio: mix: {}: {}", display, m);
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(err("not a WAV file"));
    }
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<(usize, usize)> = None;
    let mut off = 12usize;
    while off + 8 <= bytes.len() {
        let id = &bytes[off..off + 4];
        let size = u32::from_le_bytes([bytes[off + 4], bytes[off + 5], bytes[off + 6], bytes[off + 7]])
            as usize;
        let body = off + 8;
        let end = body.saturating_add(size).min(bytes.len());
        if id == b"fmt " {
            if end - body < 16 {
                return Err(err("truncated fmt chunk"));
            }
            let format = u16::from_le_bytes([bytes[body], bytes[body + 1]]);
            let channels = u16::from_le_bytes([bytes[body + 2], bytes[body + 3]]);
            let rate = u32::from_le_bytes([bytes[body + 4], bytes[body + 5], bytes[body + 6], bytes[body + 7]]);
            let bits = u16::from_le_bytes([bytes[body + 14], bytes[body + 15]]);
            fmt = Some((format, channels, rate, bits));
        } else if id == b"data" {
            data = Some((body, end - body));
        }
        off = end + (size % 2);
    }
    let (format, channels, rate, bits) = fmt.ok_or_else(|| err("missing fmt chunk"))?;
    let (data_off, data_len) = data.ok_or_else(|| err("missing data chunk"))?;
    if format != 1 || bits != 16 {
        return Err(err(&format!(
            "unsupported WAV format {} ({}-bit); only 16-bit PCM stems can be mixed",
            format, bits
        )));
    }
    if channels == 0 {
        return Err(err("zero channels"));
    }
    Ok((rate, channels, data_off, data_len))
}

/// Sum 16-bit PCM WAV stems (each scaled by its gain) into `out`.
/// Output length is the longest stem; shorter stems are zero-padded.
/// If the summed peak would exceed 0.99 the whole mix is scaled down by
/// one factor (balance preserved, no clipping) and `scale < 1` reports it.
pub fn mix_wavs(stems: &[(PathBuf, f64)], out: &Path) -> Result<MixInfo, String> {
    if stems.is_empty() {
        return Err("rsn audio: mix: no stems to mix".to_string());
    }
    let mut rate0: u32 = 0;
    let mut ch0: u16 = 0;
    let mut max_frames: usize = 0;
    let mut headers: Vec<(u32, u16, usize, usize)> = Vec::with_capacity(stems.len());
    for (path, _gain) in stems {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("rsn audio: mix: {}: {}", path.display(), e))?;
        let h = parse_wav(&bytes, &path.display().to_string())?;
        let frame_bytes = 2 * h.1 as usize;
        if h.3 % frame_bytes != 0 {
            return Err(format!(
                "rsn audio: mix: {}: data length {} is not a whole number of frames",
                path.display(),
                h.3
            ));
        }
        if headers.is_empty() {
            rate0 = h.0;
            ch0 = h.1;
        } else if h.0 != rate0 || h.1 != ch0 {
            return Err(format!(
                "rsn audio: mix: {}: {} Hz/{} ch does not match first stem ({} Hz/{} ch)",
                path.display(),
                h.0,
                h.1,
                rate0,
                ch0
            ));
        }
        max_frames = max_frames.max(h.3 / frame_bytes);
        headers.push(h);
    }
    let channels = ch0 as usize;
    let mut acc = vec![0f32; max_frames * channels];
    for ((path, gain), h) in stems.iter().zip(headers.iter()) {
        if *gain == 0.0 {
            continue;
        }
        let bytes = std::fs::read(path)
            .map_err(|e| format!("rsn audio: mix: {}: {}", path.display(), e))?;
        let data = &bytes[h.2..h.2 + h.3];
        let g = *gain as f32;
        for (i, c) in data.chunks_exact(2).enumerate() {
            let v = i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0 * g;
            acc[i] += v;
        }
    }
    let peak = acc.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
    let scale = if peak > 0.99 { 0.99 / peak } else { 1.0 };
    let data_len = (acc.len() * 2) as u32;
    let mut file = std::fs::File::create(out)
        .map_err(|e| format!("rsn audio: mix: {}: {}", out.display(), e))?;
    let mut hdr: Vec<u8> = Vec::with_capacity(44);
    hdr.extend_from_slice(b"RIFF");
    hdr.extend_from_slice(&(36u32.wrapping_add(data_len)).to_le_bytes());
    hdr.extend_from_slice(b"WAVE");
    hdr.extend_from_slice(b"fmt ");
    hdr.extend_from_slice(&16u32.to_le_bytes());
    hdr.extend_from_slice(&1u16.to_le_bytes());
    hdr.extend_from_slice(&ch0.to_le_bytes());
    hdr.extend_from_slice(&rate0.to_le_bytes());
    hdr.extend_from_slice(&(rate0 * ch0 as u32 * 2).to_le_bytes());
    hdr.extend_from_slice(&(ch0 * 2).to_le_bytes());
    hdr.extend_from_slice(&16u16.to_le_bytes());
    hdr.extend_from_slice(b"data");
    hdr.extend_from_slice(&data_len.to_le_bytes());
    file.write_all(&hdr)
        .map_err(|e| format!("rsn audio: mix: {}: {}", out.display(), e))?;
    let s = scale as f32;
    let mut buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    for v in &acc {
        let x = (v * s * 32767.0).round().clamp(-32768.0, 32767.0) as i16;
        buf.extend_from_slice(&x.to_le_bytes());
        if buf.len() >= 64 * 1024 {
            file.write_all(&buf)
                .map_err(|e| format!("rsn audio: mix: {}: {}", out.display(), e))?;
            buf.clear();
        }
    }
    if !buf.is_empty() {
        file.write_all(&buf)
            .map_err(|e| format!("rsn audio: mix: {}: {}", out.display(), e))?;
    }
    Ok(MixInfo {
        frames: max_frames,
        peak,
        scale,
    })
}