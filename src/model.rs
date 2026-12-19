use crate::frac::Fraction as F;
use std::collections::HashMap;
use std::fmt;

pub const PPQ: i128 = 960;
pub const DEFAULT_VELOCITY: f64 = 80.0;
pub const HAIRPIN_STEP: i128 = 20;
pub const BEND_RANGE: i128 = 200;
pub const MAX_NESTING: usize = 100;
pub const MAX_BAR_ITEMS: usize = 10000;
pub const MAX_REPEATED: usize = 100000;
pub const MAX_BARS: usize = 100000;
pub const MAX_REST_BARS: usize = 10000;
pub const MAX_NOTES: usize = 500000;
pub const MAX_PLAYED_BARS: usize = 200000;
pub const MAX_MOTIF_DEPTH: usize = 32;
pub const MAX_MOTIF_TEXT: usize = 1000000;

pub fn dyn_level(name:&str)->Option<i128>{ match name{"pppp"=>Some(16),"ppp"=>Some(24),"pp"=>Some(36),"p"=>Some(48),"mp"=>Some(64),"mf"=>Some(80),"f"=>Some(96),"ff"=>Some(108),"fff"=>Some(118),"ffff"=>Some(127),_=>None} }
pub fn sudden(name:&str)->Option<i128>{ match name{"sf"|"sfz"=>Some(25),"sffz"=>Some(35),"fz"=>Some(25),"rf"=>Some(20),"rfz"=>Some(25),"fp"=>Some(20),"sfp"=>Some(25),_=>None} }
pub fn vel_value(name:&str)->Option<i128>{ if let Some(n)=name.strip_prefix("vel"){ if !n.is_empty() && n.chars().all(|c|c.is_ascii_digit()){ let v:i128=n.parse().ok()?; return Some(v.clamp(1,127)); } } None }
pub fn ottava(name:&str)->Option<i128>{ match name{"8va"=>Some(12),"8vb"=>Some(-12),"15ma"=>Some(24),"15mb"=>Some(-24),"loco"=>Some(0),_=>None} }
pub fn gate_normal()->F{F::new(9,10)} pub fn gate_legato()->F{F::one()} pub fn gate_slur()->F{F::new(21,20)}
pub fn artic_gate(a:&str)->Option<F>{ match a{"'"=>Some(F::new(1,2)),"''"=>Some(F::new(1,4)),"="=>Some(F::one()),"='"=>Some(F::new(3,4)),_=>None} }
pub fn fermata_factor(name:&str)->Option<F>{ match name{"fermata"|"fermata.short"=>Some(F::new(3,2)),"fermata.long"=>Some(F::new(2,1)),_=>None} }
pub const TIMING_PLAIN:&[&str]=&["ring","flam","drag","roll","buzz","arpeggio","arpeggio.up","arpeggio.down","strum","strum.down","strum.up","rasgueado"];
pub fn timing_param(name:&str)->Option<(String,i128)>{ for k in ["trem2","trem","rasgueado"]{ let p=format!("{}:",k); if let Some(r)=name.strip_prefix(&p){ if !r.is_empty()&&r.chars().all(|c|c.is_ascii_digit()){ return Some((k.to_string(), r.parse().ok()?)); } } } None }
pub const TREM_DENOMS:&[i128]=&[1,2,4,8,16,32,64];

#[derive(Clone,Debug)]
pub struct RSNError{ pub code:String, pub message:String, pub file:String, pub line:i128, pub col:i128 }
impl RSNError{ pub fn new(code:&str,msg:&str,file:&str,line:i128,col:i128)->Self{ RSNError{code:code.to_string(),message:msg.to_string(),file:file.to_string(),line,col} }
 pub fn format(&self)->String{ format!("{}:{}:{} error RSN-{}: {}",self.file,self.line,self.col,self.code,self.message)} }
impl fmt::Display for RSNError{ fn fmt(&self,f:&mut fmt::Formatter)->fmt::Result{ write!(f,"{}",self.format()) } }
impl std::error::Error for RSNError{}
pub type Res<T>=Result<T,RSNError>;

#[derive(Clone,Debug,PartialEq)]
pub struct Src{ pub file:String, pub line:i128, pub col:i128 }
impl Src{ pub fn new(file:&str,line:i128,col:i128)->Src{Src{file:file.to_string(),line,col}} pub fn at(file:&str,line:i128)->Src{Src::new(file,line,1)} }

pub const NOTE_LETTERS:&str="cdefgab";
pub const LETTER_SEMIS:[i128;7]=[0,2,4,5,7,9,11];
pub fn acc_value(a:&str)->i128{ match a{"##"=>2,"#"=>1,"bb"=>-2,"b"=>-1,_=>0} }
pub fn major_fifths(c:char)->Option<i128>{ match c{'C'=>Some(0),'D'=>Some(2),'E'=>Some(4),'F'=>Some(-1),'G'=>Some(1),'A'=>Some(3),'B'=>Some(5),_=>None} }
pub fn mode_shift(m:&str)->Option<i128>{ match m{"major"|"ionian"=>Some(0),"dorian"=>Some(-2),"phrygian"=>Some(-4),"lydian"=>Some(1),"mixolydian"=>Some(-1),"minor"|"aeolian"=>Some(-3),"locrian"=>Some(-5),_=>None} }
pub fn is_mode(m:&str)->bool{ mode_shift(m).is_some() }
pub fn alts_for_fifths(fifths:i128)->[i128;7]{ let mut alts=[0i128;7]; let sharp="fcgdaeb"; let flat="beadgcf";
 for k in 0..fifths.abs(){ let idx=if fifths>0{ sharp.chars().nth((k%7)as usize).unwrap() } else { flat.chars().nth((k%7)as usize).unwrap() };
  let pos=NOTE_LETTERS.find(idx).unwrap(); alts[pos]+= if fifths>0{1}else{-1}; } alts }

pub fn gm_drums()->HashMap<String,i128>{ let pairs=[("bd",36),("ss",37),("sn",38),("cl",39),("ft",41),("hh",42),("hhp",44),("lt",45),("hho",46),("mt",47),("cr",49),("ht",50),("rd",51),("rb",53),("tb",54),("cb",56)]; pairs.iter().map(|(k,v)|(k.to_string(),*v)).collect() }
pub fn tunings(name:&str)->Option<&'static str>{ match name{"guitar"=>Some("e2,a2,d3,g3,b3,e4"),"dropd"=>Some("d2,a2,d3,g3,b3,e4"),"bass4"=>Some("e1,a1,d2,g2"),"bass5"=>Some("b0,e1,a1,d2,g2"),"ukulele"=>Some("g4,c4,e4,a4"),_=>None} }

pub const GM_PROGRAMS:&str="Acoustic Grand Piano|Bright Acoustic Piano|Electric Grand Piano|Honky-tonk Piano|Electric Piano 1|Electric Piano 2|Harpsichord|Clavinet|Celesta|Glockenspiel|Music Box|Vibraphone|Marimba|Xylophone|Tubular Bells|Dulcimer|Drawbar Organ|Percussive Organ|Rock Organ|Church Organ|Reed Organ|Accordion|Harmonica|Tango Accordion|Acoustic Guitar (nylon)|Acoustic Guitar (steel)|Electric Guitar (jazz)|Electric Guitar (clean)|Electric Guitar (muted)|Overdriven Guitar|Distortion Guitar|Guitar Harmonics|Acoustic Bass|Electric Bass (finger)|Electric Bass (pick)|Fretless Bass|Slap Bass 1|Slap Bass 2|Synth Bass 1|Synth Bass 2|Violin|Viola|Cello|Contrabass|Tremolo Strings|Pizzicato Strings|Orchestral Harp|Timpani|String Ensemble 1|String Ensemble 2|Synth Strings 1|Synth Strings 2|Choir Aahs|Voice Oohs|Synth Voice|Orchestra Hit|Trumpet|Trombone|Tuba|Muted Trumpet|French Horn|Brass Section|Synth Brass 1|Synth Brass 2|Soprano Sax|Alto Sax|Tenor Sax|Baritone Sax|Oboe|English Horn|Bassoon|Clarinet|Piccolo|Flute|Recorder|Pan Flute|Blown Bottle|Shakuhachi|Whistle|Ocarina|Lead 1 (square)|Lead 2 (sawtooth)|Lead 3 (calliope)|Lead 4 (chiff)|Lead 5 (charang)|Lead 6 (voice)|Lead 7 (fifths)|Lead 8 (bass + lead)|Pad 1 (new age)|Pad 2 (warm)|Pad 3 (polysynth)|Pad 4 (choir)|Pad 5 (bowed)|Pad 6 (metallic)|Pad 7 (halo)|Pad 8 (sweep)|FX 1 (rain)|FX 2 (soundtrack)|FX 3 (crystal)|FX 4 (atmosphere)|FX 5 (brightness)|FX 6 (goblins)|FX 7 (echoes)|FX 8 (sci-fi)|Sitar|Banjo|Shamisen|Koto|Kalimba|Bagpipe|Fiddle|Shanai|Tinkle Bell|Agogo|Steel Drums|Woodblock|Taiko Drum|Melodic Tom|Synth Drum|Reverse Cymbal|Guitar Fret Noise|Breath Noise|Seashore|Bird Tweet|Telephone Ring|Helicopter|Applause|Gunshot";
pub fn norm_name(s:&str)->String{ s.to_lowercase().chars().filter(|c|c.is_ascii_alphanumeric()).collect() }
pub fn gm_lookup(name:&str)->Option<i128>{ let n=norm_name(name);
 match n.as_str(){"piano"=>return Some(0),"guitar"|"nylonguitar"=>return Some(24),"steelguitar"=>return Some(25),"electricguitar"=>return Some(27),"bass"|"electricbass"=>return Some(33),"strings"=>return Some(48),"organ"=>return Some(19),"harp"=>return Some(46),"sax"=>return Some(65),"choir"|"voice"=>return Some(52),"drums"|"drumkit"=>return Some(0),_=>{}}
 for (i,p) in GM_PROGRAMS.split('|').enumerate(){ if norm_name(p)==n { return Some(i as i128);} } None }

pub const KEYWORDS:&[&str]=&["title","subtitle","composer","lyricist","arranger","copyright","source","notes","license","key","time","tempo","pickup","beams","transpose","feel","mark","section","kit","midi.gchord"];
pub const META_KEYWORDS:&[&str]=&["title","subtitle","composer","lyricist","arranger","copyright","source","notes","license"];
pub const FRONTMATTER_MUSIC:&[&str]=&["key","time","tempo","part","parts","staff","staves","clef","pickup","beams","transpose","feel","kit"];
pub const PART_OPTIONS:&[&str]=&["short","instrument","transpose","group"];
pub const STAFF_OPTIONS:&[&str]=&["clef","lines","key","time","tuning","capo","of","kit","from","to"];
pub const CLEFS:&[&str]=&["treble","bass","alto","tenor","soprano","mezzo","baritone","treble8vb","treble8va","bass8vb","perc","tab"];
pub const ARG_COMMANDS:&[&str]=&["key","time","tempo","clef","len","staff","feel"];

#[derive(Clone,Debug)]
pub struct Cmd{ pub name:String, pub args:Vec<String>, pub col:i128 }
#[derive(Clone,Debug)]
pub enum Element{ Cmd(Cmd), Grace{kind:String, elements:Vec<Element>, col:i128}, Item(Item) }
#[derive(Clone,Debug,PartialEq)]
pub enum PitchKind{ Pitch, Drum, Tab }
#[derive(Clone,Debug)]
pub struct PitchTok{ pub kind:PitchKind, pub letter:usize, pub acc:Option<String>, pub octave:i128, pub cents:i128, pub name:String, pub string:i128, pub fret:Option<i128>, pub tech:String, pub caution:bool, pub col:i128 }
impl PitchTok{ pub fn pitch(letter:usize,acc:Option<String>,octave:i128,cents:i128,caution:bool,col:i128)->Self{ PitchTok{kind:PitchKind::Pitch,letter,acc,octave,cents,name:String::new(),string:0,fret:None,tech:String::new(),caution,col} }
 pub fn drum(name:&str,col:i128)->Self{ PitchTok{kind:PitchKind::Drum,letter:0,acc:None,octave:4,cents:0,name:name.to_string(),string:0,fret:None,tech:String::new(),caution:false,col} }
 pub fn tab(string:i128,fret:Option<i128>,tech:&str,col:i128)->Self{ PitchTok{kind:PitchKind::Tab,letter:0,acc:None,octave:4,cents:0,name:String::new(),string,fret,tech:tech.to_string(),caution:false,col} } }
pub type Member=(PitchTok,bool,Vec<Cmd>,Vec<String>);
#[derive(Clone,Debug)]
pub struct Item{ pub kind:String, pub pitch:Option<PitchTok>, pub members:Vec<Member>, pub children:Vec<Element>, pub layers:Vec<Vec<Element>>, pub dur:Option<F>, pub weight:F, pub reps:Vec<(char,i128)>, pub tie:bool, pub arts:Vec<String>, pub attach:Vec<Cmd>, pub slur_open:i128, pub slur_close:i128, pub col:i128, pub size:i128 }
impl Item{ pub fn new(kind:&str,col:i128)->Self{ Item{kind:kind.to_string(),pitch:None,members:vec![],children:vec![],layers:vec![],dur:None,weight:F::one(),reps:vec![],tie:false,arts:vec![],attach:vec![],slur_open:0,slur_close:0,col,size:1} } }

#[derive(Clone,Debug)]
pub struct Part{ pub id:String, pub name:String, pub program:i128, pub transpose:i128, pub channel:i128, pub order:usize, pub src:Option<Src>, pub staff_ids:Vec<String> }
#[derive(Clone,Debug)]
pub struct Staff{ pub id:String, pub part_idx:usize, pub clef:String, pub kind:String, pub key:Option<Vec<i128>>, pub time:Option<TimeSig>, pub tuning:Option<Vec<i128>>, pub capo:i128, pub of:Option<String>, pub src:Option<Src> }
#[derive(Clone,Debug,PartialEq)]
pub enum TimeSig{ Sig(i128,i128), Free }
impl TimeSig{ pub fn len(&self)->Option<F>{ match self{ TimeSig::Sig(n,d)=>Some(F::new(*n,*d)), TimeSig::Free=>None } } pub fn fmt_sig(&self)->String{ match self{TimeSig::Sig(n,d)=>format!("{}/{}",n,d),TimeSig::Free=>"free".to_string()} } }

#[derive(Clone,Debug)]
pub struct GBar{ pub index:usize, pub start_repeat:bool, pub end_repeat:i128, pub left_volta:Option<Vec<i128>>, pub right_kind:String, pub lines:Vec<((String,i128),String,Src)>, pub directives:Vec<(String,Vec<String>,Src)>, pub nav:Vec<String>, pub jump:Option<(String,String)>, pub volta:Option<Vec<i128>>, pub vgroup:i128, pub src:Option<Src>, pub before:i128, pub lyrics:Vec<((String,i128),String,Src)>, pub symbols:Vec<(String,String,String,Src)> }

#[derive(Clone,Debug)]
pub struct NoteEv{ pub off:F, pub dur:F, pub midi:i128, pub gate:F, pub accent:i128, pub mult:f64, pub tie:bool, pub vid:String, pub staff:String, pub cents:i128, pub start:F, pub end:F, pub sound_end:F, pub absorbed:bool, pub part_idx:Option<usize>, pub src:Option<Src>, pub tie_src:Option<Src>, pub spell:Option<(PitchTok,i128)>, pub origin:Option<usize>, pub skip_slot:bool, pub bend_env:Vec<(F,i128)>, pub tab_string:i128, pub tech:String, pub gliss:bool, pub harm_off:i128, pub orn:bool, pub orn_head:bool, pub vel_override:Option<i128>, pub vel:i128 }
impl NoteEv{ pub fn base(off:F,dur:F,midi:i128,gate:F,accent:i128,mult:f64,tie:bool,vid:&str,staff:&str)->Self{ NoteEv{off,dur,midi,gate,accent,mult,tie,vid:vid.to_string(),staff:staff.to_string(),cents:0,start:F::zero(),end:F::zero(),sound_end:F::zero(),absorbed:false,part_idx:None,src:None,tie_src:None,spell:None,origin:None,skip_slot:false,bend_env:vec![],tab_string:0,tech:String::new(),gliss:false,harm_off:0,orn:false,orn_head:false,vel_override:None,vel:0} } }

#[derive(Clone,Debug,Default)]
pub struct BarOut{ pub notes:Vec<usize>, pub dyn_:Vec<(F,String,i128,Src)>, pub cc:Vec<(F,i128,i128)>, pub tempo:Vec<(F,f64)>, pub curves:Vec<(F,String,Option<f64>)>, pub fermatas:Vec<(F,F,F)>, pub feel_changes:Vec<(F,Option<(F,F)>)> }
#[derive(Clone,Debug)]
pub struct BarRecord{ pub tempo:f64, pub feel:Option<(F,F)>, pub sig:Option<(i128,i128)>, pub lengths:Vec<(String,Option<F>)>, pub outs:Vec<(String,BarOut)> }
impl BarRecord{ pub fn out(&self,id:&str)->Option<&BarOut>{ self.outs.iter().find(|(s,_)|s==id).map(|(_,o)|o) } }

#[derive(Clone,Debug)]
pub struct VState{ pub trstack:Vec<i128>, pub ottava:i128, pub slurs:Vec<usize>, pub phrases:Vec<usize>, pub last_notes:Vec<usize>, pub pending_accent:i128, pub pending_graces:Vec<(String,Vec<Element>)>, pub bend_state:HashMap<i128,i128>, pub pending_release:bool, pub pending_ghost:bool, pub pending_pm:bool, pub pending_ring:bool, pub pending_chunk:bool, pub pending_vel:Option<i128>, pub pending_pick:i128, pub pending_fermata:Option<F> }
impl Default for VState{ fn default()->Self{ VState{trstack:vec![],ottava:0,slurs:vec![],phrases:vec![],last_notes:vec![],pending_accent:0,pending_graces:vec![],bend_state:HashMap::new(),pending_release:false,pending_ghost:false,pending_pm:false,pending_ring:false,pending_chunk:false,pending_vel:None,pending_pick:0,pending_fermata:None} } }
#[derive(Clone,Debug,Default)]
pub struct SState{ pub key_inline:Option<Vec<i128>>, pub time_inline:Option<TimeSig>, pub bar_acc:HashMap<(usize,i128),i128>, pub courtesy:Vec<(usize,i128)>, pub tied:HashMap<(String,usize,i128),(i128,F)>, pub tied_midi:HashMap<(String,i128),F> }
pub type Feel = Option<(F,F)>;