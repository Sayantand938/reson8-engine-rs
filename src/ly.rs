//! RSN -> LilyPond (.ly) conversion: a port of `rsn2ly.py`.
//!
//! The emitter walks the *written* representation (per-bar `GBar.lines`
//! re-parsed with `BarParser`, written repeats/voltas) after the same
//! `parse_structure` / `prepare_structure` / `render` validation passes the
//! MIDI converter runs, so its output matches the Python tool byte for byte
//! on the golden corpora.

use crate::barparser::BarParser;
use crate::convert::Converter;
use crate::frac::Fraction as F;
use crate::model::*;
use crate::parse::{dir_tokenize, key_alts, note_to_midi, parse_tempo, parse_time, symbol_top_items, unquote, yaml_string};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const PAPER_PRESETS: &[(&str, &str, &str)] = &[
    ("a4", "210", "297"),
    ("a5", "148", "210"),
    ("letter", "215.9", "279.4"),
];

const CLEF_MAP: &[(&str, &str)] = &[
    ("treble", "treble"), ("bass", "bass"), ("alto", "alto"), ("tenor", "tenor"),
    ("soprano", "soprano"), ("mezzo", "mezzo-soprano"), ("baritone", "baritone"),
    ("treble8vb", "G_8"), ("treble8va", "G^8"), ("bass8vb", "F_8"), ("bass8va", "F^8"),
];
const FIFTHS_MAJOR: &[(i128, &str)] = &[
    (-7, "cf"), (-6, "gf"), (-5, "df"), (-4, "af"), (-3, "ef"), (-2, "bf"),
    (-1, "f"), (0, "c"), (1, "g"), (2, "d"), (3, "a"), (4, "e"), (5, "b"),
    (6, "fs"), (7, "cs"),
];
const DYN_NAMES: &[&str] = &["pppp", "ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "ffff"];
const SUDDEN_MAP: &[(&str, &str)] = &[
    ("sf", "sf"), ("sfz", "sfz"), ("sffz", "sff"), ("fp", "fp"),
    ("sfp", "sfp"), ("rf", "rfz"), ("rfz", "rfz"), ("fz", "fz"),
];
const OTTAVA_MAP: &[(&str, i128)] = &[("8va", 1), ("8vb", -1), ("15ma", 2), ("15mb", -2), ("loco", 0)];
const ART_SCRIPT: &[(&str, &str)] = &[
    ("'", "-."), ("''", "-\\staccatissimo"), ("=", "-\\tenuto"),
    ("='", "-\\portato"), (">", "->"), ("^", "-\\marcato"),
];
const TEXT_MARK: &[(&str, &str)] = &[
    ("roll", "roll"), ("buzz", "buzz"), ("flam", "flam"), ("drag", "drag"),
    ("strum", "strum"), ("strum.down", "strum down"), ("strum.up", "strum up"),
    ("rasgueado", "rasgueado"),
];
const PERF_ONLY: &[&str] = &["ghost", "pm", "ring", "chunk", "pick.down", "pick.up",
    "open", "stopped", "x", "diamond", "slash"];
const SHARP_NAMES: &[&str] = &["c", "cs", "d", "ds", "e", "f", "fs", "g", "gs", "a", "as", "b"];
const MODES: &[&str] = &["major", "ionian", "dorian", "phrygian", "lydian",
    "mixolydian", "minor", "aeolian", "locrian"];
const GRACE_STEAL: &[(&str, i128, i128)] = &[("acc", 1, 8), ("grace", 1, 4), ("app", 1, 2)];

fn grace_steal(kind: &str) -> F {
    for (k, n, d) in GRACE_STEAL {
        if *k == kind { return F::new(*n, *d); }
    }
    F::new(1, 4)
}

fn octave_marks(octave: i128) -> String {
    let n = octave - 3;
    if n > 0 { "'".repeat(n as usize) } else if n < 0 { ",".repeat((-n) as usize) } else { String::new() }
}

fn eng_name(letter: usize, alt: i128, octave: i128) -> String {
    let mut name = NOTE_LETTERS.chars().nth(letter).unwrap().to_string();
    if alt > 0 { name.push_str(&"s".repeat(alt as usize)); }
    else if alt < 0 { name.push_str(&"f".repeat((-alt) as usize)); }
    name.push_str(&octave_marks(octave));
    name
}

fn midi_to_lily(midi: i128) -> String {
    let idx = (midi % 12).rem_euclid(12) as usize;
    SHARP_NAMES[idx].to_string() + &octave_marks(midi.div_euclid(12) - 1)
}

// ---------------------------------------------------------------- durations

fn writable_values() -> Vec<(F, String)> {
    let mut vals: Vec<(F, String)> = vec![];
    for den in [1i128, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
        for dots in 0..3i128 {
            let v = F::new(1, den) * (F::new(2, 1) - F::new(1, 2i128.pow(dots as u32)));
            vals.push((v, format!("{}{}", den, ".".repeat(dots as usize))));
        }
    }
    vals.sort_by(|a, b| b.0.cmp(&a.0));
    vals
}

fn plain_values() -> Vec<(F, String)> {
    writable_values().into_iter().filter(|(_, s)| !s.contains('.')).collect()
}

fn writable_by_value(fr: F) -> Option<String> {
    writable_values().into_iter().find(|(v, _)| *v == fr).map(|(_, s)| s)
}

fn is_dyadic(fr: F) -> bool { fr.den > 0 && (fr.den & (fr.den - 1)) == 0 }

fn scaling_dur(fr: F) -> String {
    let mut best: Option<((i128, F), String, F)> = None;
    for (base, s) in plain_values() {
        let ratio = fr / base;
        let score = (ratio.num + ratio.den, -base);
        let better = match &best {
            None => true,
            Some((bs, _, _)) => score.0 < bs.0 || (score.0 == bs.0 && score.1 < bs.1),
        };
        if better { best = Some((score, s, ratio)); }
    }
    let (_, s, ratio) = best.unwrap();
    if ratio.den == 1 { format!("{}*{}", s, ratio.num) }
    else { format!("{}*{}/{}", s, ratio.num, ratio.den) }
}

fn duration_strs(fr: F) -> Vec<String> {
    if fr <= F::zero() { return vec![]; }
    if let Some(s) = writable_by_value(fr) { return vec![s]; }
    if !is_dyadic(fr) { return vec![scaling_dur(fr)]; }
    let writable = writable_values();
    let mut out = vec![];
    let mut rem = fr;
    while rem > F::zero() {
        match writable.iter().find(|(v, _)| *v <= rem) {
            Some((v, s)) => { out.push(s.clone()); rem = rem - *v; }
            None => return vec![scaling_dur(fr)],
        }
    }
    out
}

fn single_dur(fr: F) -> String {
    match writable_by_value(fr) {
        Some(s) => s,
        None => scaling_dur(fr),
    }
}

fn markup_text(text: &str) -> String {
    let text: String = text.chars().map(|c| if c == '\\' { ' ' } else if c == '"' { '\'' } else { c }).collect();
    format!("^\\markup {{ \\italic \"{}\" }}", text)
}

fn escape_ly(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

// ---------------------------------------------------------------- keys

fn key_token_from_alts(alts: &[i128]) -> String {
    let mut fifths: i128 = alts.iter().sum();
    fifths = ((fifths + 7) % 14) - 7;
    let name = FIFTHS_MAJOR.iter().find(|(k, _)| *k == fifths).map(|(_, v)| *v).unwrap_or("c");
    format!("\\key {} \\major", name)
}

fn key_token_from_spec(vals: &[String]) -> Option<String> {
    if vals.is_empty() { return None; }
    let first = &vals[0];
    if first == "none" { return Some("\\key c \\major".to_string()); }
    if first.starts_with('[') {
        let src = Src::at("<rsn2ly>", 1);
        let alts = key_alts(vals, &src).ok()?;
        return Some(key_token_from_alts(&alts));
    }
    // fullmatch ([A-G])(#|b)?(m)?
    let chars: Vec<char> = first.chars().collect();
    let parsed: Option<(char, Option<char>, bool)> = (|| {
        if chars.is_empty() || !('A'..='G').contains(&chars[0]) { return None; }
        let mut i = 1;
        let mut acc = None;
        if i < chars.len() && (chars[i] == '#' || chars[i] == 'b') { acc = Some(chars[i]); i += 1; }
        let mut minor = false;
        if i < chars.len() && chars[i] == 'm' { minor = true; i += 1; }
        if i != chars.len() { return None; }
        Some((chars[0], acc, minor))
    })();
    let (letter, acc, minor) = match parsed {
        Some(p) => p,
        None => {
            let src = Src::at("<rsn2ly>", 1);
            let alts = key_alts(vals, &src).ok()?;
            return Some(key_token_from_alts(&alts));
        }
    };
    let mut tonic = letter.to_lowercase().to_string();
    match acc { Some('#') => tonic.push('s'), Some('b') => tonic.push('f'), _ => {} }
    let mut mode = if minor { "minor".to_string() } else { "major".to_string() };
    for v in &vals[1..] {
        if MODES.contains(&v.as_str()) {
            mode = match v.as_str() {
                "ionian" => "major".to_string(),
                "aeolian" => "minor".to_string(),
                _ => v.clone(),
            };
        }
    }
    Some(format!("\\key {} \\{}", tonic, mode))
}

fn tempo_token(beat_spec: &str, text_token: Option<&str>) -> String {
    // fullmatch (?:([whqes])(\.*)=)?(\d+(?:\.\d+)?)
    let chars: Vec<char> = beat_spec.chars().collect();
    let mut unit = "4".to_string();
    let mut value = "120".to_string();
    let mut ok = false;
    if !chars.is_empty() {
        let mut i = 0;
        let mut u = "4".to_string();
        let mut dots = String::new();
        let mut has_prefix = false;
        if "whqes".contains(chars[0]) {
            let mut j = 1;
            let mut d = String::new();
            while j < chars.len() && chars[j] == '.' { d.push('.'); j += 1; }
            if j < chars.len() && chars[j] == '=' {
                u = match chars[0] { 'w' => "1", 'h' => "2", 'q' => "4", 'e' => "8", 's' => "16", _ => "4" }.to_string() + &d;
                i = j + 1;
                has_prefix = true;
            }
        }
        let rest: String = chars[i..].iter().collect();
        let rchars: Vec<char> = rest.chars().collect();
        let valid_digits = {
            let mut k = 0;
            while k < rchars.len() && rchars[k].is_ascii_digit() { k += 1; }
            let mut good = k > 0;
            if k < rchars.len() && rchars[k] == '.' {
                let st = k + 1;
                let mut m = st;
                while m < rchars.len() && rchars[m].is_ascii_digit() { m += 1; }
                good = good && m > st && m == rchars.len();
            } else {
                good = good && k == rchars.len();
            }
            if !has_prefix && i == 0 { good }
            else { good }
        };
        if valid_digits && !rest.is_empty() {
            unit = u; value = rest; ok = true; let _ = dots; dots.clear();
        }
    }
    if !ok { unit = "4".to_string(); value = "120".to_string(); }
    match text_token {
        Some(t) if t.starts_with('"') => format!("\\tempo \\markup {{ \"{}\" }} {} = {}", escape_ly(&unquote(t)), unit, value),
        _ => format!("\\tempo {} = {}", unit, value),
    }
}

fn tempo_token_from_spec(vals: &[String]) -> String {
    tempo_token(vals.get(0).map(|s| s.as_str()).unwrap_or(""), vals.get(1).map(|s| s.as_str()))
}

fn clef_token(clef: &str, fallback_treble: bool) -> String {
    let name = if fallback_treble || clef == "tab" {
        "treble"
    } else if clef == "perc" {
        "percussion"
    } else {
        CLEF_MAP.iter().find(|(k, _)| *k == clef).map(|(_, v)| *v).unwrap_or("treble")
    };
    format!("\\clef \"{}\"", name)
}

// ---------------------------------------------------------------- lyrics

fn lyric_syllable(syl: &str) -> String {
    if syl.is_empty() { return "\"\"".to_string(); }
    if syl.chars().all(|c| c.is_ascii_alphanumeric() || c == '\'' || c == '~') {
        return syl.to_string();
    }
    let s2 = syl.replace('"', "'");
    format!("\"{}\"", s2.replace('\\', "\\\\"))
}

pub fn lyric_tokens_for_bar(text: &str) -> Vec<String> {
    // tokenize: quoted strings or non-whitespace runs
    let chars: Vec<char> = text.chars().collect();
    let mut toks: Vec<String> = vec![];
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() { i += 1; }
        if i >= chars.len() { break; }
        let start = i;
        if chars[i] == '"' {
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' { i += 2; continue; }
                if chars[i] == '"' { i += 1; break; }
                i += 1;
            }
        } else {
            while i < chars.len() && !chars[i].is_whitespace() { i += 1; }
        }
        toks.push(chars[start..i].iter().collect());
    }
    let mut out: Vec<String> = vec![];
    for tok in &toks {
        if !tok.is_empty() && tok.chars().all(|c| c == '_' || c == '*') {
            for ch in tok.chars() {
                out.push(if ch == '_' { "_".to_string() } else { "\"\"".to_string() });
            }
            continue;
        }
        if tok.starts_with('"') {
            out.push(lyric_syllable(&unquote(tok)));
            continue;
        }
        for (i, part) in tok.split('-').enumerate() {
            if i > 0 { out.push("--".to_string()); }
            if part.is_empty() { continue; }
            let syl = if let Some(s) = part.strip_prefix('+') { s } else { part };
            out.push(lyric_syllable(syl));
        }
    }
    out
}

// ------------------------------------------------------------ chord symbols

const CHORD_BASES: &[&str] = &["mmaj7", "maj7", "m7b5", "dim7", "m7", "m6", "dim", "aug",
    "sus2", "sus4", "sus", "m", "7", "6", "5"];

fn chord_base_map(base: &str) -> Option<&'static str> {
    match base {
        "" => Some(""), "m" => Some("m"), "m7" => Some("m7"), "m6" => Some("m6"),
        "maj7" => Some("maj7"), "mmaj7" => Some("maj7"), "dim" => Some("dim"),
        "dim7" => Some("dim7"), "aug" => Some("aug"), "sus" => Some("sus"),
        "sus2" => Some("sus2"), "sus4" => Some("sus4"), "7" => Some("7"),
        "6" => Some("6"), "5" => Some("5"),
        _ => None,
    }
}

fn chord_ext_tokens(rest: &str, paren: &str) -> Vec<(String, String)> {
    let mut toks: Vec<(String, String)> = vec![];
    let mut sources: Vec<&str> = vec![rest];
    if !paren.is_empty() { sources.push(paren); }
    for src in sources {
        let mut s = src;
        while !s.is_empty() {
            // (add|no)(\d+)
            let handled_add = (|| -> Option<usize> {
                for kw in ["add", "no"] {
                    if let Some(r) = s.strip_prefix(kw) {
                        let n: usize = r.chars().take_while(|c| c.is_ascii_digit()).count();
                        if n > 0 {
                            if kw == "add" { toks.push((String::new(), r[..n].parse::<i128>().unwrap().to_string())); }
                            return Some(kw.len() + n);
                        }
                    }
                }
                None
            })();
            if let Some(adv) = handled_add { s = &s[adv..]; continue; }
            if let Some(r) = s.strip_prefix("sus") {
                let n: usize = r.chars().take_while(|c| c.is_ascii_digit()).count();
                toks.push(("sus".to_string(), r[..n].to_string()));
                s = &r[n..];
                continue;
            }
            // ([#b]?)(\d+)
            {
                let mut idx = 0;
                let b: Vec<char> = s.chars().collect();
                let mut acc = "";
                if !b.is_empty() && (b[0] == '#' || b[0] == 'b') { acc = if b[0] == '#' { "#" } else { "b" }; idx = 1; }
                let mut m = idx;
                while m < b.len() && b[m].is_ascii_digit() { m += 1; }
                if m > idx {
                    let num: String = b[idx..m].iter().collect();
                    toks.push((acc.to_string(), num.parse::<i128>().unwrap().to_string()));
                    s = &s[s.char_indices().nth(m).map(|(ix, _)| ix).unwrap_or(s.len())..];
                    continue;
                }
            }
            break;
        }
    }
    toks
}

pub fn chord_base_for_token(tok: &str) -> Option<(String, Option<String>)> {
    if ["", "_", "r", "s", "R", "N.C."].contains(&tok) { return None; }
    let chars: Vec<char> = tok.chars().collect();
    if chars.is_empty() || !('A'..='G').contains(&chars[0]) { return None; }
    let mut root = chars[0].to_lowercase().to_string();
    let mut idx = 1;
    if idx < chars.len() && chars[idx] == '#' { root.push('s'); idx += 1; }
    else if idx < chars.len() && chars[idx] == 'b' { root.push('f'); idx += 1; }
    let mut rest: String = chars[idx..].iter().collect();
    let mut bass: Option<String> = None;
    if let Some(slash) = rest.rfind('/') {
        let tail = &rest[slash + 1..];
        let tc: Vec<char> = tail.chars().collect();
        let valid = !tc.is_empty() && ('A'..='G').contains(&tc[0])
            && (tc.len() == 1 || (tc.len() == 2 && (tc[1] == '#' || tc[1] == 'b')));
        if valid {
            let mut b = tc[0].to_lowercase().to_string();
            if tc.len() == 2 { b.push(if tc[1] == '#' { 's' } else { 'f' }); }
            bass = Some(b);
            rest = rest[..slash].to_string();
        }
    }
    let mut paren = String::new();
    if let Some(open) = rest.find('(') {
        if let Some(close_rel) = rest[open..].find(')') {
            let close = open + close_rel;
            paren = rest[open + 1..close].to_string();
            rest = format!("{}{}", &rest[..open], &rest[close + 1..]);
        }
    }
    let mut base = "";
    for cand in CHORD_BASES {
        if rest.starts_with(cand) { base = cand; rest = rest[cand.len()..].to_string(); break; }
    }
    let (mut quality, exts) = if base == "m7b5" {
        ("m7.5-".to_string(), chord_ext_tokens(&rest, &paren))
    } else {
        (chord_base_map(base).unwrap_or("").to_string(), chord_ext_tokens(&rest, &paren))
    };
    // LilyPond rejects a sharp extension after a flat one; flats go last.
    let mut exts: Vec<(String, String)> = exts.iter().filter(|e| e.0 != "b").cloned().collect();
    exts.extend(exts_all_b(&rest, &paren));
    for (acc, num) in &exts {
        if acc == "sus" {
            quality.push_str(&format!("sus{}", num));
        } else if acc == "#" {
            if quality.is_empty() { quality = format!("7+{}", num); }
            else { quality = format!("{}+{}", quality, num); }
        } else if acc == "b" {
            if quality.is_empty() { quality = format!("7.{}-", num); }
            else { quality = format!("{}.{}-", quality, num); }
        } else if quality.is_empty() {
            quality = num.clone();
        } else {
            quality = format!("{}.{}", quality, num);
        }
    }
    let rootq = if quality.is_empty() { root } else { format!("{}:{}", root, quality) };
    Some((rootq, bass))
}


// ------------------------------------------------------- chord naming
//
// LilyPond 2.26 misconstructs chordmode quality templates (e.g. d:m
// yields only root+9th) and its default namer then misnames every
// qualified chord. Chords are therefore emitted as explicit pitch
// sets (<bf d' f' b'>) and named by a custom namer driven by a
// per-song interval -> suffix table built from chords::realize_symbol.

fn chord_root_parse(sym: &str) -> Option<(usize, i128, i128, String)> {
    let chars: Vec<char> = sym.chars().collect();
    if chars.is_empty() || !('A'..='G').contains(&chars[0]) { return None; }
    let letter = chars[0].to_ascii_lowercase();
    let lidx = "cdefgab".find(letter)?;
    let natural: i128 = match letter {
        'c' => 0, 'd' => 2, 'e' => 4, 'f' => 5, 'g' => 7, 'a' => 9, _ => 11,
    };
    let mut alt: i128 = 0;
    let mut idx = 1;
    if idx < chars.len() && chars[idx] == '#' { alt = 1; idx += 1; }
    else if idx < chars.len() && chars[idx] == 'b' { alt = -1; idx += 1; }
    let root_pc = (natural + alt).rem_euclid(12);
    let rest: String = chars[idx..].iter().collect();
    let suffix = rest.split('/').next().unwrap_or("").to_string();
    Some((lidx, alt, root_pc, suffix))
}

fn explicit_chord_token(sym: &str, bass: Option<&str>) -> Option<String> {
    let pitches = crate::chords::realize_symbol(sym)?;
    if pitches.is_empty() { return None; }
    let (lidx, alt, root_pc, _suffix) = chord_root_parse(sym)?;
    if pitches[0].rem_euclid(12) != root_pc { return None; }
    let root_pitch = pitches[0];
    let mut names: Vec<String> = vec![];
    if let Some(b) = bass { names.push(format!("{},", b)); }
    for (i, p) in pitches.iter().enumerate() {
        if i == 0 {
            names.push(eng_name(lidx, alt, 3));
        } else {
            let off = p - root_pitch;
            let pc = p.rem_euclid(12) as usize;
            names.push(format!("{}{}", SHARP_NAMES[pc], octave_marks(3 + (root_pc + off) / 12)));
        }
    }
    Some(format!("<{}>", names.join(" ")))
}

fn chord_core_symbols(text: &str) -> Vec<String> {
    let mut out = vec![];
    for raw in symbol_top_items(text) {
        if raw == "_" { continue; }
        if raw.starts_with('[') && raw.ends_with(']') {
            for t in raw[1..raw.len() - 1].split_whitespace() { out.push(chord_item_tok(t)); }
            continue;
        }
        out.push(chord_item_tok(&raw));
    }
    out
}

fn chord_table_entries(
    chord_text: &HashMap<(String, usize), String>,
) -> BTreeMap<Vec<i128>, String> {
    let mut table: BTreeMap<Vec<i128>, String> = BTreeMap::new();
    let mut texts: Vec<&String> = chord_text.values().collect();
    texts.sort();
    for text in texts {
        for sym in chord_core_symbols(text) {
            let Some(pitches) = crate::chords::realize_symbol(&sym) else { continue; };
            if pitches.is_empty() { continue; }
            let Some((_l, _a, root_pc, suffix)) = chord_root_parse(&sym) else { continue; };
            if pitches[0].rem_euclid(12) != root_pc { continue; }
            let mut intervals: Vec<i128> =
                pitches.iter().map(|p| (p - pitches[0]).rem_euclid(12)).collect();
            intervals.sort();
            intervals.dedup();
            table.entry(intervals).or_insert(suffix);
        }
    }
    table
}


const RSN_CHORD_NAMER_SCHEME: &str = r#"
#(define (rsn-unique-sorted xs)
  (cond ((null? xs) '())
        ((null? (cdr xs)) xs)
        ((= (car xs) (cadr xs)) (rsn-unique-sorted (cdr xs)))
        (else (cons (car xs) (rsn-unique-sorted (cdr xs))))))
#(define (rsn-chord-names in-pitches bass inversion context)
  (if (null? in-pitches)
      (markup "")
      (let* ((sorted (sort in-pitches
                           (lambda (a b) (< (ly:pitch-semitones a) (ly:pitch-semitones b)))))
             (name-root (ly:context-property context 'chordRootNamer))
             (pick (let loop ((cands sorted) (seen '()))
                     (cond ((null? cands) #f)
                           ((memv (modulo (ly:pitch-semitones (car cands)) 12) seen)
                            (loop (cdr cands) seen))
                           (else
                            (let* ((root (car cands))
                                   (rsemi (ly:pitch-semitones root))
                                   (intervals (rsn-unique-sorted
                                                (sort (map (lambda (p)
                                                             (modulo (- (ly:pitch-semitones p) rsemi) 12))
                                                          in-pitches)
                                                      <)))
                                   (suffix (assoc-get intervals rsn-chord-table #f)))
                              (if suffix
                                  (cons root suffix)
                                  (loop (cdr cands)
                                        (cons (modulo rsemi 12) seen))))))))
             (lowest (car sorted)))
        (if pick
            (let* ((root (car pick))
                   (suffix (cdr pick))
                   (parts (list (name-root root #f))))
              (if (and suffix (not (string=? suffix "")))
                  (set! parts (append parts (list (make-super-markup (markup suffix))))))
              (if (and (> (length sorted) 1)
                       (not (= (modulo (ly:pitch-semitones lowest) 12)
                               (modulo (ly:pitch-semitones root) 12))))
                  (set! parts (append parts (list (ly:context-property context 'slashChordSeparator)
                                                  (name-root lowest #f)))))
              (make-line-markup parts))
            (make-line-markup (list (name-root lowest #f)))))))
"#;

fn exts_all_b(rest: &str, paren: &str) -> Vec<(String, String)> {
    chord_ext_tokens(rest, paren).into_iter().filter(|e| e.0 == "b").collect()
}
// --------------------------------------------------------------- bar shares

fn timed_seq(els: &[Element]) -> (Vec<(Item, F, Option<F>)>, Vec<SeqEntry>) {
    let mut timed: Vec<(Item, F, Option<F>)> = vec![];
    let mut seq: Vec<SeqEntry> = vec![];
    for e in els {
        if let Element::Item(it) = e {
            if it.kind == "hold" {
                if !timed.is_empty() && timed.last().unwrap().2.is_none() {
                    timed.last_mut().unwrap().1 += F::one();
                    continue;
                }
                timed.push((Item::new("cont", it.col), F::one(), None));
            } else {
                timed.push((it.clone(), it.weight, it.dur));
            }
            seq.push(SeqEntry::Timed(timed.len() - 1));
        } else {
            seq.push(SeqEntry::Elem(e.clone()));
        }
    }
    (timed, seq)
}

#[derive(Clone)]
enum SeqEntry { Timed(usize), Elem(Element) }

fn shares(timed: &[(Item, F, Option<F>)], total: F, lenient: bool) -> Vec<F> {
    let mut abs_total = F::zero();
    let mut wsum = F::zero();
    for (_, w, d) in timed {
        match d { Some(x) => abs_total += *x, None => wsum += *w }
    }
    let mut rem = total - abs_total;
    if lenient && rem < F::zero() { rem = F::zero(); }
    timed.iter().map(|(_, w, d)| match d {
        Some(x) => *x,
        None => if wsum > F::zero() { rem * *w / wsum } else { F::zero() },
    }).collect()
}

// ------------------------------------------------------------------ emitter

#[derive(Clone, Default)]
struct Pend {
    suffix: Vec<String>,
    phrase_open: i128,
    phrase_close: i128,
    trem: Option<i128>,
}

pub struct Emitter {
    path: String,
    kit: HashMap<String, i128>,
    warnings: Vec<String>,
    global_key_alts: Vec<i128>,
    global_key_spec: Option<Vec<String>>,
    global_time: TimeSig,
    inline_key: HashMap<String, Vec<i128>>,
    inline_time: HashMap<String, TimeSig>,
    bar_acc: HashMap<String, HashMap<(usize, i128), i128>>,
    tied_alt: HashMap<(String, usize, i128), i128>,
    pending: HashMap<String, Pend>,
    last_pitches: HashMap<String, Vec<String>>,
    voice_bars: HashMap<(String, i128), Vec<Vec<String>>>,
    last_ref: HashMap<String, (String, i128, usize)>,
    deferred_warned: HashSet<String>,
    last_key_token: HashMap<String, String>,
    last_time_token: HashMap<String, TimeSig>,
    last_tempo_qpm: Option<f64>,
    mark_auto_count: i128,
    first_sid: Option<String>,
}

fn py_repr(s: &str) -> String {
    // Python %r for the simple identifiers/words used here.
    if s.contains('\'') && !s.contains('"') {
        format!("\"{}\"", s.replace('\\', "\\\\"))
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

impl Emitter {
    fn new(path: &str, kit: HashMap<String, i128>, warnings: Vec<String>, first_sid: Option<String>) -> Emitter {
        Emitter {
            path: path.to_string(), kit, warnings,
            global_key_alts: vec![0; 7], global_key_spec: None,
            global_time: TimeSig::Sig(4, 4),
            inline_key: HashMap::new(), inline_time: HashMap::new(),
            bar_acc: HashMap::new(), tied_alt: HashMap::new(),
            pending: HashMap::new(), last_pitches: HashMap::new(),
            voice_bars: HashMap::new(), last_ref: HashMap::new(),
            deferred_warned: HashSet::new(), last_key_token: HashMap::new(),
            last_time_token: HashMap::new(), last_tempo_qpm: None,
            mark_auto_count: 0, first_sid,
        }
    }

    fn warn_deferred(&mut self, st: &Staff) {
        if self.deferred_warned.contains(&st.id) { return; }
        self.deferred_warned.insert(st.id.clone());
        if let Some(of) = &st.of {
            self.warnings.push(format!(
                "{}: tab/drums notation deferred: staff {} ({}) is an alternate notation of {} and is omitted",
                self.path, py_repr(&st.id), st.kind, py_repr(of)));
        } else {
            self.warnings.push(format!(
                "{}: tab/drums notation deferred: staff {} ({}) rendered as a pitched staff",
                self.path, py_repr(&st.id), st.kind));
        }
    }

    fn effective_key_alts(&self, st: &Staff) -> Vec<i128> {
        if let Some(k) = self.inline_key.get(&st.id) { return k.clone(); }
        if let Some(k) = &st.key { return k.clone(); }
        self.global_key_alts.clone()
    }

    fn effective_time(&self, st: &Staff) -> TimeSig {
        if let Some(t) = self.inline_time.get(&st.id) { return t.clone(); }
        if let Some(t) = &st.time { return t.clone(); }
        self.global_time.clone()
    }

    fn mark_token(&mut self, vals: &[String]) -> String {
        let mut name = vals.get(0).cloned().unwrap_or_default();
        if name == "auto" {
            self.mark_auto_count += 1;
            let mut n = self.mark_auto_count;
            name = String::new();
            while n > 0 {
                n -= 1;
                let r = (n % 26) as u8;
                name = format!("{}{}", (b'A' + r) as char, name);
                n /= 26;
            }
        }
        format!("\\mark \\markup {{ \\bold \"{}\" }}", escape_ly(&name))
    }

    fn main_vk(sid: &str) -> String { format!("{}#v1", sid) }

    fn pending_for(&mut self, vk: &str) -> &mut Pend {
        self.pending.entry(vk.to_string()).or_default()
    }

    fn apply_global_directive(&mut self, kw: &str, vals: &[String], src: &Src) -> Vec<String> {
        let mut first: Vec<String> = vec![];
        match kw {
            "key" => {
                match key_alts(vals, src) {
                    Ok(a) => self.global_key_alts = a,
                    Err(_) => self.global_key_alts = vec![0; 7],
                }
                self.global_key_spec = Some(vals.to_vec());
                self.inline_key.clear();
            }
            "time" => {
                if !vals.is_empty() {
                    if let Ok(t) = parse_time(&vals[0], src) { self.global_time = t; }
                }
                self.inline_time.clear();
            }
            "tempo" => {
                first.push(tempo_token_from_spec(vals));
                if let Ok(q) = parse_tempo(vals, src) { self.last_tempo_qpm = Some(q); }
            }
            "feel" => {
                let first_sid = self.first_sid.clone().unwrap_or_else(|| "None".to_string());
                let vk = Self::main_vk(&first_sid);
                let script = markup_text(&vals.join(" "));
                self.pending_for(&vk).suffix.push(script);
            }
            "mark" => {
                let t = self.mark_token(vals);
                first.push(t);
            }
            _ => {}
        }
        first
    }

    fn sounding_alt(&mut self, pt: &PitchTok, st: &Staff, vk: &str) -> i128 {
        if let Some(acc) = &pt.acc {
            let alt = acc_value(acc);
            self.bar_acc.entry(st.id.clone()).or_default().insert((pt.letter, pt.octave), alt);
            return alt;
        }
        if let Some(tied) = self.tied_alt.get(&(vk.to_string(), pt.letter, pt.octave)) {
            return *tied;
        }
        if let Some(bar) = self.bar_acc.get(&st.id) {
            if let Some(a) = bar.get(&(pt.letter, pt.octave)) { return *a; }
        }
        self.effective_key_alts(st)[pt.letter]
    }

    fn pitch_name(&mut self, pt: &PitchTok, st: &Staff, vk: &str, tie: bool, in_grace: bool) -> String {
        if pt.kind == PitchKind::Tab {
            let tun: Vec<i128> = match &st.tuning {
                Some(t) if !t.is_empty() => t.clone(),
                _ => tunings("guitar").unwrap().split(',')
                    .map(|x| note_to_midi(x, &Src::at(&self.path.clone(), 1)).unwrap_or(60)).collect(),
            };
            let idx = tun.len() as i128 - pt.string;
            let midi = if idx >= 0 && idx < tun.len() as i128 {
                tun[idx as usize] + st.capo + pt.fret.unwrap_or(0)
            } else { 60 };
            return midi_to_lily(midi);
        }
        if pt.kind == PitchKind::Drum {
            return midi_to_lily(*self.kit.get(&pt.name).unwrap_or(&60));
        }
        let alt = self.sounding_alt(pt, st, vk);
        if !in_grace {
            let key = (vk.to_string(), pt.letter, pt.octave);
            if tie { self.tied_alt.insert(key, alt); }
            else { self.tied_alt.remove(&key); }
        }
        eng_name(pt.letter, alt, pt.octave)
    }

    fn suffix_for(&self, cmd: &Cmd, attached: bool) -> Vec<String> {
        let n = cmd.name.as_str();
        if DYN_NAMES.contains(&n) { return vec![format!("\\{}", n)]; }
        if let Some((_, v)) = SUDDEN_MAP.iter().find(|(k, _)| *k == n) {
            return vec![format!("\\{}", v)];
        }
        if n == "<" || n == "cresc" { return vec!["\\<".to_string()]; }
        if n == ">" || n == "dim" || n == "decresc" { return vec!["\\>".to_string()]; }
        if n == "!" { return vec!["\\!".to_string()]; }
        if n == "ped" { return vec!["\\sustainOn".to_string()]; }
        if n == "pedup" { return vec!["\\sustainOff".to_string()]; }
        if n == "pedchange" { return vec!["\\sustainOff".to_string(), "\\sustainOn".to_string()]; }
        if fermata_factor(n).is_some() { return vec!["-\\fermata".to_string()]; }
        if !attached { return vec![]; }
        // trill[#bn]?
        let is_trill = {
            if let Some(r) = n.strip_prefix("trill") {
                r.is_empty() || (r.len() == 1 && ["#", "b", "n"].contains(&r))
            } else { false }
        };
        if is_trill { return vec!["-\\trill".to_string()]; }
        if n == "mordent" { return vec!["-\\mordent".to_string()]; }
        if n == "prall" { return vec!["-\\prall".to_string()]; }
        if n == "turn" { return vec!["-\\turn".to_string()]; }
        if n == "invturn" { return vec!["-\\markup { \\musicglyph \"scripts.turn.inverted\" }".to_string()]; }
        if n == "gliss" { return vec!["-\\glissando".to_string()]; }
        if ["arpeggio", "arpeggio.up", "arpeggio.down"].contains(&n) { return vec!["-\\arpeggio".to_string()]; }
        if n == "up" { return vec!["-\\upbow".to_string()]; }
        if n == "down" { return vec!["-\\downbow".to_string()]; }
        if n.len() == 1 && ('1'..='5').contains(&n.chars().next().unwrap()) {
            return vec![format!("-{}", n)];
        }
        if let Some((_, v)) = TEXT_MARK.iter().find(|(k, _)| *k == n) {
            return vec![markup_text(v)];
        }
        if n.starts_with("rasgueado") { return vec![markup_text("rasgueado")]; }
        if n.starts_with("trem2") { return vec![markup_text("trem2")]; }
        if n.starts_with("harm") { return vec![markup_text("harm")]; }
        vec![]
    }

    fn is_prefix_command(&self, n: &str) -> bool {
        OTTAVA_MAP.iter().any(|(k, _)| *k == n)
            || ["clef", "key", "time", "len", "tempo", "break", "pagebreak",
                "stemup", "stemdown", "stemauto", "nobeam", "staff"].contains(&n)
    }

    fn prefix_token_for(&mut self, cmd: &Cmd, sid: &str, vk: &str, st: &Staff, tokens_out: &mut Vec<String>) -> bool {
        let n = cmd.name.as_str();
        if let Some((_, v)) = OTTAVA_MAP.iter().find(|(k, _)| *k == n) {
            tokens_out.push(format!("\\ottava #{}", v));
            return true;
        }
        if n == "clef" && !cmd.args.is_empty() {
            tokens_out.push(clef_token(&cmd.args[0], false));
            return true;
        }
        if n == "key" && !cmd.args.is_empty() {
            if let Some(tok) = key_token_from_spec(&cmd.args) {
                tokens_out.push(tok.clone());
                self.last_key_token.insert(sid.to_string(), tok);
            }
            let src = Src::at(&self.path.clone(), 1);
            if let Ok(a) = key_alts(&cmd.args, &src) {
                self.inline_key.insert(sid.to_string(), a);
            }
            return true;
        }
        if n == "time" && !cmd.args.is_empty() {
            let src = Src::at(&self.path.clone(), 1);
            if let Ok(sig) = parse_time(&cmd.args[0], &src) {
                self.inline_time.insert(sid.to_string(), sig.clone());
                if let TimeSig::Sig(nn, dd) = sig {
                    tokens_out.push(format!("\\time {}/{}", nn, dd));
                    self.last_time_token.insert(sid.to_string(), TimeSig::Sig(nn, dd));
                }
            }
            return true;
        }
        if n == "len" { return true; }
        if n == "tempo" {
            let is_first = self.first_sid.as_deref() == Some(sid) && vk == Self::main_vk(sid).as_str();
            if is_first {
                tokens_out.push(tempo_token_from_spec(&cmd.args));
                let src = Src::at(&self.path.clone(), 1);
                if let Ok(q) = parse_tempo(&cmd.args, &src) { self.last_tempo_qpm = Some(q); }
            }
            return true;
        }
        if n == "break" { tokens_out.push("\\break".to_string()); return true; }
        if n == "pagebreak" { tokens_out.push("\\pagebreak".to_string()); return true; }
        if n == "stemup" { tokens_out.push("\\stemUp".to_string()); return true; }
        if n == "stemdown" { tokens_out.push("\\stemDown".to_string()); return true; }
        if n == "stemauto" { tokens_out.push("\\stemNeutral".to_string()); return true; }
        if n == "nobeam" { tokens_out.push("\\noBeam".to_string()); return true; }
        if n == "staff" { return true; }
        let _ = st;
        false
    }

    fn apply_to_last_leaf(&mut self, tokens: &mut Vec<String>, vk: &str, suffix: &str) -> bool {
        fn search(lst: &mut [String], suffix: &str) -> bool {
            for i in (0..lst.len()).rev() {
                let tt = &lst[i];
                if ["{", "}", "<<", ">>", "\\\\", "|", "\\tiny"].contains(&tt.as_str()) || tt.starts_with('\\') {
                    continue;
                }
                lst[i] = format!("{}{}", tt, suffix);
                return true;
            }
            false
        }
        if search(tokens, suffix) { return true; }
        if let Some((sid, vn, idx)) = self.last_ref.get(vk).cloned() {
            if let Some(bars) = self.voice_bars.get_mut(&(sid, vn)) {
                if idx < bars.len() {
                    return search(&mut bars[idx], suffix);
                }
            }
        }
        false
    }

    fn apply_phrase_close(&mut self, tokens: &mut Vec<String>, vk: &str) -> bool {
        fn skippable(t: &str) -> bool {
            if ["{", "}", "<<", ">>", "\\\\", "|", "\\tiny"].contains(&t) { return true; }
            // Python: t.startswith("\\") and " " not in t and not t[1:2].isalpha()
            if t.starts_with('\\') && !t.contains(' ') {
                let second_alpha = t.chars().nth(1).map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
                if !second_alpha { return true; }
            }
            if t.starts_with('\\') || t == "|" { return true; }
            false
        }
        fn search(lst: &mut [String]) -> bool {
            for i in (0..lst.len()).rev() {
                if skippable(&lst[i]) { continue; }
                lst[i] = format!("{}\\)", lst[i]);
                return true;
            }
            false
        }
        if search(tokens) { return true; }
        if let Some((sid, vn, idx)) = self.last_ref.get(vk).cloned() {
            if let Some(bars) = self.voice_bars.get_mut(&(sid, vn)) {
                if idx < bars.len() {
                    return search(&mut bars[idx]);
                }
            }
        }
        false
    }

    fn handle_event(&mut self, cmd: &Cmd, vk: &str, sid: &str, st: &Staff, tokens: &mut Vec<String>) {
        let n = cmd.name.as_str();
        if n == "(" {
            self.pending_for(vk).phrase_open += 1;
            return;
        }
        if n == ")" {
            if !self.apply_phrase_close(tokens, vk) {
                self.pending_for(vk).phrase_close += 1;
            }
            return;
        }
        if self.is_prefix_command(n) {
            self.prefix_token_for(cmd, sid, vk, st, tokens);
            return;
        }
        if n == "!" {
            if !self.apply_to_last_leaf(tokens, vk, "\\!") {
                self.pending_for(vk).suffix.push("\\!".to_string());
            }
            return;
        }
        if n == "segno" {
            self.pending_for(vk).suffix.push("^\\markup \\segno".to_string());
            return;
        }
        if n == "coda" {
            self.pending_for(vk).suffix.push("^\\markup \\coda".to_string());
            return;
        }
        if n == "fine" {
            self.pending_for(vk).suffix.push(markup_text("Fine"));
            return;
        }
        if n == "tocoda" {
            self.pending_for(vk).suffix.push(markup_text("To Coda"));
            return;
        }
        if n.starts_with("dc") || n.starts_with("ds") {
            let mut label = if n.starts_with("dc") { "D.C.".to_string() } else { "D.S.".to_string() };
            if n.contains("alfine") { label.push_str(" al Fine"); }
            else if n.contains("alcoda") { label.push_str(" al Coda"); }
            else if n.contains(".repeats") || n.ends_with(".repeats") { label.push_str(" (repeats)"); }
            self.pending_for(vk).suffix.push(markup_text(&label));
            return;
        }
        let is_curve = ["rit", "rall", "accel", "atempo"].contains(&n)
            || ["rit:", "rall:", "accel:"].iter().any(|p| n.starts_with(p) && n.len() > p.len());
        if is_curve {
            let base = n.split(':').next().unwrap_or(n);
            let label = match base {
                "rit" => "rit.", "rall" => "rall.", "accel" => "accel.", "atempo" => "a tempo",
                _ => n,
            };
            self.pending_for(vk).suffix.push(markup_text(label));
            return;
        }
        if n == "feel" && !cmd.args.is_empty() {
            self.pending_for(vk).suffix.push(markup_text(&cmd.args.join(" ")));
            return;
        }
        let scripts = self.suffix_for(cmd, false);
        for s in scripts { self.pending_for(vk).suffix.push(s); }
    }

    fn process_attach(&mut self, cmds: &[Cmd], sid: &str, vk: &str, st: &Staff, prefix_out: &mut Vec<String>) -> (Vec<String>, Option<i128>) {
        let mut suffixes: Vec<String> = vec![];
        let mut trem: Option<i128> = None;
        for cmd in cmds {
            let n = cmd.name.as_str();
            if self.is_prefix_command(n) {
                self.prefix_token_for(cmd, sid, vk, st, prefix_out);
                continue;
            }
            if let Some(rest) = n.strip_prefix("trem:") {
                if let Ok(denom) = rest.parse::<i128>() {
                    if TREM_DENOMS.contains(&denom) { trem = Some(denom); }
                }
                continue;
            }
            if PERF_ONLY.contains(&n)
                || ["release", "vib", "scoop", "fall"].contains(&n)
                || n.starts_with("bend") || n.starts_with("prebend")
                || vel_value(n).is_some() {
                continue;
            }
            suffixes.extend(self.suffix_for(cmd, true));
        }
        (suffixes, trem)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_leaf(&mut self, pitch_part: &str, pitches: &[String], share: F, vk: &str,
                 tie: bool, suffixes_in: &[String], trem_in: Option<i128>,
                 slur_open: i128, slur_close: i128, is_rest: bool, is_mrest: bool,
                 forced_dur: Option<&str>, in_grace: bool) -> Vec<String> {
        let pend = self.pending_for(vk).clone();
        let mut all_suffix: Vec<String> = {
            let mut v = pend.suffix.clone();
            v.extend(suffixes_in.iter().cloned());
            v
        };
        let phrase_open = pend.phrase_open;
        let phrase_close = pend.phrase_close;
        let trem = if trem_in.is_none() { pend.trem } else { trem_in };
        {
            let p = self.pending_for(vk);
            p.suffix.clear();
            p.phrase_open = 0;
            p.phrase_close = 0;
            p.trem = None;
        }
        if share <= F::zero() && forced_dur.is_none() { return vec![]; }
        let dur_strs: Vec<String> = match forced_dur {
            Some(d) => vec![d.to_string()],
            None => {
                if is_mrest { vec![single_dur(share)] }
                else { duration_strs(share) }
            }
        };
        if dur_strs.is_empty() { return vec![]; }
        let mut suffixes_take = all_suffix.clone();
        all_suffix.clear();
        let _ = &mut suffixes_take;
        let mut out: Vec<String> = vec![];
        for (i, ds) in dur_strs.iter().enumerate() {
            let mut tok = format!("{}{}", pitch_part, ds);
            if i == 0 {
                if let Some(t) = trem {
                    if !is_mrest { tok.push_str(&format!(":{}", t)); }
                }
                for s in &suffixes_take { tok.push_str(s); }
                if !is_rest && !is_mrest {
                    tok.push_str(&"(".repeat(slur_open.max(0) as usize));
                    tok.push_str(&"\\)".repeat(phrase_open.max(0) as usize));
                }
            }
            if !is_rest {
                if i + 1 < dur_strs.len() || tie { tok.push('~'); }
            }
            if i + 1 == dur_strs.len() && !is_rest && !is_mrest {
                tok.push_str(&")".repeat(slur_close.max(0) as usize));
                tok.push_str(&"\\)".repeat(phrase_close.max(0) as usize));
            }
            out.push(tok);
        }
        if !pitches.is_empty() && !is_rest && !in_grace {
            self.last_pitches.insert(vk.to_string(), pitches.to_vec());
        }
        out
    }

    fn emit_seq(&mut self, els: &[Element], total: F, vk: &str, sid: &str, st: &Staff,
                lenient: bool, tie_last: bool, in_grace: bool) -> Vec<String> {
        let (timed, seq) = timed_seq(els);
        let sh = shares(&timed, total, lenient);
        let mut tokens: Vec<String> = vec![];
        let mut pending_graces: Vec<Element> = vec![];
        let last = if timed.is_empty() { 0 } else { timed.len() - 1 };
        for entry in &seq {
            match entry {
                SeqEntry::Elem(e) => {
                    match e {
                        Element::Grace { .. } => pending_graces.push(e.clone()),
                        Element::Cmd(c) => {
                            let c = c.clone();
                            self.handle_event(&c, vk, sid, st, &mut tokens);
                        }
                        Element::Item(_) => {}
                    }
                }
                SeqEntry::Timed(x) => {
                    let it = timed[*x].0.clone();
                    let share = sh[*x];
                    if !pending_graces.is_empty() && ["note", "chord", "group", "voices", "cue"].contains(&it.kind.as_str()) {
                        let g = std::mem::take(&mut pending_graces);
                        tokens.extend(self.emit_graces(&g, share, vk, sid, st));
                    }
                    let force_tie = tie_last && *x == last;
                    tokens.extend(self.emit_item(&it, share, vk, sid, st, force_tie, in_grace, None));
                }
            }
        }
        tokens
    }

    fn emit_graces(&mut self, graces: &[Element], main_share: F, vk: &str, sid: &str, st: &Staff) -> Vec<String> {
        let fracs: Vec<F> = graces.iter().map(|g| match g {
            Element::Grace { kind, .. } => grace_steal(kind),
            _ => F::new(1, 4),
        }).collect();
        let total_frac: F = fracs.iter().copied().sum();
        let cap = F::new(3, 4);
        let scale = if total_frac > cap { cap / total_frac } else { F::one() };
        let mut out: Vec<String> = vec![];
        for (g, fr) in graces.iter().zip(fracs.iter()) {
            let (wkind, elements) = match g {
                Element::Grace { kind, elements, .. } => (kind.clone(), elements.clone()),
                _ => continue,
            };
            let gshare = main_share * *fr * scale;
            if gshare <= F::zero() { continue; }
            out.push(match wkind.as_str() {
                "grace" => "\\grace".to_string(),
                "acc" => "\\acciaccatura".to_string(),
                "app" => "\\appoggiatura".to_string(),
                _ => "\\grace".to_string(),
            });
            out.push("{".to_string());
            out.extend(self.emit_seq(&elements, gshare, vk, sid, st, true, false, true));
            out.push("}".to_string());
        }
        out
    }

    fn group_attach_events(&mut self, item: &Item, sid: &str, vk: &str, st: &Staff, prefix_out: &mut Vec<String>) {
        let cmds = item.attach.clone();
        for cmd in &cmds {
            self.handle_event(cmd, vk, sid, st, prefix_out);
        }
    }

    fn emit_item(&mut self, it: &Item, share: F, vk: &str, sid: &str, st: &Staff,
                 force_tie: bool, in_grace: bool, forced_dur: Option<&str>) -> Vec<String> {
        if ["note", "chord", "rest", "mrest"].contains(&it.kind.as_str()) {
            let mut prefix: Vec<String> = vec![];
            let (suffixes, trem) = self.process_attach(&it.attach.clone(), sid, vk, st, &mut prefix);
            let arts: Vec<String> = it.arts.iter()
                .filter_map(|a| ART_SCRIPT.iter().find(|(k, _)| *k == a.as_str()).map(|(_, v)| v.to_string()))
                .collect();
            let mut tie = it.tie || force_tie;
            if it.kind == "rest" {
                let mut all = suffixes.clone(); all.extend(arts.iter().cloned());
                let leaf = self.emit_leaf("r", &[], share, vk, false, &all, trem, 0, 0, true, false, forced_dur, in_grace);
                prefix.extend(leaf);
                return prefix;
            }
            if it.kind == "mrest" {
                let mut all = suffixes.clone(); all.extend(arts.iter().cloned());
                let leaf = self.emit_leaf("R", &[], share, vk, false, &all, trem, 0, 0, true, true, forced_dur, in_grace);
                prefix.extend(leaf);
                return prefix;
            }
            let pitches: Vec<String>;
            let mut member_suffix: Vec<String> = vec![];
            if it.kind == "note" {
                let pt = it.pitch.clone().unwrap();
                pitches = vec![self.pitch_name(&pt, st, vk, tie, in_grace)];
            } else {
                let mut by_pitch: Vec<(String, bool)> = vec![];
                for (pt, mtie, mattach, _marts) in &it.members {
                    let name = self.pitch_name(pt, st, vk, *mtie || tie, in_grace);
                    let mval = *mtie || tie;
                    let mut mprefix: Vec<String> = vec![];
                    let (msuffix, _mt) = self.process_attach(&mattach.clone(), sid, vk, st, &mut mprefix);
                    member_suffix.extend(msuffix);
                    match by_pitch.iter_mut().find(|(n, _)| *n == name) {
                        Some(e) => e.1 = e.1 || mval,
                        None => by_pitch.push((name, mval)),
                    }
                }
                tie = by_pitch.iter().any(|(_, v)| *v);
                pitches = by_pitch.into_iter().map(|(n, _)| n).collect();
                if pitches.is_empty() {
                    let leaf = self.emit_leaf("r", &[], share, vk, false, &[], None, 0, 0, true, false, forced_dur, in_grace);
                    prefix.extend(leaf);
                    return prefix;
                }
            }
            let pitch_part = if pitches.len() == 1 { pitches[0].clone() } else { format!("<{}>", pitches.join(" ")) };
            let mut all = suffixes.clone();
            all.extend(member_suffix.iter().cloned());
            all.extend(arts.iter().cloned());
            let leaf = self.emit_leaf(&pitch_part, &pitches, share, vk, tie, &all, trem,
                                      it.slur_open, it.slur_close, false, false, forced_dur, in_grace);
            prefix.extend(leaf);
            return prefix;
        }

        let mut prefix: Vec<String> = vec![];
        self.group_attach_events(it, sid, vk, st, &mut prefix);
        match it.kind.as_str() {
            "group" => {
                if let Some(tup) = self.try_tuplet(it, share, vk, sid, st) {
                    prefix.extend(tup);
                    return prefix;
                }
                let body = self.emit_seq(&it.children.clone(), share, vk, sid, st, false, it.tie || force_tie, in_grace);
                prefix.extend(body);
                prefix
            }
            "voices" => {
                let mut out = prefix.clone();
                out.push("<<".to_string());
                for (idx, layer) in it.layers.iter().enumerate() {
                    if idx > 0 { out.push("\\\\".to_string()); }
                    let lvk = if idx == 0 { vk.to_string() } else { format!("{}/L{}", vk, idx + 1) };
                    out.push("{".to_string());
                    out.push(match idx {
                        0 => "\\voiceOne".to_string(),
                        1 => "\\voiceTwo".to_string(),
                        2 => "\\voiceThree".to_string(),
                        _ => "\\voiceFour".to_string(),
                    });
                    if !layer.is_empty() {
                        let tie_last = (it.tie || force_tie) && idx == 0;
                        let layer_clone = layer.clone();
                        out.extend(self.emit_seq(&layer_clone, share, &lvk, sid, st, false, tie_last, in_grace));
                    } else {
                        out.extend(self.emit_leaf("r", &[], share, &lvk, false, &[], None, 0, 0, true, false, None, in_grace));
                    }
                    out.push("}".to_string());
                }
                out.push(">>".to_string());
                out
            }
            "cue" => {
                let mut out = prefix.clone();
                out.push("{".to_string());
                out.push("\\tiny".to_string());
                let children = it.children.clone();
                let cue_vk = format!("{}/cue", vk);
                out.extend(self.emit_seq(&children, share, &cue_vk, sid, st, true, false, in_grace));
                out.push("}".to_string());
                out
            }
            "cont" => {
                let pitches = self.last_pitches.get(vk).cloned().unwrap_or_default();
                let tie = it.tie || force_tie;
                if pitches.is_empty() {
                    let leaf = self.emit_leaf("r", &[], share, vk, false, &[], None, 0, 0, true, false, forced_dur, in_grace);
                    prefix.extend(leaf);
                    return prefix;
                }
                let pitch_part = if pitches.len() == 1 { pitches[0].clone() } else { format!("<{}>", pitches.join(" ")) };
                let leaf = self.emit_leaf(&pitch_part, &pitches, share, vk, tie, &[], None, 0, 0, false, false, forced_dur, in_grace);
                prefix.extend(leaf);
                prefix
            }
            _ => {
                let leaf = self.emit_leaf("r", &[], share, vk, false, &[], None, 0, 0, true, false, forced_dur, in_grace);
                prefix.extend(leaf);
                prefix
            }
        }
    }

    fn try_tuplet(&mut self, it: &Item, share: F, vk: &str, sid: &str, st: &Staff) -> Option<Vec<String>> {
        if share <= F::zero() { return None; }
        if it.children.iter().any(|e| matches!(e, Element::Cmd(_) | Element::Grace { .. })) { return None; }
        let (timed, _seq) = timed_seq(&it.children);
        if timed.len() < 2 { return None; }
        if timed.iter().any(|(t, _, _)| !["note", "chord", "rest"].contains(&t.kind.as_str())) { return None; }
        let sh = shares(&timed, share, false);
        let unit = sh[0];
        if unit <= F::zero() || sh.iter().any(|s| *s != unit) { return None; }
        if writable_by_value(unit).is_some() { return None; }
        let k = timed.len() as i128;
        let writable = writable_values();
        let mut best: Option<((i128, i128, F, i128), String, i128)> = None;
        for (base_val, base_str) in &writable {
            let q_frac = unit * F::int(k) / *base_val;
            if q_frac.den == 1 && q_frac.num >= 1 && q_frac.num <= 2 * k {
                let q = q_frac.num;
                let dots = base_str.matches('.').count() as i128;
                let plain = if dots == 0 { 0 } else { 1 };
                let above = if *base_val >= unit { 0 } else { 1 };
                let score = (above, plain, (*base_val - unit).abs(), q);
                let better = match &best {
                    None => true,
                    Some((bs, _, _)) => score.0 < bs.0
                        || (score.0 == bs.0 && (score.1 < bs.1
                        || (score.1 == bs.1 && (score.2 < bs.2 || (score.2 == bs.2 && score.3 < bs.3))))),
                };
                if better { best = Some((score, base_str.clone(), q)); }
            }
        }
        let (_, base_str, q) = best?;
        let mut out: Vec<String> = vec![format!("\\tuplet {}/{}", k, q), "{".to_string()];
        for (item, _, _) in &timed {
            out.extend(self.emit_item(item, unit, vk, sid, st, false, false, Some(&base_str)));
        }
        out.push("}".to_string());
        Some(out)
    }
}
// ------------------------------------------------------------- form (repeats)

enum PlanNode {
    Plain(Vec<usize>),
    Repeat { cnt: i128, main: Vec<usize>, alts: Vec<Vec<usize>> },
}

fn build_plan(bars: &[GBar]) -> Vec<PlanNode> {
    let n = bars.len();
    let mut plan: Vec<PlanNode> = vec![];
    let mut pos = 0usize;
    while pos < n {
        let ends: Vec<usize> = (pos..n).filter(|j| bars[*j].end_repeat > 0).collect();
        if ends.is_empty() {
            if pos < n { plan.push(PlanNode::Plain((pos..n).collect())); }
            break;
        }
        let j = ends[0];
        if bars[j].vgroup >= 0 {
            let gid = bars[j].vgroup;
            let gstart = (pos..n).find(|i| bars[*i].vgroup == gid).unwrap();
            let mut gend = gstart;
            while gend + 1 < n && bars[gend + 1].vgroup == gid { gend += 1; }
            let mut segstart = pos;
            if !bars[segstart].start_repeat {
                for k in pos..gstart {
                    if ["||", "|]"].contains(&bars[k].right_kind.as_str()) { segstart = k + 1; }
                }
            }
            if pos < segstart {
                plan.push(PlanNode::Plain((pos..segstart).collect()));
            }
            let main: Vec<usize> = (segstart..gstart).collect();
            let mut groups: Vec<Vec<usize>> = vec![];
            let mut cur: Vec<usize> = vec![];
            for idx in gstart..=gend {
                if bars[idx].left_volta.is_some() && !cur.is_empty() {
                    groups.push(std::mem::take(&mut cur));
                    cur = vec![idx];
                } else {
                    cur.push(idx);
                }
            }
            if !cur.is_empty() { groups.push(cur); }
            let mut vmax: i128 = 0;
            for idx in gstart..=gend {
                if let Some(v) = &bars[idx].volta {
                    for x in v { if *x > vmax { vmax = *x; } }
                }
            }
            let cnt = bars[j].end_repeat.max(vmax).max(1);
            let mut passmap: HashMap<i128, Vec<usize>> = HashMap::new();
            for grp in &groups {
                let vset: Vec<i128> = bars[grp[0]].volta.clone()
                    .or_else(|| bars[grp[0]].left_volta.clone())
                    .unwrap_or_default();
                let mut sorted = vset.clone();
                sorted.sort();
                for p in sorted {
                    passmap.entry(p).or_insert_with(|| grp.clone());
                }
            }
            let mut alts: Vec<Vec<usize>> = vec![];
            for p in 1..=cnt {
                if let Some(g) = passmap.get(&p) {
                    alts.push(g.clone());
                } else if !groups.is_empty() {
                    alts.push(groups.last().unwrap().clone());
                }
            }
            if !main.is_empty() {
                plan.push(PlanNode::Repeat { cnt, main, alts });
            } else {
                plan.push(PlanNode::Plain((segstart..=gend).collect()));
            }
            pos = gend + 1;
        } else {
            let cnt = bars[j].end_repeat;
            let mut segstart = pos;
            if !bars[segstart].start_repeat {
                for k in pos..j {
                    if ["||", "|]"].contains(&bars[k].right_kind.as_str()) { segstart = k + 1; }
                }
            }
            if pos < segstart {
                plan.push(PlanNode::Plain((pos..segstart).collect()));
            }
            plan.push(PlanNode::Repeat { cnt, main: (segstart..=j).collect(), alts: vec![] });
            pos = j + 1;
        }
    }
    plan
}

fn render_plan<FN: Fn(usize) -> Vec<String>>(plan: &[PlanNode], bar_fn: &FN, n_bars: usize) -> Vec<String> {
    fn add_bar<FN: Fn(usize) -> Vec<String>>(out: &mut Vec<String>, bar_fn: &FN, n_bars: usize, idx: usize) {
        out.extend(bar_fn(idx));
        if idx != n_bars - 1 { out.push("|".to_string()); }
    }
    let mut out: Vec<String> = vec![];
    for node in plan {
        match node {
            PlanNode::Plain(idxs) => {
                for idx in idxs { add_bar(&mut out, bar_fn, n_bars, *idx); }
            }
            PlanNode::Repeat { cnt, main, alts } => {
                out.push(format!("\\repeat volta {} {{", cnt));
                for idx in main { add_bar(&mut out, bar_fn, n_bars, *idx); }
                out.push("}".to_string());
                if !alts.is_empty() {
                    out.push("\\alternative {".to_string());
                    for alt in alts {
                        out.push("{".to_string());
                        for idx in alt { add_bar(&mut out, bar_fn, n_bars, *idx); }
                        out.push("}".to_string());
                    }
                    out.push("}".to_string());
                }
            }
        }
    }
    out
}

// ------------------------------------------------------------ chord symbols

struct SymRhythm { start: usize, weight: Option<F>, dur: Option<F>, reps: i128 }

fn parse_sym_rhythm(tok: &str) -> SymRhythm {
    // (?:@(\d+(?:[./]\d+)?)|:(\d+)(\.*))?(?:([!*])(\d+))?$  searched.
    let chars: Vec<char> = tok.chars().collect();
    let byte_at = |ci: usize| tok.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(tok.len());
    let try_parse = |start: usize| -> Option<(Option<F>, Option<F>, i128)> {
        let mut i = start;
        let mut weight: Option<F> = None;
        let mut dur: Option<F> = None;
        let mut reps: i128 = 1;
        if i < chars.len() && chars[i] == '@' {
            i += 1;
            let st = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            if i == st { return None; }
            if i < chars.len() && (chars[i] == '.' || chars[i] == '/') {
                i += 1;
                let st2 = i;
                while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
                if i == st2 { return None; }
            }
            let wstr: String = chars[st..i].iter().collect();
            weight = Some(F::parse(&wstr).unwrap_or(F::one()));
        } else if i < chars.len() && chars[i] == ':' {
            i += 1;
            let st = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            if i == st { return None; }
            let den: i128 = chars[st..i].iter().collect::<String>().parse().ok()?;
            if den == 0 { return None; }
            let mut dots = 0i128;
            while i < chars.len() && chars[i] == '.' { dots += 1; i += 1; }
            if dots > 20 { return None; }
            dur = Some(F::new(1, den) * (F::new(2, 1) - F::new(1, 2i128.pow(dots as u32))));
        }
        if i < chars.len() && (chars[i] == '!' || chars[i] == '*') {
            let op = chars[i];
            i += 1;
            let st = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            if i == st { return None; }
            if op == '!' {
                reps = chars[st..i].iter().collect::<String>().parse().ok()?;
            }
        }
        if i != chars.len() { return None; }
        Some((weight, dur, reps))
    };
    for start in 0..chars.len() {
        if chars[start] == '@' || chars[start] == ':' {
            if let Some((weight, dur, reps)) = try_parse(start) {
                return SymRhythm { start: byte_at(start), weight, dur, reps };
            }
        }
    }
    // trailing !N / *N with no @/: prefix
    {
        let mut i = chars.len();
        while i > 0 && chars[i - 1].is_ascii_digit() { i -= 1; }
        if i > 0 && i < chars.len() && (chars[i - 1] == '!' || chars[i - 1] == '*') {
            if let Some((weight, dur, reps)) = try_parse(i - 1) {
                return SymRhythm { start: byte_at(i - 1), weight, dur, reps };
            }
        }
    }
    SymRhythm { start: tok.len(), weight: None, dur: None, reps: 1 }
}

fn chord_item_tok(tok: &str) -> String {
    let r = parse_sym_rhythm(tok);
    tok[..r.start].to_string()
}

fn chord_bar_tokens(text: Option<&str>, bar_len: F) -> Vec<String> {
    let text = match text {
        Some(t) if !t.trim().is_empty() => t,
        _ => return vec![format!("r{}", single_dur(bar_len))],
    };
    // raw items: (tok: Option<String>, weight, dur)  None tok with kind hold marker
    #[derive(Clone)]
    enum CI { Sym(String), Hold }
    let mut raw_items: Vec<(CI, F, Option<F>)> = vec![];
    for raw in symbol_top_items(text) {
        if raw == "_" {
            raw_items.push((CI::Hold, F::one(), None));
            continue;
        }
        if raw.starts_with('[') && raw.ends_with(']') {
            for t in raw[1..raw.len() - 1].split_whitespace() {
                raw_items.push((CI::Sym(chord_item_tok(t)), F::one(), None));
            }
            continue;
        }
        let r = parse_sym_rhythm(&raw);
        let tok = raw[..r.start].to_string();
        let weight = r.weight.unwrap_or(F::one());
        let dur = r.dur;
        for _ in 0..r.reps.max(0) {
            raw_items.push((CI::Sym(tok.clone()), weight, dur));
        }
    }
    // timed
    #[derive(Clone)]
    enum CT { Sym(String), Hold }
    let mut timed: Vec<(CT, F, Option<F>)> = vec![];
    for (kind, w, d) in &raw_items {
        match kind {
            CI::Hold => {
                if !timed.is_empty() && timed.last().unwrap().2.is_none() {
                    timed.last_mut().unwrap().1 += F::one();
                } else {
                    timed.push((CT::Hold, F::one(), None));
                }
            }
            CI::Sym(t) => timed.push((CT::Sym(t.clone()), *w, *d)),
        }
    }
    let fake_timed: Vec<(Item, F, Option<F>)> = timed.iter().map(|(_, w, d)| (Item::new("x", 0), *w, *d)).collect();
    let sh = shares(&fake_timed, bar_len, false);
    let plains = plain_values();
    let mut out: Vec<String> = vec![];
    let mut prev: Option<String> = None;
    for ((kind, _, _), share) in timed.iter().zip(sh.iter()) {
        if *share <= F::zero() { continue; }
        let tok: Option<String> = match kind {
            CT::Sym(t) => Some(t.clone()),
            CT::Hold => prev.clone(),
        };
        let tok = match tok {
            None => {
                for ds in duration_strs(*share) { out.push(format!("r{}", ds)); }
                continue;
            }
            Some(t) => t,
        };
        prev = Some(tok.clone());
        let base = match chord_base_for_token(&tok) {
            None => {
                for ds in duration_strs(*share) { out.push(format!("r{}", ds)); }
                continue;
            }
            Some(b) => b,
        };
        let (rootq, bass) = base;
        let (pieces, use_bass): (Vec<String>, Option<String>) = if is_dyadic(*share) {
            let mut pieces: Vec<String> = vec![];
            let mut rem = *share;
            while rem > F::zero() {
                match plains.iter().find(|(v, _)| *v <= rem) {
                    Some((v, s)) => { pieces.push(s.clone()); rem = rem - *v; }
                    None => {
                        pieces = vec![scaling_dur(*share)];
                        break;
                    }
                }
            }
            (pieces, bass.clone())
        } else {
            (vec![scaling_dur(*share)], None)
        };
        let explicit = explicit_chord_token(&tok, use_bass.as_deref());
        for (i, ds) in pieces.iter().enumerate() {
            let mut t2 = match &explicit {
                Some(e) => format!("{} {}", e, ds),
                None => {
                    let mut s = format!("{} {}", rootq, ds);
                    if let Some(b) = &use_bass { s.push_str(&format!("/{}", b)); }
                    s
                }
            };
            if i + 1 < pieces.len() { t2.push('~'); }
            out.push(t2);
        }
    }
    if out.is_empty() { vec![format!("r{}", single_dur(bar_len))] } else { out }
}

// ---------------------------------------------------------------- assembly

fn header_fields(conv: &Converter) -> HashMap<String, String> {
    let mut fields: HashMap<String, String> = HashMap::new();
    for k in ["title", "composer", "subtitle", "lyricist", "arranger", "copyright"] {
        if let Some(raw) = conv.fields.get(k) {
            if !raw.is_empty() {
                let v = yaml_string(raw);
                if !v.is_empty() { fields.insert(k.to_string(), v); }
            }
        }
    }
    if let Some(t) = &conv.title {
        fields.entry("title".to_string()).or_insert_with(|| t.clone());
    }
    let meta = ["title", "composer", "subtitle", "lyricist", "arranger", "copyright",
        "source", "notes", "license"];
    for (text, _src) in &conv.lines {
        let toks = dir_tokenize(text.trim());
        if toks.len() >= 2 && meta.contains(&toks[0].as_str()) && !fields.contains_key(&toks[0]) {
            fields.insert(toks[0].clone(), unquote(&toks[1]));
        }
    }
    fields
}

fn voice_name(sid: &str, vn: i128) -> String { format!("lyr-{}-v{}", sid, vn) }

fn py_g(x: f64) -> String {
    // Python "%g" % x  (6 significant digits)
    if x == 0.0 { return "0".to_string(); }
    if !x.is_finite() { return format!("{}", x); }
    let neg = x < 0.0;
    let ax = x.abs();
    let sci = format!("{:.5e}", ax); // d.ddddde<exp>
    let (mant, exp_s) = sci.split_once('e').unwrap();
    let exp: i32 = exp_s.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let mut out = String::new();
    if neg { out.push('-'); }
    if (-4..6).contains(&exp) {
        // fixed notation
        if exp >= 0 {
            let intlen = (exp + 1) as usize;
            if digits.len() <= intlen {
                out.push_str(&digits);
                out.push_str(&"0".repeat(intlen - digits.len()));
            } else {
                out.push_str(&digits[..intlen]);
                let frac = digits[intlen..].trim_end_matches('0');
                if !frac.is_empty() { out.push('.'); out.push_str(frac); }
            }
        } else {
            out.push_str("0.");
            out.push_str(&"0".repeat((-exp - 1) as usize));
            let frac = digits.trim_end_matches('0');
            out.push_str(frac);
        }
        out
    } else {
        let frac = digits[1..].trim_end_matches('0');
        out.push_str(&digits[..1]);
        if !frac.is_empty() { out.push('.'); out.push_str(frac); }
        out.push_str(&format!("e{}{:02}", if exp < 0 { "-" } else { "+" }, exp.abs()));
        out
    }
}

fn sig_pair(sig: &TimeSig) -> (i128, i128) {
    match sig { TimeSig::Sig(n, d) => (*n, *d), TimeSig::Free => (4, 4) }
}

fn assemble(conv: &Converter, emitter: &mut Emitter, paper_key: &str) -> Res<String> {
    for st in &conv.staves {
        if st.kind == "tab" || st.kind == "perc" {
            emitter.warn_deferred(st);
        }
    }
    let n = conv.bars.len();
    let plan = build_plan(&conv.bars);
    let included: Vec<Staff> = conv.staves.iter().filter(|s| s.of.is_none()).cloned().collect();
    let included_ids: HashSet<String> = included.iter().map(|s| s.id.clone()).collect();

    let mut voice_ids: HashMap<String, Vec<i128>> = HashMap::new();
    for st in &included {
        let mut vns: Vec<i128> = vec![];
        for b in &conv.bars {
            for ((sid, vn), _, _) in &b.lines {
                if *sid == st.id && !vns.contains(vn) { vns.push(*vn); }
            }
        }
        vns.sort();
        if vns.is_empty() { vns = vec![1]; }
        voice_ids.insert(st.id.clone(), vns);
    }

    // lyrics verses: (staff, voice) -> [verse][bar] -> tokens
    let mut verses: HashMap<(String, i128), Vec<Vec<Vec<String>>>> = HashMap::new();
    for (idx, gb) in conv.bars.iter().enumerate() {
        let mut counts: HashMap<(String, i128), usize> = HashMap::new();
        for ((sid, vn), text, _src) in &gb.lyrics {
            if !included_ids.contains(sid) { continue; }
            let target = (sid.clone(), *vn);
            let vi = counts.get(&target).copied().unwrap_or(0);
            counts.insert(target.clone(), vi + 1);
            let lst = verses.entry(target).or_default();
            while lst.len() <= vi {
                lst.push(vec![vec![]; n]);
            }
            lst[vi][idx].extend(lyric_tokens_for_bar(text));
        }
    }
    for lst in verses.values_mut() {
        for verse in lst.iter_mut() {
            while verse.len() < n { verse.push(vec![]); }
        }
    }

    // chord symbols per staff/bar
    let mut chord_text: HashMap<(String, usize), String> = HashMap::new();
    for (idx, gb) in conv.bars.iter().enumerate() {
        for (kind, sid, text, _src) in &gb.symbols {
            if kind == "ch" && included_ids.contains(sid) {
                chord_text.insert((sid.clone(), idx), text.clone());
            }
        }
    }

    let mut sigs: HashMap<(String, usize), TimeSig> = HashMap::new();

    for idx in 0..n {
        let mut first_prefix: Vec<String> = vec![];
        let mut tempo_emitted = false;
        let directives = conv.bars[idx].directives.clone();
        for (kw, vals, src) in &directives {
            let toks = emitter.apply_global_directive(kw, vals, src);
            if kw == "tempo" && !toks.is_empty() { tempo_emitted = true; }
            first_prefix.extend(toks);
        }
        let rec = conv.records.get(idx);
        if let Some(rec) = rec {
            if emitter.first_sid.is_some() && !tempo_emitted
                && emitter.last_tempo_qpm.is_some()
                && (rec.tempo - emitter.last_tempo_qpm.unwrap()).abs() > 1e-9 {
                first_prefix.push(format!("\\tempo 4 = {}", py_g(rec.tempo)));
                emitter.last_tempo_qpm = Some(rec.tempo);
            }
        }
        for st in &included {
            emitter.bar_acc.insert(st.id.clone(), HashMap::new());
            let sig = emitter.effective_time(st);
            sigs.insert((st.id.clone(), idx), sig.clone());
            let bar_len: F = {
                let mut bl: Option<F> = None;
                if let Some(rec) = rec {
                    for (sid2, l) in &rec.lengths {
                        if *sid2 == st.id { bl = *l; break; }
                    }
                }
                match bl {
                    Some(x) => x,
                    None => match &sig {
                        TimeSig::Sig(nn, dd) => F::new(*nn, *dd),
                        TimeSig::Free => F::one(),
                    },
                }
            };
            let mut staff_prefix: Vec<String> = vec![];
            if idx == 0 {
                staff_prefix.push(clef_token(&st.clef, st.kind == "tab" || st.kind == "perc"));
                let ktok = if let Some(k) = &st.key {
                    key_token_from_alts(k)
                } else if let Some(spec) = &emitter.global_key_spec.clone() {
                    key_token_from_spec(spec).unwrap_or_default()
                } else {
                    key_token_from_alts(&emitter.effective_key_alts(st))
                };
                if !ktok.is_empty() {
                    staff_prefix.push(ktok.clone());
                    emitter.last_key_token.insert(st.id.clone(), ktok);
                }
                if let TimeSig::Sig(nn, dd) = sig {
                    staff_prefix.push(format!("\\time {}/{}", nn, dd));
                    emitter.last_time_token.insert(st.id.clone(), TimeSig::Sig(nn, dd));
                }
                if let Some(pk) = conv.pickup {
                    staff_prefix.push(format!("\\partial {}", single_dur(pk)));
                }
            } else {
                let ktok = if emitter.inline_key.get(&st.id).is_some() {
                    key_token_from_alts(&emitter.inline_key[&st.id].clone())
                } else if let Some(k) = &st.key {
                    key_token_from_alts(k)
                } else if let Some(spec) = &emitter.global_key_spec.clone() {
                    key_token_from_spec(spec).unwrap_or_default()
                } else {
                    key_token_from_alts(&emitter.effective_key_alts(st))
                };
                if !ktok.is_empty() && emitter.last_key_token.get(&st.id) != Some(&ktok) {
                    staff_prefix.push(ktok.clone());
                    emitter.last_key_token.insert(st.id.clone(), ktok);
                }
                if let TimeSig::Sig(nn, dd) = sig {
                    let cur = TimeSig::Sig(nn, dd);
                    if emitter.last_time_token.get(&st.id) != Some(&cur) {
                        staff_prefix.push(format!("\\time {}/{}", nn, dd));
                        emitter.last_time_token.insert(st.id.clone(), cur);
                    }
                }
            }
            for vn in voice_ids[&st.id].clone() {
                let vk = format!("{}#v{}", st.id, vn);
                let mut tokens: Vec<String> = staff_prefix.clone();
                if emitter.first_sid.as_deref() == Some(st.id.as_str()) && vn == 1 {
                    tokens.extend(first_prefix.iter().cloned());
                }
                let line = conv.bars[idx].lines.iter()
                    .find(|((sid2, vn2), _, _)| *sid2 == st.id && *vn2 == vn)
                    .map(|(_, t, s)| (t.clone(), s.clone()));
                match line {
                    None => {
                        if voice_ids[&st.id].len() == 1 {
                            tokens.extend(emitter.emit_leaf("R", &[], bar_len, &vk, false, &[], None, 0, 0, true, true, None, false));
                        } else {
                            tokens.extend(emitter.emit_leaf("r", &[], bar_len, &vk, false, &[], None, 0, 0, true, false, None, false));
                        }
                    }
                    Some((text, src)) => {
                        let mut parser = BarParser::new(&text, &st.kind, conv.kit.clone(), src);
                        let els = parser.parse()?;
                        tokens.extend(emitter.emit_seq(&els, bar_len, &vk, &st.id.clone(), st, false, false, false));
                    }
                }
                if conv.bars[idx].right_kind == "||" {
                    tokens.push("\\bar \"||\"".to_string());
                }
                if idx == n - 1 && conv.bars[idx].right_kind == "|]" {
                    tokens.push("\\bar \"|.\"".to_string());
                }
                let barslot = emitter.voice_bars.entry((st.id.clone(), vn)).or_insert_with(|| vec![vec![]; n]);
                barslot[idx] = tokens;
                emitter.last_ref.insert(vk, (st.id.clone(), vn, idx));
            }
        }
    }
    let voice_bars = std::mem::take(&mut emitter.voice_bars);

    let chord_table = chord_table_entries(&chord_text);
    let mut any_chords = false;
    let mut part_exprs: Vec<Vec<String>> = vec![];
    for part in &conv.parts {
        let staffs: Vec<Staff> = part.staff_ids.iter()
            .filter_map(|sid| conv.staves.iter().find(|s| &s.id == sid))
            .filter(|s| s.of.is_none())
            .cloned().collect();
        if staffs.is_empty() { continue; }
        let mut exprs: Vec<Vec<String>> = vec![];
        for st in &staffs {
            let mut streams: Vec<Vec<String>> = vec![];
            for vn in &voice_ids[&st.id] {
                let bt = &voice_bars[&(st.id.clone(), *vn)];
                let idxs_bt = bt.clone();
                let mut toks = render_plan(&plan, &|i: usize| idxs_bt[i].clone(), n);
                if verses.contains_key(&(st.id.clone(), *vn)) {
                    let mut wrapped = vec![format!("\\new Voice = \"{}\" {{", voice_name(&st.id, *vn))];
                    wrapped.extend(toks);
                    wrapped.push("}".to_string());
                    toks = wrapped;
                }
                streams.push(toks);
            }
            let inner: Vec<String> = if streams.len() == 1 {
                // Brace the music: a bare note sequence after \new Staff is
                // re-parsed by LilyPond as a new implicit context per bar
                // (vertical explosion in PDF), and inside << >> every bar
                // would be simultaneous at time zero.
                let mut toks = vec!["{".to_string()];
                toks.extend(streams.into_iter().next().unwrap());
                toks.push("}".to_string());
                toks
            } else {
                let mut inner: Vec<String> = vec!["<<".to_string()];
                for (i, s) in streams.iter().enumerate() {
                    if i > 0 { inner.push("\\\\".to_string()); }
                    let vdir = match i {
                        0 => "\\voiceOne", 1 => "\\voiceTwo", 2 => "\\voiceThree", _ => "\\voiceFour",
                    };
                    if !s.is_empty() && s[0].starts_with("\\new Voice") {
                        inner.push(s[0].clone());
                        inner.push(vdir.to_string());
                        inner.extend(s[1..].iter().cloned());
                    } else {
                        inner.push("{".to_string());
                        inner.push(vdir.to_string());
                        inner.extend(s.iter().cloned());
                        inner.push("}".to_string());
                    }
                }
                inner.push(">>".to_string());
                inner
            };
            let mut chord_expr: Vec<String> = vec![];
            if (0..n).any(|i| chord_text.contains_key(&(st.id.clone(), i))) {
                let chord_bar = |i: usize| -> Vec<String> {
                    let sig = sigs.get(&(st.id.clone(), i)).cloned().unwrap_or(TimeSig::Sig(4, 4));
                    let mut bl: Option<F> = None;
                    if let Some(rec) = conv.records.get(i) {
                        for (sid2, l) in &rec.lengths {
                            if *sid2 == st.id { bl = *l; break; }
                        }
                    }
                    let bl = match bl {
                        Some(x) => x,
                        None => match &sig {
                            TimeSig::Sig(nn, dd) => F::new(*nn, *dd),
                            TimeSig::Free => F::one(),
                        },
                    };
                    let (nn, dd) = sig_pair(&sig);
                    let _ = (nn, dd);
                    chord_bar_tokens(chord_text.get(&(st.id.clone(), i)).map(|s| s.as_str()), bl)
                };
                chord_expr = vec!["\\new ChordNames {".to_string(), "\\chordmode {".to_string()];
                chord_expr.extend(render_plan(&plan, &chord_bar, n));
                chord_expr.push("}".to_string());
                chord_expr.push("}".to_string());
            }
            let mut with_block: Vec<String> = vec![];
            if !conv.implicit && !part.name.is_empty() {
                with_block = vec![format!("\\with {{ instrumentName = \"{}\" }}", escape_ly(&part.name))];
            }
            if !chord_expr.is_empty() {
                any_chords = true;
                let mut e = vec!["\\new Staff".to_string()];
                e.extend(with_block.iter().cloned());
                e.push("<<".to_string());
                e.extend(chord_expr.iter().cloned());
                e.extend(inner.iter().cloned());
                e.push(">>".to_string());
                exprs.push(e);
            } else {
                let mut e = vec!["\\new Staff".to_string()];
                e.extend(with_block.iter().cloned());
                e.extend(inner.iter().cloned());
                exprs.push(e);
            }
        }
        if staffs.len() == 1 {
            part_exprs.push(exprs.into_iter().next().unwrap());
        } else if staffs.len() == 2 {
            let mut wb: Vec<String> = vec![];
            if !conv.implicit && !part.name.is_empty() {
                wb = vec![format!("\\with {{ instrumentName = \"{}\" }}", escape_ly(&part.name))];
            }
            let mut part_expr = vec!["\\new PianoStaff".to_string()];
            part_expr.extend(wb.iter().cloned());
            part_expr.push("<<".to_string());
            for e in &exprs { part_expr.extend(e.iter().cloned()); }
            part_expr.push(">>".to_string());
            part_exprs.push(part_expr);
        } else {
            let mut part_expr = vec!["\\new StaffGroup".to_string(), "<<".to_string()];
            for e in &exprs { part_expr.extend(e.iter().cloned()); }
            part_expr.push(">>".to_string());
            part_exprs.push(part_expr);
        }
    }

    let mut lyric_exprs: Vec<Vec<String>> = vec![];
    for st in &conv.staves {
        if !included_ids.contains(&st.id) { continue; }
        for vn in &voice_ids[&st.id] {
            if let Some(verses_for) = verses.get(&(st.id.clone(), *vn)) {
                for verse in verses_for {
                    let mut toks: Vec<String> = vec![];
                    for (i, btoks) in verse.iter().enumerate() {
                        if i > 0 { toks.push("|".to_string()); }
                        toks.extend(btoks.iter().cloned());
                    }
                    let mut expr = vec![format!("\\new Lyrics \\lyricsto \"{}\" {{ \\lyricmode {{", voice_name(&st.id, *vn))];
                    expr.extend(toks);
                    expr.push("}".to_string());
                    expr.push("}".to_string());
                    lyric_exprs.push(expr);
                }
            }
        }
    }

    let mut lines: Vec<String> = vec![
        "\\version \"2.24.0\"".to_string(),
        "\\language \"english\"".to_string(),
    ];
    let fields = header_fields(conv);
    let lily_map: &[(&str, &str)] = &[
        ("title", "title"), ("subtitle", "subtitle"), ("composer", "composer"),
        ("lyricist", "poet"), ("arranger", "arranger"), ("copyright", "copyright"),
    ];
    let header: Vec<String> = lily_map.iter()
        .filter_map(|(key, lily)| fields.get(*key).map(|v| format!("{} = \"{}\"", lily, escape_ly(v))))
        .collect();
    if !header.is_empty() {
        lines.push("\\header {".to_string());
        for h in &header { lines.push(format!("  {}", h)); }
        lines.push("}".to_string());
    }
    let (pw, ph) = PAPER_PRESETS.iter().find(|(k, _, _)| *k == paper_key).map(|(_, w, h)| (*w, *h)).unwrap_or(("210", "297"));
    lines.push(format!("\\paper {{ paper-width = {}\\mm paper-height = {}\\mm }}", pw, ph));
    if any_chords && !chord_table.is_empty() {
        let mut entries = String::from("#(define rsn-chord-table (list");
        for (intervals, suffix) in &chord_table {
            let iv: Vec<String> = intervals.iter().map(|i| i.to_string()).collect();
            entries.push_str(&format!(" (cons (list {}) \"{}\")", iv.join(" "), escape_ly(suffix)));
        }
        entries.push_str("))");
        lines.push(entries);
        lines.push(RSN_CHORD_NAMER_SCHEME.to_string());
        lines.push("\\layout { \\context { \\ChordNames chordNameFunction = #rsn-chord-names } }".to_string());
    }
    let mut score: Vec<String> = vec!["\\score {".to_string(), "<<".to_string()];
    for e in &part_exprs { score.push(e.join(" ")); }
    for e in &lyric_exprs { score.push(e.join(" ")); }
    score.push(">>".to_string());
    score.push("}".to_string());
    lines.extend(score);
    let mut text = lines.join("\n");
    text.push('\n');
    Ok(text)
}

// ------------------------------------------------------------------- convert

#[derive(Debug)]
pub enum LyError {
    Rsn(RSNError),
    BadPaper(String),
}
impl From<RSNError> for LyError {
    fn from(e: RSNError) -> LyError { LyError::Rsn(e) }
}

pub fn convert(input: &str, paper: &str) -> Result<(String, Vec<String>), LyError> {
    let mut paper_key = paper.to_lowercase();
    let mut extra_warnings: Vec<String> = vec![];
    if paper_key == "screen" {
        extra_warnings.push(format!("{}: screen paper preset is not a print size; using A4", input));
        paper_key = "a4".to_string();
    }
    if !PAPER_PRESETS.iter().any(|(k, _, _)| *k == paper_key.as_str()) {
        return Err(LyError::BadPaper(format!(
            "unknown paper preset {} (use a4, a5 or letter)", py_repr(paper))));
    }
    let mut conv = Converter::from_path(input)?;
    conv.parse_structure()?;
    if conv.bars.is_empty() {
        return Err(RSNError::new("E301", "the file contains no music", input, 1, 1).into());
    }
    conv.prepare_structure()?;
    conv.render()?;
    let mut warnings = conv.warnings.clone();
    warnings.extend(extra_warnings);
    let first_sid = conv.staves.iter().find(|s| s.of.is_none()).map(|s| s.id.clone());
    let mut emitter = Emitter::new(input, conv.kit.clone(), warnings, first_sid);
    let text = assemble(&conv, &mut emitter, &paper_key)?;
    Ok((text, emitter.warnings))
}
