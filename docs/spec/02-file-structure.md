# 02 · File structure and header

**Scope:** version line, frontmatter, lexical rules, directives and defaults. **Needs:** nothing else.

## Layout of a file

An RSN file is UTF-8 text with the extension `.rsn` and the proposed media type `text/vnd.rsn`. It has four parts in order: a version line, optional YAML frontmatter, header directives and declarations, and the score body. Frontmatter describes the piece; directives describe the music.

```
rsn 1.0
---
title: Twinkle Twinkle
composer: Traditional
tags: [nursery, melody]
---
key C  time 4/4  tempo 100

| c4 c4 g4 g4 | a4 a4 g4@2 |
```

## Frontmatter

Frontmatter is an optional YAML 1.2 block between two `---` lines, directly after the version line.

| Field | Type | Example |
| --- | --- | --- |
| `title`, `subtitle` | string | `title: Little Waltz` |
| `composer`, `lyricist`, `arranger` | string or list | `composer: [Jane Doe, Ravi Rao]` |
| `copyright`, `license` | string | `license: CC-BY-4.0` |
| `source`, `notes` | string | `source: Collected 1952, Kerala` |
| `year` | string | `year: "1824"` |
| `language` | BCP 47 tag, for lyrics | `language: hi` |
| `tags` | list of strings | `tags: [waltz, piano]` |
| `x-<vendor>` | any | `x-acme: {layout: compact}` |

- Frontmatter MUST NOT hold musical settings (`key`, `time`, `tempo`, parts, staves). These can change mid-piece, so they stay in RSN syntax.
- Tools MUST read scalar values as strings unless the table gives another type. Writers SHOULD quote values that look like numbers, dates or booleans.
- Unknown fields MUST be kept when the file is re-saved.
- Files without frontmatter MAY use one-line directives (`title "..."`, `composer "..."`). If both forms set a field, frontmatter wins and tools SHOULD warn (`RSN-W301`, see 11).

## Lexical rules

- **Version line.** The first non-blank, non-comment line MUST be `rsn <major>.<minor>`.
- **Comments.** `//` runs to the end of the line. `/* ... */` is a block comment and does not nest. Comment markers inside strings are text.
- **Whitespace.** Spaces and tabs separate tokens. Newlines end lines; a blank line ends a system (see 05).
- **Line continuation.** A music line MAY continue on the next line if that line has no label and starts with a bar line. Both lines count as one for bar counting.
- **Case.** Note names, commands and keywords are lowercase. Uppercase is reserved for keys (`G`, `Em`), chord symbols and `R` (whole-bar rest).
- **Strings.** Double quotes, with `\"` for a quote and `\\` for a backslash.

## Directives

A directive is a keyword and its value; several MAY share a line. Between bars it takes effect from the next bar. Inside a bar it is written with a backslash (`\key D`) and takes effect at that point (see 07).

| Directive | Example | Meaning |
| --- | --- | --- |
| `title`, `subtitle` | `title "Sonata"` | Score titles |
| `composer`, `lyricist`, `arranger` | `composer "J. Doe"` | Credits |
| `copyright`, `source`, `notes` | `copyright "CC BY 4.0"` | Rights and free text |
| `key` | `key G`, `key Em`, `key D dorian`, `key none`, `key [f# c# g#]` | Key signature and mode; brackets give a custom signature |
| `time` | `time 4/4`, `time C`, `time C\|`, `time 3+2+2/8`, `time none` | Time signature, additive or free (see 04) |
| `tempo` | `tempo 100`, `tempo q.=60 "Allegro"` | Beats per minute; beat is `q` unless `w`, `h`, `e`, `s` or a dotted form is given |
| `pickup` | `pickup 1/4` | Length of the opening anacrusis bar |
| `beams` | `beams 3+3+2` | Beam grouping in eighths, overriding the default |
| `transpose` | `transpose -2` | Written-to-sounding shift in semitones |
| `feel` | `feel swing8 2:1`, `feel straight` | Playback feel |
| `mark` | `mark A`, `mark auto` | Rehearsal mark before the next bar |
| `section` | `section "Chorus"` | Named section, not printed |

Defaults: `key C`, `time 4/4`, `tempo 120`, `feel straight`. There is no octave setting: every note states its own octave (see 03).
