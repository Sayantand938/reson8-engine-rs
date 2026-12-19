//! ABC notation -> RSN conversion. Port of abc2rsn.py.
use crate::frac::{round_half_even_f64, Fraction as F};
use crate::model::{alts_for_fifths, major_fifths, mode_shift, LETTER_SEMIS};
use std::collections::{BTreeMap, HashMap, HashSet};
pub const LETTERS: &str = "cdefgab";
const SEMITONES: [i128; 7] = LETTER_SEMIS;
const MAX_PLAYED_CENTS: i128 = 200;
const MAX_PLAYED_BARS: i128 = 200000;
const MAX_TUPLET: i128 = 64;
const SENTINEL: &str = "\u{0}W\u{0}";
fn alt_token(a: i128) -> &'static str { match a { 2 => "##", 1 => "#", -1 => "b", -2 => "bb", _ => "n" } }
fn abc_acc(s: &str) -> i128 { match s { "^^" => 2, "^" => 1, "=" => 0, "_" => -1, "__" => -2, _ => 0 } }
pub fn py_repr(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::new(); out.push(q);
    for c in s.chars() { match c {
        '\\' => out.push_str("\\\\"),
        c if c == q => { out.push('\\'); out.push(c); }
        '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
        c if (c as u32) < 0x20 || (c as u32) == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
        c => out.push(c), } }
    out.push(q); out
}
pub fn yaml_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() { match c {
        '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
        '\u{8}' => out.push_str("\\b"), '\u{c}' => out.push_str("\\f"),
        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
        c => out.push(c), } }
    out.push('"'); out
}
pub fn rsn_string(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")) }
fn motif_safe(s: &str, warn: &dyn Fn(&str)) -> String {
    let out = s.replace('$', "\u{ff04}");
    if out != s { warn(&format!("'$' would be read as an RSN motif reference; written as '\u{ff04}' in {}", py_repr(s.trim()))); }
    out
}
fn gcd_int(mut a: i128, mut b: i128) -> i128 { while b != 0 { let t = a % b; a = b; b = t; } a }
pub fn parse_length(chars: &[char], mut i: usize) -> (F, usize) {
    let mut num = String::new();
    while i < chars.len() && chars[i].is_ascii_digit() { num.push(chars[i]); i += 1; }
    let mut slashes = 0usize;
    while i < chars.len() && chars[i] == '/' { slashes += 1; i += 1; }
    let mut den = String::new();
    while i < chars.len() && chars[i].is_ascii_digit() { den.push(chars[i]); i += 1; }
    let mut n: i128 = if num.is_empty() { 1 } else { num.parse().unwrap_or(1) };
    if n == 0 || n > 4096 { n = 1; }
    if slashes == 0 { return (F::int(n), i); }
    let d: i128 = if !den.is_empty() && slashes == 1 { den.parse().unwrap_or(1) }
        else if den.is_empty() { 2i128.pow(slashes as u32) }
        else { den.parse::<i128>().unwrap_or(1) * 2i128.pow((slashes - 1) as u32) };
    if d == 0 { return (F::int(n), i); }
    (F::new(n, d), i)
}pub fn py_g(x: f64) -> String {
    if x == 0.0 { return "0".to_string(); }
    if !x.is_finite() { return format!("{}", x); }
    let s = format!("{:.5e}", x);
    let (mant, exps) = s.split_once('e').unwrap();
    let exp: i32 = exps.parse().unwrap();
    let neg = mant.starts_with('-');
    let mant = mant.trim_start_matches('-');
    let mut digits: String = mant.chars().filter(|c| *c != '.').collect();
    while digits.len() > 1 && digits.ends_with('0') { digits.pop(); }
    let sign = if neg { "-" } else { "" };
    if exp < -4 || exp >= 6 {
        let mut out = format!("{}{}", sign, &digits[0..1]);
        if digits.len() > 1 { out += "."; out += &digits[1..]; }
        if exp >= 0 { out += &format!("e+{:02}", exp); } else { out += &format!("e-{:02}", -exp); }
        out
    } else if exp >= (digits.len() as i32 - 1) {
        let mut out = format!("{}{}", sign, digits);
        for _ in 0..(exp - digits.len() as i32 + 1) { out.push('0'); }
        out
    } else if exp >= 0 {
        let cut = (exp + 1) as usize;
        format!("{}{}.{}", sign, &digits[..cut], &digits[cut..])
    } else {
        let mut out = format!("{}0.", sign);
        for _ in 0..(-exp - 1) { out.push('0'); }
        out += &digits; out
    }
}
pub fn parse_meter(v: &str, warn: &dyn Fn(&str)) -> (String, Option<F>) {
    let v = v.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("none") { return ("none".to_string(), None); }
    if v == "C" { return ("C".to_string(), Some(F::one())); }
    if v == "C|" { return ("C|".to_string(), Some(F::one())); }
    let parse = || -> Option<(String, F)> {
        let ch: Vec<char> = v.chars().collect();
        let mut i = 0usize;
        if i < ch.len() && ch[i] == '(' { i += 1; }
        let mut nums: Vec<i128> = vec![];
        loop {
            while i < ch.len() && ch[i].is_whitespace() { i += 1; }
            if i < ch.len() && ch[i] == ')' { i += 1; while i < ch.len() && ch[i].is_whitespace() { i += 1; } }
            if i >= ch.len() { return None; }
            if ch[i] == '/' { break; }
            if ch[i] == '+' { i += 1; continue; }
            if !ch[i].is_ascii_digit() { return None; }
            let mut num = String::new();
            while i < ch.len() && ch[i].is_ascii_digit() { num.push(ch[i]); i += 1; }
            nums.push(num.parse().ok()?);
            if i < ch.len() && !ch[i].is_whitespace() && ch[i] != '+' && ch[i] != '/' && ch[i] != ')' { return None; }
        }
        if nums.is_empty() || nums.iter().any(|n| *n == 0) { return None; }
        i += 1;
        while i < ch.len() && ch[i].is_whitespace() { i += 1; }
        let mut den = String::new();
        while i < ch.len() && ch[i].is_ascii_digit() { den.push(ch[i]); i += 1; }
        if den.is_empty() { return None; }
        while i < ch.len() && ch[i].is_whitespace() { i += 1; }
        if i != ch.len() { return None; }
        let d: i128 = den.parse().ok()?;
        if d == 0 { return None; }
        let text = format!("{}/{}", nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("+"), d);
        Some((text, F::new(nums.iter().sum(), d)))
    };
    if let Some(r) = parse() { return (r.0, Some(r.1)); }
    warn(&format!("unsupported meter {}; using 4/4", py_repr(v)));
    ("4/4".to_string(), Some(F::one()))
}
fn default_unit(meter: &(String, Option<F>)) -> F {
    match meter.1 { None => F::new(1, 8), Some(m) => if m < F::new(3, 4) { F::new(1, 16) } else { F::new(1, 8) } }
}fn mode_abbr(word: &str) -> Option<&'static str> {
    match word { "" | "maj" | "ion" => Some("major"), "m" | "min" => Some("minor"), "aeo" => Some("aeolian"),
        "dor" => Some("dorian"), "phr" => Some("phrygian"), "lyd" => Some("lydian"),
        "mix" => Some("mixolydian"), "loc" => Some("locrian"), _ => None }
}
fn abc_clef(name: &str) -> Option<&'static str> {
    match name { "treble" | "g" => Some("treble"), "bass" | "f" => Some("bass"), "bass3" => Some("baritone"),
        "alto" | "c" | "c3" => Some("alto"), "tenor" | "c4" => Some("tenor"),
        "treble-8" => Some("treble8vb"), "treble+8" => Some("treble8va"), "bass-8" => Some("bass8vb"),
        "soprano" => Some("soprano"), "mezzo" => Some("mezzo"), "baritone" => Some("baritone"),
        "none" => Some("treble"), _ => None }
}
pub fn parse_key(v: &str, warn: &dyn Fn(&str)) -> (Option<Vec<i128>>, Option<String>, Option<String>) {
    let mut clef: Option<String> = None;
    let mut rest: Vec<String> = vec![];
    for t in v.split_whitespace() {
        if let Some((k, val)) = t.split_once('=') {
            if k.eq_ignore_ascii_case("clef") { clef = Some(val.to_string()); }
            continue;
        }
        if abc_clef(&t.to_lowercase()).is_some() && t != "C" && t != "G" && t != "F" { clef = Some(t.to_string()); continue; }
        rest.push(t.to_string());
    }
    let v2 = rest.join(" ");
    if v2.trim().is_empty() { return (None, None, clef); }
    if v2.trim().eq_ignore_ascii_case("none") { return (Some(vec![0; 7]), Some("none".to_string()), clef); }
    let mut v_owned = v2.clone();
    if v2.trim() == "HP" || v2.trim() == "Hp" { warn("Highland pipe key treated as D mixolydian"); v_owned = "D mix".to_string(); }
    let ch: Vec<char> = v_owned.chars().collect();
    let mut idx = 0usize; while idx < ch.len() && ch[idx].is_whitespace() { idx += 1; }
    let (root, acc, mut mode, mut fifths, tailstr);
    let mut explicit = false;
    let mut extras: Vec<(usize, i128)> = vec![];
    if idx < ch.len() && ('A'..='G').contains(&ch[idx]) {
        root = ch[idx]; idx += 1;
        acc = if idx < ch.len() && (ch[idx] == '#' || ch[idx] == 'b') { let a = ch[idx]; idx += 1; a.to_string() } else { String::new() };
        while idx < ch.len() && ch[idx].is_whitespace() { idx += 1; }
        let ms = idx; while idx < ch.len() && ch[idx].is_ascii_alphabetic() { idx += 1; }
        let mode_word: String = ch[ms..idx].iter().collect::<String>().to_lowercase();
        tailstr = ch[idx..].iter().collect::<String>();
        let key3 = if mode_word == "m" { "m".to_string() } else { mode_word.chars().take(3).collect::<String>() };
        match mode_abbr(&key3) {
            Some(m) => mode = m.to_string(),
            None => {
                if mode_word == "exp" { explicit = true; mode = "major".to_string(); }
                else { warn(&format!("unknown mode {}; using major", py_repr(&mode_word))); mode = "major".to_string(); }
            }
        }
        fifths = major_fifths(root).unwrap_or(0) + match acc.as_str() { "#" => 7, "b" => -7, _ => 0 } + mode_shift(&mode).unwrap_or(0);
    } else {
        root = 'C'; acc = String::new(); mode = "major".to_string(); fifths = 0; tailstr = v_owned.clone();
    }
    for t in tailstr.split_whitespace() {
        if t.eq_ignore_ascii_case("exp") { explicit = true; continue; }
        let tch: Vec<char> = t.chars().collect();
        let extra = (|tch: &[char]| -> Option<(usize, i128)> {
            let (accs, letter): (String, char) = if tch.len() == 3 && tch[0] == tch[1] && (tch[0] == '^' || tch[0] == '_') {
                (format!("{}{}", tch[0], tch[1]), tch[2])
            } else if tch.len() == 2 && (tch[0] == '^' || tch[0] == '=' || tch[0] == '_') {
                (tch[0].to_string(), tch[1])
            } else { return None; };
            if !letter.is_ascii_alphabetic() { return None; }
            let li = LETTERS.find(letter.to_lowercase().next().unwrap())?;
            Some((li, abc_acc(&accs)))
        })(&tch);
        if let Some((li, alt)) = extra { extras.push((li, alt)); }
        else if let Some(m) = mode_abbr(&t.to_lowercase().chars().take(3).collect::<String>()) {
            mode = m.to_string();
            fifths = major_fifths(root).unwrap_or(0) + match acc.as_str() { "#" => 7, "b" => -7, _ => 0 } + mode_shift(&mode).unwrap_or(0);
        } else { warn(&format!("ignored key element {}", py_repr(t))); }
    }
    let mut alts: Vec<i128> = if explicit { vec![0; 7] } else { alts_for_fifths(fifths).to_vec() };
    for (letter, alt) in &extras { alts[*letter] = *alt; }
    let text = if explicit || !extras.is_empty() {
        let inner: Vec<String> = alts.iter().enumerate().filter(|(_, a)| **a != 0).map(|(i, a)| format!("{}{}", LETTERS.chars().nth(i).unwrap(), alt_token(*a))).collect();
        if inner.is_empty() { "none".to_string() } else { format!("[{}]", inner.join(" ")) }
    } else if mode == "major" || mode == "ionian" { format!("{}{}", root, acc) }
    else if mode == "minor" || mode == "aeolian" { format!("{}{}m", root, acc) }
    else { format!("{}{} {}", root, acc, mode) };
    (Some(alts), Some(text), clef)
}fn tempo_beat_name(b: F) -> Option<&'static str> {
    if b == F::new(1,1) { Some("w") } else if b == F::new(1,2) { Some("h") } else if b == F::new(1,4) { Some("q") }
    else if b == F::new(1,8) { Some("e") } else if b == F::new(1,16) { Some("s") }
    else if b == F::new(3,2) { Some("w.") } else if b == F::new(3,4) { Some("h.") }
    else if b == F::new(3,8) { Some("q.") } else if b == F::new(3,16) { Some("e.") } else { None }
}
pub fn parse_tempo(v: &str, unit: F, warn: &dyn Fn(&str)) -> (Option<String>, Option<String>) {
    let mut texts: Vec<String> = vec![];
    let mut body = String::new();
    { let ch: Vec<char> = v.chars().collect(); let mut i = 0;
      while i < ch.len() { if ch[i] == '"' { let mut j = i + 1; let mut t = String::new();
        while j < ch.len() && ch[j] != '"' { t.push(ch[j]); j += 1; }
        texts.push(t); body.push(' '); i = if j < ch.len() { j + 1 } else { j };
      } else { body.push(ch[i]); i += 1; } } }
    let bch: Vec<char> = body.chars().collect();
    let num_at = |ch: &[char], mut i: usize| -> Option<(f64, usize)> {
        let s = i; while i < ch.len() && ch[i].is_ascii_digit() { i += 1; }
        if i < ch.len() && ch[i] == '.' { let mut j = i + 1; if j < ch.len() && ch[j].is_ascii_digit() { while j < ch.len() && ch[j].is_ascii_digit() { j += 1; } i = j; } }
        if i == s { None } else { ch[s..i].iter().collect::<String>().parse().ok().map(|x| (x, i)) }
    };
    let frac_at = |ch: &[char], i: usize| -> Option<(F, usize)> {
        let mut j = i; let mut a = String::new();
        while j < ch.len() && ch[j].is_ascii_digit() { a.push(ch[j]); j += 1; }
        if a.is_empty() || j >= ch.len() || ch[j] != '/' { return None; }
        j += 1; let mut b = String::new();
        while j < ch.len() && ch[j].is_ascii_digit() { b.push(ch[j]); j += 1; }
        if b.is_empty() { return None; }
        let d: i128 = b.parse().ok()?;
        if d == 0 { return None; }
        Some((F::new(a.parse().ok()?, d), j))
    };
    let mut beat: Option<F> = None; let mut bpm: Option<f64> = None; let mut bad = false;
    { let mut i = 0usize;
      'outer: while i < bch.len() {
            if !bch[i].is_ascii_digit() { i += 1; continue; }
            if i > 0 && (bch[i-1].is_ascii_digit() || bch[i-1] == '/') { i += 1; continue; }
            let mut pos = i; let mut sum = F::zero(); let mut ok = true;
            loop {
                { let mut j = pos; while j < bch.len() && bch[j].is_ascii_digit() { j += 1; }
                  if j < bch.len() && bch[j] == '/' { let mut k = j + 1; let mut bb = String::new(); while k < bch.len() && bch[k].is_ascii_digit() { bb.push(bch[k]); k += 1; }
                    if !bb.is_empty() && bb.parse::<i128>().unwrap_or(1) == 0 { bad = true; } } }
                match frac_at(&bch, pos) { Some((f, np)) => { sum += f; pos = np; }, None => { ok = false; break; } }
                let save = pos; let mut q = pos; let mut anyws = false;
                while q < bch.len() && bch[q].is_whitespace() { q += 1; anyws = true; }
                if anyws && q < bch.len() && bch[q].is_ascii_digit() && frac_at(&bch, q).is_some() { pos = q; continue; }
                pos = save; break;
            }
            if !ok { i += 1; continue; }
            let mut q = pos; while q < bch.len() && bch[q].is_whitespace() { q += 1; }
            if q < bch.len() && bch[q] == '=' {
                q += 1; while q < bch.len() && bch[q].is_whitespace() { q += 1; }
                if let Some((b, _)) = num_at(&bch, q) { beat = Some(sum); bpm = Some(b); break 'outer; }
            }
            i += 1;
      } }
    if bpm.is_none() && !bad {
        let t = body.trim();
        let tch: Vec<char> = t.chars().collect();
        let mut s = tch.len();
        while s > 0 && (tch[s-1].is_ascii_digit() || tch[s-1] == '.') { s -= 1; }
        if s < tch.len() {
            let prefix: String = tch[..s].iter().collect();
            let p = prefix.as_str();
            let valid = p.trim().is_empty() || p.trim_end().ends_with('=') || p.ends_with(|c: char| c.is_whitespace());
            if valid {
                if p.trim_end().ends_with('=') {
                    let pp = p.trim_end().trim_end_matches('=').trim_end();
                    if !(pp.is_empty() || (pp.len() == 1 && pp.chars().next().map(|c| ('A'..='G').contains(&c) || ('a'..='g').contains(&c)).unwrap_or(false))) { /* invalid */ }
                    else if let Some((bv, _)) = num_at(&tch, s) { beat = Some(unit); bpm = Some(bv); }
                } else if let Some((bv, _)) = num_at(&tch, s) { beat = Some(unit); bpm = Some(bv); }
            }
        }
    }
    if bad { bpm = None; }
    let qpm = bpm.map(|b| b * beat.unwrap_or(F::zero()).to_f64() * 4.0).unwrap_or(0.0);
    let bpmv = match bpm { Some(b) if b > 0.0 => b, _ => {
        if !texts.is_empty() && body.trim().is_empty() { return (None, Some(texts[0].clone())); }
        warn(&format!("unsupported tempo {}", py_repr(v)));
        return (None, None);
    }};
    let text = if texts.is_empty() { String::new() } else { format!(" {}", rsn_string(&texts[0])) };
    if !(1.0..=2000.0).contains(&qpm) {
        warn(&format!("tempo {} is out of range and is ignored", py_repr(v.trim())));
        return (None, None);
    }
    let beatv = beat.unwrap();
    let val = if beatv == F::new(1, 4) { py_g(bpmv) }
        else if let Some(nm) = tempo_beat_name(beatv) { format!("{}={}", nm, py_g(bpmv)) }
        else { py_g(round_half_even_f64(bpmv * beatv.to_f64() * 4.0 * 100.0) / 100.0) };
    (Some(format!("{}{}", val, text)), None)
}pub fn frac_text(x: F, den: i128) -> String {
    if den != 0 && (x * F::int(den)).den == 1 { format!("{}/{}", (x * F::int(den)).num, den) }
    else { format!("{}/{}", x.num, x.den) }
}
fn inline_meter(text: &str) -> String { match text { "C" => "4/4".to_string(), "C|" => "2/2".to_string(), t => t.to_string() } }
pub fn expand_volta(s: &str) -> Vec<i128> {
    let mut out: HashSet<i128> = HashSet::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<i128>(), b.parse::<i128>()) { for v in a..=b { out.insert(v); } }
        } else if !part.is_empty() { if let Ok(v) = part.parse::<i128>() { out.insert(v); } }
    }
    let mut v: Vec<i128> = out.into_iter().collect(); v.sort(); v
}
fn abs_duration(d: F) -> Option<String> {
    for n in [1i128, 2, 4, 8, 16, 32, 64] { for dots in 0..3i32 {
        if F::new(1, n) * (F::int(2) - F::new(1, 2i128.pow(dots as u32))) == d { return Some(format!(":{}{}", n, ".".repeat(dots as usize))); }
    }}
    None
}
// ---------------- model ----------------
#[derive(Clone, Debug)]
pub struct APitch { pub letter: usize, pub octave: i128, pub acc: Option<i128>, pub cents: Option<i128>, pub tie: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind { Note, Rest, Space, MRest }
#[derive(Clone, Debug)]
pub struct AItem {
    pub id: i64, pub kind: ItemKind, pub pitches: Vec<APitch>, pub dur: F, pub tie: bool,
    pub arts: Vec<String>, pub cmds: Vec<String>, pub texts: Vec<String>, pub chords: Vec<String>,
    pub slur_open: i128, pub slur_close: i128, pub grace: Option<(String, Vec<APitch>)>,
    pub tuplet: Option<i128>, pub count: i128, pub tied_into: bool, pub line: i128,
}
impl AItem {
    fn new(kind: ItemKind) -> Self { AItem { id: 0, kind, pitches: vec![], dur: F::zero(), tie: false, arts: vec![], cmds: vec![], texts: vec![], chords: vec![], slur_open: 0, slur_close: 0, grace: None, tuplet: None, count: 1, tied_into: false, line: 0 } }
}
#[derive(Clone, Debug)]
pub struct ABar { pub end_repeat: i128, pub start_repeat: bool, pub kind: String, pub volta: Option<Vec<i128>>, pub start_passes: i128 }
impl Default for ABar { fn default() -> Self { ABar { end_repeat: 0, start_repeat: false, kind: "|".to_string(), volta: None, start_passes: 0 } } }
impl ABar {
    fn merge(&mut self, o: &ABar) {
        self.end_repeat = self.end_repeat.max(o.end_repeat);
        self.start_repeat = self.start_repeat || o.start_repeat;
        self.start_passes = self.start_passes.max(o.start_passes);
        if o.kind != "|" { self.kind = o.kind.clone(); }
        if o.volta.is_some() { self.volta = o.volta.clone(); }
    }
}
pub type Meter = (String, Option<F>);
#[derive(Clone, Debug)]
pub enum AEvent { Key(Vec<i128>, Option<String>), Meter(Meter), Tempo(String), Unit(F), Program }
#[derive(Clone, Debug)]
pub enum StreamItem { Item(AItem), Bar(ABar), Event(AEvent), Eol, Lyrics(String), Overlay(i128) }
#[derive(Clone, Debug)]
pub struct PState {
    pub texts: Vec<String>, pub chords: Vec<String>, pub arts: Vec<String>, pub cmds: Vec<String>,
    pub slur: i128, pub grace: Option<(String, Vec<APitch>)>, pub broken: Option<F>,
    pub tuplet: Option<(i128, F, i128)>, pub tuplet_id: i128, pub layer: i128,
}
impl Default for PState { fn default() -> Self { PState { texts: vec![], chords: vec![], arts: vec![], cmds: vec![], slur: 0, grace: None, broken: None, tuplet: None, tuplet_id: 0, layer: 0 } } }
#[derive(Clone, Debug)]
pub struct Voice {
    pub id: String, pub name: String, pub clef: String, pub program: Option<i128>,
    pub stream: Vec<StreamItem>, pub unit: Option<F>, pub meter: Option<Meter>, pub st: PState,
}
impl Voice { fn new(id: &str) -> Self { Voice { id: id.to_string(), name: String::new(), clef: "treble".to_string(), program: None, stream: vec![], unit: None, meter: None, st: PState::default() } } }fn decoration_of(name: &str) -> Option<(char, String)> {
    let r: (char, &str) = match name {
        "." | "staccato" | "dot" => ('a', "'"),
        "wedge" => ('a', "''"), "tenuto" => ('a', "="),
        "accent" | ">" | "emphasis" | "L" => ('a', ">"),
        "marcato" | "^" => ('a', "^"),
        "~" | "roll" | "turn" | "turnx" => ('c', "turn"),
        "invertedturn" | "invertedturnx" => ('c', "invturn"),
        "H" | "fermata" | "invertedfermata" => ('c', "fermata"),
        "T" | "trill" | "trill(" => ('c', "trill"),
        "M" | "lowermordent" | "mordent" => ('c', "mordent"),
        "P" | "uppermordent" | "pralltriller" => ('c', "prall"),
        "u" | "upbow" => ('c', "up"), "v" | "downbow" => ('c', "down"),
        "S" | "segno" => ('c', "segno"), "O" | "coda" => ('c', "coda"),
        "D.C." | "dacapo" => ('c', "dc"), "D.S." => ('c', "ds"), "fine" => ('c', "fine"),
        "D.C.alfine" => ('c', "dc.alfine"), "D.C.alcoda" => ('c', "dc.alcoda"),
        "D.S.alfine" => ('c', "ds.alfine"), "D.S.alcoda" => ('c', "ds.alcoda"),
        "dacoda" | "tocoda" => ('c', "tocoda"),
        "arpeggio" => ('c', "arpeggio"), "open" => ('c', "open"), "+" | "plus" => ('c', "stopped"),
        "snap" => ('c', "harm"), "ped" => ('c', "ped"), "ped-up" => ('c', "pedup"),
        "crescendo(" | "<(" => ('c', "<"), "crescendo)" | "<)" => ('c', "!"),
        "diminuendo(" | ">(" => ('c', ">"), "diminuendo)" | ">)" => ('c', "!"),
        "trill)" | "breath" | "shortphrase" | "mediumphrase" | "longphrase" | "thumb" | "slide" | "editorial" | "courtesy" | "0" => ('i', ""),
        "pppp" | "ppp" | "pp" | "p" | "mp" | "mf" | "f" | "ff" | "fff" | "ffff" | "sfz" | "sf" | "sffz" | "fp" | "sfp" | "rf" | "rfz" | "fz" => return Some(('c', name.to_string())),
        "1" | "2" | "3" | "4" | "5" => return Some(('c', name.to_string())),
        _ => return None,
    };
    Some((r.0, r.1.to_string()))
}
const SHORTCUTS: &str = ".~HLMOPSTuv";
#[derive(Clone, Debug)]
pub struct Macro { pub source: String, pub target: String, pub transposing: bool }
impl Macro {
    fn note_index(note: &str) -> i128 {
        let ch: Vec<char> = note.chars().collect();
        let l = LETTERS.find(ch[0].to_lowercase().next().unwrap()).unwrap() as i128;
        let oct = (if ch[0].is_lowercase() { 5 } else { 4 }) + note.matches('\'').count() as i128 - note.matches(',').count() as i128;
        oct * 7 + l
    }
    fn index_note(idx: i128) -> String {
        let octave = idx.div_euclid(7); let l = idx.rem_euclid(7) as usize;
        let letter = LETTERS.chars().nth(l).unwrap();
        if octave >= 5 { format!("{}{}", letter, "'".repeat((octave - 5) as usize)) }
        else { format!("{}{}", letter.to_uppercase().next().unwrap(), ",".repeat((4 - octave) as usize)) }
    }
    pub fn apply(&self, line: &str) -> String {
        if !self.transposing { return line.replace(&self.source, &self.target); }
        let Some(npos) = self.source.find('n') else { return line.to_string(); };
        let pre = &self.source[..npos]; let post = &self.source[npos + 1..];
        let lch: Vec<char> = line.chars().collect();
        let prech: Vec<char> = pre.chars().collect();
        let postch: Vec<char> = post.chars().collect();
        let mut out = String::new(); let mut i = 0usize;
        while i < lch.len() {
            if lch[i..].starts_with(&prech) {
                let mut j = i + prech.len();
                // parse note at j: [A-Ga-g][',]*
                if j < lch.len() && ('A'..='G').contains(&lch[j]) || j < lch.len() && ('a'..='g').contains(&lch[j]) {
                    let ns = j; j += 1;
                    while j < lch.len() && (lch[j] == '\'' || lch[j] == ',') { j += 1; }
                    if lch[j..].starts_with(&postch) {
                        let note: String = lch[ns..j].iter().collect();
                        let base = Self::note_index(&note);
                        for t in self.target.chars() {
                            if ('h'..='z').contains(&t) { out += &Self::index_note(base + t as i128 - 'n' as i128); }
                            else { out.push(t); }
                        }
                        i = j + postch.len(); continue;
                    }
                }
            }
            out.push(lch[i]); i += 1;
        }
        out
    }
}
// NOTE_RE at chars[i..]: (\^\^|__|[\^_]\d*/\d*|\^|_|=)?([A-Ga-g])([',]*)
fn parse_note_re(chars: &[char], i: usize) -> Option<(Option<String>, char, String, usize)> {
    let mut j = i;
    let mut acc: Option<String> = None;
    if j + 1 < chars.len() && chars[j] == '^' && chars[j + 1] == '^' { acc = Some("^^".into()); j += 2; }
    else if j + 1 < chars.len() && chars[j] == '_' && chars[j + 1] == '_' { acc = Some("__".into()); j += 2; }
    else if j < chars.len() && (chars[j] == '^' || chars[j] == '_') {
        // [\^_]\d*/\d* preferred over single? regex alternation order: ^^, __, [\^_]\d*/\d*, \^, _, =
        // [\^_]\d*/\d* can match just ^ (digits empty, slash optional? no: \d*/\d* has literal /)
        // pattern is [\^_]\d*/\d*  -> requires '/'. Check.
        let mut k = j + 1; let mut saw_digit = false;
        while k < chars.len() && chars[k].is_ascii_digit() { saw_digit = true; k += 1; }
        let _ = saw_digit;
        if k < chars.len() && chars[k] == '/' {
            let mut e = k + 1; while e < chars.len() && chars[e].is_ascii_digit() { e += 1; }
            acc = Some(chars[j..e].iter().collect()); j = e;
        } else { acc = Some(chars[j].to_string()); j += 1; }
    } else if j < chars.len() && chars[j] == '=' { acc = Some("=".into()); j += 1; }
    if j >= chars.len() || !('A'..='G').contains(&chars[j].to_uppercase().next().unwrap_or(' ')) || !chars[j].is_ascii_alphabetic() { return None; }
    let letter = chars[j]; j += 1;
    let mut octs = String::new();
    while j < chars.len() && (chars[j] == '\'' || chars[j] == ',') { octs.push(chars[j]); j += 1; }
    Some((acc, letter, octs, j))
}// ---------------- TuneParser ----------------
pub struct TuneParser {
    pub lines: Vec<(i128, String)>, pub file_header: Vec<(i128, String)>, pub start_line: i128,
    pub filename: String, pub warnings: Vec<String>, pub meta: HashMap<String, Vec<String>>,
    pub titles: Vec<String>, pub voices: HashMap<String, Voice>, pub voice_order: Vec<String>,
    pub cur: Option<String>, pub unit: Option<F>, pub meter: Option<Meter>,
    pub key: Option<(Vec<i128>, String)>, pub tempo: Option<String>,
    pub lineno: i128, pub in_header: bool, pub pending_program: Option<i128>,
    pub user_decos: HashMap<char, String>, pub macros: Vec<Macro>, pub file_meta: HashMap<String, Vec<String>>,
    pub header_clef: Option<String>, pub number: String, pub next_item_id: i64,
}
impl TuneParser {
    pub fn new(lines: Vec<(i128, String)>, file_header: Vec<(i128, String)>, start_line: i128, filename: &str) -> Self {
        TuneParser { lines, file_header, start_line, filename: filename.to_string(), warnings: vec![], meta: HashMap::new(), titles: vec![], voices: HashMap::new(), voice_order: vec![], cur: None, unit: None, meter: None, key: None, tempo: None, lineno: start_line, in_header: true, pending_program: None, user_decos: HashMap::new(), macros: vec![], file_meta: HashMap::new(), header_clef: None, number: "1".to_string(), next_item_id: 1 }
    }
    pub fn warn(&mut self, msg: &str) {
        let w = format!("{}:{}: warning: {}", self.filename, self.lineno, msg);
        if !self.warnings.contains(&w) { self.warnings.push(w); }
    }
    pub fn voice(&mut self, vid: &str, opts: &str) -> String {
        if !self.voices.contains_key(vid) { self.voices.insert(vid.to_string(), Voice::new(vid)); self.voice_order.push(vid.to_string()); }
        // (\w+)\s*=\s*("[^"]*"|\S+)
        let ch: Vec<char> = opts.chars().collect();
        let mut i = 0usize;
        let mut pairs: Vec<(String, String)> = vec![];
        while i < ch.len() {
            while i < ch.len() && !(ch[i].is_alphanumeric() || ch[i] == '_') { i += 1; }
            let ks = i; while i < ch.len() && (ch[i].is_alphanumeric() || ch[i] == '_') { i += 1; }
            if ks == i { break; }
            let key: String = ch[ks..i].iter().collect();
            let mut j = i; while j < ch.len() && ch[j].is_whitespace() { j += 1; }
            if j >= ch.len() || ch[j] != '=' { continue; }
            j += 1; while j < ch.len() && ch[j].is_whitespace() { j += 1; }
            let val = if j < ch.len() && ch[j] == '"' {
                let mut e = j + 1; let mut t = String::new();
                while e < ch.len() && ch[e] != '"' { t.push(ch[e]); e += 1; }
                i = if e < ch.len() { e + 1 } else { e }; t
            } else {
                let vs = j; while j < ch.len() && !ch[j].is_whitespace() { j += 1; }
                i = j; ch[vs..j].iter().collect()
            };
            pairs.push((key, val));
        }
        let mut warn_perc = false;
        for (k, val) in pairs {
            let kl = k.to_lowercase();
            let v = self.voices.get_mut(vid).unwrap();
            if kl == "name" || kl == "nm" { v.name = val.trim_matches('"').to_string(); }
            else if (kl == "sname" || kl == "snm") && v.name.is_empty() { v.name = val.trim_matches('"').to_string(); }
            else if kl == "clef" {
                v.clef = abc_clef(&val.to_lowercase()).unwrap_or("treble").to_string();
                if val.to_lowercase() == "perc" { warn_perc = true; }
            }
        }
        if warn_perc { self.warn("percussion clef converted as pitched notes"); }
        for t in opts.split_whitespace() {
            if !t.contains('=') {
                if let Some(c) = abc_clef(&t.to_lowercase()) { self.voices.get_mut(vid).unwrap().clef = c.to_string(); }
            }
        }
        vid.to_string()
    }
    pub fn current_id(&mut self) -> String {
        if self.cur.is_none() { let id = self.voice("1", ""); self.cur = Some(id); }
        self.cur.clone().unwrap()
    }    fn field(&mut self, k: &str, v: &str, inline: bool) {
        if k == "T" { if self.in_header { self.titles.push(v.trim().to_string()); } return; }
        if "COSNZRBDFGHIr".contains(k) {
            if self.in_header || k == "N" || k == "Z" { self.meta.entry(k.to_string()).or_default().push(v.trim().to_string()); }
            return;
        }
        if k == "X" { return; }
        if k == "M" {
            let lineno = self.lineno; let mut warns: Vec<String> = vec![];
            let meter = { let wc: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(vec![]); let w = |m: &str| wc.borrow_mut().push(format!("{}:{}: warning: {}", self.filename, lineno, m)); let r = parse_meter(v, &w); warns = wc.into_inner(); r };
            for w in warns { if !self.warnings.contains(&w) { self.warnings.push(w); } }
            if self.in_header { self.meter = Some(meter); }
            else { let cid = self.current_id(); self.voices.get_mut(&cid).unwrap().stream.push(StreamItem::Event(AEvent::Meter(meter))); }
            return;
        }
        if k == "L" {
            let vt = v.trim();
            let unit = if { let ch: Vec<char> = vt.chars().collect(); let mut i = 0; let mut d1 = false; while i < ch.len() && ch[i].is_ascii_digit() { d1 = true; i += 1; } d1 && i < ch.len() && ch[i] == '/' && { let mut j = i + 1; let mut d2 = false; while j < ch.len() && ch[j].is_ascii_digit() { d2 = true; j += 1; } d2 && j == ch.len() } } {
                Some(parse_length(&vt.chars().collect::<Vec<char>>(), 0).0)
            } else { None };
            match unit {
                Some(u) => { if self.in_header { self.unit = Some(u); } else { let cid = self.current_id(); self.voices.get_mut(&cid).unwrap().unit = Some(u); } }
                None => self.warn(&format!("bad unit length {}", py_repr(v))),
            }
            return;
        }
        if k == "Q" {
            if self.in_header { self.tempo = Some(v.to_string()); }
            else { let cid = self.current_id(); self.voices.get_mut(&cid).unwrap().stream.push(StreamItem::Event(AEvent::Tempo(v.to_string()))); }
            return;
        }
        if k == "K" {
            let lineno = self.lineno; let mut warns: Vec<String> = vec![];
            let (alts, text, clef) = { let wc: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(vec![]); let w = |m: &str| wc.borrow_mut().push(format!("{}:{}: warning: {}", self.filename, lineno, m)); let r = parse_key(v, &w); warns = wc.into_inner(); r };
            for w in warns { if !self.warnings.contains(&w) { self.warnings.push(w); } }
            if self.in_header {
                self.key = Some((alts.clone().unwrap_or(vec![0; 7]), text.clone().unwrap_or("C".to_string())));
                if clef.is_some() { self.header_clef = clef.clone(); }
                self.in_header = false;
                return;
            }
            let cid = self.current_id();
            if let Some(c) = &clef {
                let cur = self.voices.get_mut(&cid).unwrap().clef.clone();
                self.voices.get_mut(&cid).unwrap().clef = abc_clef(&c.to_lowercase()).unwrap_or(&cur).to_string();
            }
            if let Some(a) = alts {
                self.voices.get_mut(&cid).unwrap().stream.push(StreamItem::Event(AEvent::Key(a, text)));
            }
            return;
        }
        if k == "V" {
            let vt = v.trim_start();
            if vt.is_empty() { return; }
            let mut sp = vt.splitn(2, |c: char| c.is_whitespace());
            let vid = sp.next().unwrap_or("").to_string();
            let opts = sp.next().unwrap_or("").trim_start().to_string();
            let vv = self.voice(&vid, &opts);
            if !self.in_header || inline { self.cur = Some(vv); }
            return;
        }
        if k == "w" {
            if self.in_header { return; }
            let cid = self.current_id();
            self.voices.get_mut(&cid).unwrap().stream.push(StreamItem::Lyrics(v.to_string()));
            return;
        }
        if k == "W" { self.meta.entry("W".to_string()).or_default().push(v.trim().to_string()); return; }
        if k == "P" { if !self.in_header { self.warn("part labels (P:) are ignored; music is converted in written order"); } return; }
        if k == "U" {
            // \s*([H-Wh-w~])\s*=\s*(?:!([^!]*)!|\+([^+]*)\+|(\S+))\s*$
            let parsed: Option<(char, String)> = {
                let t = v.trim();
                let ch: Vec<char> = t.chars().collect();
                let mut res = None;
                if !ch.is_empty() && (('H'..='W').contains(&ch[0]) || ('h'..='w').contains(&ch[0]) || ch[0] == '~') {
                    let mut i = 1; while i < ch.len() && ch[i].is_whitespace() { i += 1; }
                    if i < ch.len() && ch[i] == '=' {
                        i += 1; while i < ch.len() && ch[i].is_whitespace() { i += 1; }
                        if i < ch.len() && ch[i] == '!' {
                            let mut j = i + 1; let mut val = String::new();
                            while j < ch.len() && ch[j] != '!' { val.push(ch[j]); j += 1; }
                            if j < ch.len() && ch[j + 1..].iter().all(|c| c.is_whitespace()) { res = Some((ch[0], val)); }
                        } else if i < ch.len() && ch[i] == '+' {
                            let mut j = i + 1; let mut val = String::new();
                            while j < ch.len() && ch[j] != '+' { val.push(ch[j]); j += 1; }
                            if j < ch.len() && ch[j + 1..].iter().all(|c| c.is_whitespace()) { res = Some((ch[0], val)); }
                        } else {
                            let mut j = i; while j < ch.len() && !ch[j].is_whitespace() { j += 1; }
                            if j < ch.len() && ch[j..].iter().any(|c| !c.is_whitespace()) { }
                            else if j > i { res = Some((ch[0], ch[i..j].iter().collect())); }
                        }
                    }
                }
                res
            };
            match parsed { Some((c, val)) => { self.user_decos.insert(c, val); }, None => self.warn(&format!("bad user decoration {}", py_repr(v.trim()))) }
            return;
        }
        if k == "m" {
            let t = v.trim_start();
            let parsed: Option<(String, String)> = {
                let ch: Vec<char> = t.chars().collect();
                let mut i = 0; while i < ch.len() && !ch[i].is_whitespace() && ch[i] != '=' { i += 1; }
                if i == 0 { None } else {
                    let src: String = ch[..i].iter().collect();
                    while i < ch.len() && ch[i].is_whitespace() { i += 1; }
                    if i < ch.len() && ch[i] == '=' {
                        i += 1; while i < ch.len() && ch[i].is_whitespace() { i += 1; }
                        let tgt: String = ch[i..].iter().collect::<String>().trim_end().to_string();
                        Some((src, tgt))
                    } else { None }
                }
            };
            match parsed {
                Some((src, tgt)) => {
                    self.macros.retain(|m| m.source != src);
                    let tr = src.contains('n');
                    self.macros.push(Macro { source: src, target: tgt, transposing: tr });
                    self.macros.sort_by(|a, b| b.source.chars().count().cmp(&a.source.chars().count()));
                }
                None => self.warn(&format!("bad macro {}", py_repr(v.trim()))),
            }
            return;
        }
    }    fn strip_comment(line: &str) -> String {
        let ch: Vec<char> = line.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < ch.len() {
            if ch[i] == '%' && (i == 0 || ch[i - 1] != '\\') { break; }
            out.push(ch[i]); i += 1;
        }
        out
    }
    pub fn parse(&mut self) {
        self.header_clef = None;
        self.parse_file_header();
        let lines = self.lines.clone();
        for (lineno, raw) in &lines {
            self.lineno = *lineno;
            let rawline = raw.trim_end_matches(['\r', '\n']);
            if rawline.starts_with("%%") { let d = rawline[2..].to_string(); self.directive(&d); continue; }
            let line0 = Self::strip_comment(rawline);
            if line0.trim().is_empty() { continue; }
            // ^([A-Za-z+]):(.*)$ unless music E:| etc
            let ch: Vec<char> = line0.chars().collect();
            let is_field = ch.len() >= 2 && (ch[0].is_ascii_alphabetic() || ch[0] == '+') && ch[1] == ':'
                && !(!self.in_header && ch.len() >= 3 && ('A'..='G').contains(&ch[0].to_uppercase().next().unwrap_or(' ')) && ('a'..='g').contains(&ch[0].to_lowercase().next().unwrap_or(' ')) || false);
            let music_exc = !self.in_header && ch.len() >= 3 && matches!(ch[0], 'A'..='G' | 'a'..='g' | 'x' | 'z' | 'Z') && ch[1] == ':' && (ch[2] == '|' || ch[2] == ':');
            if is_field && !music_exc {
                let k = ch[0].to_string();
                let v: String = ch[2..].iter().collect();
                if k == "+" { self.warn("field continuation (+:) is ignored"); continue; }
                self.field(&k, &v, false);
                continue;
            }
            if self.in_header {
                self.warn("music before K: field; treating header as ended");
                if self.key.is_none() { self.key = Some((vec![0; 7], "C".to_string())); }
                self.in_header = false;
            }
            let mut line = line0;
            let macros = self.macros.clone();
            for mac in &macros { line = mac.apply(&line); }
            self.music_line(&line);
        }
        if self.key.is_none() { self.key = Some((vec![0; 7], "C".to_string())); }
        let fm = self.file_meta.clone();
        for (k, vals) in fm { self.meta.entry(k).or_insert(vals); }
        let order = self.voice_order.clone();
        for vid in &order {
            let v = self.voices.get(vid).unwrap().clone();
            self.warn_leftovers(&v);
        }
    }
    fn parse_file_header(&mut self) {
        let fh = self.file_header.clone();
        for (lineno, raw) in &fh {
            self.lineno = *lineno;
            let stripped = Self::strip_comment(raw.trim_end_matches(['\r', '\n']));
            let ch: Vec<char> = stripped.chars().collect();
            if ch.len() < 2 || !ch[0].is_ascii_alphabetic() || ch[1] != ':' { continue; }
            let k = ch[0].to_string();
            let v: String = ch[2..].iter().collect();
            if "ABCDFGHILMNOQRSUZmr".contains(&k) { self.field(&k, &v, false); }
            else { self.warn(&format!("{}: field in the file header is ignored", k)); }
        }
        self.file_meta = std::mem::take(&mut self.meta);
        self.lineno = self.start_line;
    }
    fn warn_leftovers(&mut self, v: &Voice) {
        let st = &v.st;
        let mut left: Vec<String> = st.cmds.iter().map(|c| format!("\\{}", c)).collect();
        left.extend(st.arts.iter().cloned());
        left.extend(st.texts.iter().cloned());
        left.extend(st.chords.iter().map(|c| format!("\"{}\"", c)));
        if st.grace.is_some() { left.push("grace notes".to_string()); }
        if !left.is_empty() { self.warn(&format!("no note after {} in voice {}; dropped", left.join(", "), v.id)); }
    }
    fn directive(&mut self, d: &str) {
        // \s*MIDI\s+program\s+(?:(\d+)\s+)?(\d+)
        let t = d.trim_start();
        if let Some(rest) = t.strip_prefix("MIDI") {
            if rest.starts_with(|c: char| c.is_whitespace()) {
                let rest2 = rest.trim_start();
                if let Some(rest3) = rest2.strip_prefix("program") {
                    if rest3.starts_with(|c: char| c.is_whitespace()) {
                        let nums: Vec<&str> = rest3.split_whitespace().collect();
                        if !nums.is_empty() {
                            if let Ok(prog) = nums[0].parse::<i128>() {
                                // two-number form: last number is program per regex (?:(\d+)\s+)?(\d+) greedy optional group takes first if two present
                                let prog = if nums.len() >= 2 && nums[0].chars().all(|c| c.is_ascii_digit()) && nums[1].chars().all(|c| c.is_ascii_digit()) {
                                    if let Ok(p2) = nums[1].trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<i128>() { p2 } else { prog }
                                } else { prog };
                                if self.in_header && self.cur.is_none() { self.pending_program = Some(prog); }
                                else { let cid = self.current_id(); self.voices.get_mut(&cid).unwrap().program = Some(prog); }
                                return;
                            }
                        }
                    }
                }
            }
        }
        if t.starts_with("score") || t.starts_with("staves") { return; }
    }    fn decoration(&mut self, name: &str, st: &mut PState) {
        match decoration_of(name) {
            None => self.warn(&format!("decoration !{}! is ignored", name)),
            Some(('a', s)) => st.arts.push(s),
            Some(('c', s)) => st.cmds.push(s),
            _ => {}
        }
    }
    fn make_pitch(&mut self, acc: &Option<String>, letter: char, octs: &str) -> APitch {
        let l = LETTERS.find(letter.to_lowercase().next().unwrap()).unwrap();
        let mut octave: i128 = if letter.is_lowercase() { 5 } else { 4 };
        octave += octs.matches('\'').count() as i128 - octs.matches(',').count() as i128;
        let mut alt: Option<i128> = None; let mut cents: Option<i128> = None;
        if let Some(accs) = acc {
            // fullmatch ([\^_])(\d*)/(\d*)
            let ach: Vec<char> = accs.chars().collect();
            let micro = ach.len() >= 2 && (ach[0] == '^' || ach[0] == '_') && {
                let mut k = 1; while k < ach.len() && ach[k].is_ascii_digit() { k += 1; }
                k < ach.len() && ach[k] == '/' && { let mut e = k + 1; while e < ach.len() && ach[e].is_ascii_digit() { e += 1; } e == ach.len() }
            };
            if micro {
                let slash = ach.iter().position(|c| *c == '/').unwrap();
                let num_s: String = ach[1..slash].iter().collect();
                let den_s: String = ach[slash + 1..].iter().collect();
                let num: i128 = if num_s.is_empty() { 1 } else { num_s.parse().unwrap_or(1) };
                let den: i128 = if den_s.is_empty() { 2 } else { den_s.parse().unwrap_or(2) };
                let mut c = round_half_even_f64(100.0 * num as f64 / den.max(1) as f64) as i128 * if ach[0] == '^' { 1 } else { -1 };
                if c.abs() > 1200 {
                    self.warn(&format!("microtone {}{} of {:+} cents is limited to 1200 cents", accs, letter, c));
                    c = c.clamp(-1200, 1200);
                }
                if c.abs() > MAX_PLAYED_CENTS {
                    self.warn(&format!("microtone {}{} is {:+} cents; rsn2midi plays at most {} cents, so the MIDI pitch will differ", accs, letter, c, MAX_PLAYED_CENTS));
                }
                alt = Some(0); cents = Some(c);
            } else {
                alt = Some(abc_acc(accs)); cents = Some(0);
            }
        }
        APitch { letter: l, octave, acc: alt, cents, tie: false }
    }
    fn unit_for(&mut self, vid: &str) -> F {
        let cur = self.voices.get(vid).unwrap().unit;
        if let Some(u) = cur { return u; }
        let u = self.unit.unwrap_or_else(|| default_unit(&self.meter.clone().unwrap_or(("4/4".to_string(), Some(F::one())))));
        self.voices.get_mut(vid).unwrap().unit = Some(u);
        u
    }
    fn meter_for(&self, vid: &str) -> Meter {
        if let Some(m) = &self.voices.get(vid).unwrap().meter { return m.clone(); }
        if let Some(m) = &self.meter { return m.clone(); }
        ("4/4".to_string(), Some(F::one()))
    }
    fn last_item_idx(&self, vid: &str) -> Option<usize> {
        for (idx, x) in self.voices.get(vid).unwrap().stream.iter().enumerate().rev() {
            match x { StreamItem::Item(_) => return Some(idx), StreamItem::Bar(_) => return None, _ => continue }
        }
        None
    }
    fn flush_bar_end_marks(&mut self, vid: &str, st: &mut PState) {
        let is_bar_end = |c: &str| -> bool {
            if c == "fine" || c == "tocoda" || c == "fermata" { return true; }
            for p in ["dc", "ds"] {
                if c == p { return true; }
                if let Some(rest) = c.strip_prefix(p) {
                    if rest.starts_with('.') {
                        let mut s = rest;
                        let mut ok = true;
                        while !s.is_empty() {
                            if !s.starts_with('.') { ok = false; break; }
                            let mut e = 1; let ch: Vec<char> = s.chars().collect();
                            while e < ch.len() && ch[e].is_ascii_lowercase() { e += 1; }
                            if e == 1 { ok = false; break; }
                            s = &s[e..];
                        }
                        if ok { return true; }
                    }
                }
            }
            false
        };
        let marks: Vec<String> = st.cmds.iter().filter(|c| is_bar_end(c)).cloned().collect();
        if marks.is_empty() { return; }
        let at = { let v = &self.voices.get(vid).unwrap();
            let mut found = None;
            for (idx, x) in v.stream.iter().enumerate().rev() { if matches!(x, StreamItem::Item(_)) { found = Some(idx); break; } }
            found };
        let Some(at) = at else { return; };
        st.cmds.retain(|c| !marks.contains(c));
        let stream = &mut self.voices.get_mut(vid).unwrap().stream;
        let mut target = at;
        if let StreamItem::Item(item) = &mut stream[at] {
            if item.kind == ItemKind::MRest && item.count > 1 {
                item.count -= 1;
                let mut ni = AItem::new(ItemKind::MRest); ni.count = 1; ni.line = item.line;
                stream.insert(at + 1, StreamItem::Item(ni));
                target = at + 1;
            }
        }
        if let StreamItem::Item(item2) = &mut stream[target] { item2.cmds.extend(marks.iter().cloned()); }
    }
    fn add_bar(&mut self, vid: &str, st: &mut PState, bar: ABar) {
        self.flush_bar_end_marks(vid, st);
        st.layer = 0;
        self.voices.get_mut(vid).unwrap().stream.push(StreamItem::Bar(bar));
    }    fn add_item(&mut self, vid: &str, st: &mut PState, item: &mut AItem) {
        item.line = self.lineno;
        item.id = self.next_item_id; self.next_item_id += 1;
        if matches!(item.kind, ItemKind::Note | ItemKind::Rest | ItemKind::Space) {
            if let Some(b) = st.broken.take() { item.dur *= b; }
            if let Some((rem, factor, tid)) = st.tuplet {
                item.dur *= factor; item.tuplet = Some(tid);
                let rem2 = rem - 1;
                st.tuplet = if rem2 <= 0 { None } else { Some((rem2, factor, tid)) };
            }
        }
        item.arts = std::mem::take(&mut st.arts);
        item.cmds = std::mem::take(&mut st.cmds);
        item.texts = std::mem::take(&mut st.texts);
        item.chords = std::mem::take(&mut st.chords);
        item.slur_open = st.slur;
        if item.kind == ItemKind::Note { item.grace = st.grace.take(); }
        st.slur = 0;
        let it = item.clone();
        self.voices.get_mut(vid).unwrap().stream.push(StreamItem::Item(it));
    }
    fn parse_volta_at(chars: &[char], mut i: usize) -> Option<(Vec<i128>, usize)> {
        if i < chars.len() && chars[i] == '[' { i += 1; }
        let start = i;
        let mut j = i;
        let readnum = |chars: &[char], mut j: usize| -> Option<(i128, usize)> {
            let s = j; while j < chars.len() && chars[j].is_ascii_digit() { j += 1; }
            if j == s { None } else { Some((chars[s..j].iter().collect::<String>().parse().ok()?, j)) }
        };
        let (_, nj) = readnum(chars, j)?; j = nj;
        loop {
            if j < chars.len() && (chars[j] == ',' || chars[j] == '-') {
                if let Some((_, nj)) = readnum(chars, j + 1) { j = nj; continue; }
            }
            break;
        }
        let s: String = chars[start..j].iter().collect();
        Some((expand_volta(&s), j))
    }
    fn bar_token(&mut self, chars: &[char], i: usize, vid: &str, st: &mut PState) -> usize {
        // regex (?:\[\||:*\|+\]?|\|*\]|::+)(?::*)
        let mut end: Option<usize> = None;
        if i + 1 < chars.len() && chars[i] == '[' && chars[i + 1] == '|' {
            let mut e = i + 2; while e < chars.len() && chars[e] == ':' { e += 1; }
            end = Some(e);
        } else {
            let mut j = i;
            while j < chars.len() && chars[j] == ':' { j += 1; }
            let colons = j - i;
            let pstart = j;
            while j < chars.len() && chars[j] == '|' { j += 1; }
            if j > pstart {
                if j < chars.len() && chars[j] == ']' { j += 1; }
                while j < chars.len() && chars[j] == ':' { j += 1; }
                end = Some(j);
            } else if colons >= 2 {
                end = Some(j); // ::+ (trailing colons already consumed)
            } else if i < chars.len() && chars[i] == ']' {
                let mut e = i + 1; while e < chars.len() && chars[e] == ':' { e += 1; }
                end = Some(e);
            }
        }
        let Some(mut j) = end else { return i + 1; };
        if j == i { return i + 1; }
        let tok: String = chars[i..j].iter().collect();
        let tlen = tok.chars().count() as i128;
        let mut lead = tlen - tok.trim_start_matches(':').chars().count() as i128;
        let mut trail = tlen - tok.trim_end_matches(':').chars().count() as i128;
        if tok.trim_matches(':').is_empty() && tlen >= 2 { lead = tlen - tlen / 2; trail = tlen / 2; }
        let mut bar = ABar::default();
        bar.end_repeat = if lead > 0 { lead + 1 } else { 0 };
        bar.start_repeat = trail > 0;
        bar.start_passes = if trail > 0 { trail + 1 } else { 0 };
        let core = tok.trim_matches(':');
        if core.contains(']') || core == "[|" { bar.kind = if core.ends_with(']') { "|]".to_string() } else { "||".to_string() }; }
        else if core.matches('|').count() >= 2 { bar.kind = "||".to_string(); }
        if let Some((volta, nj)) = Self::parse_volta_at(chars, j) { bar.volta = Some(volta); j = nj; }
        self.add_bar(vid, st, bar);
        j
    }
    fn chord(&mut self, chars: &[char], i: usize, vid: &str, st: &mut PState) -> usize {
        let mut j = i + 1;
        let mut pitches: Vec<APitch> = vec![];
        let mut first_mult: Option<F> = None;
        while j < chars.len() && chars[j] != ']' {
            if let Some((acc, letter, octs, nj)) = parse_note_re(chars, j) {
                let p = self.make_pitch(&acc, letter, &octs);
                let (mult, nj2) = parse_length(chars, nj);
                if first_mult.is_none() { first_mult = Some(mult); }
                let mut p = p;
                let mut jj = nj2;
                if jj < chars.len() && chars[jj] == '-' { p.tie = true; jj += 1; }
                pitches.push(p); j = jj; continue;
            }
            if chars[j] == '!' {
                if let Some(k) = chars[j + 1..].iter().position(|c| *c == '!') {
                    let k = j + 1 + k;
                    let name: String = chars[j + 1..k].iter().collect();
                    self.decoration(&name, st);
                    j = k + 1; continue;
                }
            }
            if self.user_decos.contains_key(&chars[j]) {
                let d = self.user_decos.get(&chars[j]).unwrap().clone();
                self.decoration(&d, st);
            } else if SHORTCUTS.contains(chars[j]) {
                let d = chars[j].to_string(); self.decoration(&d, st);
            }
            j += 1;
        }
        if j >= chars.len() { self.warn("unterminated chord"); return chars.len(); }
        let (mult, mut j2) = parse_length(chars, j + 1);
        let _ = &mut j2;
        if pitches.is_empty() { return j2; }
        let unit = self.unit_for(vid);
        let mut item = AItem::new(ItemKind::Note);
        item.tie = pitches.iter().all(|p| p.tie);
        item.pitches = pitches;
        item.dur = unit * first_mult.unwrap_or(F::one()) * mult;
        self.add_item(vid, st, &mut item);
        j2
    }    fn music_line(&mut self, line: &str) {
        let cont = line.trim_end().ends_with('\\');
        let s_owned: String = if cont { line.trim_end().trim_end_matches('\\').to_string() } else { line.to_string() };
        // Python: s.rstrip()[:-1] removes the backslash after rstrip; above reimpl: trim_end then remove one trailing backslash (if present after trim) -- equivalent
        let s_owned = if cont { let t = line.trim_end(); t[..t.len() - 1].to_string() } else { s_owned };
        let chars: Vec<char> = s_owned.chars().collect();
        let n = chars.len();
        let mut vid = self.current_id();
        let mut st: PState = std::mem::take(&mut self.voices.get_mut(&vid).unwrap().st);
        let mut i = 0usize;
        while i < n {
            let c = chars[i];
            if c.is_whitespace() || c == '\u{60}' || c == '$' || c == 'y' { i += 1; continue; }
            if c == '&' {
                if (i + 1 < n && chars[i + 1] == ')') || (i > 0 && chars[i - 1] == '(') { self.warn("multi-bar overlays (&...&) are not supported; read as a one-bar overlay"); }
                st.layer += 1;
                st.broken = None; st.tuplet = None;
                self.voices.get_mut(&vid).unwrap().stream.push(StreamItem::Overlay(st.layer));
                i += 1; continue;
            }
            if c == '"' {
                match chars[i + 1..].iter().position(|x| *x == '"') {
                    None => { self.warn("unterminated quoted string"); break; }
                    Some(p) => {
                        let j = i + 1 + p;
                        let txt: String = chars[i + 1..j].iter().collect();
                        i = j + 1;
                        if !txt.is_empty() && "^_<>@".contains(txt.chars().next().unwrap()) {
                            let place = if txt.starts_with('_') { "_" } else { "^" };
                            let body2 = txt[1..].replace('$', "\u{ff04}");
                            if body2 != txt[1..] { self.warn(&format!("'$' would be read as an RSN motif reference; written as '\u{ff04}' in {}", py_repr(txt[1..].trim()))); }
                            st.texts.push(format!("{}{}", place, rsn_string(&body2)));
                        } else if !txt.is_empty() {
                            let body2 = txt.replace('$', "\u{ff04}");
                            if body2 != txt { self.warn(&format!("'$' would be read as an RSN motif reference; written as '\u{ff04}' in {}", py_repr(txt.trim()))); }
                            st.chords.push(body2);
                        }
                        continue;
                    }
                }
            }
            if (c == '!' || c == '+') && (c == '!' || { // \+[A-Za-z.()<>0-9-]+\+
                let mut j = i + 1; let mut ok = false;
                while j < n && (chars[j].is_ascii_alphanumeric() || ".()<>-".contains(chars[j])) { j += 1; }
                if j > i + 1 && j < n && chars[j] == '+' { ok = true; }
                ok }) {
                match chars[i + 1..].iter().position(|x| *x == c) {
                    None => { i += 1; continue; }
                    Some(p) => {
                        let j = i + 1 + p;
                        let name: String = chars[i + 1..j].iter().collect();
                        self.decoration(&name, &mut st);
                        i = j + 1; continue;
                    }
                }
            }
            if c == '[' {
                // inline field \[([A-Za-z]):([^\]]*)\]
                let inline_field: Option<(String, String, usize)> = if i + 3 < n && chars[i + 1].is_ascii_alphabetic() && chars[i + 2] == ':' {
                    match chars[i + 3..].iter().position(|x| *x == ']') {
                        Some(p) => Some((chars[i + 1].to_string(), chars[i + 3..i + 3 + p].iter().collect(), i + 3 + p + 1)),
                        None => None,
                    }
                } else { None };
                if let Some((k, v, nj)) = inline_field {
                    let is_v = k == "V";
                    self.field(&k, &v, true);
                    if is_v {
                        self.voices.get_mut(&vid).unwrap().st = st;
                        vid = self.current_id();
                        st = std::mem::take(&mut self.voices.get_mut(&vid).unwrap().st);
                    }
                    i = nj; continue;
                }
                if i + 1 < n && chars[i + 1].is_ascii_digit() {
                    if let Some((volta, nj)) = Self::parse_volta_no_bracket(&chars, i + 1) {
                        let mut bar = ABar::default(); bar.volta = Some(volta);
                        self.add_bar(&vid.clone(), &mut st, bar);
                        i = nj; continue;
                    }
                }
                if i + 1 < n && chars[i + 1] == '|' { i = self.bar_token(&chars.clone(), i, &vid.clone(), &mut st); continue; }
                let vid2 = vid.clone();
                i = self.chord(&chars.clone(), i, &vid2, &mut st);
                continue;
            }
            if c == '|' || (c == ':' && i + 1 < n && (chars[i + 1] == '|' || chars[i + 1] == ':')) || (c == '.' && chars[i..].starts_with(&['.', '|'])) {
                if c == '.' { i += 1; }
                let vid2 = vid.clone();
                i = self.bar_token(&chars.clone(), i, &vid2, &mut st);
                continue;
            }            if c == '{' {
                match chars[i + 1..].iter().position(|x| *x == '}') {
                    None => { self.warn("unterminated grace notes"); break; }
                    Some(p) => {
                        let j = i + 1 + p;
                        let body: Vec<char> = chars[i + 1..j].to_vec();
                        let kind = if !body.is_empty() && body[0] == '/' { "acc" } else { "grace" };
                        let mut pitches: Vec<APitch> = vec![];
                        let mut k = if kind == "acc" { 1 } else { 0 };
                        while k < body.len() {
                            if let Some((acc, letter, octs, nj)) = parse_note_re(&body, k) {
                                pitches.push(self.make_pitch(&acc, letter, &octs));
                                let (_, nj2) = parse_length(&body, nj);
                                k = nj2;
                            } else { k += 1; }
                        }
                        if !pitches.is_empty() { st.grace = Some((kind.to_string(), pitches)); }
                        i = j + 1; continue;
                    }
                }
            }
            if c == '(' {
                // \((\d+)(?::(\d*))?(?::(\d*))?
                let tup: Option<(i128, Option<i128>, Option<i128>, usize, String)> = {
                    let mut j = i + 1; let mut ds = String::new();
                    while j < n && chars[j].is_ascii_digit() { ds.push(chars[j]); j += 1; }
                    if ds.is_empty() { None } else {
                        let mut groups: Vec<Option<i128>> = vec![];
                        let mut jj = j;
                        for _ in 0..2 {
                            if jj < n && chars[jj] == ':' {
                                jj += 1; let mut g = String::new();
                                while jj < n && chars[jj].is_ascii_digit() { g.push(chars[jj]); jj += 1; }
                                groups.push(if g.is_empty() { None } else { Some(g.parse().unwrap_or(0)) });
                            } else { groups.push(None); break; }
                        }
                        while groups.len() < 2 { groups.push(None); }
                        let text: String = chars[i..jj].iter().collect();
                        Some((ds.parse().unwrap_or(0), groups[0], groups[1], jj, text))
                    }
                };
                if let Some((p0, q0, r0, nj, text)) = tup {
                    let trunc9 = |x: Option<i128>| x.map(|v| if v.to_string().len() > 9 { v.to_string()[..9].parse().unwrap_or(0) } else { v });
                    let p = trunc9(Some(p0)).unwrap();
                    let qv = trunc9(q0); let rv = trunc9(r0);
                    let r = rv.unwrap_or(p);
                    let bad = !(1..=MAX_TUPLET).contains(&p) || r == 0 || if qv.is_none() { p == 1 } else { !(1..=MAX_TUPLET).contains(&qv.unwrap()) };
                    if bad {
                        let t20: String = text.chars().take(20).collect();
                        self.warn(&format!("bad tuplet {} is ignored; its notes keep their written lengths", py_repr(&t20)));
                        st.tuplet = None; i = nj; continue;
                    }
                    let q = match qv {
                        Some(q) => q,
                        None => {
                            let meter = self.meter_for(&vid);
                            let compound = meter.1.is_some() && meter.0.split('/').next().map(|s| s == "6" || s == "9" || s == "12").unwrap_or(false);
                            match p { 2 => 3, 3 => 2, 4 => 3, 6 => 2, 8 => 3, _ => if compound { 3 } else { 2 } }
                        }
                    };
                    st.tuplet_id += 1;
                    st.tuplet = Some((r, F::new(q, p), st.tuplet_id));
                    i = nj; continue;
                }
                st.slur += 1; i += 1; continue;
            }
            if c == ')' {
                if let Some(idx) = self.last_item_idx(&vid) {
                    if let StreamItem::Item(it) = &mut self.voices.get_mut(&vid).unwrap().stream[idx] { it.slur_close += 1; }
                }
                i += 1; continue;
            }
            if c == '-' {
                if let Some(idx) = self.last_item_idx(&vid) {
                    if let StreamItem::Item(it) = &mut self.voices.get_mut(&vid).unwrap().stream[idx] {
                        if it.kind == ItemKind::Note { it.tie = true; for p in it.pitches.iter_mut() { p.tie = true; } }
                    }
                }
                i += 1; continue;
            }
            if c == '<' || c == '>' {
                let mut j = i; while j < n && chars[j] == c { j += 1; }
                let k = (j - i) as u32;
                if let Some(idx) = self.last_item_idx(&vid) {
                    let big = F::int(2) - F::new(1, 2i128.pow(k));
                    let small = F::new(1, 2i128.pow(k));
                    if let StreamItem::Item(it) = &mut self.voices.get_mut(&vid).unwrap().stream[idx] {
                        if c == '>' { it.dur *= big; st.broken = Some(small); }
                        else { it.dur *= small; st.broken = Some(big); }
                    }
                }
                i = j; continue;
            }
            if self.user_decos.contains_key(&c) {
                let d = self.user_decos.get(&c).unwrap().clone();
                self.decoration(&d, &mut st);
                i += 1; continue;
            }
            if SHORTCUTS.contains(c) {
                let d = c.to_string(); self.decoration(&d, &mut st);
                i += 1; continue;
            }
            if let Some((acc, letter, octs, nj)) = parse_note_re(&chars, i) {
                let p = self.make_pitch(&acc, letter, &octs);
                let (mult, nj2) = parse_length(&chars, nj);
                let unit = self.unit_for(&vid.clone());
                let mut item = AItem::new(ItemKind::Note);
                item.pitches = vec![p]; item.dur = unit * mult;
                self.add_item(&vid.clone(), &mut st, &mut item);
                i = nj2; continue;
            }
            if c == 'z' || c == 'x' {
                let (mult, nj) = parse_length(&chars, i + 1);
                let unit = self.unit_for(&vid.clone());
                let mut item = AItem::new(if c == 'z' { ItemKind::Rest } else { ItemKind::Space });
                item.dur = unit * mult;
                self.add_item(&vid.clone(), &mut st, &mut item);
                i = nj; continue;
            }
            if c == 'Z' || c == 'X' {
                let mut j = i + 1; let mut ds = String::new();
                while j < n && chars[j].is_ascii_digit() { ds.push(chars[j]); j += 1; }
                let cnt: i128 = if ds.is_empty() { 1 } else { ds.parse().unwrap_or(1) };
                let mut item = AItem::new(ItemKind::MRest);
                item.count = cnt.max(1);
                self.add_item(&vid.clone(), &mut st, &mut item);
                i = j; continue;
            }
            if c == '*' || c == '\\' { i += 1; continue; }
            self.warn(&format!("skipped unknown character {}", py_repr(&c.to_string())));
            i += 1;
        }
        self.voices.get_mut(&vid).unwrap().st = st;
        if !cont {
            // flush_bar_end_marks then Eol (st now in voice; take again to pass)
            let mut st2: PState = std::mem::take(&mut self.voices.get_mut(&vid).unwrap().st);
            self.flush_bar_end_marks(&vid.clone(), &mut st2);
            self.voices.get_mut(&vid).unwrap().st = st2;
            self.voices.get_mut(&vid).unwrap().stream.push(StreamItem::Eol);
        }
    }
    fn parse_volta_no_bracket(chars: &[char], i: usize) -> Option<(Vec<i128>, usize)> {
        // chars[i] is first digit; pattern (\d+(?:[,\-]\d+)*)
        let mut j = i;
        while j < chars.len() && chars[j].is_ascii_digit() { j += 1; }
        if j == i { return None; }
        loop {
            if j < chars.len() && (chars[j] == ',' || chars[j] == '-') {
                let mut k = j + 1;
                if k < chars.len() && chars[k].is_ascii_digit() { while k < chars.len() && chars[k].is_ascii_digit() { k += 1; } j = k; continue; }
            }
            break;
        }
        Some((expand_volta(&chars[i..j].iter().collect::<String>()), j))
    }
}// ---------------- VoiceWriter ----------------
#[derive(Clone, Debug)]
pub enum OutEvent { Key(Vec<i128>, Option<String>), Tempo(String), Meter(Meter) }
#[derive(Clone, Debug)]
pub enum BuildItem { Item(AItem), Ev(OutEvent) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MarkKind { Note, Grace, Tie, Open, Close, Dyn, Key }
#[derive(Clone, Debug)]
pub struct Mark {
    pub kind: MarkKind, pub at: F, pub line: i128, pub item_id: i64, pub text: String,
    pub pitch: Option<APitch>, pub dur: F, pub tie: bool, pub notes: Vec<usize>,
    pub closed: bool, pub cmd: String, pub alts: Option<Vec<i128>>,
    pub alt: i128, pub cents: i128, pub octave: i128, pub midi: i128,
    pub added: bool, pub caution: bool,
}
impl Mark {
    fn new(kind: MarkKind, at: F, line: i128, item_id: i64) -> Self {
        Mark { kind, at, line, item_id, text: String::new(), pitch: None, dur: F::zero(), tie: false, notes: vec![], closed: false, cmd: String::new(), alts: None, alt: 0, cents: 0, octave: 0, midi: 0, added: false, caution: false }
    }
    pub fn spelled(&self) -> bool {
        self.added || (self.pitch.as_ref().map(|p| p.acc.is_some() && p.cents.unwrap_or(0) == 0).unwrap_or(false))
    }
}
#[derive(Clone, Debug, Default)]
pub struct OutBar {
    pub tokens: Vec<String>, pub length: Option<F>, pub chords: Vec<(F, String)>,
    pub time_text: Option<String>, pub events: Vec<OutEvent>, pub is_rest: bool,
    pub single_rest: bool, pub abs_tokens: Option<Vec<String>>,
    pub overlays: BTreeMap<i128, Vec<String>>, pub len_token: Option<String>,
    pub marks: BTreeMap<i128, Vec<usize>>, pub keys: Option<Vec<i128>>,
}
#[derive(Clone, Debug)]
pub enum LyricEntry { Syl(String, bool, bool), Hold, Skip, Bar }
pub struct VoiceWriter {
    pub v: Voice, pub key_alts: Vec<i128>, pub key_text: String, pub meter: Meter,
    pub bars: Vec<OutBar>, pub boundaries: Vec<ABar>, pub lines_end: Vec<usize>,
    pub lyric_slots: Vec<Vec<(usize, i64)>>,
    pub lyrics: HashMap<i128, HashMap<usize, Vec<(LyricEntry, i64)>>>,
    pub placed: Vec<Mark>, pub carry_events: Vec<OutEvent>, pub verse: i128,
    pub tied_into: HashMap<i64, bool>,
}
const HAIRPINS: [&str; 2] = ["<", ">"];
fn is_hairpin(c: &str) -> bool { HAIRPINS.contains(&c) }
fn is_hairpin_end(c: &str) -> bool { matches!(c, "!" | "pppp" | "ppp" | "pp" | "p" | "mp" | "mf" | "f" | "ff" | "fff" | "ffff" | "fp" | "sfp") }
impl VoiceWriter {
    pub fn new(tp: &TuneParser, v: Voice) -> Self {
        let key = tp.key.clone().unwrap_or((vec![0; 7], "C".to_string()));
        let meter = v.meter.clone().or_else(|| tp.meter.clone()).unwrap_or(("4/4".to_string(), Some(F::one())));
        VoiceWriter { v, key_alts: key.0, key_text: key.1, meter, bars: vec![], boundaries: vec![ABar::default()], lines_end: vec![], lyric_slots: vec![], lyrics: HashMap::new(), placed: vec![], carry_events: vec![], verse: 0, tied_into: HashMap::new() }
    }
    fn mark(&mut self, marks: &mut Vec<usize>, m: Mark) -> String {
        marks.push(self.placed.len());
        self.placed.push(m);
        format!("\u{1}{}\u{1}", self.placed.len() - 1)
    }
    fn warn_at(tp: &mut TuneParser, line: i128, msg: &str) {
        let keep = tp.lineno;
        if line != 0 { tp.lineno = line; }
        tp.warn(msg);
        tp.lineno = keep;
    }
    pub fn mode(durs: &[F]) -> Option<F> {
        let durs: Vec<F> = durs.iter().cloned().filter(|d| *d > F::zero()).collect();
        if durs.is_empty() { return None; }
        let mut counts: HashMap<F, i128> = HashMap::new();
        for d in &durs { *counts.entry(*d).or_insert(0) += 1; }
        let whole: Vec<F> = counts.keys().cloned().filter(|u| durs.iter().all(|d| (*d / *u).den == 1) && *durs.iter().max().unwrap() / *u <= F::int(16)).collect();
        if !whole.is_empty() {
            return whole.into_iter().max_by(|a, b| (counts[a], *a).cmp(&(counts[b], *b)));
        }
        let mut g = durs[0];
        for d in &durs[1..] {
            let num = gcd_int(g.num * d.den, d.num * g.den);
            g = F::new(num, g.den * d.den);
        }
        if *durs.iter().max().unwrap() / g <= F::int(16) { return Some(g); }
        let best = *counts.values().max().unwrap();
        counts.iter().filter(|(_, n)| **n == best).map(|(d, _)| *d).min()
    }
    pub fn weight(w: F) -> String {
        if w == F::one() { return String::new(); }
        if w.den == 1 { return format!("@{}", w.num); }
        let mut d = w.den;
        while d % 2 == 0 { d /= 2; }
        while d % 5 == 0 { d /= 5; }
        if d == 1 && w.den <= 1000 { return format!("@{}", py_g(w.to_f64())); }
        format!("@{}/{}", w.num, w.den)
    }    fn event_token(&mut self, ev: &OutEvent, marks: &mut Vec<usize>, at: F) -> String {
        match ev {
            OutEvent::Key(alts, text) => {
                let mut m = Mark::new(MarkKind::Key, at, 0, 0);
                m.alts = Some(alts.clone());
                self.mark(marks, m);
                format!("\\key {}", text.clone().unwrap_or_default())
            }
            OutEvent::Tempo(s) => format!("\\tempo {}", s),
            OutEvent::Meter(_) => String::new(),
        }
    }
    fn command_text(&mut self, it: &AItem, marks: &mut Vec<usize>, at: F) -> String {
        let mut out = String::new();
        for c in &it.cmds {
            if is_hairpin(c) || is_hairpin_end(c) {
                let mut m = Mark::new(MarkKind::Dyn, at, it.line, it.id);
                m.text = format!("\\{}", c); m.cmd = c.clone();
                out += &self.mark(marks, m);
                if c == "fp" || c == "sfp" {
                    let mut m2 = Mark::new(MarkKind::Dyn, at + F::new(1, 4096), it.line, it.id);
                    m2.cmd = "p".to_string();
                    self.mark(marks, m2);
                }
            } else { out += &format!("\\{}", c); }
        }
        out
    }
    fn item_tokens(&mut self, it: &AItem, w: &str, marks: &mut Vec<usize>, at: F) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        if let Some((kind, gp)) = &it.grace {
            if it.kind == ItemKind::Note {
                let mut toks: Vec<String> = vec![];
                for p in gp {
                    let mut m = Mark::new(MarkKind::Grace, at, it.line, it.id);
                    m.pitch = Some(p.clone());
                    toks.push(self.mark(marks, m));
                }
                out.push(format!("\\{}[{}]", kind, toks.join(" ")));
            }
        }
        let mut opens = String::new();
        for _ in 0..it.slur_open { opens += &self.mark(marks, Mark::new(MarkKind::Open, at, it.line, it.id)); }
        let (core, tie_ph) = if it.kind == ItemKind::Note {
            let first = marks.len();
            let mut parts: Vec<String> = vec![];
            for p in &it.pitches {
                let mut m = Mark::new(MarkKind::Note, at, it.line, it.id);
                m.pitch = Some(p.clone()); m.dur = it.dur; m.tie = p.tie;
                parts.push(self.mark(marks, m));
            }
            let core = if parts.len() == 1 { parts[0].clone() } else { format!("[{}]", parts.join(",")) };
            let mut tm = Mark::new(MarkKind::Tie, at, it.line, it.id);
            tm.notes = marks[first..].to_vec();
            let ph = self.mark(marks, tm);
            (core, ph)
        } else {
            (if it.kind == ItemKind::Rest { "r".to_string() } else { "s".to_string() }, String::new())
        };
        let mut tok = format!("{}{}{}{}", opens, core, w, tie_ph);
        tok += &it.arts.join("");
        tok += &it.texts.join("");
        tok += &self.command_text(it, marks, at);
        for _ in 0..it.slur_close { tok += &self.mark(marks, Mark::new(MarkKind::Close, at, it.line, it.id)); }
        out.push(tok);
        out
    }
    fn render_bar(&mut self, tp: &mut TuneParser, bar: &mut OutBar, items: &[BuildItem], marks: &mut Vec<usize>) {
        enum Group { Item(AItem), Tuplet(Vec<AItem>), Event(OutEvent) }
        let mut groups: Vec<(Group, F)> = vec![];
        let mut k = 0usize;
        while k < items.len() {
            match &items[k] {
                BuildItem::Ev(ev) => { groups.push((Group::Event(ev.clone()), F::zero())); k += 1; }
                BuildItem::Item(it) => {
                    if let Some(tid) = it.tuplet {
                        let mut members: Vec<AItem> = vec![];
                        while k < items.len() {
                            if let BuildItem::Item(m) = &items[k] { if m.tuplet == Some(tid) { members.push(m.clone()); k += 1; continue; } }
                            break;
                        }
                        let d: F = members.iter().map(|m| m.dur).sum();
                        groups.push((Group::Tuplet(members), d));
                    } else { groups.push((Group::Item(it.clone()), it.dur)); k += 1; }
                }
            }
        }
        let durs: Vec<F> = groups.iter().filter(|(g, _)| !matches!(g, Group::Event(_))).map(|(_, d)| *d).filter(|d| *d > F::zero()).collect();
        bar.length = Some(durs.iter().cloned().sum());
        let unit = Self::mode(&durs);
        let mut tokens: Vec<String> = vec![];
        let mut abs_tokens: Option<Vec<String>> = Some(vec![]);
        let mut offset = F::zero();
        for (kind, d) in &groups {
            match kind {
                Group::Event(ev) => {
                    let t = self.event_token(ev, marks, offset);
                    tokens.push(t.clone());
                    if let Some(a) = &mut abs_tokens { a.push(t); }
                }
                Group::Item(it) => {
                    if !it.chords.is_empty() { bar.chords.push((offset, it.chords.last().unwrap().clone())); }
                    let w = unit.map(|u| Self::weight(*d / u)).unwrap_or_default();
                    let raw = self.item_tokens(it, SENTINEL, marks, offset);
                    for t in &raw { tokens.push(t.replace(SENTINEL, &w)); }
                    let a = abs_duration(*d);
                    match (&mut abs_tokens, &a) {
                        (Some(av), Some(ad)) => { for t in &raw { av.push(t.replace(SENTINEL, ad)); } }
                        _ => abs_tokens = None,
                    }
                }
                Group::Tuplet(members) => {
                    let inner_unit = Self::mode(&members.iter().map(|m| m.dur).collect::<Vec<_>>());
                    let mut inner: Vec<String> = vec![];
                    let mut inner_off = offset;
                    for m in members {
                        if !m.chords.is_empty() { bar.chords.push((inner_off, m.chords.last().unwrap().clone())); }
                        let w = inner_unit.map(|u| Self::weight(m.dur / u)).unwrap_or_default();
                        inner.extend(self.item_tokens(m, &w, marks, inner_off));
                        inner_off += m.dur;
                    }
                    let w = unit.map(|u| Self::weight(*d / u)).unwrap_or_default();
                    tokens.push(format!("[{}]{}", inner.join(" "), w));
                    abs_tokens = None;
                }
            }
            offset += *d;
        }
        let _ = tp;
        bar.single_rest = groups.len() == 1 && matches!(&groups[0].0, Group::Item(it) if it.kind == ItemKind::Rest && it.cmds.is_empty() && it.texts.is_empty() && it.arts.is_empty());
        bar.tokens = tokens;
        bar.abs_tokens = abs_tokens;
    }
    fn render_overlay(&mut self, tp: &mut TuneParser, bar: &mut OutBar, n: i128, items_in: Vec<AItem>) {
        let mut items = items_in;
        let length: F = items.iter().map(|it| it.dur).sum();
        if let Some(bl) = bar.length {
            if bl > F::zero() && length > bl {
                tp.warn(&format!("overlay is longer than its bar ({} > {}); overlay dropped", length, bl));
                return;
            }
        }
        if let Some(bl) = bar.length {
            if bl > F::zero() && length < bl {
                let mut sp = AItem::new(ItemKind::Space); sp.dur = bl - length;
                items.push(sp);
            }
        }
        let build_items: Vec<BuildItem> = items.iter().cloned().map(BuildItem::Item).collect();
        let mut ob = OutBar::default();
        // marks for this layer live directly in bar.marks[n]
        let marks_key = n;
        let mut layer_marks: Vec<usize> = bar.marks.entry(marks_key).or_default().clone();
        self.render_bar(tp, &mut ob, &build_items, &mut layer_marks);
        bar.marks.insert(marks_key, layer_marks);
        bar.overlays.insert(n, ob.tokens);
    }    fn take_carry(&mut self) -> Vec<OutEvent> { std::mem::take(&mut self.carry_events) }
    fn close_bar(&mut self, tp: &mut TuneParser, cur: &mut OutBar, items_in_bar: &mut Vec<BuildItem>,
                 pending_events: &mut Vec<OutEvent>, boundary: ABar,
                 overlay_items: &mut HashMap<i128, Vec<AItem>>, layer: &mut i128) {
        let overlays = std::mem::take(overlay_items);
        *layer = 0;
        let has_item = items_in_bar.iter().any(|x| matches!(x, BuildItem::Item(_)));
        if !has_item {
            if !overlays.is_empty() { tp.warn("overlay in a bar with no notes; overlay dropped"); }
            for x in items_in_bar.drain(..) { if let BuildItem::Ev(ev) = x { cur.events.push(ev); } }
            self.boundaries.last_mut().unwrap().merge(&boundary);
            let mut evs = std::mem::take(pending_events);
            evs.extend(cur.events.drain(..));
            if !evs.is_empty() { self.carry_events.extend(evs); }
            *cur = OutBar::default();
            return;
        }
        let mrest_count = items_in_bar.iter().filter(|x| matches!(x, BuildItem::Item(it) if it.kind == ItemKind::MRest)).count();
        let mut items: Vec<BuildItem> = items_in_bar.drain(..).collect();
        if mrest_count > 0 {
            for x in items.iter() { if let BuildItem::Ev(ev) = x { cur.events.push(ev.clone()); } }
            items.retain(|x| matches!(x, BuildItem::Item(_)));
        }
        if mrest_count > 0 && mrest_count == items.len() {
            let mut cells: Vec<(String, Vec<usize>)> = vec![];
            for x in &items {
                if let BuildItem::Item(m) = x {
                    let mut marks: Vec<usize> = vec![];
                    let cmd = self.command_text(m, &mut marks, F::zero());
                    cells.push((format!("R{}{}", m.texts.join(""), cmd), marks));
                    for _ in 1..m.count { cells.push(("R".to_string(), vec![])); }
                }
            }
            let total = cells.len();
            for k in 0..total {
                let mut b = OutBar::default();
                b.tokens = vec![cells[k].0.clone()];
                b.length = None; b.is_rest = true;
                b.marks.insert(0, cells[k].1.clone());
                if k == 0 {
                    let mut evs = self.take_carry();
                    evs.extend(std::mem::take(&mut cur.events));
                    b.events = evs;
                    b.chords = vec![];
                }
                self.bars.push(b);
                if k + 1 < total { self.boundaries.push(ABar::default()); }
            }
            self.boundaries.push(boundary);
        } else {
            if mrest_count > 0 {
                tp.warn("multi-bar rest mixed with notes in one bar; rest dropped");
                items.retain(|x| !matches!(x, BuildItem::Item(it) if it.kind == ItemKind::MRest));
            }
            let mut evs = self.take_carry();
            evs.extend(std::mem::take(&mut cur.events));
            cur.events = evs;
            let mut marks0: Vec<usize> = cur.marks.get(&0).cloned().unwrap_or_default();
            self.render_bar(tp, cur, &items, &mut marks0);
            cur.marks.insert(0, marks0);
            let mut keys: Vec<i128> = overlays.keys().cloned().collect(); keys.sort();
            for n in keys { let its = overlays.get(&n).unwrap().clone(); self.render_overlay(tp, cur, n, its); }
            self.bars.push(std::mem::take(cur));
            self.boundaries.push(boundary);
        }
        *cur = OutBar::default();
        items_in_bar.clear();
    }
    pub fn build(&mut self, tp: &mut TuneParser) -> &mut Self {
        let mut cur = OutBar::default();
        let mut items_in_bar: Vec<BuildItem> = vec![];
        let mut line_slots: Vec<(usize, i64)> = vec![];
        let mut pending_events: Vec<OutEvent> = vec![];
        let mut overlay_items: HashMap<i128, Vec<AItem>> = HashMap::new();
        let mut layer: i128 = 0;
        let stream = self.v.stream.clone();
        for x in &stream {
            match x {
                StreamItem::Overlay(n) => { layer = *n; }
                StreamItem::Item(it) if layer != 0 => {
                    if it.kind != ItemKind::MRest { overlay_items.entry(layer).or_default().push(it.clone()); }
                }
                StreamItem::Item(it) => {
                    items_in_bar.push(BuildItem::Item(it.clone()));
                    if it.kind == ItemKind::Note { line_slots.push((self.bars.len(), it.id)); }
                }
                StreamItem::Bar(boundary) => {
                    let boundary = boundary.clone();
                    self.close_bar(tp, &mut cur, &mut items_in_bar, &mut pending_events, boundary, &mut overlay_items, &mut layer);
                }
                StreamItem::Event(AEvent::Key(alts, text)) => {
                    let ev = OutEvent::Key(alts.clone(), text.clone());
                    if !items_in_bar.is_empty() { items_in_bar.push(BuildItem::Ev(ev)); } else { cur.events.push(ev); }
                }
                StreamItem::Event(AEvent::Meter(m)) => {
                    if !items_in_bar.is_empty() { tp.warn("meter change inside a bar takes effect at the next bar"); }
                    cur.events.push(OutEvent::Meter(m.clone()));
                }
                StreamItem::Event(AEvent::Unit(u)) => { self.v.unit = Some(*u); }
                StreamItem::Event(AEvent::Tempo(raw)) => {
                    let unit = tp.unit.unwrap_or(F::new(1, 8));
                    let warns = std::cell::RefCell::new(Vec::<String>::new());
                    let val = { let w = |m: &str| warns.borrow_mut().push(m.to_string()); parse_tempo(raw, unit, &w).0 };
                    for m in warns.borrow().iter() { tp.warn(m); }
                    if let Some(val) = val {
                        let val2 = val.replace('$', "\u{ff04}");
                        if val2 != val { let s = val.trim().to_string(); tp.warn(&format!("'$' would be read as an RSN motif reference; written as '\u{ff04}' in {}", py_repr(&s))); }
                        let ev = OutEvent::Tempo(val2);
                        if !items_in_bar.is_empty() { items_in_bar.push(BuildItem::Ev(ev)); } else { cur.events.push(ev); }
                    }
                }
                StreamItem::Event(AEvent::Program) => {}
                StreamItem::Eol => {
                    if items_in_bar.is_empty() { let n = self.bars.len(); self.lines_end.push(n); }
                    if !line_slots.is_empty() { self.lyric_slots.push(std::mem::take(&mut line_slots)); self.verse = 0; }
                }
                StreamItem::Lyrics(text) => {
                    let slots: Vec<(usize, i64)> = self.lyric_slots.last().cloned().unwrap_or_default();
                    self.verse += 1;
                    let verse = self.verse;
                    self.place_lyrics(tp, text, &slots, verse);
                }
            }
        }
        if !items_in_bar.is_empty() {
            self.close_bar(tp, &mut cur, &mut items_in_bar, &mut pending_events, ABar::default(), &mut overlay_items, &mut layer);
        }
        if !line_slots.is_empty() { self.lyric_slots.push(line_slots); }
        if self.lines_end.is_empty() || *self.lines_end.last().unwrap() != self.bars.len() { let n = self.bars.len(); self.lines_end.push(n); }
        self
    }    fn in_time_order(&self, bar: &OutBar) -> Vec<usize> {
        let mut idxs: Vec<usize> = vec![];
        let mut keys: Vec<i128> = bar.marks.keys().cloned().collect(); keys.sort();
        for n in &keys { idxs.extend(bar.marks[n].iter().cloned()); }
        let placed = &self.placed;
        idxs.sort_by(|a, b| {
            let (ma, mb) = (&placed[*a], &placed[*b]);
            ma.at.cmp(&mb.at).then((ma.kind != MarkKind::Key).cmp(&(mb.kind != MarkKind::Key)))
        });
        idxs
    }
    fn sound_pitches(&mut self, tp: &mut TuneParser, before: &[i128]) {
        let mut keys: Vec<i128> = self.key_alts.clone();
        let mut ends: HashMap<i128, HashMap<(i128, usize, i128), (i128, i128)>> = HashMap::new();
        ends.insert(-1, HashMap::new());
        for k in 0..self.bars.len() {
            for e in self.bars[k].events.clone() {
                if let OutEvent::Key(alts, _) = e { keys = alts; }
            }
            self.bars[k].keys = Some(keys.clone());
            let layer_of: HashMap<usize, i128> = {
                let mut m = HashMap::new();
                for (n, ms) in &self.bars[k].marks { for id in ms { m.insert(*id, *n); } }
                m
            };
            let prev: HashMap<(i128, usize, i128), (i128, i128)> = ends.get(&before[k]).cloned().unwrap_or_default()
                .into_iter().map(|(place, v)| (place, v)).collect();
            let mut tied: HashMap<(i128, usize, i128), ((i128, i128), F)> = prev.into_iter().map(|(p, v)| (p, (v, F::zero()))).collect();
            let mut acc: HashMap<(usize, i128), (i128, i128)> = HashMap::new();
            let order = self.in_time_order_clone(k);
            for midx in order {
                if self.placed[midx].kind == MarkKind::Key {
                    if let Some(alts) = self.placed[midx].alts.clone() { keys = alts; }
                }
                if !matches!(self.placed[midx].kind, MarkKind::Note | MarkKind::Grace) { continue; }
                let p = self.placed[midx].pitch.clone().unwrap();
                let layer = layer_of.get(&midx).cloned().unwrap_or(0);
                let place = (p.letter, p.octave);
                let voice = (layer, p.letter, p.octave);
                let value: (i128, i128) = if let Some(a) = p.acc {
                    let v = (a, p.cents.unwrap_or(0));
                    acc.insert(place, v);
                    v
                } else if tied.contains_key(&voice) && tied[&voice].1 == self.placed[midx].at {
                    tied[&voice].0
                } else {
                    *acc.get(&place).unwrap_or(&(keys[p.letter], 0))
                };
                let playable = Self::playable_octave(p.letter, p.octave, value.0);
                let midi = 12 * (playable + 1) + SEMITONES[p.letter] + value.0;
                let line = self.placed[midx].line;
                let (alt_o, cents_o, oct_o, midi_o) = (value.0, value.1, playable, midi);
                let m = &mut self.placed[midx];
                m.alt = alt_o; m.cents = cents_o; m.octave = oct_o; m.midi = midi_o;
                if playable != p.octave {
                    Self::warn_at(tp, line, &format!("note {} in octave {} is outside the range RSN can write and play; moved to octave {}", LETTERS.chars().nth(p.letter).unwrap(), p.octave, playable));
                }
                if self.placed[midx].tie {
                    let end = self.placed[midx].at + self.placed[midx].dur;
                    tied.insert(voice, (value, end));
                }
            }
            let blen = self.bars[k].length.unwrap_or(F::zero());
            let mut e: HashMap<(i128, usize, i128), (i128, i128)> = HashMap::new();
            for (place, (v, end)) in tied { if end == blen { e.insert(place, v); } }
            ends.insert(k as i128, e);
        }
    }
    fn in_time_order_clone(&self, k: usize) -> Vec<usize> { let b = self.bars[k].clone(); self.in_time_order(&b) }
    fn playable_octave(letter: usize, octave: i128, alt: i128) -> i128 {
        let octave = octave.max(0);
        let semis = SEMITONES[letter] + alt;
        octave.min((127 - semis).div_euclid(12) - 1)
    }
    fn check_ties(&mut self, tp: &mut TuneParser, follows: &HashMap<usize, HashSet<usize>>) {
        let mut heads: HashSet<(usize, i128, F, i128)> = HashSet::new();
        for (k, b) in self.bars.iter().enumerate() {
            for (n, ms) in &b.marks { for id in ms { let m = &self.placed[*id]; if m.kind == MarkKind::Note { heads.insert((k, *n, m.at, m.midi)); } } }
        }
        for k in 0..self.bars.len() {
            let blen = self.bars[k].length.unwrap_or(F::zero());
            let layer_keys: Vec<i128> = self.bars[k].marks.keys().cloned().collect();
            for n in layer_keys {
                let ids = self.bars[k].marks[&n].clone();
                for id in ids {
                    if !self.placed[id].tie { continue; }
                    let (end, midi, line, letter, octave) = { let m = &self.placed[id]; (m.at + m.dur, m.midi, m.line, m.pitch.as_ref().unwrap().letter, m.octave) };
                    let mut newtie = self.placed[id].tie;
                    if end < blen { newtie = heads.contains(&(k, n, end, midi)); }
                    else if follows.contains_key(&k) { newtie = follows[&k].iter().any(|j| heads.contains(&(*j, n, F::zero(), midi))); }
                    self.placed[id].tie = newtie;
                    if !newtie {
                        Self::warn_at(tp, line, &format!("tie after {}{} reaches no note of the same pitch; dropped", LETTERS.chars().nth(letter).unwrap(), octave));
                    }
                }
            }
        }
    }    fn spell_read(&mut self, k: usize, order: &[usize], is_time: bool,
                  ends_before: &HashMap<(i128, usize, i128), i128>) -> (bool, HashMap<(i128, usize, i128), i128>) {
        let mut changed = false;
        let mut keys: Vec<i128> = self.bars[k].keys.clone().unwrap_or_else(|| self.key_alts.clone());
        let mut acc: HashMap<(usize, i128), i128> = HashMap::new();
        let layer_of: HashMap<usize, i128> = {
            let mut m = HashMap::new();
            for (n, ms) in &self.bars[k].marks { for id in ms { m.insert(*id, *n); } }
            m
        };
        let mut tied: HashMap<(i128, usize, i128), (i128, F)> = ends_before.iter().map(|(p, a)| (*p, (*a, F::zero()))).collect();
        for id in order {
            let (kind, alts) = (self.placed[*id].kind, self.placed[*id].alts.clone());
            if kind == MarkKind::Key { if let Some(a) = alts { keys = a; } }
            if !matches!(kind, MarkKind::Note | MarkKind::Grace) { continue; }
            let (letter, octave_play, p_octave, alt, tie, at, dur) = {
                let m = &self.placed[*id]; let p = m.pitch.as_ref().unwrap();
                (p.letter, m.octave, p.octave, m.alt, m.tie, m.at, m.dur)
            };
            let _ = p_octave;
            let place = (letter, octave_play);
            let layer = layer_of.get(id).cloned().unwrap_or(0);
            let voice = (layer, letter, octave_play);
            let in_force = *acc.get(&place).unwrap_or(&keys[letter]);
            let into = kind == MarkKind::Note && tied.contains_key(&voice) && tied[&voice].1 == at;
            let spelled_before = self.placed[*id].spelled();
            if !spelled_before && (in_force != alt || (into && tied[&voice].0 != alt)) {
                self.placed[*id].added = true; changed = true;
            }
            if is_time {
                let c = self.placed[*id].added && !into && acc.get(&place) == Some(&alt);
                self.placed[*id].caution = c;
            }
            if self.placed[*id].spelled() { acc.insert(place, alt); }
            if tie { tied.insert(voice, (alt, at + dur)); }
        }
        let blen = self.bars[k].length.unwrap_or(F::zero());
        let out: HashMap<(i128, usize, i128), i128> = tied.into_iter().filter(|(_, (_, end))| *end == blen).map(|(p, (a, _))| (p, a)).collect();
        (changed, out)
    }
    fn spell_notes(&mut self, before: &[i128]) {
        let mut ends: HashMap<i128, HashMap<(i128, usize, i128), i128>> = HashMap::new();
        ends.insert(-1, HashMap::new());
        for k in 0..self.bars.len() {
            let by_time = self.in_time_order_clone(k);
            let mut by_voice: Vec<usize> = vec![];
            let mut lkeys: Vec<i128> = self.bars[k].marks.keys().cloned().collect(); lkeys.sort();
            for n in &lkeys { by_voice.extend(self.bars[k].marks[n].iter().cloned()); }
            let eb = ends.get(&before[k]).cloned().unwrap_or_default();
            let (_, e) = self.spell_read(k, &by_time, true, &eb);
            ends.insert(k as i128, e);
            if self.bars[k].marks.len() > 1 {
                loop {
                    let eb2 = ends.get(&before[k]).cloned().unwrap_or_default();
                    let (c1, _) = self.spell_read(k, &by_voice, false, &eb2);
                    if !c1 { break; }
                    let eb3 = ends.get(&before[k]).cloned().unwrap_or_default();
                    let (c2, e2) = self.spell_read(k, &by_time, true, &eb3);
                    ends.insert(k as i128, e2);
                    if !c2 { break; }
                }
                let eb4 = ends.get(&before[k]).cloned().unwrap_or_default();
                let (_, e4) = self.spell_read(k, &by_time, true, &eb4);
                ends.insert(k as i128, e4);
            }
        }
    }
    fn mark_tied_into(&mut self, before: &[i128]) {
        let mut ends: HashMap<i128, Vec<i128>> = HashMap::new();
        ends.insert(-1, vec![]);
        for k in 0..self.bars.len() {
            let mut tied: HashMap<i128, F> = ends.get(&before[k]).cloned().unwrap_or_default().into_iter().map(|midi| (midi, F::zero())).collect();
            let notes: Vec<usize> = self.bars[k].marks.get(&0).cloned().unwrap_or_default().into_iter().filter(|id| self.placed[*id].kind == MarkKind::Note).collect();
            for id in &notes { let iid = self.placed[*id].item_id; self.tied_into.insert(iid, true); }
            for id in &notes {
                let (midi, at, tie, dur, iid) = { let m = &self.placed[*id]; (m.midi, m.at, m.tie, m.dur, m.item_id) };
                if tied.get(&midi) != Some(&at) { self.tied_into.insert(iid, false); }
                if tie { tied.insert(midi, at + dur); }
            }
            let blen = self.bars[k].length.unwrap_or(F::zero());
            ends.insert(k as i128, tied.into_iter().filter(|(_, e)| *e == blen).map(|(m, _)| m).collect());
        }
    }
    fn check_slurs(&mut self, tp: &mut TuneParser, before: &[i128]) {
        let mut ends: HashMap<i128, HashMap<i128, Vec<usize>>> = HashMap::new();
        ends.insert(-1, HashMap::new());
        for k in 0..self.bars.len() {
            let mut stacks: HashMap<i128, Vec<usize>> = ends.get(&before[k]).cloned().unwrap_or_default();
            let lkeys: Vec<i128> = self.bars[k].marks.keys().cloned().collect();
            for n in lkeys {
                let ids = self.bars[k].marks[&n].clone();
                let stack = stacks.entry(n).or_default();
                for id in ids {
                    match self.placed[id].kind {
                        MarkKind::Open => stack.push(id),
                        MarkKind::Close => {
                            if let Some(open_id) = stack.pop() {
                                self.placed[id].text = ")".to_string();
                                self.placed[open_id].closed = true;
                            } else {
                                let line = self.placed[id].line;
                                Self::warn_at(tp, line, "slur end without a slur start; dropped");
                            }
                        }
                        _ => {}
                    }
                }
            }
            ends.insert(k as i128, stacks);
        }
        for idx in 0..self.placed.len() {
            if self.placed[idx].kind == MarkKind::Open {
                if self.placed[idx].closed { self.placed[idx].text = "(".to_string(); }
                else { let line = self.placed[idx].line; Self::warn_at(tp, line, "slur start without a slur end; dropped"); }
            }
        }
    }
    fn check_hairpins(&mut self, tp: &mut TuneParser) {
        let mut dyns: Vec<usize> = vec![];
        for k in 0..self.bars.len() {
            let order = self.in_time_order_clone(k);
            for id in order { if self.placed[id].kind == MarkKind::Dyn { dyns.push(id); } }
        }
        while let Some(id) = dyns.last().cloned() {
            if is_hairpin(&self.placed[id].cmd) {
                dyns.pop();
                let (line, cmd) = (self.placed[id].line, self.placed[id].cmd.clone());
                self.placed[id].text = String::new();
                Self::warn_at(tp, line, &format!("hairpin \\{} is never ended; dropped", cmd));
            } else { break; }
        }
    }    fn place_lyrics(&mut self, tp: &mut TuneParser, text: &str, slots: &[(usize, i64)], verse: i128) {
        let text2 = text.replace('$', "\u{ff04}");
        if text2 != text { let s = text.trim().to_string(); tp.warn(&format!("'$' would be read as an RSN motif reference; written as '\u{ff04}' in {}", py_repr(&s))); }
        let ch: Vec<char> = text2.chars().collect();
        let mut entries: Vec<LyricEntry> = vec![];
        let mut cur = String::new();
        let mut i = 0usize;
        fn flush(cur: &mut String, entries: &mut Vec<LyricEntry>, hyphen: bool) -> bool {
            if !cur.is_empty() { entries.push(LyricEntry::Syl(std::mem::take(cur), hyphen, false)); true } else { false }
        }
        while i < ch.len() {
            let c = ch[i];
            if c == '\\' && i + 1 < ch.len() && ch[i + 1] == '-' { cur.push('-'); i += 2; continue; }
            if c.is_whitespace() { flush(&mut cur, &mut entries, false); }
            else if c == '-' { if !flush(&mut cur, &mut entries, true) { entries.push(LyricEntry::Skip); } }
            else if c == '_' { flush(&mut cur, &mut entries, false); entries.push(LyricEntry::Hold); }
            else if c == '*' { flush(&mut cur, &mut entries, false); entries.push(LyricEntry::Skip); }
            else if c == '|' { flush(&mut cur, &mut entries, false); entries.push(LyricEntry::Bar); }
            else { cur.push(c); }
            i += 1;
        }
        flush(&mut cur, &mut entries, false);
        let bars = self.lyrics.entry(verse).or_default();
        let mut k = 0usize;
        for e in entries {
            if matches!(e, LyricEntry::Bar) {
                if k < slots.len() {
                    let b: i128 = if k > 0 { slots[k - 1].0 as i128 } else { slots[0].0 as i128 - 1 };
                    while k < slots.len() && (slots[k].0 as i128) <= b { k += 1; }
                }
                continue;
            }
            if k >= slots.len() { tp.warn("more lyric syllables than notes; extra syllables dropped"); break; }
            let (bar, note) = slots[k]; k += 1;
            bars.entry(bar).or_default().push((e, note));
        }
    }
    fn fill(&self, token: &str) -> String {
        let mut out = String::new();
        let ch: Vec<char> = token.chars().collect();
        let mut i = 0;
        while i < ch.len() {
            if ch[i] == '\u{1}' {
                let mut j = i + 1; let mut num = String::new();
                while j < ch.len() && ch[j] != '\u{1}' { num.push(ch[j]); j += 1; }
                if j < ch.len() {
                    if let Ok(idx) = num.parse::<usize>() { out += &self.placed[idx].text; i = j + 1; continue; }
                }
            }
            out.push(ch[i]); i += 1;
        }
        out
    }
    pub fn resolve(&mut self, tp: &mut TuneParser, before: &[i128], follows: &HashMap<usize, HashSet<usize>>) {
        self.sound_pitches(tp, before);
        self.check_ties(tp, follows);
        self.spell_notes(before);
        self.mark_tied_into(before);
        self.check_slurs(tp, before);
        self.check_hairpins(tp);
        for idx in 0..self.placed.len() {
            if matches!(self.placed[idx].kind, MarkKind::Note | MarkKind::Grace) {
                let (pitch, alt, caution, cents, octave, spelled) = { let m = &self.placed[idx]; (m.pitch.clone().unwrap(), m.alt, m.caution, m.cents, m.octave, m.spelled()) };
                let acc = if spelled { format!("{}{}", alt_token(alt), if caution { "?" } else { "" }) } else { String::new() };
                let cents_s = if cents != 0 { format!("<{:+}>", cents) } else { String::new() };
                self.placed[idx].text = format!("{}{}{}{}", LETTERS.chars().nth(pitch.letter).unwrap(), acc, octave, cents_s);
            }
        }
        for idx in 0..self.placed.len() {
            if self.placed[idx].kind == MarkKind::Tie {
                let notes = self.placed[idx].notes.clone();
                if notes.iter().all(|n| self.placed[*n].tie) { self.placed[idx].text = "~".to_string(); }
                else {
                    for n in &notes { if self.placed[*n].tie { let t = format!("{}~", self.placed[*n].text); self.placed[*n].text = t; } }
                }
            }
        }
        for bi in 0..self.bars.len() {
            let toks = std::mem::take(&mut self.bars[bi].tokens);
            self.bars[bi].tokens = toks.iter().map(|t| self.fill(t)).collect();
            let ov: Vec<(i128, Vec<String>)> = self.bars[bi].overlays.iter().map(|(n, toks2)| (*n, toks2.iter().map(|t| self.fill(t)).collect())).collect();
            self.bars[bi].overlays = ov.into_iter().collect();
        }
        // lyrics tied-into adjustment
        let tied = self.tied_into.clone();
        let mut new_lyrics: HashMap<i128, HashMap<usize, Vec<(LyricEntry, i64)>>> = HashMap::new();
        for (verse, bars) in &self.lyrics {
            let mut done: HashMap<usize, Vec<(LyricEntry, i64)>> = HashMap::new();
            for (k, entries) in bars {
                for (e, note) in entries {
                    if tied.get(note).cloned().unwrap_or(false) {
                        match e {
                            LyricEntry::Syl(t, h, _) => { done.entry(*k).or_default().push((LyricEntry::Syl(t.clone(), *h, true), *note)); }
                            _ => continue,
                        }
                    } else { done.entry(*k).or_default().push((e.clone(), *note)); }
                }
            }
            new_lyrics.insert(*verse, done);
        }
        self.lyrics = new_lyrics;
    }
}
pub fn render_lyric_bar(entries: &[(LyricEntry, i64)]) -> String {
    let mut out = String::new();
    for (e, _) in entries {
        let piece = match e {
            LyricEntry::Syl(t, hyph, ext) => {
                let stripped: String = t.chars().filter(|c| *c != '~').collect();
                let needs = stripped.chars().any(|c| c.is_whitespace() || matches!(c, '_' | '*' | '"' | '|' | '-' | '[' | ']' | '{' | '}' | '\\')) || stripped.contains("//") || t.is_empty() || t == "-" || t.starts_with('+');
                let tt = if needs { rsn_string(t) } else { t.clone() };
                format!("{}{}{}", if *ext { "+" } else { "" }, tt, if *hyph { "-" } else { "" })
            }
            LyricEntry::Hold => "_".to_string(),
            _ => "*".to_string(),
        };
        if !out.is_empty() && !out.ends_with('-') { out.push(' '); }
        out += &piece;
    }
    out
}
pub fn render_chord_bar(chords: &[(F, String)], length: F, had_prev: bool) -> String {
    if chords.is_empty() { return if had_prev { "_".to_string() } else { String::new() }; }
    let mut last: BTreeMap<F, String> = BTreeMap::new();
    for (off, name) in chords {
        let cleaned: String = name.chars().filter(|c| !(c.is_whitespace() || matches!(c, '|' | '[' | ']' | '{' | '}' | '"' | '@' | ':'))).collect();
        // re.sub(r"/[/*]+", "/", name)
        let mut out_name = String::new();
        let ch: Vec<char> = cleaned.chars().collect();
        let mut i = 0;
        while i < ch.len() {
            if ch[i] == '/' && i + 1 < ch.len() && (ch[i + 1] == '/' || ch[i + 1] == '*') {
                out_name.push('/');
                i += 1;
                while i < ch.len() && (ch[i] == '/' || ch[i] == '*') { i += 1; }
            } else { out_name.push(ch[i]); i += 1; }
        }
        let v = if out_name.is_empty() { "_".to_string() } else { out_name };
        last.insert(*off, v);
    }
    let offs: Vec<F> = last.keys().cloned().collect();
    let mut segs: Vec<(String, F)> = vec![];
    if offs[0] > F::zero() { segs.push(("_".to_string(), offs[0])); }
    for (idx, o) in offs.iter().enumerate() {
        let end = if idx + 1 < offs.len() { offs[idx + 1] } else { length };
        segs.push((last[o].clone(), end - *o));
    }
    let durs: Vec<F> = segs.iter().map(|s| s.1).filter(|d| *d > F::zero()).collect();
    if durs.is_empty() { return segs.iter().map(|s| s.0.clone()).collect::<Vec<_>>().join(" "); }
    let unit = VoiceWriter::mode(&durs).unwrap_or(F::one());
    segs.iter().map(|(n, d)| format!("{}{}", n, if *d > F::zero() { VoiceWriter::weight(*d / unit) } else { String::new() })).collect::<Vec<_>>().join(" ")
}// ---------------- tune assembly ----------------
fn ident(s: &str, used: &mut HashSet<String>) -> String {
    let first = if s.trim().is_empty() { String::new() } else { s.to_lowercase().split_whitespace().next().unwrap_or("").to_string() };
    let mut base: String = first.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect();
    let is_reserved = { let b = base.as_str(); b == "ch" || b == "fb" || b == "r" || b == "s"
        || (b.starts_with('v') && b[1..].chars().all(|c| c.is_ascii_digit()) && b.len() > 1)
        || (b.starts_with("ly") && b[2..].chars().all(|c| c.is_ascii_digit())) };
    if base.is_empty() || !base.chars().next().unwrap().is_ascii_alphabetic() || is_reserved {
        base = format!("voice{}", s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect::<String>());
    }
    if base == "voice" { base = "voice1".to_string(); }
    let mut name = base.clone(); let mut n = 2;
    while used.contains(&name) { name = format!("{}{}", base, n); n += 1; }
    used.insert(name.clone());
    name
}
fn boundary_left(b: &ABar) -> String {
    if b.start_repeat { "|:".to_string() }
    else if let Some(v) = &b.volta { format!("|{}", v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")) }
    else { "|".to_string() }
}
fn boundary_right(b: &ABar) -> String {
    if b.end_repeat != 0 { if b.end_repeat == 2 { ":|".to_string() } else { format!(":|x{}", b.end_repeat) } }
    else { b.kind.clone() }
}
fn boundary_mid(b: &ABar) -> String {
    if b.end_repeat != 0 && b.start_repeat { ":|:".to_string() }
    else if b.end_repeat != 0 {
        if let Some(v) = &b.volta { format!(":{}", format!("|{}", v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","))) }
        else { boundary_right(b) }
    }
    else if b.start_repeat { "|:".to_string() }
    else if let Some(v) = &b.volta { format!("{}{}", b.kind, v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")) }
    else { b.kind.clone() }
}
fn fix_repeats(bounds: &mut [ABar], nbars: usize, tp: &mut TuneParser) {
    let mut groups: Vec<Vec<usize>> = vec![];
    let mut group_ends: HashMap<usize, usize> = HashMap::new(); // boundary index -> group index
    let mut active = false; let mut cont = false;
    for k in 0..nbars {
        if bounds[k].volta.is_some() {
            if !cont { groups.push(vec![]); }
            groups.last_mut().unwrap().push(k);
            active = true;
        }
        cont = false;
        if active {
            let r = &bounds[k + 1];
            if r.end_repeat != 0 || r.kind == "||" || r.kind == "|]" || k + 1 == nbars || r.volta.is_some() || r.start_repeat {
                cont = r.volta.is_some() && k + 1 < nbars;
                active = false;
                group_ends.insert(k + 1, groups.len() - 1);
            }
        }
    }
    for gi in 0..groups.len() {
        let grp = groups[gi].clone();
        let seen: Vec<i128> = grp.iter().flat_map(|k| bounds[*k].volta.clone().unwrap_or_default()).collect();
        let clash = grp.iter().any(|k| bounds[*k].start_repeat);
        let sorted_ok = { let mut s = seen.clone(); s.sort(); let expect: Vec<i128> = if seen.is_empty() { vec![] } else { (1..=*seen.iter().max().unwrap()).collect() }; s == expect };
        if clash || !sorted_ok {
            tp.warn(&format!("volta numbers {:?} are incomplete; endings converted as plain bars", seen));
            for k in &grp { bounds[*k].volta = None; }
        }
    }
    let mut started: i128 = 0;
    for k in 0..=nbars {
        let gidx = group_ends.get(&k).cloned();
        if bounds[k].end_repeat != 0 {
            if let Some(gi) = gidx {
                if bounds[groups[gi][0]].volta.is_some() {
                    let last = groups[gi].iter().flat_map(|j| bounds[*j].volta.clone().unwrap_or_default()).max().unwrap_or(0);
                    if bounds[k].end_repeat > 2.max(last) {
                        tp.warn(&format!("repeat sign asks for {} passes but the endings stop at {}; the endings are used", bounds[k].end_repeat, last));
                    }
                    bounds[k].end_repeat = 2;
                } else if started > bounds[k].end_repeat {
                    tp.warn(&format!("start repeat asks for {} passes, end repeat for {}; played {} times", started, bounds[k].end_repeat, started));
                    bounds[k].end_repeat = started;
                }
            } else if started > bounds[k].end_repeat {
                tp.warn(&format!("start repeat asks for {} passes, end repeat for {}; played {} times", started, bounds[k].end_repeat, started));
                bounds[k].end_repeat = started;
            }
            started = 0;
        }
        if bounds[k].start_repeat { started = bounds[k].start_passes; }
    }
}
fn read_boundary(line: &str) -> (bool, i128, Option<HashSet<i128>>, String) {
    if line == "|:" { return (true, 0, None, "|".to_string()); }
    if line == ":|:" { return (true, 2, None, "|".to_string()); }
    let (prefix, rest) = if let Some(r) = line.strip_prefix(":|") { (":|", r) }
        else if let Some(r) = line.strip_prefix("||") { ("||", r) }
        else if let Some(r) = line.strip_prefix("|]") { ("|]", r) }
        else if let Some(r) = line.strip_prefix('|') { ("|", r) }
        else { ("|", line) };
    let (xval, rest2) = if let Some(r) = rest.strip_prefix('x') {
        let mut e = 0; let rch: Vec<char> = r.chars().collect();
        while e < rch.len() && rch[e].is_ascii_digit() { e += 1; }
        (rch[..e].iter().collect::<String>().parse::<i128>().ok(), &r[e..])
    } else { (None, rest) };
    let volta = if !rest2.is_empty() || prefix == ":|" && !rest2.is_empty() {
        let s: HashSet<i128> = rest2.split(',').filter_map(|x| x.parse().ok()).collect();
        if s.is_empty() { None } else { Some(s) }
    } else { None };
    if prefix == ":|" { (false, xval.unwrap_or(2), volta, "|".to_string()) }
    else { (false, 0, volta, prefix.to_string()) }
}fn nav_cmds(text: &str) -> Vec<(String, String)> {
    // NAV_CMDS = \\(segno|tocoda|coda|fine|dc|ds)((?:\.[a-z]+)*)(?![\w.])
    let ch: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, String)> = vec![];
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '\\' {
            for word in ["segno", "tocoda", "coda", "fine", "dc", "ds"] {
                let wch: Vec<char> = word.chars().collect();
                if ch[i + 1..].starts_with(&wch) {
                    let mut j = i + 1 + wch.len();
                    // possible suffix end positions, greedy first
                    let mut ends: Vec<usize> = vec![j];
                    loop {
                        let mut k = j;
                        if k < ch.len() && ch[k] == '.' {
                            k += 1; let ds = k;
                            while k < ch.len() && ch[k].is_ascii_lowercase() { k += 1; }
                            if k > ds { j = k; ends.push(j); continue; }
                        }
                        break;
                    }
                    ends.reverse();
                    let mut done = false;
                    for e in ends {
                        let next_ok = e >= ch.len() || !(ch[e].is_alphanumeric() || ch[e] == '_' || ch[e] == '.');
                        if next_ok {
                            out.push((word.to_string(), ch[i + 1 + wch.len()..e].iter().collect()));
                            i = e; done = true; break;
                        }
                    }
                    if done { break; }
                }
            }
            if out.last().map(|_| false).unwrap_or(false) { }
            i += 1; continue;
        }
        i += 1;
    }
    out
}
fn play_links(bounds: &[ABar], breaks: &[usize], nbars: usize, texts: &[String], tp: &mut TuneParser) -> (Vec<i128>, HashMap<usize, HashSet<usize>>) {
    let starts: HashSet<usize> = { let mut s: HashSet<usize> = breaks.iter().cloned().collect(); s.insert(0); s };
    let left: Vec<(bool, i128, Option<HashSet<i128>>, String)> = (0..nbars).map(|k| read_boundary(&(if starts.contains(&k) { boundary_left(&bounds[k]) } else { boundary_mid(&bounds[k]) }))).collect();
    let right: Vec<(bool, i128, Option<HashSet<i128>>, String)> = (1..=nbars).map(|k| read_boundary(&(if starts.contains(&k) { boundary_right(&bounds[k]) } else { boundary_mid(&bounds[k]) }))).collect();
    let start_repeat: Vec<bool> = left.iter().map(|x| x.0).collect();
    let mut passes: Vec<i128> = right.iter().map(|x| x.1).collect();
    let ends_section: Vec<bool> = right.iter().map(|x| x.3 != "|").collect();
    let mut before: Vec<i128> = (0..nbars).map(|k| k as i128 - 1).collect();
    let mut volta: Vec<Option<HashSet<i128>>> = vec![None; nbars];
    let mut group: Vec<i128> = vec![-1; nbars];
    let mut last: HashMap<i128, i128> = HashMap::new();
    let mut cur: Option<HashSet<i128>> = None;
    let mut lead: i128 = -1; let mut cont = false;
    for k in 0..nbars {
        if let Some(lv) = &left[k].2 {
            if !cont { lead = k as i128 - 1; }
            before[k] = lead; cur = Some(lv.clone());
            let mx = lv.iter().cloned().max().unwrap_or(0);
            let e = last.entry(lead).or_insert(0); *e = (*e).max(mx);
        }
        volta[k] = cur.clone(); group[k] = lead;
        cont = false;
        if cur.is_some() && (passes.get(k).cloned().unwrap_or(0) != 0 || ends_section[k] || k + 1 == nbars || left[k + 1].2.is_some() || start_repeat[k + 1]) {
            cont = k + 1 < nbars && left[k + 1].2.is_some();
            cur = None;
        }
    }
    for k in 0..nbars {
        if passes[k] != 0 && volta[k].is_some() {
            let l = last.get(&group[k]).cloned().unwrap_or(0);
            if l > passes[k] { passes[k] = l; }
        }
    }
    let mut nav: Vec<HashSet<String>> = vec![HashSet::new(); nbars];
    let mut jump: Vec<Option<(String, String)>> = vec![None; nbars];
    for (k, text) in texts.iter().enumerate() {
        for (w, suffix) in nav_cmds(text) {
            if w == "dc" || w == "ds" { jump[k] = Some((w, suffix)); }
            else { nav[k].insert(w); }
        }
    }
    let find = |name: &str| (0..nbars).find(|k| nav[*k].contains(name));
    let segno = find("segno"); let coda = find("coda");
    let mut follows: HashMap<usize, HashSet<usize>> = HashMap::new();
    let mut prev: Option<usize> = None;
    let mut played: i128 = 0;
    let (mut k, mut start, mut explicit, mut passn, mut jumped, mut take, mut mode): (usize, usize, bool, i128, bool, bool, Option<String>) = (0, 0, false, 1, false, true, None);
    while k < nbars {
        if take && start_repeat[k] {
            if k != start { start = k; passn = 1; }
            explicit = true;
        }
        let skip_volta = if let Some(v) = &volta[k] {
            let pn = if take { passn } else { last.get(&group[k]).cloned().unwrap_or(0) };
            !v.contains(&pn)
        } else { false };
        if skip_volta { k += 1; continue; }
        played += 1;
        if played > MAX_PLAYED_BARS {
            tp.warn(&format!("the repeats play more than {} bars, more than rsn2midi accepts", MAX_PLAYED_BARS));
            break;
        }
        follows.entry(k).or_default();
        if let Some(p) = prev { follows.entry(p).or_default().insert(k); }
        prev = Some(k);
        if jumped && mode.as_deref() == Some("alfine") && nav[k].contains("fine") { break; }
        if jumped && mode.as_deref() == Some("alcoda") && nav[k].contains("tocoda") {
            start = coda.unwrap_or(k); k = start; explicit = false; passn = 1; mode = None; continue;
        }
        if take && passes[k] != 0 {
            if passn < passes[k] { passn += 1; k = start; continue; }
            passn = 1; start = k + 1; explicit = false;
        } else if ends_section[k] && !explicit { start = k + 1; }
        if let Some((kind, suffix)) = jump[k].clone() {
            if !jumped {
                jumped = true;
                take = suffix.contains(".repeats");
                mode = if suffix.contains("alfine") { Some("alfine".to_string()) } else if suffix.contains("alcoda") { Some("alcoda".to_string()) }
                    else if find("fine").is_some() { Some("alfine".to_string()) }
                    else if find("tocoda").is_some() { Some("alcoda".to_string()) } else { None };
                start = if kind == "ds" { segno.unwrap_or(0) } else { 0 }; k = start;
                explicit = false; passn = 1; continue;
            }
        }
        k += 1;
    }
    (before, follows)
}
fn drop_dangling_jumps(voices: &mut [Voice], tp: &mut TuneParser) {
    let mut have: HashSet<String> = HashSet::new();
    for v in voices.iter() { for x in &v.stream { if let StreamItem::Item(it) = x { for c in &it.cmds { have.insert(c.clone()); } } } }
    for (jump, target) in [("ds", "segno"), ("tocoda", "coda")] {
        if have.contains(target) { continue; }
        for v in voices.iter_mut() {
            for x in v.stream.iter_mut() {
                if let StreamItem::Item(it) = x {
                    let bad: Vec<String> = it.cmds.iter().filter(|c| c.split('.').next().unwrap_or("") == jump).cloned().collect();
                    if !bad.is_empty() {
                        tp.warn(&format!("\\{} has no \\{} to go with it; dropped", bad[0], target));
                        it.cmds.retain(|c| !bad.contains(c));
                    }
                }
            }
        }
    }
}
fn title_lines(title: &str) -> (Option<String>, Option<String>) {
    let cleaned: String = title.chars().map(|c| if (c as u32) < 0x20 || (c as u32) == 0x7f { ' ' } else { c }).collect();
    let title = cleaned.trim().to_string();
    if title.contains('"') || title.contains('\\') || title.starts_with('\'') || title.ends_with('\'') {
        (None, Some(format!("title {}", rsn_string(&title))))
    } else { (Some(format!("title: {}", yaml_str(&title))), None) }
}fn format_system(rows: &[(String, Vec<String>, bool)], bounds: &[ABar], start: usize, end: usize, _nbars: usize) -> Vec<String> {
    let left = boundary_left(&bounds[start]);
    let right = boundary_right(&bounds[end]);
    let mids: Vec<String> = (start + 1..end).map(|k| boundary_mid(&bounds[k])).collect();
    let ncol = end - start;
    let charlen = |s: &str| s.chars().count();
    let widths: Vec<usize> = (0..ncol).map(|c| rows.iter().map(|r| charlen(&r.1[c])).max().unwrap_or(0)).collect();
    let pw = rows.iter().map(|r| charlen(&r.0)).max().unwrap_or(0);
    let mut lines: Vec<String> = vec![];
    for (prefix, cells, text) in rows {
        let seps: Vec<String> = if *text { vec!["|".to_string(); ncol + 1] } else {
            let mut v = vec![left.clone()]; v.extend(mids.iter().cloned()); v.push(right.clone()); v
        };
        let sepw: Vec<usize> = { let mut v = vec![charlen(&boundary_left(&bounds[start])).max(1)]; v.extend(mids.iter().map(|m| charlen(m))); v.push(charlen(&right)); v };
        let mut s = format!("{:<width$}", prefix, width = pw);
        for c in 0..ncol {
            s += &format!("{:<w$} ", seps[c], w = sepw[c]);
            s += &format!("{:<w$} ", cells[c], w = widths[c]);
        }
        s += &seps[ncol];
        lines.push(s.trim_end().to_string());
    }
    lines
}
pub fn assemble(tp: &mut TuneParser) -> Result<String, String> {
    let mut voice_ids: Vec<String> = tp.voice_order.iter().filter(|id| !tp.voices[*id].stream.is_empty()).cloned().collect();
    if voice_ids.is_empty() { let cid = tp.current_id(); voice_ids = vec![cid]; }
    let mut voices: Vec<Voice> = voice_ids.iter().map(|id| tp.voices[id].clone()).collect();
    for v in voices.iter_mut() { if v.program.is_none() && tp.pending_program.is_some() { v.program = tp.pending_program; } }
    if let Some(hc) = tp.header_clef.clone() {
        if !voices.is_empty() {
            let nc = abc_clef(&hc.to_lowercase()).map(|s| s.to_string()).unwrap_or_else(|| voices[0].clef.clone());
            voices[0].clef = nc;
        }
    }
    drop_dangling_jumps(&mut voices, tp);
    let mut writers: Vec<VoiceWriter> = vec![];
    for v in voices { let mut w = VoiceWriter::new(tp, v); w.build(tp); writers.push(w); }
    let multi = writers.len() > 1;
    let nbars = writers.iter().map(|w| w.bars.len()).max().unwrap_or(0);
    if nbars == 0 { return Err("tune has no music".to_string()); }
    for wi in 0..writers.len() {
        if writers[wi].bars.len() < nbars {
            if multi { tp.warn(&format!("voice {} has {} bars, others {}; padded with rests", writers[wi].v.id, writers[wi].bars.len(), nbars)); }
            while writers[wi].bars.len() < nbars {
                let mut b = OutBar::default(); b.tokens = vec!["R".to_string()]; b.length = None; b.is_rest = true;
                writers[wi].bars.push(b);
                writers[wi].boundaries.push(ABar::default());
            }
        }
    }
    let mut bounds: Vec<ABar> = writers[0].boundaries.iter().take(nbars + 1).cloned().collect();
    while bounds.len() < nbars + 1 { bounds.push(ABar::default()); }
    for wi in 1..writers.len() {
        for i in 0..bounds.len().min(writers[wi].boundaries.len()) {
            let (a, b) = (&writers[wi].boundaries[i], &bounds[i]);
            if (a.end_repeat, &a.start_repeat, &a.volta) != (b.end_repeat, &b.start_repeat, &b.volta) {
                tp.warn("bar lines differ between voices; the first voice's bar lines are used");
                break;
            }
        }
    }
    fix_repeats(&mut bounds, nbars, tp);
    // bar lengths / pickup / time changes
    let (meter_text, meter_len) = tp.meter.clone().unwrap_or(("4/4".to_string(), Some(F::one())));
    let free = meter_len.is_none();
    let mut pickup: Option<F> = None;
    {
        let mut first_lens: HashSet<F> = HashSet::new();
        for w in &writers { let b = &w.bars[0]; if let Some(l) = b.length { if !b.is_rest { first_lens.insert(l); } } }
        if !free && first_lens.len() == 1 {
            let l0 = *first_lens.iter().next().unwrap();
            if l0 > F::zero() && l0 < meter_len.unwrap() { pickup = Some(l0); }
        }
    }
    for w in writers.iter_mut() {
        let mut declared: Meter = (meter_text.clone(), meter_len);
        let mut cur_m: Meter = (meter_text.clone(), meter_len);
        let last = w.bars.len() - 1;
        for k in 0..w.bars.len() {
            let meter_events: Vec<Meter> = w.bars[k].events.iter().filter_map(|e| if let OutEvent::Meter(m) = e { Some(m.clone()) } else { None }).collect();
            for m in meter_events { cur_m = m; }
            w.bars[k].events.retain(|e| !matches!(e, OutEvent::Meter(_)));
            if cur_m.1.is_none() {
                if declared.0 != "none" { w.bars[k].time_text = Some("none".to_string()); declared = ("none".to_string(), None); }
                let length = w.bars[k].length.unwrap_or(F::one());
                let lt = format!("\\len {}", frac_text(length, 4));
                w.bars[k].len_token = Some(lt.clone());
                w.bars[k].tokens.insert(0, lt);
                continue;
            }
            let den: i128 = cur_m.0.rsplit('/').next().and_then(|s| if cur_m.0.contains('/') { s.parse().ok() } else { None }).unwrap_or(4);
            if w.bars[k].single_rest && w.bars[k].length == cur_m.1 { w.bars[k].tokens = vec!["R".to_string()]; }
            if k == 0 && pickup.is_some() && w.bars[k].length == pickup { continue; }
            if k == last && pickup.is_some() {
                if let Some(bl) = w.bars[k].length {
                    if bl > F::zero() && bl < cur_m.1.unwrap() && w.bars[k].abs_tokens.is_some() && declared == cur_m {
                        w.bars[k].tokens = w.bars[k].abs_tokens.clone().unwrap();
                        continue;
                    }
                }
            }
            let want: Meter = if w.bars[k].length.is_none() || w.bars[k].length == cur_m.1 { cur_m.clone() }
                else { let l = w.bars[k].length.unwrap(); (frac_text(l, den), Some(l)) };
            if want != declared {
                w.bars[k].time_text = Some(inline_meter(&want.0));
                declared = want;
            }
        }
    }    // system boundaries
    let mut breaks: Vec<usize> = {
        let mut s: HashSet<usize> = writers[0].lines_end.iter().cloned().filter(|x| *x > 0 && *x <= nbars).collect();
        s.insert(nbars);
        let mut v: Vec<usize> = s.into_iter().collect(); v.sort(); v
    };
    if !multi && breaks.len() == 1 && nbars > 8 {
        breaks = (4..nbars).step_by(4).collect(); breaks.push(nbars);
    }
    {
        let mut s: HashSet<usize> = breaks.iter().cloned().collect();
        for k in 1..nbars { if bounds[k].start_repeat && bounds[k].end_repeat > 2 { s.insert(k); } }
        breaks = s.into_iter().collect(); breaks.sort();
    }
    let texts: Vec<String> = (0..nbars).map(|k| {
        let mut parts: Vec<String> = vec![];
        for w in &writers {
            parts.push(w.bars[k].tokens.join(" "));
            for toks in w.bars[k].overlays.values() { parts.push(toks.join(" ")); }
        }
        parts.join(" ")
    }).collect();
    let (before, follows) = play_links(&bounds, &breaks, nbars, &texts, tp);
    for w in writers.iter_mut() { w.resolve(tp, &before, &follows); }
    // header
    let mut out: Vec<String> = vec!["rsn 1.0".to_string(), "---".to_string()];
    let title = tp.titles.first().cloned().unwrap_or_else(|| format!("Tune {}", tp.number));
    let (front_title, title_directive) = title_lines(&title);
    if let Some(f) = front_title { out.push(f); }
    if tp.titles.len() > 1 { out.push(format!("subtitle: {}", yaml_str(&tp.titles[1..].join(" / ")))); }
    let meta = tp.meta.clone();
    let get = |k: &str| meta.get(k).cloned().unwrap_or_default();
    if !get("C").is_empty() { out.push(format!("composer: {}", yaml_str(&get("C").join(", ")))); }
    let src: Vec<String> = [get("S"), get("O")].concat();
    if !src.is_empty() { out.push(format!("source: {}", yaml_str(&src.join("; ")))); }
    let notes: Vec<String> = [get("N"), get("Z"), get("H"), get("W")].concat();
    if !notes.is_empty() { out.push(format!("notes: {}", yaml_str(&notes.join(" / ")))); }
    let mut extra: Vec<(String, String)> = vec![("X".to_string(), tp.number.clone())];
    if !get("R").is_empty() { extra.push(("R".to_string(), get("R")[0].clone())); }
    out.push(format!("x-abc: {{{}}}", extra.iter().map(|(k, v)| format!("{}: {}", k, yaml_str(v))).collect::<Vec<_>>().join(", ")));
    out.push("---".to_string());
    out.push("// Converted from ABC by abc2rsn".to_string());
    if let Some(d) = title_directive { out.push(d); }
    let mut header: Vec<String> = vec![format!("key {}", tp.key.clone().unwrap_or((vec![], "C".to_string())).1), format!("time {}", meter_text)];
    if let Some(traw) = tp.tempo.clone() {
        let unit = tp.unit.unwrap_or_else(|| default_unit(&tp.meter.clone().unwrap_or(("4/4".to_string(), Some(F::one())))));
        let warns = std::cell::RefCell::new(Vec::<String>::new());
        let val = { let w = |m: &str| warns.borrow_mut().push(m.to_string()); parse_tempo(&traw, unit, &w).0 };
        for m in warns.borrow().iter() { tp.warn(m); }
        if let Some(val) = val { header.push(format!("tempo {}", val)); }
    }
    out.push(header.join("  "));
    if let Some(p) = pickup { out.push(format!("pickup {}", frac_text(p, 4))); }
    out.push(String::new());
    let declare = multi || writers.iter().any(|w| w.v.clef != "treble" || w.v.program.is_some() || w.bars.iter().any(|b| !b.overlays.is_empty()));
    let mut labels: Vec<Option<String>> = vec![];
    let mut used: HashSet<String> = HashSet::new();
    for w in &writers {
        if declare {
            let pid = ident(if !w.v.name.is_empty() { &w.v.name } else { &w.v.id }, &mut used);
            let name = if !w.v.name.is_empty() { w.v.name.clone() } else if multi { format!("Voice {}", w.v.id) } else { title.clone() };
            let mut part = format!("part {} {}", pid, rsn_string(&name));
            if let Some(prog) = w.v.program { part += &format!(" instrument={}", prog + 1); }
            out.push(part);
            out.push(format!("staff {} clef={}", pid, w.v.clef));
            labels.push(Some(pid));
        } else { labels.push(None); }
    }
    if declare { out.push(String::new()); }
    let mut had_chord: Vec<bool> = vec![false; writers.len()];
    let mut start = 0usize;
    for &end in &breaks.clone() {
        if end <= start { continue; }
        let mut rows: Vec<(String, Vec<String>, bool)> = vec![];
        for wi in 0..writers.len() {
            let w = &writers[wi];
            let lab = &labels[wi];
            let prefix = lab.as_ref().map(|l| format!("{}: ", l)).unwrap_or_default();
            let mut cells: Vec<String> = vec![];
            for k in start..end {
                let b = &w.bars[k];
                let mut toks: Vec<String> = vec![];
                if let Some(t) = &b.time_text { toks.push(format!("\\time {}", t)); }
                for e in &b.events {
                    match e {
                        OutEvent::Key(_, text) => toks.push(format!("\\key {}", text.clone().unwrap_or_default())),
                        OutEvent::Tempo(s) => toks.push(format!("\\tempo {}", s)),
                        OutEvent::Meter(_) => {}
                    }
                }
                toks.extend(b.tokens.iter().cloned());
                cells.push(toks.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" "));
            }
            if (start..end).any(|k| !w.bars[k].chords.is_empty()) {
                let mut ch_cells: Vec<String> = vec![];
                for k in start..end {
                    let b = &w.bars[k];
                    let blen = b.length.unwrap_or_else(|| meter_len.unwrap_or(F::one()));
                    ch_cells.push(render_chord_bar(&b.chords, blen, had_chord[wi]));
                    had_chord[wi] = had_chord[wi] || !b.chords.is_empty();
                }
                rows.push((lab.as_ref().map(|l| format!("{}.ch: ", l)).unwrap_or_else(|| "ch: ".to_string()), ch_cells, true));
            }
            rows.push((prefix.clone(), cells, false));
            let mut overlay_ns: Vec<i128> = vec![];
            for k in start..end { for n in w.bars[k].overlays.keys() { if !overlay_ns.contains(n) { overlay_ns.push(*n); } } }
            overlay_ns.sort();
            for n in overlay_ns {
                let mut ocells: Vec<String> = vec![];
                for k in start..end {
                    let b = &w.bars[k];
                    let toks = b.overlays.get(&n).cloned().unwrap_or_else(|| vec!["s".to_string()]);
                    let mut all: Vec<String> = vec![];
                    if let Some(lt) = &b.len_token { all.push(lt.clone()); }
                    all.extend(toks);
                    ocells.push(all.join(" "));
                }
                rows.push((format!("{}.v{}: ", lab.clone().unwrap_or_default(), n + 1), ocells, false));
            }
            let verses: Vec<i128> = w.lyrics.keys().cloned().collect::<Vec<_>>();
            let mut verses = verses; verses.sort();
            for verse in verses {
                if (start..end).any(|k| w.lyrics[&verse].contains_key(&k)) {
                    let lyl = if verse == 1 { "ly".to_string() } else { format!("ly{}", verse) };
                    let lcells: Vec<String> = (start..end).map(|k| render_lyric_bar(w.lyrics[&verse].get(&k).cloned().unwrap_or_default().as_slice())).collect();
                    rows.push((lab.as_ref().map(|l| format!("{}.{}: ", l, lyl)).unwrap_or_else(|| format!("{}: ", lyl)), lcells, true));
                }
            }
        }
        // fix overlay prefix when lab is None (unreachable in practice, mirrors Python f-string with pid required)
        out.extend(format_system(&rows, &bounds, start, end, nbars));
        out.push(String::new());
        start = end;
    }
    Ok(format!("{}\n", out.join("\n").trim_end().to_string()))
}// ---------------- file level ----------------
pub struct TuneRes { pub number: String, pub title: String, pub rsn: String, pub warnings: Vec<String> }
pub fn split_tunes(text: &str) -> (Vec<(i128, String)>, Vec<(i128, Vec<(i128, String)>)>) {
    let mut tunes: Vec<(i128, Vec<(i128, String)>)> = vec![];
    let mut cur: Option<Vec<(i128, String)>> = None;
    let mut start: i128 = 0;
    let mut header: Vec<(i128, String)> = vec![];
    for (idx, line) in text.split('\n').enumerate() {
        let n = idx as i128 + 1;
        if line.starts_with("X:") {
            if let Some(c) = cur.take() { tunes.push((start, c)); }
            cur = Some(vec![(n, line.to_string())]); start = n;
            continue;
        }
        if cur.is_none() { header.push((n, line.to_string())); continue; }
        if line.trim().is_empty() {
            if let Some(c) = cur.take() { tunes.push((start, c)); }
            continue;
        }
        cur.as_mut().unwrap().push((n, line.to_string()));
    }
    if let Some(c) = cur.take() { tunes.push((start, c)); }
    if tunes.is_empty() && header.iter().any(|(_, l)| l.starts_with("K:")) {
        tunes = vec![(1, header.clone())];
        header = vec![];
    }
    (header, tunes)
}
pub fn convert_abc(text: &str, filename: &str, only: Option<&str>) -> Vec<TuneRes> {
    let (header, tunes) = split_tunes(text);
    let first_start = tunes.first().map(|t| t.0).unwrap_or(0);
    let file_header: Vec<(i128, String)> = if !tunes.is_empty() { header.iter().filter(|(n, _)| *n < first_start).cloned().collect() } else { vec![] };
    let mut results: Vec<TuneRes> = vec![];
    for (start, lines) in &tunes {
        let mut number = "1".to_string();
        if let Some(first) = lines.first() {
            if first.1.starts_with("X:") { number = first.1[2..].trim().to_string(); if number.is_empty() { number = "1".to_string(); } }
        }
        if let Some(o) = only { if number != o { continue; } }
        let mut tp_lines: Vec<(i128, String)> = header.iter().filter(|(_, l)| l.starts_with("%%")).cloned().collect();
        tp_lines.extend(lines.iter().cloned());
        let mut tp = TuneParser::new(tp_lines, file_header.clone(), *start, filename);
        tp.number = number.clone();
        tp.parse();
        let rsn = match assemble(&mut tp) {
            Ok(r) => r,
            Err(e) => { tp.warn(&e); continue; }
        };
        let title = tp.titles.first().cloned().unwrap_or_else(|| format!("Tune {}", number));
        results.push(TuneRes { number: number.clone(), title, rsn, warnings: tp.warnings.clone() });
    }
    results
}
pub fn output_names(base: &str, numbers: &[String]) -> Vec<String> {
    if numbers.len() == 1 { return vec![format!("{}.rsn", base)]; }
    let mut out: Vec<String> = vec![];
    let mut used: HashSet<String> = HashSet::new();
    for number in numbers {
        // re.sub(r"[^\w.\-]+", "_", number).strip("._")[:60] or "tune"
        let mut stem = String::new();
        let mut last_bad = false;
        for c in number.chars() {
            let ok = c.is_alphanumeric() || c == '_' || c == '.' || c == '-';
            if ok { stem.push(c); last_bad = false; }
            else if !last_bad { stem.push('_'); last_bad = true; }
        }
        let stemmed = stem.trim_matches(|c| c == '.' || c == '_');
        let mut stem60: String = stemmed.chars().take(60).collect();
        if stem60.is_empty() { stem60 = "tune".to_string(); }
        let mut name = stem60.clone(); let mut n = 2;
        while used.contains(&name.to_lowercase()) { name = format!("{}-{}", stem60, n); n += 1; }
        used.insert(name.to_lowercase());
        out.push(format!("{}-{}.rsn", base, name));
    }
    out
}