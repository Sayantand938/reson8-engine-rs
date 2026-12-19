# 11 · Validation and errors

**Scope:** message format and every error and warning code. **Needs:** nothing; codes point to the tab that defines the rule.

## Message format

Tools SHOULD report problems in one form, so messages read the same in every tool and can be parsed by agents:

```
<file>:<line>:<column> <severity> RSN-<code>: <message>

waltz.rsn:12:18 error RSN-E101: bar 7 overflows by 1/8 (absolute values total 9/8 in 4/4)
waltz.rsn:15:1 warning RSN-W201: lyric bar 3 has 5 syllables for 4 notes
```

- Lines and columns count from 1; columns count Unicode code points.
- Severity is `error` or `warning`. A file with any error is invalid; warnings never make it invalid.
- Tools MAY also output JSON objects with the keys `file`, `line`, `column`, `severity`, `code`, `message`.

## Errors

| Code | Meaning | Rule in |
| --- | --- | --- |
| `E101` | Absolute values exceed the bar length | 04 |
| `E102` | Absolute values fall short and no weighted item fills the bar | 04 |
| `E103` | Item has both a duration and a weight | 03 |
| `E104` | Weight is zero or negative | 04 |
| `E105` | Tie has no following note of the same pitch in any pass through the piece | 04 |
| `E106` | Weights used in free time without `\len` | 04 |
| `E201` | Lines in a system have different bar counts | 05 |
| `E202` | Bar lines or repeats disagree across a system | 05 |
| `E203` | Volta pass numbers missing or repeated | 07 |
| `E204` | `\ds` without `\segno`, or `\tocoda` without `\coda` | 07 |
| `E301` | Unknown token | 12 |
| `E302` | Unknown command (not `\x-` vendor) | 06 |
| `E303` | Malformed note, chord or group | 03, 12 |
| `E304` | Unterminated string or block comment | 02 |
| `E305` | Slur not closed in the same voice, or closed without being opened | 06 |
| `E306` | Hairpin left open at the end | 06 |
| `E307` | Tab technique with no next note on the same string | 09 |
| `E308` | Note without an octave number (write c4, not c) | 03 |
| `E401` | Label or staff used before it is declared, declared twice, or given a reserved id | 05, 12 |
| `E402` | Motif refers to itself | 10 |
| `E403` | Motif defined twice | 10 |
| `E404` | Circular include, or included file not found | 10 |
| `E405` | Unknown major version | 14 |
| `E406` | Musical setting in frontmatter | 02 |

## Warnings

| Code | Meaning | Rule in |
| --- | --- | --- |
| `W201` | Lyric bar does not match its notes | 08 |
| `W202` | Bar-number check does not match | 05 |
| `W203` | Unknown chord symbol or figure, kept as text | 08 |
| `W204` | Lyric, chord or figured-bass line with no music line or staff to align to | 08 |
| `W301` | Field set in both frontmatter and a directive | 02 |
| `W302` | Redundant accidental | 03 |
| `W303` | Reserved and unused (element above a tool’s conformance level; held for a future conformance-level tool, never emitted) | 14 |
| `W304` | Value the tool cannot use as written, such as an unknown instrument; a substitute is used | 14 |
| `W305` | Inline `\time` on one staff leaves parallel staves with different meters in the same bar | 05 |
| `W306` | Chord or figure bar whose explicit durations/weights do not sum to the meter | 08 |

`W303` is reserved and unused, and `rsn midi` never emits it: warning on every unplayed element would make valid spec examples warn, so the code is held rather than assigned. `rsn midi` emits every other code above: it reads every element of all three levels, and `docs/usage-manual.md` lists the ones it reads but does not play. It reports `W302` only when the same accidental is already written earlier in the bar, not when it repeats the key signature.

Code ranges: `E1xx` rhythm, `E2xx` systems and form, `E3xx` tokens and syntax, `E4xx` declarations, motifs and files, `W2xx` alignment, `W3xx` style and tooling. New codes are only ever added, never reused.
