//! Chord-symbol realization (`--realize-chords`): pure symbol -> pitches.
//!
//! Voicing table (offsets are semitones above the root; entries are
//! (scale degree, offset)):
//!   quality ""    maj    [(1,0),(3,4),(5,7)]
//!   quality "m"          [(1,0),(3,3),(5,7)]
//!   quality "7"          [(1,0),(3,4),(5,7),(7,10)]
//!   quality "maj7"       [(1,0),(3,4),(5,7),(7,11)]
//!   quality "m7"         [(1,0),(3,3),(5,7),(7,10)]
//!   quality "mmaj7"      [(1,0),(3,3),(5,7),(7,11)]
//!   quality "m7b5"       [(1,0),(3,3),(5,6),(7,10)]
//!   quality "6"          [(1,0),(3,4),(5,7),(6,9)]
//!   quality "m6"         [(1,0),(3,3),(5,7),(6,9)]
//!   quality "dim"        [(1,0),(3,3),(5,6)]
//!   quality "dim7"       [(1,0),(3,3),(5,6),(7,9)]
//!   quality "aug"        [(1,0),(3,4),(5,8)]
//!   quality "sus4"/"sus" [(1,0),(3,5),(5,7)]
//!   quality "sus2"       [(1,0),(3,2),(5,7)]
//!   quality "5"          [(1,0),(5,7)]
//! Bare "9" is not a grammar quality: it parses as a plain-9 part on the
//! major triad and is treated like 7+9 -> [(7,10),(9,14)] added.
//!
//! Alterations, applied in token order (parenthesised parts inline):
//!   susN / bare sus : degree-3 offset := natural_offset(N)
//!                     (sus4=5, sus2=2, bare sus=sus4=5); adds degree 3
//!                     if absent (e.g. after no3).
//!   addN            : add degree N at its quality degree offset if
//!                     absent (add4=5, add6=9, add9=14, add11=17, ...).
//!   noN             : remove degree N.
//!   plain N         : add degree N at its quality degree offset if
//!                     absent; plain 9 also adds degree 7 (10, or 11
//!                     for maj7/mmaj7) first -- the bare-9 rule above.
//!   #N / bN         : degree N offset += 1 / -= 1 if present; if
//!                     absent, add degree N at natural_offset(N) +/- 1
//!                     (natural = major-scale degree semitones, extended
//!                     by octaves: 9->14, 11->17, 13->21).
//! A trailing slash bass (/E etc.) is accepted by the grammar but
//! ignored: the voicing is root position as specified.
//!
//! Register: root pitch is the lowest MIDI >= 43 with the root pitch
//! class (G2 register). Each pitch is root_pitch + offset (offsets
//! >= 12, e.g. add9=14, already place extensions at/above root+12).
//! Sorted ascending, deduped; pitches above 71 are dropped (in
//! practice only extensions can exceed 71: root <= 54, base <= +11).

use crate::frac::Fraction as F;
use crate::parse::symbol_top_items;

#[derive(Clone, Debug, PartialEq)]
enum Part {
    Sus(i128),
    Add(i128),
    No(i128),
    Degree { acc: i128, n: i128 }, // acc 0 = plain, +1 = #, -1 = b
}

fn natural_offset(deg: i128) -> i128 {
    let major = [0i128, 2, 4, 5, 7, 9, 11];
    let d = (deg.max(1) - 1) as usize;
    major[d % 7] + 12 * (d / 7) as i128
}

fn quality_offset(quality: &str, deg: i128) -> i128 {
    match deg {
        3 => match quality {
            "sus2" => 2,
            "sus4" | "sus" => 5,
            "m" | "m7" | "m6" | "mmaj7" | "m7b5" | "dim" | "dim7" => 3,
            _ => 4,
        },
        5 => match quality {
            "dim" | "dim7" | "m7b5" => 6,
            "aug" => 8,
            _ => 7,
        },
        7 => match quality {
            "maj7" | "mmaj7" => 11,
            "dim7" => 9,
            _ => 10,
        },
        _ => natural_offset(deg),
    }
}

fn base_entries(quality: &str) -> Vec<(i128, i128)> {
    let v: &[(i128, i128)] = match quality {
        "" => &[(1, 0), (3, 4), (5, 7)],
        "m" => &[(1, 0), (3, 3), (5, 7)],
        "7" => &[(1, 0), (3, 4), (5, 7), (7, 10)],
        "maj7" => &[(1, 0), (3, 4), (5, 7), (7, 11)],
        "m7" => &[(1, 0), (3, 3), (5, 7), (7, 10)],
        "mmaj7" => &[(1, 0), (3, 3), (5, 7), (7, 11)],
        "m7b5" => &[(1, 0), (3, 3), (5, 6), (7, 10)],
        "6" => &[(1, 0), (3, 4), (5, 7), (6, 9)],
        "m6" => &[(1, 0), (3, 3), (5, 7), (6, 9)],
        "dim" => &[(1, 0), (3, 3), (5, 6)],
        "dim7" => &[(1, 0), (3, 3), (5, 6), (7, 9)],
        "aug" => &[(1, 0), (3, 4), (5, 8)],
        "sus4" | "sus" => &[(1, 0), (3, 5), (5, 7)],
        "sus2" => &[(1, 0), (3, 2), (5, 7)],
        "5" => &[(1, 0), (5, 7)],
        _ => return vec![],
    };
    v.to_vec()
}

fn digits(chars: &[char], mut i: usize) -> Option<(i128, usize)> {
    let st = i;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i == st {
        return None;
    }
    let s: String = chars[st..i].iter().collect();
    Some((s.parse().ok()?, i))
}

fn starts(chars: &[char], i: usize, p: &str) -> bool {
    let p: Vec<char> = p.chars().collect();
    i + p.len() <= chars.len() && chars[i..i + p.len()] == p[..]
}

fn parse_part(chars: &[char], i: usize) -> Option<(Part, usize)> {
    if starts(chars, i, "sus") {
        let mut j = i + 3;
        let mut n = 4;
        if j < chars.len() && (chars[j] == '2' || chars[j] == '4') {
            n = chars[j] as i128 - '0' as i128;
            j += 1;
        }
        return Some((Part::Sus(n), j));
    }
    if starts(chars, i, "add") {
        let (n, j) = digits(chars, i + 3)?;
        return Some((Part::Add(n), j));
    }
    if starts(chars, i, "no") {
        let (n, j) = digits(chars, i + 2)?;
        return Some((Part::No(n), j));
    }
    let mut acc = 0i128;
    let mut j = i;
    if j < chars.len() && chars[j] == '#' {
        acc = 1;
        j += 1;
    } else if j < chars.len() && chars[j] == 'b' {
        acc = -1;
        j += 1;
    }
    let (n, j2) = digits(chars, j)?;
    Some((Part::Degree { acc, n }, j2))
}

/// Parse the part sequence after root+quality; a trailing /bass is
/// consumed (and ignored). Mirrors the parse.rs chord grammar.
fn parse_parts(chars: &[char]) -> Option<Vec<Part>> {
    let mut parts = vec![];
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '(' {
            i += 1;
            if i >= chars.len() {
                return None;
            }
            loop {
                let (p, j) = parse_part(chars, i)?;
                parts.push(p);
                i = j;
                if i < chars.len() && chars[i] == ',' {
                    i += 1;
                    continue;
                }
                if i < chars.len() && chars[i] == ')' {
                    i += 1;
                    break;
                }
                return None;
            }
        } else if chars[i] == '/' {
            let j = i + 1;
            if j >= chars.len() || !('A'..='G').contains(&chars[j]) {
                return None;
            }
            let mut k = j + 1;
            if k < chars.len() && (chars[k] == '#' || chars[k] == 'b') {
                k += 1;
            }
            if k != chars.len() {
                return None;
            }
            i = k;
        } else {
            let (p, j) = parse_part(chars, i)?;
            parts.push(p);
            i = j;
        }
    }
    Some(parts)
}

/// Realize one chord symbol (core token, rhythm suffix already stripped)
/// to ascending MIDI pitches. None if not a valid chord symbol.
pub fn realize_symbol(sym: &str) -> Option<Vec<i128>> {
    let chars: Vec<char> = sym.chars().collect();
    if chars.is_empty() || !('A'..='G').contains(&chars[0]) {
        return None;
    }
    let letter_pc = match chars[0] {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => unreachable!(),
    };
    let mut idx = 1usize;
    let mut pc: i128 = letter_pc;
    if idx < chars.len() && chars[idx] == '#' {
        pc += 1;
        idx += 1;
    } else if idx < chars.len() && chars[idx] == 'b' {
        pc -= 1;
        idx += 1;
    }
    let root_pc = pc.rem_euclid(12);
    let rest: String = chars[idx..].iter().collect();
    // Longest quality first, so e.g. "5" beats a plain-5 part and
    // "m7b5" beats "m"; "" (triad) is tried last.
    const QUALITIES: &[&str] = &[
        "mmaj7", "maj7", "m7b5", "dim7", "sus2", "sus4", "m7", "m6", "dim", "aug", "sus", "m", "7",
        "6", "5", "",
    ];
    let mut parsed: Option<(&str, Vec<Part>)> = None;
    for q in QUALITIES {
        if let Some(tail) = rest.strip_prefix(q) {
            let tail_chars: Vec<char> = tail.chars().collect();
            if let Some(parts) = parse_parts(&tail_chars) {
                parsed = Some((q, parts));
                break;
            }
        }
    }
    let (quality, parts) = parsed?;
    let mut entries = base_entries(quality);
    let pos_of = |entries: &[(i128, i128)], deg: i128| entries.iter().position(|(d, _)| *d == deg);
    for part in &parts {
        match *part {
            Part::Sus(n) => {
                let off = natural_offset(n);
                match pos_of(&entries, 3) {
                    Some(p) => entries[p].1 = off,
                    None => entries.push((3, off)),
                }
            }
            Part::Add(n) => {
                if pos_of(&entries, n).is_none() {
                    entries.push((n, quality_offset(quality, n)));
                }
            }
            Part::No(n) => {
                entries.retain(|(d, _)| *d != n);
            }
            Part::Degree { acc: 0, n } => {
                if n == 9 && pos_of(&entries, 7).is_none() {
                    let seventh = if quality == "maj7" || quality == "mmaj7" { 11 } else { 10 };
                    entries.push((7, seventh));
                }
                if pos_of(&entries, n).is_none() {
                    entries.push((n, quality_offset(quality, n)));
                }
            }
            Part::Degree { acc, n } => match pos_of(&entries, n) {
                Some(p) => entries[p].1 += acc,
                None => entries.push((n, natural_offset(n) + acc)),
            },
        }
    }
    let root_pitch = 43 + (root_pc - 43).rem_euclid(12);
    let mut pitches: Vec<i128> = entries.iter().map(|(_, off)| root_pitch + off).filter(|p| *p <= 71).collect();
    pitches.sort();
    pitches.dedup();
    Some(pitches)
}

// ------------------------------------------------- .ch bar segmentation

#[derive(Clone, Debug)]
pub struct ChordSeg {
    pub token: Option<String>, // None = rest (no notes)
    pub start: F,
    pub dur: F,
}

struct SymRhythm {
    start: usize,
    weight: Option<F>,
    dur: Option<F>,
    reps: i128,
}

/// Mirror of ly.rs parse_sym_rhythm (suffix [@w|:dur[dots]][!N|*N]).
fn parse_sym_rhythm(tok: &str) -> SymRhythm {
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
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == st {
                return None;
            }
            if i < chars.len() && (chars[i] == '.' || chars[i] == '/') {
                i += 1;
                let st2 = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if i == st2 {
                    return None;
                }
            }
            let wstr: String = chars[st..i].iter().collect();
            weight = Some(F::parse(&wstr).unwrap_or(F::one()));
        } else if i < chars.len() && chars[i] == ':' {
            i += 1;
            let st = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == st {
                return None;
            }
            let den: i128 = chars[st..i].iter().collect::<String>().parse().ok()?;
            if den == 0 {
                return None;
            }
            let mut dots = 0i128;
            while i < chars.len() && chars[i] == '.' {
                dots += 1;
                i += 1;
            }
            if dots > 20 {
                return None;
            }
            dur = Some(F::new(1, den) * (F::new(2, 1) - F::new(1, 2i128.pow(dots as u32))));
        }
        if i < chars.len() && (chars[i] == '!' || chars[i] == '*') {
            let op = chars[i];
            i += 1;
            let st = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == st {
                return None;
            }
            if op == '!' {
                reps = chars[st..i].iter().collect::<String>().parse().ok()?;
            }
        }
        if i != chars.len() {
            return None;
        }
        Some((weight, dur, reps))
    };
    for start in 0..chars.len() {
        if chars[start] == '@' || chars[start] == ':' {
            if let Some((weight, dur, reps)) = try_parse(start) {
                return SymRhythm { start: byte_at(start), weight, dur, reps };
            }
        }
    }
    {
        let mut i = chars.len();
        while i > 0 && chars[i - 1].is_ascii_digit() {
            i -= 1;
        }
        if i > 0 && i < chars.len() && (chars[i - 1] == '!' || chars[i - 1] == '*') {
            if let Some((weight, dur, reps)) = try_parse(i - 1) {
                return SymRhythm { start: byte_at(i - 1), weight, dur, reps };
            }
        }
    }
    SymRhythm { start: tok.len(), weight: None, dur: None, reps: 1 }
}

fn chord_core(tok: &str) -> String {
    let r = parse_sym_rhythm(tok);
    tok[..r.start].to_string()
}

/// Segments for one .ch bar text, mirroring ly::chord_bar_tokens'
/// weight/duration/hold logic: `@w` weights share the bar remainder
/// proportionally, `:dur` values are absolute (whole-note units),
/// `!N` repeats a symbol N times, `_` holds the previous symbol
/// (merging its weight into it, or a fresh segment after an explicit
/// duration), and `[...]` groups split into equal symbols. A trailing
/// weighted remainder is clamped at zero (overfull bars already warn
/// W306). Unknown tokens still occupy their segment (token kept;
/// realize_symbol returns None for them, so they emit no notes).
pub fn chord_segments(text: &str, bar_len: F) -> Vec<ChordSeg> {
    #[derive(Clone)]
    enum CI {
        Sym(String),
        Hold,
    }
    let mut raw_items: Vec<(CI, F, Option<F>)> = vec![];
    for raw in symbol_top_items(text) {
        if raw == "_" {
            raw_items.push((CI::Hold, F::one(), None));
            continue;
        }
        if raw.starts_with('[') && raw.ends_with(']') {
            for t in raw[1..raw.len() - 1].split_whitespace() {
                raw_items.push((CI::Sym(chord_core(t)), F::one(), None));
            }
            continue;
        }
        let r = parse_sym_rhythm(&raw);
        let tok = raw[..r.start].to_string();
        let weight = r.weight.unwrap_or(F::one());
        for _ in 0..r.reps.max(0) {
            raw_items.push((CI::Sym(tok.clone()), weight, r.dur));
        }
    }
    #[derive(Clone)]
    enum CT {
        Sym(String),
        Hold,
    }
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
    // shares(): absolute durations first, remainder split by weight.
    let mut abs_total = F::zero();
    let mut wsum = F::zero();
    for (_, w, d) in &timed {
        match d {
            Some(x) => abs_total += *x,
            None => wsum += *w,
        }
    }
    let mut rem = bar_len - abs_total;
    if rem < F::zero() {
        rem = F::zero();
    }
    let shares: Vec<F> = timed
        .iter()
        .map(|(_, w, d)| match d {
            Some(x) => *x,
            None => {
                if wsum > F::zero() {
                    rem * *w / wsum
                } else {
                    F::zero()
                }
            }
        })
        .collect();
    let mut out: Vec<ChordSeg> = vec![];
    let mut prev: Option<String> = None;
    let mut start = F::zero();
    for ((kind, _, _), share) in timed.iter().zip(shares.iter()) {
        let tok: Option<String> = match kind {
            CT::Sym(t) => {
                prev = Some(t.clone());
                Some(t.clone())
            }
            CT::Hold => prev.clone(),
        };
        out.push(ChordSeg { token: tok, start, dur: *share });
        start += *share;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pitches(sym: &str) -> Vec<i128> {
        realize_symbol(sym).unwrap_or_else(|| panic!("{} should realize", sym))
    }

    #[test]
    fn voicing_table_triads_and_sevenths() {
        assert_eq!(pitches("C"), vec![48, 52, 55]);
        assert_eq!(pitches("Cm"), vec![48, 51, 55]);
        assert_eq!(pitches("C7"), vec![48, 52, 55, 58]);
        assert_eq!(pitches("Cmaj7"), vec![48, 52, 55, 59]);
        assert_eq!(pitches("Fm7"), vec![53, 56, 60, 63]);
        assert_eq!(pitches("Dbmaj7"), vec![49, 53, 56, 60]);
        assert_eq!(pitches("E7sus4"), vec![52, 57, 59, 62]);
        assert_eq!(pitches("Gsus4"), vec![43, 48, 50]);
        assert_eq!(pitches("Ddim7"), vec![50, 53, 56, 59]);
    }

    #[test]
    fn voicing_table_alterations() {
        assert_eq!(pitches("Cadd9"), vec![48, 52, 55, 62]);
        assert_eq!(pitches("Cno5"), vec![48, 52]);
        assert_eq!(pitches("Bb7#5"), vec![46, 50, 54, 56]);
        assert_eq!(pitches("C9"), vec![48, 52, 55, 58, 62]);
        assert_eq!(pitches("Csus2"), vec![48, 50, 55]);
        assert_eq!(pitches("Cmaj7b5"), vec![48, 52, 54, 59]);
        assert_eq!(pitches("Cm7b5"), vec![48, 51, 54, 58]);
        assert_eq!(pitches("Caug"), vec![48, 52, 56]);
        assert_eq!(pitches("C5"), vec![48, 55]);
        assert_eq!(pitches("Cm6"), vec![48, 51, 55, 57]);
        assert_eq!(pitches("C(b9)"), vec![48, 52, 55, 61]);
        // Slash bass is grammar-valid and ignored (root position).
        assert_eq!(pitches("C/E"), vec![48, 52, 55]);
    }

    #[test]
    fn voicing_unknown_symbols() {
        assert_eq!(realize_symbol("Xyz"), None);
        assert_eq!(realize_symbol("H"), None);
        assert_eq!(realize_symbol("N.C."), None);
        assert_eq!(realize_symbol(""), None);
        assert_eq!(realize_symbol("Cmin7"), None);
    }

    #[test]
    fn segments_weights_holds_and_reps() {
        use crate::frac::Fraction as F;
        let segs = chord_segments("F _ C _", F::one());
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].token.as_deref(), Some("F"));
        assert_eq!(segs[0].dur, F::new(1, 2));
        assert_eq!(segs[1].token.as_deref(), Some("C"));
        assert_eq!(segs[1].start, F::new(1, 2));
        let segs = chord_segments("C@4", F::one());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].dur, F::one());
        let segs = chord_segments("Fm Dbmaj7@3", F::one());
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].dur, F::new(1, 4));
        assert_eq!(segs[1].dur, F::new(3, 4));
        let segs = chord_segments("_ C", F::one());
        assert_eq!(segs[0].token, None);
    }
}