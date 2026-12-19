//! Renumber bar groups 1..n by order. Only the leading numbers change.
//!
//! Faithful port of the Python `renumber` in `scripts/rsn.py`
//! (reson8-studio history, commits 74580fb and 7ee476e, identical there):
//! the file must open with a `+++` TOML header fence; body lines matching
//! `<n> <lane>` whose lane is `@` start a new group (counted 1, 2, ...),
//! and every other numbered line must carry the number of the group it
//! sits in, otherwise renumbering refuses and writes nothing. Only the
//! first run of digits on each numbered line is rewritten; every other
//! byte (spacing, comments, headings, header) is preserved, and the
//! result is the lines joined with `\n` plus one trailing `\n`
//! (Python `splitlines` semantics for LF/CRLF input).
//!
//! The current RSN 1.0 format has no explicit bar numbers (bars are
//! positional `| ... |` groups), so there is nothing to renumber there;
//! `rsn renumber` handles that format as a validated identity copy in
//! `main.rs`. This module implements the legacy `+++` transform.

#[derive(Debug)]
pub struct RenumberError {
    pub line: i128,
    pub message: String,
}

fn err(line: i128, message: String) -> RenumberError {
    RenumberError { line, message }
}

/// True when the first line is a `+++` header fence (after right-trim),
/// i.e. the legacy format Python `renumber` operated on.
pub fn is_legacy(text: &str) -> bool {
    match text.lines().next() {
        Some(first) => first.trim_end() == "+++",
        None => false,
    }
}

/// Python `re.match(r"(\\d+)\\s+(\\S+)", stripped)` -> (digits, lane).
fn match_bar_line(stripped: &str) -> Option<(&str, &str)> {
    let bytes = stripped.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let digits = &stripped[..i];
    let mut j = i;
    while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
        j += 1;
    }
    if j == i || j >= bytes.len() {
        return None;
    }
    let mut k = j;
    while k < bytes.len() && bytes[k] != b' ' && bytes[k] != b'\t' {
        k += 1;
    }
    Some((digits, &stripped[j..k]))
}

/// Replace the first run of ASCII digits in `line` with `new`.
fn replace_first_number(line: &str, new: i128) -> String {
    let bytes = line.as_bytes();
    let start = match bytes.iter().position(|b| b.is_ascii_digit()) {
        Some(p) => p,
        None => return line.to_string(),
    };
    let mut end = start;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    let mut out = String::with_capacity(line.len());
    out.push_str(&line[..start]);
    out.push_str(&new.to_string());
    out.push_str(&line[end..]);
    out
}

/// The Python transform. Errors carry the 1-based line and the Python
/// message text (without its `line N: ` prefix).
pub fn renumber_text(text: &str) -> Result<String, RenumberError> {
    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    if lines.is_empty() || lines[0].trim_end() != "+++" {
        return Err(err(1, "file must start with a +++ header fence".to_string()));
    }
    let end = match lines[1..].iter().position(|ln| ln.trim_end() == "+++") {
        Some(p) => p + 1,
        None => return Err(err(1, "header has no closing +++ fence".to_string())),
    };
    let mut new: i128 = 0;
    let mut old: Option<String> = None;
    for idx in (end + 1)..lines.len() {
        let lno = (idx + 1) as i128;
        let stripped = lines[idx].trim().to_string();
        let (digits, lane) = match match_bar_line(&stripped) {
            Some(m) => m,
            None => continue,
        };
        if lane == "@" {
            new += 1;
            old = Some(digits.to_string());
        } else if old.as_deref() != Some(digits) {
            let old_str = old.as_deref().unwrap_or("None");
            return Err(err(
                lno,
                format!(
                    "bar {} {}: sits in the group of bar {}; fix the grouping first (nothing written)",
                    digits, lane, old_str
                ),
            ));
        }
        let replaced = replace_first_number(&lines[idx], new);
        lines[idx] = replaced;
    }
    Ok(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn renumbers_groups_in_order() {
        let src = "+++\nformat = \"reson8-rsn\"\nversion = 2\n+++\n\n## intro\n7 @ 4/4\n7 Vocal c4:4\n7 Ins c4:4\n9 @ 4/4\n9 Vocal c4:4\n9 Ins c4:4\n";
        let want = "+++\nformat = \"reson8-rsn\"\nversion = 2\n+++\n\n## intro\n1 @ 4/4\n1 Vocal c4:4\n1 Ins c4:4\n2 @ 4/4\n2 Vocal c4:4\n2 Ins c4:4\n";
        assert_eq!(renumber_text(src).unwrap(), want);
    }

    #[test]
    fn preserves_spacing_comments_and_other_bytes() {
        let src = "+++\nversion = 2\n+++\n# a comment with 99 digits\n  30   @   4/4  \n30\tVocal   c4:4  # trailing 5\n";
        let want = "+++\nversion = 2\n+++\n# a comment with 99 digits\n  1   @   4/4  \n1\tVocal   c4:4  # trailing 5\n";
        assert_eq!(renumber_text(src).unwrap(), want);
    }

    #[test]
    fn grouping_mismatch_is_an_error_and_writes_nothing() {
        let src = "+++\nversion = 2\n+++\n5 @ 4/4\n5 Vocal c4:4\n6 Ins c4:4\n";
        let e = renumber_text(src).err().unwrap();
        assert_eq!(e.line, 6);
        assert_eq!(e.message, "bar 6 Ins: sits in the group of bar 5; fix the grouping first (nothing written)");
    }

    #[test]
    fn voice_line_before_any_group_is_an_error() {
        let src = "+++\nversion = 2\n+++\n3 Vocal c4:4\n";
        let e = renumber_text(src).err().unwrap();
        assert_eq!(e.line, 4);
        assert!(e.message.contains("sits in the group of bar None"), "{}", e.message);
    }

    #[test]
    fn missing_fences_are_errors() {
        assert_eq!(renumber_text("").err().unwrap().message, "file must start with a +++ header fence");
        assert_eq!(renumber_text("x\n+++\n").err().unwrap().message, "file must start with a +++ header fence");
        assert_eq!(renumber_text("+++\nversion = 2\n").err().unwrap().message, "header has no closing +++ fence");
    }

    #[test]
    fn already_numbered_is_unchanged_except_final_newline() {
        let src = "+++\nversion = 2\n+++\n1 @ 4/4\n1 Vocal c4:4";
        assert_eq!(renumber_text(src).unwrap(), "+++\nversion = 2\n+++\n1 @ 4/4\n1 Vocal c4:4\n");
    }

    #[test]
    fn idempotent() {
        let src = "+++\nversion = 2\n+++\n10 @ 4/4\n10 Vocal c4:4\n20 @ 4/4\n20 Vocal c4:4\n";
        let once = renumber_text(src).unwrap();
        assert_eq!(renumber_text(&once).unwrap(), once);
    }

    #[test]
    fn legacy_detection() {
        assert!(is_legacy("+++  \nversion = 2\n+++\n"));
        assert!(!is_legacy("rsn 1.0\n"));
        assert!(!is_legacy(""));
    }
}