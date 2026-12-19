# 12 · Formal grammar

**Scope:** the normative EBNF for all line types and the tie-breaking rules. **Needs:** nothing for syntax; meaning lives in 02 to 10.

## Notation

The grammar is ISO 14977 EBNF and is normative for syntax. Meaning (key signatures, bar arithmetic) is defined in 02 to 10. Whitespace (`ws`) is allowed between elements unless noted. Inside a note, chord suffix, group suffix or bar line token, no whitespace is allowed.

## File and header

```
file          = { blank } , version_line , [ frontmatter ] , { block } ;
version_line  = "rsn" , ws , digits , "." , digits , nl ;
frontmatter   = "---" , nl , yaml_text , "---" , nl ;          (* YAML 1.2 *)
block         = directive_line | decl_line | let_line | include_line | system | blank ;
blank         = [ ws ] , nl ;

directive_line= directive , { ws , directive } , nl ;
directive     = keyword , ws , value , { ws , option } ;
keyword       = "title" | "subtitle" | "composer" | "lyricist" | "arranger"
              | "copyright" | "source" | "notes" | "key" | "time" | "tempo"
              | "pickup" | "beams" | "transpose"
              | "feel" | "mark" | "section" | "kit" | vendor_word ;
value         = word | string | custom_key ;
custom_key    = "[" , key_note , { ws , key_note } , "]" ;
key_note      = letter , accidental ;                (* no octave: f# means every F *)
decl_line     = ( "part" , ws , ident , [ ws , string ]
              | "staff" , ws , staff_id ) , { ws , option } , nl ;
option        = ident , "=" , ( word | string | word , "," , word , { "," , word } ) ;
let_line      = "let" , ws , ident , ws , "=" , ws , ( bar_seq | bar_body ) , nl ;
include_line  = "include" , ws , string , nl ;
vendor_word   = "x-" , ident , { "." , ident } ;
```

## Systems and lines

```
system        = line_entry , { line_entry } ;           (* ends at a blank line *)
line_entry    = music_line | text_line ;
music_line    = [ staff_label , ":" ] , [ digits ] , bar_seq , nl , { bar_seq , nl } ;
                (* later bar_seq lines are continuations: no label *)
bar_seq       = barline , { bar_body , barline } ;
staff_label   = staff_id , [ ".v" , digits ] ;
staff_id      = ident , [ "." , ident ] ;

text_line     = text_label , ":" , barline , { text_body , barline } , nl ;
text_label    = [ staff_id , "." ] , ( "ly" , [ digits ] | "ch" | "fb" ) ;
text_body     = lyric_body | chord_body | figure_body ;  (* chosen by the label *)

barline       = "|:" | ":|:"
              | ":|" , [ "x" , digits | volta_nums ]
              | ( "||" | "|]" | "|" ) , [ volta_nums ] ;
volta_nums    = digits , { "," , digits } ;
```

## Bar contents

```
bar_body      = { element } ;
element       = item | event | beam_group | motif_ref ;
beam_group    = "{" , bar_body , "}" ;
motif_ref     = "$" , ident , [ "^" , [ "-" ] , ( digits | interval ) ] ;
interval      = ( "m" | "M" | "P" | "A" | "d" ) , digits ;

item          = { slur_open } , core , item_suffix ;
core          = note | rest | chord | group | cue | multirest | "_" ;
slur_open     = "(" | "\(" ;
multirest     = "R" , [ "*" , digits ] ;
rest          = "r" | "s" ;
cue           = "\cue" , "[" , bar_body , "]" ;

note          = pitch_name | drum_name | string_fret ;
pitch_name    = letter , [ accidental ] , [ "?" ] , octave , [ cents ] ;   (* octave is required *)
letter        = "a" | "b" | "c" | "d" | "e" | "f" | "g" ;
accidental    = "##" | "#" | "bb" | "b" | "n" ;
octave        = digits ;                              (* scientific: c4 = middle C *)
cents         = "<" , ( "+" | "-" ) , digits , ">" ;
drum_name     = lower , { lower } ;                     (* names of the active kit *)
string_fret   = digits , "." , ( digits | "x" ) , [ "h" | "p" | "/" ] ;

chord         = "[" , layer , "," , layer , { "," , layer } , "]" ;
group         = [ digits , ":" , digits ] , "[" , layer , "]" ;
layer         = bar_body ;

item_suffix   = [ duration | weight ] , [ repeat ] , [ "~" ] ,
                { articulation } , { attachment } ;
duration      = ":" , ( "1" | "2" | "4" | "8" | "16" | "32" | "64" ) , { "." } ;
weight        = "@" , number ;
number        = digits , [ ( "." | "/" ) , digits ] ;
repeat        = ( "!" | "*" ) , digits ;
articulation  = "''" | "'" | "='" | "=" | ">" | "^" ;
attachment    = command | text | ")" | "\)" ;

event         = command | text | arg_command | grace , ws , item ;
command       = "\" , ( cmd_word , { "." , cmd_word } | "<" | ">" | "!" ) ;
cmd_word      = alnum , { alnum | "#" | "_" | ":" | "/" } ;
arg_command   = "\" , ( "key" | "time" | "tempo" | "clef" | "len" | "staff" | "feel" ) ,
                ws , value , { ws , value } ;
grace         = "\" , ( "grace" | "acc" | "app" ) , "[" , bar_body , "]" ;
text          = ( "^" | "_" ) , string ;
```

## Lyric, chord and figure lines

```
lyric_body    = { syllables | "_" | "*" } ;
syllables     = syllable , { ( "-" | "~" ) , syllable } , [ "-" ] ;
                (* a trailing "-" continues the word into the next bar *)
syllable      = [ "+" ] , ( lyric_chars | string ) ;   (* "+": also on a tied-into note *)

chord_body    = { ( chord_symbol | "N.C." ) , [ duration | weight ] | "_" } ;
chord_symbol  = root , [ quality ] , { extension } ,
                [ "(" , extension , { "," , extension } , ")" ] , [ "/" , root ] ;
root          = ( "A" | "B" | "C" | "D" | "E" | "F" | "G" ) , [ "#" | "b" ] ;
quality       = "mmaj7" | "maj7" | "m7b5" | "m7" | "m6" | "m" | "dim7" | "dim"
              | "aug" | "sus2" | "sus4" | "7" | "6" | "5" ;
extension     = [ "#" | "b" | "add" | "no" ] , digits ;

figure_body   = { figure , [ duration | weight ] | "_" } ;
figure        = fig , { "/" , fig } ;
fig           = [ fig_acc ] , digits , [ fig_acc ] | fig_acc ;
fig_acc       = "#" | "b" | "n" ;
```

## Lexical

```
ident         = alpha , { alpha | digit | "_" | "-" } ;
word          = ( alnum | sym ) , { alnum | sym } ;      (* any run of non-space, non-quote characters *)
string        = '"' , { char - ( '"' | "\" ) | '\"' | '\\' } , '"' ;
digits        = digit , { digit } ;
comment       = "//" , { char } , nl | "/*" , { char } , "*/" ;  (* removed before parsing *)
```

## Resolving ambiguity

1. **Longest match.** Tokens are read greedily: `''` before `'`, `##` before `#`, `:|:` before `:|`, `mmaj7` before `m`.
2. **Flats.** `b` right after a letter is a flat; a `b` that starts a token is the note B.
3. **Staff type.** On a `perc` staff, tokens are kit names, never note letters. On a `tab` staff, `digits.digits` is a string and fret.
4. **Attach vs event.** A backslash command, text, `)` or `\)` directly after an item attaches to it. After whitespace it is an event. `(` and `\(` directly before an item open a slur on it.
5. **`^` and `_`.** Followed by `"`, they start text. Directly after a motif reference, `^` is a transposition. Directly after an item, `^` is marcato. A `_` standing alone is a hold.
6. **Chord or voices.** In `[a, b]`, if every layer has one item it is a chord; otherwise each layer is a voice.
7. **`~`.** Directly after an item it is a tie. In a lyric line it joins syllables. It has no other meaning.
8. **Reserved names.** `ly`, `ly<n>`, `ch`, `fb` and `v<n>` MUST NOT be part or staff ids, and `r`, `s` MUST NOT be kit names.
