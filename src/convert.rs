use crate::barparser::BarParser;
use crate::frac::{round_half_even_f64, Fraction as F};
use crate::model::*;
use crate::parse::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone,Debug)]
pub struct Resolved{ pub midi:i128, pub cents:i128, pub dead:bool, pub tech:String, pub spell:Option<(PitchTok,i128)>, pub src:Src }
#[derive(Clone,Debug,Default)]
pub struct MemberMods{ pub ghost:bool,pub pm:bool,pub ring:bool,pub chunk:bool,pub vel:Option<i128>,pub pick:i128,pub pick_set:bool,pub accent:i128,pub arts:Vec<String> }
pub fn voice_of_str(vid:&str)->String{ vid.split('/').next().unwrap_or("").to_string() }
pub fn sounding_item(it:&Item)->bool{ if it.kind=="note"||it.kind=="chord"{return true;} if it.kind=="group"{return it.children.iter().any(|e|if let Element::Item(c)=e{sounding_item(c)}else{false});} if it.kind=="voices"{return it.layers.iter().any(|l|l.iter().any(|e|if let Element::Item(c)=e{sounding_item(c)}else{false}));} false }
pub fn parse_curve(n:&str)->Option<(String,Option<f64>)>{ for k in ["rit","rall","accel"]{ if n==k{return Some((k.to_string(),None));} if let Some(r)=n.strip_prefix(&format!("{}:",k)){ if let Ok(v)=r.parse::<f64>(){return Some((k.to_string(),Some(v)));} } } None }
#[derive(Clone,Debug)]
pub struct Atom{ pub key:(String,i128),pub midi:i128,pub cents:i128,pub gate:F,pub mult:f64,pub tie:bool,pub src:Src,pub spell:Option<(PitchTok,i128)>,pub accent:i128,pub vel:Option<i128>,pub tab_string:i128,pub tech:String,pub bend_env:Vec<(F,i128)>,pub harm_off:i128,pub gliss:bool }
pub fn harm_off_of(names:&[String])->i128{ for nm in names{ if nm.starts_with("harm"){ let r=&nm[4..]; if r.is_empty(){return 12;} if let Ok(n)=r.parse::<f64>(){ if n>=2.0{return round_half_even_f64(12.0*(n.log2())) as i128;} } return 0; } } 0 }
pub fn aux_tok(pt:&PitchTok,step:i128,acc:Option<String>)->PitchTok{ let letter=((pt.letter as i128+step).rem_euclid(7)) as usize; let octave=pt.octave+(pt.letter as i128+step).div_euclid(7); PitchTok::pitch(letter,acc,octave,0,false,pt.col) }
pub fn segments_fn(total:F,sub:F,min_count:i128)->Vec<(F,F)>{ let cnt0=total.floor_div(sub); let count=std::cmp::max(min_count,cnt0); if count==1{return vec![(F::zero(),total)];} if cnt0<min_count{ let step=total/F::int(count); return (0..count).map(|i|(step*F::int(i),step)).collect(); } (0..count).map(|i|{ let off=sub*F::int(i); let dur=if i<count-1{sub}else{total-sub*F::int(count-1)}; (off,dur)}).collect() }
pub fn order_atoms(atoms:&[Atom],reverse:bool)->Vec<Atom>{ let mut v=atoms.to_vec(); let key=|a:&Atom|->i128{ if let Some((pt,base))= &a.spell{ base+pt.acc.as_deref().map(acc_value).unwrap_or(0)}else{a.midi} }; v.sort_by_key(|a|key(a)); if reverse{v.reverse();} v }
pub fn min_frac(a:F,b:F)->F{ if a<b{a}else{b} }
pub fn orn_segments(kind:&str,share:F,next_hint:bool)->Vec<(F,F,String)>{
 let slot=F::new(1,32);
 if share<F::new(2,1)*slot{return vec![(F::zero(),share,"main".to_string())];}
 if kind=="trill"{
   let term=if share>=F::new(1,2){F::new(1,4)}else{F::zero()}; let alt_end=share-term; let n=alt_end.floor_div(slot);
   let mut segs:Vec<(F,F,String)>=vec![];
   for i in 0..n{ segs.push((slot*F::int(i),slot,if i%2==0{"main".to_string()}else{"upper".to_string()})); }
   if !segs.is_empty(){ let last=segs.last_mut().unwrap(); last.1+=alt_end-slot*F::int(n); }
   if term>F::zero(){ let q=term/F::new(4,1); for (i,r) in ["upper","main","lower","main"].iter().enumerate(){ segs.push((alt_end+q*F::int(i as i128),q,r.to_string())); } }
   else if !segs.is_empty()&&segs.last().unwrap().2!="main"{ segs.last_mut().unwrap().2="main".to_string(); }
   return segs;
 }
 if kind=="mordent"||kind=="prall"{
   let other=if kind=="mordent"{"upper"}else{"lower"};
   if share<=F::new(3,1)*slot{ let q=share/F::new(3,1); return vec![(F::zero(),q,"main".to_string()),(q,q,other.to_string()),(q*F::new(2,1),q,"main".to_string())]; }
   return vec![(F::zero(),slot,"main".to_string()),(slot,slot,other.to_string()),(slot*F::new(2,1),share-slot*F::new(2,1),"main".to_string())];
 }
 let roles:Vec<&str>=if kind=="turn"{vec!["upper","main","lower","main"]}else{vec!["lower","main","upper","main"]};
 if share<F::new(4,1)*slot{ let q=share/F::new(4,1); return roles.iter().enumerate().map(|(i,r)|(q*F::int(i as i128),q,r.to_string())).collect(); }
 let turn_len=slot*F::new(4,1);
 let turn:Vec<(F,F,String)>=roles.iter().enumerate().map(|(i,r)|(slot*F::int(i as i128),slot,r.to_string())).collect();
 if next_hint{ let mut v=vec![(F::zero(),share-turn_len,"main".to_string())]; for (o,d,r) in turn{v.push((o+share-turn_len,d,r));} return v; }
 let mut v=turn; v.push((turn_len,share-turn_len,"main".to_string())); v
}
pub fn vib_env(base:&[(F,i128)],share:F)->Vec<(F,i128)>{
 let base2:Vec<(F,i128)>=if base.is_empty(){vec![(F::zero(),0),(F::one(),0)]}else{base.to_vec()};
 let interp=|fr:F|->f64{ for w in base2.windows(2){ let (f0,c0)=w[0]; let (f1,c1)=w[1]; if fr<=f1{ return if f1==f0{c0 as f64}else{c0 as f64+(c1-c0) as f64*((fr-f0)/(f1-f0)).to_f64()}; } } base2.last().unwrap().1 as f64 };
 let delay=min_frac(share/F::new(4,1),F::new(1,8)); let period=F::new(1,16);
 let mut step=min_frac(F::new(1,64),share/F::new(512,1)); if !(share/F::new(512,1)<F::new(1,64)){ step=F::new(1,64); } else { step=share/F::new(512,1); if step<F::new(1,64){step=F::new(1,64);} }
 // python: step=max(F(1,64), share/512)
 step=if share/F::new(512,1)>F::new(1,64){share/F::new(512,1)}else{F::new(1,64)};
 let mut pts=vec![]; let mut fr=F::zero();
 while fr<F::one(){
   let tabs=fr*share;
   let vib=if tabs<=delay{0}else{round_half_even_f64(50.0*(2.0*std::f64::consts::PI*((tabs-delay)/period).to_f64()).sin()) as i128};
   let v=(round_half_even_f64(interp(fr)) as i128+vib).clamp(-BEND_RANGE,BEND_RANGE);
   pts.push((fr,v)); fr+=step/share;
 }
 let lastv=pts.last().map(|x|x.1).unwrap_or(0); pts.push((F::one(),lastv)); pts
}
pub type CarryState=(HashMap<String,(Vec<usize>,Vec<usize>,Vec<usize>)>,HashMap<String,(HashMap<(String,usize,i128),(i128,F)>,HashMap<(String,i128),F>)>);
pub fn rl_is(v:Option<F>,e:F)->bool{ v.is_some()&&v.unwrap()==e }
pub fn fmt_g(x:f64)->String{ if x==x.trunc(){format!("{}",x as i128)}else{ let s=format!("{}",x); s } }
pub fn sorted_vec(v:&[i128])->Vec<i128>{ let mut x=v.to_vec(); x.sort(); x }
#[derive(Clone,Debug)]
pub enum UnsettledKind{ Key(Vec<i128>), Note(usize) }
#[derive(Clone,Debug)]
pub struct Unsettled{ pub t:F, pub pri:i128, pub seq:usize, pub kind:String, pub payload:UnsettledKind }

#[derive(Clone,Debug)]
pub struct SysEntry{ pub kind:String, pub vkey:Option<(String,i128)>, pub label:String, pub lines:Vec<(String,Src,Option<String>)> }

pub struct Converter{
 pub path:String,
 pub warnings:Vec<String>,
 warned:HashSet<String>,
 pub lines:Vec<(String,Src)>,
 pub fields:HashMap<String,String>,
 pub title:Option<String>,
 pub parts:Vec<Part>,
 pub staves:Vec<Staff>,
 motifs:HashMap<String,String>,
 expanded:HashMap<String,String>,
 motif_text:usize,
 pub kit:HashMap<String,i128>,
 pub realize_chords:bool,
 chords_map:Vec<(String,usize)>,
 pub bars:Vec<GBar>,
 pending:Vec<(String,Vec<String>,Src)>,
 pub pickup:Option<F>,
 pub implicit:bool,
 sys_entries:Vec<SysEntry>,
 vmax:HashMap<i128,i128>,
 // render
 sstate:HashMap<String,SState>,
 vstates:Vec<VState>,
 vstate_ids:Vec<String>,
 pub records:Vec<BarRecord>,
 g_key:Vec<i128>,
 g_time:TimeSig,
 g_tempo:f64,
 g_transpose:i128,
 feel:Feel,
 pub gchord:Option<String>,
 slurs:Vec<(Src,bool)>,
 tabs:HashMap<usize,Vec<(F,(String,i128),String,Src)>>,
 grace_at:Option<F>,
 cur_src:Src,
 bar:usize,
 arena:Vec<NoteEv>,
 unsettled:Vec<Unsettled>,
 trem2_ctx:Option<(Item,F)>,
 slots:HashMap<String,BTreeMap<F,bool>>,
 pub stats_notes:usize, pub stats_tracks:usize, pub stats_bars_played:usize, pub stats_bars_written:usize, pub stats_seconds:f64, pub stats_end_tick:i128,
}
#[derive(Clone,Debug)]
pub struct StemInfo{ pub part_id:String, pub staff_id:Option<String>, pub name:String, pub notes:usize }
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum StemMode{ All, ByPart, ByStaff }
impl Converter{
 pub fn new(path:&str)->Res<Converter>{ Self::from_path(path) }
 pub fn from_path(path:&str)->Res<Converter>{
   let (lines,frontmatter)=load_source(path,&[])?;
   Self::init(path,lines,frontmatter)
 }
 pub fn from_text(path:&str,text:&str)->Res<Converter>{
   let (lines,frontmatter)=load_source_text(path,Some(text.to_string()),&[])?;
   Self::init(path,lines,frontmatter)
 }
 fn init(path:&str,lines:Vec<(String,Src)>,frontmatter:Vec<(String,Src)>)->Res<Converter>{
   let mut fields:HashMap<String,String>=HashMap::new();
   // need fail before struct exists for frontmatter music check
   for (line,src) in &frontmatter{
     // (["']?)([A-Za-z][\w.\-]*)\1\s*:\s*(.*)
     let mut s=line.as_str();
     let mut quote=None;
     if s.starts_with('"')||s.starts_with('\''){ quote=Some(s.chars().next().unwrap()); s=&s[1..]; }
     let mut i=0; let chars:Vec<char>=s.chars().collect();
     if chars.is_empty()||!chars[0].is_ascii_alphabetic(){ continue; }
     while i<chars.len()&&(chars[i].is_alphanumeric()||chars[i]=='_'||chars[i]=='.'||chars[i]=='-'){i+=1;}
     let key:String=chars[..i].iter().collect();
     let mut rest:String=chars[i..].iter().collect();
     if let Some(q)=quote{ rest=rest.trim_start().to_string(); if !rest.starts_with(q){ continue; } rest=rest[1..].to_string(); }
     let rest=rest.trim_start();
     if !rest.starts_with(':'){ continue; }
     let val=rest[1..].trim_start();
     if FRONTMATTER_MUSIC.contains(&key.as_str()){ return Err(RSNError::new("E406",&format!("{:?} is a musical setting and cannot be in the frontmatter; write it as a directive below the closing ---",key),&src.file,src.line,src.col)); }
     if !val.trim().is_empty(){
       if key=="midi.gchord"{ parse_gchord(val,src)?; }
       fields.insert(key,val.to_string());
     }
   }
   let title_val=fields.get("title").map(|v|yaml_string(v)).unwrap_or_default();
   let title=if title_val.is_empty(){None}else{Some(title_val)};
   Ok(Converter{ path:path.to_string(), warnings:vec![], warned:HashSet::new(), lines, fields, title, parts:vec![], staves:vec![], motifs:HashMap::new(), expanded:HashMap::new(), motif_text:0, kit:gm_drums(), realize_chords:false, chords_map:vec![], bars:vec![], pending:vec![], pickup:None, implicit:false, sys_entries:vec![], vmax:HashMap::new(), sstate:HashMap::new(), vstates:vec![], vstate_ids:vec![], records:vec![], g_key:vec![0;7], g_time:TimeSig::Sig(4,4), g_tempo:120.0, g_transpose:0, feel:None, gchord:None, slurs:vec![], tabs:HashMap::new(), grace_at:None, cur_src:Src::at(path,1), bar:0, arena:vec![], unsettled:vec![], trem2_ctx:None, slots:HashMap::new(), stats_notes:0, stats_tracks:0, stats_bars_played:0, stats_bars_written:0, stats_seconds:0.0, stats_end_tick:0 })
 }
 pub fn warn(&mut self,code:&str,msg:&str,src:Src){
   let key=format!("{}|{}|{}:{}:{}",code,msg,src.file,src.line,src.col);
   if self.warned.insert(key){ self.warnings.push(format!("{}:{}:{} warning RSN-{}: {}",src.file,src.line,src.col,code,msg)); }
 }
 pub fn fail<T>(&self,code:&str,msg:&str,src:Src)->Res<T>{ Err(RSNError::new(code,msg,&src.file,src.line,src.col)) }
 pub fn pos(&self,col:i128)->Src{ Src::new(&self.cur_src.file,self.cur_src.line,self.cur_src.col+col) }
 pub fn bar_number(&self,index:i128)->i128{ index+if self.pickup.is_some(){0}else{1} }
 pub fn set_realize_chords(&mut self,v:bool){ self.realize_chords=v; }
 pub fn part_idx(&self,id:&str)->Option<usize>{ self.parts.iter().position(|p|p.id==id) }
 pub fn staff_idx(&self,id:&str)->Option<usize>{ self.staves.iter().position(|s|s.id==id) }
 pub fn convert(&mut self)->Res<Vec<u8>>{
   self.prepare_all()?;
   self.build()
 }
 pub fn convert_stems(&mut self, by_staff:bool)->Res<Vec<(StemInfo,Vec<u8>)>>{
   self.prepare_all()?;
   self.build_stems(if by_staff{StemMode::ByStaff}else{StemMode::ByPart})
 }
 fn prepare_all(&mut self)->Res<()>{
   self.parse_structure()?;
   if self.bars.is_empty(){ return self.fail("E301","the file contains no music",Src::at(&self.path.clone(),1)); }
   self.prepare_structure()?;
   if self.realize_chords&&self.chords_map.is_empty(){ self.add_chords_parts(); }
   self.render()?;
   Ok(())
 }
 // ---- pass1
 pub fn parse_structure(&mut self)->Res<()>{
   let lines=self.lines.clone();
   for (text,src) in &lines{
     if text.trim().is_empty(){ self.close_system()?; continue; }
     let noq=remove_quoted(text);
     if noq.matches(|c:char|c.is_ascii_digit()).count()>=1000 || contains_long_number(&noq){ /* approx */ }
     if let Some((body,off,number))=try_unlabeled(text){
       let s=Src::new(&src.file,src.line,off as i128+1);
       self.add_music(None,&body,s,number)?;
     } else if let Some((label,body,off,number))=try_labeled(text){
       let s=Src::new(&src.file,src.line,off as i128+1);
       self.add_music(Some(&label),&body,s,number)?;
     } else {
       self.close_system()?;
       let t=text.trim().to_string(); let src2=src.clone();
       self.directive_line(&t,src2)?;
     }
   }
   self.close_system()?;
   for st in self.staves.clone(){
     if let Some(of)=&st.of{ if self.staff_idx(of).is_none()&&self.part_idx(of).is_none(){ let src=st.src.clone().unwrap_or(Src::at(&self.path.clone(),1)); return self.fail("E401",&format!("staff {:?} follows {:?}, which is not declared",st.id,of),src); } }
   }
   self.parts.sort_by_key(|p|p.order);
   // staff_list sort by (part.order, part.staves.index) approx: stable sort by part order then position in part.staff_ids
   let part_order:HashMap<String,usize>=self.parts.iter().map(|p|(p.id.clone(),p.order)).collect();
   let mut staff_pos:HashMap<String,usize>=HashMap::new();
   for p in self.parts.clone(){ for (i,sid) in p.staff_ids.iter().enumerate(){ staff_pos.insert(sid.clone(),i); } }
   // recompute part_idx after sort
   let new_part_idx:HashMap<String,usize>=self.parts.iter().enumerate().map(|(i,p)|(p.id.clone(),i)).collect();
   for st in &mut self.staves{ if let Some(&i)=new_part_idx.get(&self.parts[st.part_idx].id.clone()){ st.part_idx=i; } }
   self.staves.sort_by_key(|s|{ let pid=self.parts[s.part_idx].id.clone(); (part_order.get(&pid).copied().unwrap_or(0), staff_pos.get(&s.id).copied().unwrap_or(0)) });
   Ok(())
 }
 pub fn ensure_implicit(&mut self,src:Src)->Res<()>{
   if self.implicit{return Ok(());}
   if !self.parts.is_empty(){ return self.fail("E401","unlabelled music line in a file that declares parts",src); }
   let name=self.title.clone().unwrap_or_else(||"Music".to_string());
   self.parts.push(Part{id:"main".to_string(),name,program:0,transpose:0,channel:0,order:0,src:None,staff_ids:vec!["main".to_string()]});
   self.staves.push(Staff{id:"main".to_string(),part_idx:0,clef:"treble".to_string(),kind:"pitch".to_string(),key:None,time:None,tuning:None,capo:0,of:None,src:None});
   self.implicit=true; Ok(())
 }
 pub fn get_staff(&mut self,sid:&str,src:Src)->Res<usize>{
   if let Some(i)=self.staff_idx(sid){ return Ok(i); }
   if let Some(pi)=self.part_idx(sid){
     if self.parts[pi].staff_ids.is_empty(){
       self.staves.push(Staff{id:sid.to_string(),part_idx:pi,clef:"treble".to_string(),kind:"pitch".to_string(),key:None,time:None,tuning:None,capo:0,of:None,src:None});
       self.parts[pi].staff_ids.push(sid.to_string());
       return Ok(self.staves.len()-1);
     }
   }
   self.fail("E401",&format!("staff {:?} is not declared",sid),src)
 }
 pub fn add_music(&mut self,label:Option<&str>,body:&str,src:Src,number:Option<String>)->Res<()>{
   let label_s=label.unwrap_or("").to_string();
   let parts:Vec<&str>=label_s.split('.').collect();
   let last=parts.last().copied().unwrap_or("");
   if label.is_some()&&(last=="ch"||last=="fb"||(last.starts_with("ly")&&last[2..].chars().all(|c|c.is_ascii_digit()))){
     self.sys_entries.push(SysEntry{kind:"text".to_string(),vkey:None,label:label_s.clone(),lines:vec![(body.to_string(),src,number)]});
     return Ok(());
   }
   let body2=self.substitute_motifs(body,&src,&[])?;
   if label.is_none(){
     if self.implicit||self.parts.is_empty(){
       if let Some(prev)=self.sys_entries.iter_mut().find(|e|e.vkey==Some(("main".to_string(),1))){ prev.lines.push((body2,src,number)); return Ok(()); }
       self.ensure_implicit(src.clone())?;
       self.sys_entries.push(SysEntry{kind:"music".to_string(),vkey:Some(("main".to_string(),1)),label:String::new(),lines:vec![(body2,src,number)]});
       return Ok(());
     }
     // attach to last music entry
     if let Some(prev)=self.sys_entries.iter_mut().rev().find(|e|e.kind=="music"){ prev.lines.push((body2,src,number)); return Ok(()); }
     return self.fail("E401","unlabelled music line in a file that declares parts",src);
   }
   let (sid,voice)=if parts.len()>1&&parts.last().unwrap().starts_with('v')&&parts.last().unwrap()[1..].chars().all(|c|c.is_ascii_digit())&&parts.last().unwrap().len()>1{
     (parts[..parts.len()-1].join("."), parts.last().unwrap()[1..].parse::<i128>().unwrap_or(1))
   } else { (label_s.clone(),1) };
   if self.implicit&&self.staff_idx(&sid).is_none(){ return self.fail("E401",&format!("staff {:?} is not declared",sid),src); }
   let _stidx=self.get_staff(&sid,src.clone())?;
   let vkey=(sid.clone(),voice);
   if self.sys_entries.iter().any(|e|e.vkey==Some(vkey.clone())){ return self.fail("E201",&format!("{} appears twice in one system",label_s),src); }
   self.sys_entries.push(SysEntry{kind:"music".to_string(),vkey:Some(vkey),label:label_s,lines:vec![(body2,src,number)]});
   Ok(())
 }
 pub fn text_target(&mut self,label:&str,music:&[(SysEntry,Vec<String>,Vec<(String,Src)>)],src:Src)->Res<Option<(String,i128)>>{
   let (sid0,voice0)=match label.rfind('.'){ Some(p)=>(label[..p].to_string(),1i128), None=>(String::new(),1i128) };
   let (sid,voice)=if sid0.starts_with(|c:char|c.is_ascii_alphabetic()){
     // check .vN suffix of sid0
     if let Some(p)=sid0.rfind(".v"){ let tail=&sid0[p+2..]; if !tail.is_empty()&&tail.chars().all(|c|c.is_ascii_digit()){ (sid0[..p].to_string(),tail.parse().unwrap_or(1)) } else {(sid0,voice0)} } else {(sid0,voice0)}
   } else {(sid0,voice0)};
   if sid.is_empty(){
     let mut staves_set:Vec<String>=vec![];
     for (e,_,_) in music{ if let Some((s,_))=&e.vkey{ if !staves_set.contains(s){staves_set.push(s.clone());} } }
     if staves_set.len()==1{ return Ok(Some((staves_set[0].clone(),1))); }
     self.warn("W204",&format!("{}: does not say which staff it belongs to; write <staff>.{}:",label,label),src);
     return Ok(None);
   }
   if self.staff_idx(&sid).is_some()||(self.part_idx(&sid).is_some()&&self.parts[self.part_idx(&sid).unwrap()].staff_ids.is_empty()){ return Ok(Some((sid,voice))); }
   self.fail("E401",&format!("staff {:?} is not declared",sid),src)
 }
 pub fn close_system(&mut self)->Res<()>{
   let entries=std::mem::take(&mut self.sys_entries);
   if entries.is_empty(){return Ok(());}
   let base=self.bars.len();
   let mut results:Vec<(SysEntry,Vec<String>,Vec<(String,Src)>)>=vec![];
   for e in entries{
     let mut bl:Vec<String>=vec![]; let mut bs:Vec<(String,Src)>=vec![];
     for (body,src,number) in &e.lines{
       if let Some(num)=number{ if num.parse::<i128>().unwrap_or(-1)!=self.bar_number((base+bs.len()) as i128){ let exp=self.bar_number((base+bs.len()) as i128); self.warn("W202",&format!("line is numbered {} but starts at bar {}",num,exp),src.clone()); } }
       let (mut bl2,bs2)=split_bars(body,src,src.col,e.kind=="text")?;
       let bs2:Vec<(String,Src)>=bs2.into_iter().map(|(t,c)|(t,Src::new(&src.file,src.line,c))).collect();
       let (bl2n,bs2n)=if e.kind=="music"{ expand_multirests(&bl2,&bs2)? } else {(bl2.clone(),bs2.clone())};
       let bl2=bl2n; let bs2=bs2n;
       if bl.is_empty(){ bl=bl2; } else { let combined=combine_barlines(bl.last().unwrap(),&bl2[0],src)?; let mut nb=bl[..bl.len()-1].to_vec(); nb.push(combined); nb.extend_from_slice(&bl2[1..]); bl=nb; }
       bs.extend(bs2);
     }
     if bs.is_empty(){ let s=e.lines[0].1.clone(); return self.fail("E301","music line has no bars",s); }
     results.push((e,bl,bs));
   }
   let music_idx:Vec<usize>=results.iter().enumerate().filter(|(_,r)|r.0.kind=="music").map(|(i,_)|i).collect();
   if music_idx.is_empty(){ let s=results[0].0.lines[0].1.clone(); self.warn("W204","lyric, chord or figure lines with no music line are ignored",s); return Ok(()); }
   let nb=results[music_idx[0]].2.len();
   for (e,_,bs) in &results{ if bs.len()!=nb{ let s=e.lines[0].1.clone(); return self.fail("E201",&format!("line has {} bars but the system has {}",bs.len(),nb),s); } }
   if base+nb>MAX_BARS{ let s=results[music_idx[0]].0.lines[0].1.clone(); return self.fail("E303",&format!("the file has more than {} bars",MAX_BARS),s); }
   let ref_bl=results[music_idx[0]].1.clone();
   for idx in &music_idx[1..]{ if results[*idx].1!=ref_bl{ let s=results[*idx].0.lines[0].1.clone(); return self.fail("E202","bar lines or repeats differ from the first line of the system",s); } }
   // text targets
   let music_results:Vec<(SysEntry,Vec<String>,Vec<(String,Src)>)>=music_idx.iter().map(|&i|results[i].clone()).collect();
   let mut lyrics:Vec<((String,i128),Vec<(String,Src)>)>=vec![];
   let mut symbol_lines:Vec<(String,String,Vec<(String,Src)>)>=vec![];
   for (e,_,bs) in &results{
     if e.kind!="text"{continue;}
     let src0=e.lines[0].1.clone();
     let target=self.text_target(&e.label,&music_results,src0.clone())?;
     let kind=e.label.rsplit('.').next().unwrap_or("").to_string();
     if kind.starts_with("ly"){ if let Some(t)=target{ lyrics.push((t,bs.clone())); } continue; }
     if let Some(t)=&target{ symbol_lines.push((kind.clone(),t.0.clone(),bs.clone())); }
     for (text,src) in bs{ for (tok,off) in bad_symbols(text,&kind){ let what=if kind=="ch"{"chord symbol"}else{"figure"}; self.warn("W203",&format!("unknown {} {:?}, kept as text",what,tok),Src::new(&src.file,src.line,src.col+off)); } }
   }
   for k in 0..nb{
     let l=barline_info(&ref_bl[k]); let r=barline_info(&ref_bl[k+1]);
     let mut gb=GBar{index:base+k,start_repeat:l.start,end_repeat:r.end,left_volta:l.volta,right_kind:r.kind,lines:vec![],directives:vec![],nav:vec![],jump:None,volta:None,vgroup:-1,src:Some(results[music_idx[0]].2[k].1.clone()),before:(base+k) as i128-1,lyrics:lyrics.iter().map(|(t,bs)|(t.clone(),bs[k].0.clone(),bs[k].1.clone())).collect(),symbols:symbol_lines.iter().map(|(kind,sid,bs)|(kind.clone(),sid.clone(),bs[k].0.clone(),bs[k].1.clone())).collect()};
     for idx in &music_idx{ let e=&results[*idx].0; let bs=&results[*idx].2; let vkey=e.vkey.clone().unwrap(); gb.lines.push((vkey,bs[k].0.clone(),bs[k].1.clone()));
       for m in find_nav(&bs[k].0){ if m.0=="dc"||m.0=="ds"{ gb.jump=Some(m.clone()); } else if !gb.nav.contains(&m.0){ gb.nav.push(m.0.clone()); } }
     }
     self.bars.push(gb);
   }
   let pending=std::mem::take(&mut self.pending);
   if !pending.is_empty()&&!self.bars.is_empty(){ let idx=base; self.bars[idx].directives.extend(pending); }
   Ok(())
 }
 pub fn directive_line(&mut self,s:&str,src:Src)->Res<()>{
   let toks=dir_tokenize(s); if toks.is_empty(){return Ok(());}
   let kw=toks[0].clone();
   if kw=="part"{ return self.declare_part(&toks,src); }
   if kw=="staff"{ return self.declare_staff(&toks,src); }
   if kw=="let"{ return self.define_motif(s,src); }
   let mut i=0usize;
   while i<toks.len(){
     let kw=toks[i].clone(); i+=1;
     if kw.starts_with("x-"){ break; }
     if kw=="octave"||kw=="pitchmode"{ return self.fail("E301",&format!("the {} directive is not part of RSN: {}",kw,REMOVED_MSG),src); }
     if !KEYWORDS.contains(&kw.as_str()){ return self.fail("E301",&format!("unknown directive or token {:?}",kw),src); }
     if kw=="kit"{
       while i<toks.len()&&toks[i].contains('='){ let (name,p)=toks[i].split_once('=').unwrap(); if ["r","s","R"].contains(&name){ return self.fail("E401",&format!("{:?} is reserved and cannot be a kit name",name),src); } if name.is_empty()||name.len()>4||!name.chars().all(|c|c.is_ascii_lowercase()){ return self.fail("E303",&format!("kit name {:?} must be 1 to 4 lowercase letters",name),src); } let v=note_to_midi(p,&src)?; self.kit.insert(name.to_string(),v); i+=1; }
       continue;
     }
     if i>=toks.len(){ return self.fail("E303",&format!("{} needs a value",kw),src); }
     let mut vals=vec![toks[i].clone()]; i+=1;
     if kw=="key"{ while i<toks.len()&&(is_mode(&toks[i])||toks[i].starts_with("cancel=")){ vals.push(toks[i].clone()); i+=1; } }
     else if kw=="tempo"&&i<toks.len()&&toks[i].starts_with('"'){ vals.push(toks[i].clone()); i+=1; }
     else if kw=="feel"&&i<toks.len()&&{let p:Vec<&str>=toks[i].split(':').collect(); p.len()==2&&p.iter().all(|x|!x.is_empty()&&x.chars().all(|c|c.is_ascii_digit()))}{ vals.push(toks[i].clone()); i+=1; }
     if META_KEYWORDS.contains(&kw.as_str()){
       if self.fields.contains_key(&kw){ let s2=src.clone(); self.warn("W301",&format!("{} is set in the frontmatter too; the frontmatter value is used",kw),s2); }
       if kw=="title"&&self.title.is_none(){ self.title=Some(unquote(&vals[0])); }
       continue;
     }
     if kw=="pickup"{
       if !self.bars.is_empty(){ self.warn("W304","pickup after the first bar is ignored",src.clone()); } else { self.pickup=Some(parse_fraction_str(&vals[0],&src)?); }
       continue;
     }
     self.pending.push((kw,vals,src.clone()));
   }
   Ok(())
 }
 pub fn unknown(&self,code:&str,what:&str,value:&str,known:&[&str],src:Src)->RSNError{
   let near=closest_match(value,known);
   let hint=match near{Some(n)=>format!("did you mean {:?}?",n),None=>format!("use one of: {}",known.join(", "))};
   RSNError::new(code,&format!("unknown {} {:?}; {}",what,value,hint),&src.file,src.line,src.col)
 }
 pub fn check_id(&self,what:&str,ident:&str,pattern_kind:&str,src:&Src)->Res<()>{
   for word in ident.split('.'){
     if is_reserved_id(word){ return self.fail("E401",&format!("{:?} is reserved for lyric, chord, figure or voice lines and cannot be a {} id",word,what),src.clone()); }
   }
   let ok=match pattern_kind{ "part"=>valid_id_part(ident), "staff"=>valid_id_staff(ident), _=>true };
   if !ok{ return self.fail("E303",&format!("bad {} id {:?}",what,ident),src.clone()); }
   Ok(())
 }
 pub fn parse_opts(&self,toks:&[String],src:&Src,what:&str,known:&[&str])->Res<HashMap<String,String>>{
   let mut opts=HashMap::new();
   for t in toks{ if !t.contains('='){ return self.fail("E303",&format!("expected name=value, found {:?}",t),src.clone()); } let (k,v)=t.split_once('=').unwrap(); if k=="octave"{ return self.fail("E303",&format!("{} option octave= is not part of RSN: {}",what,REMOVED_MSG),src.clone()); } if !known.contains(&k)&&!k.starts_with("x-"){ return Err(self.unknown("E301",&format!("{} option",what),k,known,src.clone())); } opts.insert(k.to_string(),unquote(v)); }
   Ok(opts)
 }
 pub fn declare_part(&mut self,toks:&[String],src:Src)->Res<()>{
   if toks.len()<2{ return self.fail("E303","part needs an id",src); }
   if self.implicit{ return self.fail("E401","parts must be declared before any music",src); }
   let pid=toks[1].clone(); let mut rest:Vec<String>=toks[2..].to_vec();
   self.check_id("part",&pid,"part",&src)?;
   if self.part_idx(&pid).is_some(){ return self.fail("E401",&format!("part {:?} is declared twice",pid),src); }
   let mut name=pid.clone();
   if !rest.is_empty()&&rest[0].starts_with('"'){ name=unquote(&rest[0].clone()); rest.remove(0); }
   let opts=self.parse_opts(&rest,&src,"part",PART_OPTIONS)?;
   let prog=match program_for(opts.get("instrument").map(|s|s.as_str()).unwrap_or("1")){ Some(p)=>p, None=>{ self.warn("W304",&format!("unknown instrument {:?}, using piano",opts.get("instrument").cloned().unwrap_or_default()),src.clone()); 0 } };
   let transpose=int_value(opts.get("transpose").map(|s|s.as_str()).unwrap_or("0"),"transpose",&src)?;
   let order=self.parts.len();
   self.parts.push(Part{id:pid,name,program:prog,transpose,channel:0,order,src:Some(src),staff_ids:vec![]});
   Ok(())
 }
 pub fn declare_staff(&mut self,toks:&[String],src:Src)->Res<()>{
   if toks.len()<2{ return self.fail("E303","staff needs an id",src); }
   let sid=toks[1].clone();
   self.check_id("staff",&sid,"staff",&src)?;
   if self.staff_idx(&sid).is_some(){ return self.fail("E401",&format!("staff {:?} is declared twice, or after it was first used",sid),src); }
   let opts=self.parse_opts(&toks[2..],&src,"staff",STAFF_OPTIONS)?;
   let pid=sid.split('.').next().unwrap().to_string();
   let pi=match self.part_idx(&pid){Some(i)=>i,None=>return self.fail("E401",&format!("staff {:?} names an undeclared part {:?}",sid,pid),src)};
   let clef=opts.get("clef").cloned().unwrap_or_else(||"treble".to_string());
   if !CLEFS.contains(&clef.as_str()){ return Err(self.unknown("E303","clef",&clef,CLEFS,src)); }
   if let Some(k)=opts.get("kit"){ if k!="gm"{ return Err(self.unknown("E303","kit",k,&["gm"],src)); } }
   let mut st=Staff{id:sid.clone(),part_idx:pi,clef:clef.clone(),kind:match clef.as_str(){"perc"=>"perc","tab"=>"tab",_=>"pitch"}.to_string(),key:None,time:None,tuning:None,capo:0,of:None,src:Some(src.clone())};
   if let Some(k)=opts.get("key"){ st.key=Some(key_alts(&k.split_whitespace().map(|s|s.to_string()).collect::<Vec<_>>(),&src)?); }
   if let Some(t)=opts.get("time"){ st.time=Some(parse_time(t,&src)?); }
   if st.kind=="tab"||opts.contains_key("tuning"){
     let tun=opts.get("tuning").cloned().unwrap_or_else(||"guitar".to_string());
     let tun2=tunings(&tun).unwrap_or(&tun).to_string();
     let mut v=vec![]; for x in tun2.split(','){ v.push(note_to_midi(x,&src)?); } st.tuning=Some(v);
     // leak tun2 if custom? tunings returns static or tun borrowed - handled by clone above (tun2 owned) but borrow of tun in fallback: tunings(&tun).unwrap_or(&tun) lifetimes ok within stmt? tun2 is String clone.
   }
   st.capo=int_value(opts.get("capo").map(|s|s.as_str()).unwrap_or("0"),"capo",&src)?;
   st.of=opts.get("of").map(|s|{ if s.ends_with(" auto"){s[..s.len()-5].to_string()}else{s.clone()} });
   self.parts[pi].staff_ids.push(sid.clone());
   self.staves.push(st);
   Ok(())
 }
 pub fn define_motif(&mut self,s:&str,src:Src)->Res<()>{
   // let name = body
   let rest=s.strip_prefix("let").unwrap_or(s).trim_start();
   let mut parts=rest.splitn(2,'=');
   let name=parts.next().unwrap_or("").trim().to_string();
   let body=match parts.next(){Some(b)=>b.trim().to_string(),None=>return self.fail("E303","expected: let name = ...",src)};
   if name.is_empty()||!name.chars().next().unwrap().is_ascii_alphabetic()||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'){ return self.fail("E303","expected: let name = ...",src); }
   if self.motifs.contains_key(&name){ return self.fail("E403",&format!("motif {:?} is defined twice",name),src); }
   let inner=if body.starts_with('|')||body.starts_with(":|"){
     let (bl,bs)=split_bars(&body,&src,src.col,false)?;
     let mut inn=bs[0].0.clone();
     for k in 1..bs.len(){ inn+=&format!(" {} {}",bl[k],bs[k].0); }
     inn
   } else { body };
   self.motifs.insert(name,inner);
   Ok(())
 }
 pub fn substitute_motifs(&mut self,body:&str,src:&Src,stack:&[String])->Res<String>{
   if !body.contains('$'){ return Ok(body.to_string()); }
   let chars:Vec<char>=body.chars().collect();
   let mut out=String::new(); let mut done=0usize; let mut i=0usize;
   while i<chars.len(){
     if chars[i]=='"'{ i+=1; while i<chars.len()&&chars[i]!='"'{ i+=if chars[i]=='\\'{2}else{1}; } i+=1; continue; }
     if chars[i]=='$'{
       let start=i; i+=1;
       let (name_opt, name_end) = if i<chars.len()&&chars[i].is_ascii_alphabetic(){
         let ns=i; let mut j=i+1;
         while j<chars.len()&&(chars[j].is_alphanumeric()||chars[j]=='_'){j+=1;}
         (Some(chars[ns..j].iter().collect::<String>()), j)
       } else { (None, i) };
       let mut semis:Option<i128>=None;
       let mut pending_interval:Option<(String,String,i128,i128)>=None;
       let mut ref_end=name_end;
       if name_opt.is_some()&&name_end<chars.len()&&chars[name_end]=='^'{
         let mut j=name_end+1; let mut sign=1i128;
         if j<chars.len()&&chars[j]=='-'{sign=-1;j+=1;}
         let qstart=j; while j<chars.len()&&"mMPAd".contains(chars[j]){j+=1;}
         let q:String=chars[qstart..j].iter().collect();
         let dstart=j; while j<chars.len()&&chars[j].is_ascii_digit(){j+=1;}
         if dstart<j{
           let num:i128=chars[dstart..j].iter().collect::<String>().parse().unwrap_or(0);
           pending_interval=Some((q.clone(),format!("{}{}",q,num),num,sign));
           ref_end=j;
         }
       }
       let tail:Vec<char>=chars[ref_end..usize::min(ref_end+2,chars.len())].to_vec();
       let is_word=|c:char| c=='_'||c.is_alphanumeric();
       let tail_bad = if tail.is_empty(){ false }
         else if tail[0]=='^'{ !(tail.len()>1&&tail[1]=='"') }
         else if tail[0]=='@'||tail[0]=='!'||tail[0]=='*'||tail[0]=='~'||tail[0]=='\''||tail[0]=='='||tail[0]=='>'||tail[0]=='<'||is_word(tail[0]){ true }
         else if tail[0]==':'{ tail.len()>1&&tail[1].is_ascii_digit() }
         else { false };
       if name_opt.is_none()||tail_bad{
         let mut found=String::new();
         let mut k=start;
         while k<chars.len()&&!chars[k].is_whitespace()&&chars[k]!='|'&&chars[k]!=','&&chars[k]!=']'&&chars[k]!='}'&&chars[k]!=')'{ found.push(chars[k]); k+=1; }
         let at=if stack.is_empty(){Src::new(&src.file,src.line,src.col+start as i128)}else{src.clone()};
         let hint=if name_opt.is_some()&&!tail.is_empty()&&"@!*~'=>:".contains(tail[0]){format!("put a suffix on a group instead, for example [${}]@2",name_opt.clone().unwrap())}else{"write $name, $name^5 or $name^-M2".to_string()};
         return self.fail("E303",&format!("malformed motif reference {:?}; {}",found,hint),at);
       }
       let name=name_opt.unwrap();
       if let Some((q,key,_num,sign))=pending_interval{
         if !q.is_empty(){
           match interval_value(&key){ Some(s)=>semis=Some(sign*s), None=>{ let at=if stack.is_empty(){Src::new(&src.file,src.line,src.col+start as i128)}else{src.clone()}; return self.fail("E303",&format!("unknown interval {}",key),at); } }
         } else {
           let v=interval_value(&key);
           semis=v.map(|s|sign*s);
         }
       }
       i=ref_end;       let at=if stack.is_empty(){Src::new(&src.file,src.line,src.col+start as i128)}else{src.clone()};
       if !self.motifs.contains_key(&name){ return self.fail("E401",&format!("unknown motif ${}",name),at); }
       if stack.contains(&name){ return self.fail("E402",&format!("motif ${} refers to itself",name),at); }
       if stack.len()>=MAX_MOTIF_DEPTH{ return self.fail("E303",&format!("motifs are nested more than {} levels deep",MAX_MOTIF_DEPTH),at); }
       if !self.expanded.contains_key(&name){
         let mbody=self.motifs.get(&name).unwrap().clone();
         let mut st2=stack.to_vec(); st2.push(name.clone());
         let ex=self.substitute_motifs(&mbody,&at,&st2)?;
         self.expanded.insert(name.clone(),ex);
       }
       let inner0=self.expanded.get(&name).unwrap().clone();
       let inner=format!(" {} ",inner0);
       let inner=if let Some(s)=semis{ format!(" \\rsntrpush:{}{}\\rsntrpop ",s,inner) } else {inner};
       self.motif_text+=inner.len();
       if self.motif_text>MAX_MOTIF_TEXT{ return self.fail("E303",&format!("motifs add more than {} characters to the file",MAX_MOTIF_TEXT),at); }
       out.push_str(&chars[done..start].iter().collect::<String>());
       out.push_str(&inner);
       done=i;
       continue;
     }
     i+=1;
   }
   out.push_str(&chars[done..].iter().collect::<String>());
   Ok(out)
 }
pub fn prepare_structure(&mut self)->Res<()>{
   let n=self.bars.len();
   let mut cur:Option<Vec<i128>>=None; let mut gid:i128=-1; let mut cont=false; let mut lead:i128=-1;
   let mut groups:HashMap<i128,Vec<(Vec<i128>,Src)>>=HashMap::new();
   for i in 0..n{
     let (left_volta,end_repeat,right_kind,start_repeat,next_left_volta)={
       let b=&self.bars[i];
       let next_left=if i+1<n{self.bars[i+1].left_volta.clone()}else{None};
       (b.left_volta.clone(),b.end_repeat,b.right_kind.clone(),b.start_repeat,next_left)
     };
     if let Some(lv)=left_volta{
       if !cont{ gid+=1; lead=i as i128-1; }
       self.bars[i].before=lead;
       cur=Some(lv.clone());
       let src=self.bars[i].src.clone().unwrap_or(Src::at(&self.path.clone(),1));
       groups.entry(gid).or_default().push((lv,src));
     }
     self.bars[i].volta=cur.clone();
     self.bars[i].vgroup=if cur.is_some(){gid}else{-1};
     cont=false;
     if cur.is_some(){
       let nxt_exists=i+1<n;
       if end_repeat!=0||right_kind=="||"||right_kind=="|]"||!nxt_exists||next_left_volta.is_some()||start_repeat{
         cont=nxt_exists&&next_left_volta.is_some();
         cur=None;
       }
     }
   }
   for (g,sets) in &groups{
     let mut seen:Vec<i128>=vec![];
     for (s,src) in sets{ for v in s{ if seen.contains(v){ return self.fail("E203",&format!("volta pass {} appears twice",v),src.clone()); } seen.push(*v); } }
     if seen.is_empty()||seen.iter().min().copied().unwrap_or(0)<1||seen.len()!=(seen.iter().max().copied().unwrap_or(0)as usize){ let src=sets[0].1.clone(); return self.fail("E203",&format!("volta passes {:?} skip a number",sorted_vec(&seen)),src); }
     let mx=seen.iter().max().copied().unwrap_or(0);
     self.vmax.insert(*g,mx);
   }
   for i in 0..n{ if self.bars[i].end_repeat!=0&&self.bars[i].vgroup>=0{ let vm=self.vmax.get(&self.bars[i].vgroup).copied().unwrap_or(0); if vm>self.bars[i].end_repeat{ self.bars[i].end_repeat=vm; } } }
   let has_segno=self.bars.iter().any(|b|b.nav.iter().any(|x|x=="segno"));
   let has_coda=self.bars.iter().any(|b|b.nav.iter().any(|x|x=="coda"));
   for b in self.bars.clone(){
     if let Some((kind,_))=&b.jump{ if kind=="ds"&&!has_segno{ let src=b.src.clone().unwrap_or(Src::at(&self.path.clone(),1)); return self.fail("E204","\\ds without \\segno",src); } }
     if b.nav.iter().any(|x|x=="tocoda")&&!has_coda{ let src=b.src.clone().unwrap_or(Src::at(&self.path.clone(),1)); return self.fail("E204","\\tocoda without \\coda",src); }
   }
   Ok(())
 }
 pub fn play_order(&self)->Res<Vec<usize>>{
   let bars=&self.bars; let n=bars.len();
   let segno=bars.iter().position(|b|b.nav.iter().any(|x|x=="segno"));
   let coda=bars.iter().position(|b|b.nav.iter().any(|x|x=="coda"));
   let has_fine=bars.iter().any(|b|b.nav.iter().any(|x|x=="fine"));
   let has_tocoda=bars.iter().any(|b|b.nav.iter().any(|x|x=="tocoda"));
   let mut order=vec![]; let mut i=0usize; let mut start=0usize; let mut explicit=false; let mut passn:i128=1;
   let mut jumped=false; let mut take=true; let mut mode:Option<String>=None;
   while i<n{
     if order.len()>MAX_PLAYED_BARS{ let src=bars[i].src.clone().unwrap_or_else(||Src::at(&self.path.clone(),1)); return self.fail("E203",&format!("the repeats and jumps play more than {} bars",MAX_PLAYED_BARS),src); }
     let b=&bars[i];
     if take&&b.start_repeat&&i!=start{ start=i; explicit=true; passn=1; }
     else if take&&b.start_repeat{ explicit=true; }
     if let Some(volta)=&b.volta{
       let allowed=if take{passn}else{self.vmax.get(&b.vgroup).copied().unwrap_or(1)};
       if !volta.contains(&allowed){ i+=1; continue; }
     }
     order.push(i);
     if jumped&&mode.as_deref()==Some("alfine")&&b.nav.iter().any(|x|x=="fine"){ break; }
     if jumped&&mode.as_deref()==Some("alcoda")&&b.nav.iter().any(|x|x=="tocoda"){
       let c=coda.unwrap_or(0); i=c; start=c; explicit=false; passn=1; mode=None; continue;
     }
     if take&&b.end_repeat!=0{
       if passn<b.end_repeat{ passn+=1; i=start; continue; }
       passn=1; start=i+1; explicit=false;
     } else if (b.right_kind=="||"||b.right_kind=="|]")&&!explicit{ start=i+1; }
     if let Some((kind,suffix))=&b.jump{
       if !jumped{
         jumped=true; take=suffix.contains(".repeats");
         if suffix.contains("alfine"){ mode=Some("alfine".to_string()); }
         else if suffix.contains("alcoda"){ mode=Some("alcoda".to_string()); }
         else if has_fine{ mode=Some("alfine".to_string()); }
         else if has_tocoda{ mode=Some("alcoda".to_string()); }
         else { mode=None; }
         i=if kind=="ds"{segno.unwrap_or(0)}else{0};
         start=i; explicit=false; passn=1; continue;
       }
     }
     i+=1;
   }
   Ok(order)
 }
 pub fn apply_directive(&mut self,kw:&str,vals:&[String],src:&Src)->Res<()>{
   match kw{
     "key"=>{ self.g_key=key_alts(vals,src)?; for ss in self.sstate.values_mut(){ ss.key_inline=None; } }
     "time"=>{ self.g_time=parse_time(&vals[0],src)?; for ss in self.sstate.values_mut(){ ss.time_inline=None; } }
     "tempo"=>{ self.g_tempo=parse_tempo(vals,src)?; }
     "transpose"=>{ self.g_transpose=int_value(&vals[0],"transpose",src)?; }
     "feel"=>{ self.feel=parse_feel(vals,src)?; }
     "midi.gchord"=>{ self.gchord=parse_gchord(&vals[0],src)?; }
     _=>{}
   }
   Ok(())
 }
 pub fn vs_idx(&mut self,vid:&str)->usize{
   if let Some(p)=self.vstate_ids.iter().position(|x|x==vid){ return p; }
   self.vstates.push(VState::default()); self.vstate_ids.push(vid.to_string()); self.vstates.len()-1
 }
 pub fn defer(&mut self,t:F,kind:&str,payload:UnsettledKind){
   let pri=if kind=="key"{0}else{1}; let seq=self.unsettled.len();
   self.unsettled.push(Unsettled{t,pri,seq,kind:kind.to_string(),payload});
 }
 pub fn pos_src(&self,col:i128)->Src{ self.pos(col) }
pub fn render(&mut self)->Res<()>{
   self.sstate=self.staves.iter().map(|s|(s.id.clone(),SState::default())).collect();
   self.vstates=vec![]; self.vstate_ids=vec![];
   self.records=vec![]; self.g_key=vec![0;7]; self.g_time=TimeSig::Sig(4,4); self.g_tempo=120.0; self.g_transpose=0; self.feel=None; self.gchord=self.fields.get("midi.gchord").map(|v|yaml_string(v)).filter(|v|!v.is_empty()&&v!="none");
   self.slurs=vec![]; self.tabs=HashMap::new(); self.grace_at=None; self.arena=vec![];
   let mut carry:HashMap<i128,Option<CarryState>>=HashMap::new();
   for b in &self.bars{ if b.before!=b.index as i128-1{ carry.insert(b.before,None); } }
   let nbars=self.bars.len();
   let mut repeated_total=0usize;
   for g in 0..nbars{
     let gb=self.bars[g].clone();
     for (kw,vals,src) in gb.directives.clone(){ self.apply_directive(&kw,&vals,&src)?; }
     let mut rec=BarRecord{tempo:self.g_tempo,feel:self.feel,sig:None,lengths:vec![],outs:vec![]};
     if gb.before!=g as i128-1{ let st=carry.get(&gb.before).cloned().unwrap_or(None); self.restore(st); }
     self.bar=g; self.cur_src=gb.src.clone().unwrap_or(Src::at(&self.path.clone(),1));
     self.slots=HashMap::new();
     let mut parsed:Vec<((String,i128),Vec<Element>,Src)>=vec![];
     for (vkey,text,src) in &gb.lines{
       let stidx=self.staff_idx(&vkey.0).unwrap();
       let kind=self.staves[stidx].kind.clone();
       let mut parser=BarParser::new(text,&kind,self.kit.clone(),src.clone());
       let els=parser.parse()?;
       repeated_total+=parser.repeated;
       if repeated_total>MAX_REPEATED{ return self.fail("E303",&format!("repeats make more than {} items in this file",MAX_REPEATED),src.clone()); }
       parsed.push((vkey.clone(),els,src.clone()));
     }
     let allow_short=self.pickup.is_some()&&g==nbars-1&&nbars>1;
     let mut bar_sigs:HashMap<String,TimeSig>=HashMap::new();
     let mut inline_times:Vec<(String,Src,TimeSig)>=vec![];
     let staff_ids:Vec<String>=self.staves.iter().map(|s|s.id.clone()).collect();
     for (sidx,sid) in staff_ids.iter().enumerate(){
       { let ss=self.sstate.get_mut(sid).unwrap(); ss.bar_acc.clear(); ss.courtesy.clear(); }
       self.unsettled=vec![];
       let mut vkeys:Vec<(String,i128)>=parsed.iter().map(|p|p.0.clone()).filter(|k|&k.0==sid).collect(); vkeys.sort();
       let mut len_override:Option<F>=None;
       for vk in &vkeys{
         let (els,src)=parsed.iter().find(|p|&p.0==vk).map(|p|(p.1.clone(),p.2.clone())).unwrap();
         for el in &els{ match el{ Element::Item(_)=>break, Element::Cmd(c) if !c.args.is_empty()=>{
           if c.name=="time"{ let ts=parse_time(&c.args[0],&src)?; let s2=Src::new(&src.file,src.line,src.col+c.col); if let Some(ss)=self.sstate.get_mut(sid){ ss.time_inline=Some(ts.clone()); } inline_times.push((sid.clone(),s2,ts)); }
           else if c.name=="len"{ len_override=Some(parse_fraction_str(&c.args[0],&src)?); }
         } _=>{} } }
       }
       let sig={ let ss=self.sstate.get(sid).unwrap(); ss.time_inline.clone().or_else(||self.staves[sidx].time.clone()).unwrap_or_else(||self.g_time.clone()) };
       if self.chords_map.iter().all(|(cs,_)|cs!=sid){ bar_sigs.insert(sid.clone(),sig.clone()); }
       let l_cached:Option<F>=if g==0&&self.pickup.is_some(){ self.pickup.clone() } else if len_override.is_some(){ len_override.clone() } else if sig==TimeSig::Free{ None } else { sig.len() };
       if sidx==0{ rec.sig=match &sig{TimeSig::Sig(n,d)=>Some((*n,*d)),TimeSig::Free=>None}; }
       let mut used:Vec<Option<F>>=vec![];
       let has_of=self.staves[sidx].of.is_some();
       for vk in &vkeys{
         let (els,src)=parsed.iter().find(|p|&p.0==vk).map(|p|(p.1.clone(),p.2.clone())).unwrap();
         self.cur_src=src.clone();
         let vid=format!("{}#v{}",sid,vk.1);
         let vs=self.vs_idx(&vid);
         self.vstates[vs].pending_graces=vec![];
         let length:Option<F>=match &l_cached{ Some(x)=>Some(*x), None=>Some(self.free_length(&els)?) };
         let length=length.unwrap();
         let u=if has_of{ let mut tmp=BarOut::default(); self.render_seq(&els,F::zero(),length,vs,&vid,&mut tmp,sidx,true,allow_short,false,false,false)? } else {
           if !rec.outs.iter().any(|(s,_)|s==sid){ rec.outs.push((sid.clone(),BarOut::default())); }
           let out:&mut BarOut=&mut rec.outs.iter_mut().find(|(s,_)|s==sid).unwrap().1;
           self.render_seq(&els,F::zero(),length,vs,&vid,out,sidx,true,allow_short,false,false,false)?
         };
         used.push(Some(u));
       }
       let present:Vec<String>=vkeys.iter().map(|vk|format!("{}#v{}",sid,vk.1)).collect();
       let ids=self.vstate_ids.clone();
       for (idx,vid2) in ids.iter().enumerate(){ if vid2.split('#').next().unwrap_or("")==sid&&!present.contains(vid2)&&!vid2.contains('/'){ self.vstates[idx].last_notes=vec![]; } }
       let max_used=used.iter().filter_map(|x|*x).max();
       let rec_len:Option<F>=if used.is_empty(){ l_cached } else { max_used };
       rec.lengths.push((sid.clone(),rec_len));
       self.settle(sidx)?;
       if let Some(ss)=self.sstate.get_mut(sid){ let rl=rec_len; ss.tied.retain(|_,(_,end)| rl_is(rl,*end)); for v in ss.tied.values_mut(){ v.1=F::zero(); } ss.tied_midi.retain(|_,end| rl_is(rl,*end)); for v in ss.tied_midi.values_mut(){ *v=F::zero(); } }
     }
     if self.staves.len()>1&&!inline_times.is_empty(){
       let sigvals:HashSet<String>=bar_sigs.values().map(|s|s.fmt_sig()).collect();
       if sigvals.len()>1{
         let first_sid=inline_times.iter().find(|(s,_,_)|bar_sigs.contains_key(s)).map(|x|x.0.clone()).unwrap_or_default();
         let isrc=inline_times.iter().find(|(s,_,_)|s==&first_sid).map(|x|x.1.clone()).unwrap();
         let detail=self.staves.iter().map(|st|{ let sg=bar_sigs.get(&st.id).cloned().unwrap_or(TimeSig::Free); format!("{}={}",st.id,sg.fmt_sig()) }).collect::<Vec<_>>().join(", ");
         self.warn("W305",&format!("inline \\time on staff {:?} leaves parallel staves with different meters in this bar ({}); repeat the change on every staff or use a time directive between systems",first_sid,detail),isrc);
       }
     }
     for (kind,sid,text,src) in &gb.symbols{
       if let Some(sg)=bar_sigs.get(sid){ if *sg!=TimeSig::Free{ let (has_plain,total)=symbol_bar_beats(text); let meter=match sg{TimeSig::Sig(n,d)=>F::new(n*4,*d),TimeSig::Free=>F::zero()}; if !has_plain&&total!=meter{ self.warn("W306",&format!("{} bar {}: explicit durations/weights sum to {} beats but the meter is {} beats",kind,self.bar_number(g as i128),fmt_g(total.to_f64()),fmt_g(meter.to_f64())),src.clone()); } } }
     }
     for (vkey,text,src) in &gb.lyrics{ let vid=format!("{}#v{}",vkey.0,vkey.1); let heads=self.slots.get(&vid).cloned().unwrap_or_default(); self.check_lyrics(text,&heads,self.bar_number(g as i128),src.clone()); }
     if carry.contains_key(&(g as i128)){ let c=self.carried(); carry.insert(g as i128,Some(c)); }
     let known:Vec<F>=rec.lengths.iter().filter_map(|(_,v)|*v).collect();
     let fallback=known.iter().copied().max().unwrap_or(F::one());
     for (_,v) in &mut rec.lengths{ if v.is_none(){ *v=Some(fallback); } }
     if !self.chords_map.is_empty(){ self.realize_chords_bar(&mut rec,g)?; }
    self.records.push(rec);
   }
   for (src,closed) in self.slurs.clone(){ if !closed{ return self.fail("E305","slur is never closed in its voice",src); } }
   self.check_hairpins()?;
   self.check_tab_links()?;
   Ok(())
 }
  pub fn add_chords_parts(&mut self){
   // One realized part per source part that has any .ch line, appended
   // after the original parts (so staves[0]/conductor timing is
   // unchanged). Program 25 = GM Acoustic Guitar (steel) for the
   // fluidsynth case; sfizz routing ignores program.
   let mut sources:Vec<usize>=vec![];
   for gb in self.bars.clone(){
     for (kind,sid,_,_) in &gb.symbols{
       if kind!="ch"{continue;}
       let pi=match self.staff_idx(sid){ Some(si)=>self.staves[si].part_idx, None=>match self.part_idx(sid){Some(p)=>p,None=>continue} };
       if !sources.contains(&pi){ sources.push(pi); }
     }
   }
   for pi in sources{
     let src_id=self.parts[pi].id.clone();
     let src=self.parts[pi].src.clone();
     let mut cand=format!("{}-chords",src_id);
     while self.part_idx(&cand).is_some()||self.staff_idx(&cand).is_some(){ cand.push_str("-chords"); }
     let new_pi=self.parts.len();
     self.parts.push(Part{id:cand.clone(),name:"Chords".to_string(),program:25,transpose:0,channel:0,order:new_pi,src:src.clone(),staff_ids:vec![cand.clone()]});
     self.staves.push(Staff{id:cand.clone(),part_idx:new_pi,clef:"treble".to_string(),kind:"pitch".to_string(),key:None,time:None,tuning:None,capo:0,of:None,src});
     self.chords_map.push((cand,pi));
   }
 }
 pub fn realize_chords_bar(&mut self,rec:&mut BarRecord,g:usize)->Res<()>{
   let gb=self.bars[g].clone();
   let map=self.chords_map.clone();
   for (chords_sid,src_pi) in &map{
     let src_part=self.parts[*src_pi].clone();
     let mut candidates:Vec<String>=src_part.staff_ids.clone();
     candidates.push(src_part.id.clone());
     let mut found:Option<(String,String,Src)>=None;
     for cand in &candidates{
       if let Some((_,_,text,src))=gb.symbols.iter().find(|(k,s,_,_)|k=="ch"&&s==cand){ found=Some((cand.clone(),text.clone(),src.clone())); break; }
     }
     let first_staff=||->String{ src_part.staff_ids.first().cloned().unwrap_or_else(||self.staves[0].id.clone()) };
     let src_sid=match &found{ Some((c,_,_)) if self.staff_idx(c).is_some()=>c.clone(), _=>first_staff() };
     let bar_len=rec.lengths.iter().find(|(s,_)|s==&src_sid).and_then(|(_,v)|*v).unwrap_or(F::one());
     if let Some(entry)=rec.lengths.iter_mut().find(|(s,_)|s.as_str()==chords_sid.as_str()){ entry.1=Some(bar_len); }
     let dyn_clone:Vec<(F,String,i128,Src)>=rec.out(&src_sid).map(|o|o.dyn_.clone()).unwrap_or_default();
     if rec.outs.iter().all(|(s,_)|s.as_str()!=chords_sid.as_str()){ rec.outs.push((chords_sid.clone(),BarOut::default())); }
     if let Some(out)=rec.outs.iter_mut().find(|(s,_)|s.as_str()==chords_sid.as_str()).map(|(_,o)|o){ out.dyn_=dyn_clone; }
     let Some((_,text,sym_src))=found else { continue; };
     let segments=crate::chords::chord_segments(&text,bar_len);
     if segments.is_empty(){ continue; }
     let vid=format!("{}#v1",chords_sid);
     let ms=ms_to_share(30,rec.tempo);
     if let Some(pattern)=self.gchord.clone(){
       self.realize_chords_pattern(rec,chords_sid,&vid,&segments,&pattern,&sym_src,bar_len,ms)?;
       continue;
     }
     for seg in &segments{
       let Some(tok)=&seg.token else { continue; };
       if seg.dur<=F::zero(){ continue; }
       let Some(pitches)=crate::chords::realize_symbol(tok) else { continue; };
       let n=pitches.len();
       if n==0{ return Err(RSNError::new("E303",&format!("chord symbol {:?} realizes to no pitches",tok),&sym_src.file,sym_src.line,sym_src.col)); }
       let mut step=F::zero();
       if n>1{ let cap=(seg.dur/F::new(2,1))/F::int((n-1) as i128); step=if ms<cap{ms}else{cap}; }
       for (hp,pitch) in pitches.iter().enumerate(){
         let off=seg.start+F::int(hp as i128)*step;
         let dur=seg.dur-F::int(hp as i128)*step;
         if dur<=F::zero(){ continue; }
         let mut nev=NoteEv::base(off,dur,*pitch,gate_normal(),-4*(hp as i128),1.0,false,&vid,chords_sid);
         nev.skip_slot=true; nev.src=Some(sym_src.clone());
         let nidx=self.arena.len(); self.arena.push(nev);
         if let Some(out)=rec.outs.iter_mut().find(|(s,_)|s.as_str()==chords_sid.as_str()).map(|(_,o)|o){ out.notes.push(nidx); }
       }
     }
   }
   Ok(())
 }
 pub fn realize_chords_pattern(&mut self,rec:&mut BarRecord,chords_sid:&str,vid:&str,segments:&[crate::chords::ChordSeg],pattern:&str,sym_src:&Src,bar_len:F,ms:F)->Res<()>{
   // midi.gchord: one char per eighth note, restarting at each barline
   // and cycling if the bar is longer than the pattern. b = bass+chord,
   // c = chord (no bass pitch), f = bass only, z = rest. The sounding
   // chord at each step is the segment covering that eighth. Each
   // stroke rings until the next stroke or its segment end.
   let pat:Vec<char>=pattern.chars().collect();
   if pat.is_empty(){ return Ok(()); }
   let eighth=F::new(1,8);
   let n_steps=bar_len.floor_div(eighth);
   if n_steps<=0{ return Ok(()); }
   let mut strokes:Vec<(F,Vec<i128>,F)>=vec![];
   for i in 0..n_steps{
     let ch=pat[(i as usize)%pat.len()];
     if ch=='z'{ continue; }
     let pos=eighth*F::int(i);
     let Some(seg)=segments.iter().find(|s|pos>=s.start&&pos<s.start+s.dur) else { continue; };
     let Some(tok)=&seg.token else { continue; };
     let Some(pitches)=crate::chords::realize_symbol(tok) else { continue; };
     if pitches.is_empty(){ return Err(RSNError::new("E303",&format!("chord symbol {:?} realizes to no pitches",tok),&sym_src.file,sym_src.line,sym_src.col)); }
     let chosen:Vec<i128>=match ch{
       'b'=>pitches.clone(),
       'c'=>pitches[1..].to_vec(),
       'f'=>pitches[..1].to_vec(),
       _=>continue,
     };
     if chosen.is_empty(){ continue; }
     strokes.push((pos,chosen,seg.start+seg.dur));
   }
   for (idx,(pos,pitches,seg_end)) in strokes.iter().enumerate(){
     let next_start=strokes.get(idx+1).map(|s|s.0).unwrap_or(bar_len);
     let stroke_end=if next_start<*seg_end{next_start}else{*seg_end};
     let stroke_dur=stroke_end-*pos;
     if stroke_dur<=F::zero(){ continue; }
     let n=pitches.len();
     let mut step=F::zero();
     if n>1{ let cap=(stroke_dur/F::new(2,1))/F::int((n-1) as i128); step=if ms<cap{ms}else{cap}; }
     for (hp,pitch) in pitches.iter().enumerate(){
       let off=*pos+F::int(hp as i128)*step;
       let dur=stroke_dur-F::int(hp as i128)*step;
       if dur<=F::zero(){ continue; }
       let mut nev=NoteEv::base(off,dur,*pitch,gate_normal(),-4*(hp as i128),1.0,false,vid,chords_sid);
       nev.skip_slot=true; nev.src=Some(sym_src.clone());
       let nidx=self.arena.len(); self.arena.push(nev);
       if let Some(out)=rec.outs.iter_mut().find(|(s,_)|s.as_str()==chords_sid).map(|(_,o)|o){ out.notes.push(nidx); }
     }
   }
   Ok(())
 }
pub fn carried(&self)->CarryState{
   let mut voices=HashMap::new();
   for (i,vid) in self.vstate_ids.iter().enumerate(){ let vs=&self.vstates[i]; voices.insert(vid.clone(),(vs.last_notes.clone(),vs.slurs.clone(),vs.phrases.clone())); }
   let mut staves=HashMap::new();
   for (sid,ss) in &self.sstate{ staves.insert(sid.clone(),(ss.tied.clone(),ss.tied_midi.clone())); }
   (voices,staves)
 }
 pub fn restore(&mut self,state:Option<CarryState>){
   let (voices,staves)=state.unwrap_or((HashMap::new(),HashMap::new()));
   for (i,vid) in self.vstate_ids.clone().iter().enumerate(){ let (last,slurs,phrases)=voices.get(vid).cloned().unwrap_or((vec![],vec![],vec![])); self.vstates[i].last_notes=last; self.vstates[i].slurs=slurs; self.vstates[i].phrases=phrases; }
   for (sid,ss) in self.sstate.iter_mut(){ let (tied,tied_midi)=staves.get(sid).cloned().unwrap_or((HashMap::new(),HashMap::new())); ss.tied=tied; ss.tied_midi=tied_midi; }
 }
 pub fn settle(&mut self,stidx:usize)->Res<()>{
   let sid=self.staves[stidx].id.clone();
   let mut unsettled=std::mem::take(&mut self.unsettled);
   unsettled.sort_by(|a,b| a.t.cmp(&b.t).then(a.pri.cmp(&b.pri)).then(a.seq.cmp(&b.seq)));
   for u in unsettled{
     match &u.payload{
       UnsettledKind::Key(alts)=>{ if let Some(ss)=self.sstate.get_mut(&sid){ ss.key_inline=Some(alts.clone()); } }
       UnsettledKind::Note(nidx)=>{
         let nidx=*nidx; let t=u.t;
         let (vid,origin,spell,harm_off,orn,orn_head,tie,dur,cents,skip_slot,src)={ let n=&self.arena[nidx]; (n.vid.clone(),n.origin,n.spell.clone(),n.harm_off,n.orn,n.orn_head,n.tie,n.dur,n.cents,n.skip_slot,n.src.clone()) };
         let voice=vid.split('/').next().unwrap_or("").to_string();
         let sounding=!(vid.contains("/grace")||vid.contains("/cue"));
         let srcv=src.clone().unwrap_or_else(||self.cur_src.clone());
         if let Some(oidx)=origin{ let om=self.arena[oidx].midi; self.arena[nidx].midi=om; }
         else if let Some((tok,base))=spell.clone(){
           let place=(tok.letter,tok.octave);
           let keyNow={ let ss=self.sstate.get(&sid).unwrap(); ss.key_inline.clone().or_else(||self.staves[stidx].key.clone()).unwrap_or_else(||self.g_key.clone()) };
           let (bar_acc_val,tied_entry,courtesy_has)={ let ss=self.sstate.get(&sid).unwrap(); (ss.bar_acc.get(&place).copied(), ss.tied.get(&(voice.clone(),tok.letter,tok.octave)).cloned(), ss.courtesy.contains(&place)) };
           let plain=bar_acc_val.unwrap_or(keyNow[tok.letter]);
           let (mut alt,tied_end)=match tied_entry{Some((a,e))=>(a,Some(e)),None=>(0,None)};
           let tied_into=sounding&&tied_end==Some(t);
           if let Some(accs)=&tok.acc{
             alt=acc_value(accs);
             if !orn{
               if bar_acc_val==Some(alt)&&!(tok.caution||tied_into||courtesy_has){ let nm=format!("{}{}{}",NOTE_LETTERS.chars().nth(tok.letter).unwrap(),accs,tok.octave); self.warn("W302",&format!("the accidental of {} is already written in this bar; write ? after it if it is a reminder",nm),srcv.clone()); }
               if let Some(ss)=self.sstate.get_mut(&sid){ ss.bar_acc.insert(place,alt); ss.courtesy.retain(|x|*x!=place); }
             }
           } else if !tied_into{ alt=plain; }
           if (tied_into||cents!=0)&&!orn{ if let Some(ss)=self.sstate.get_mut(&sid){ if !ss.courtesy.contains(&place){ss.courtesy.push(place);} } }
           let midi=base+alt+harm_off;
           if !(0..=127).contains(&midi){ return self.fail("E303",&format!("pitch is outside the MIDI range (note number {})",midi),srcv.clone()); }
           self.arena[nidx].midi=midi;
           if tie&&sounding{ if let Some(ss)=self.sstate.get_mut(&sid){ ss.tied.insert((voice.clone(),tok.letter,tok.octave),(alt,t+dur)); } }
         }
         if !sounding{ continue; }
         let midi_now=self.arena[nidx].midi;
         if orn&&!orn_head{ if tie{ if let Some(ss)=self.sstate.get_mut(&sid){ ss.tied_midi.insert((voice.clone(),midi_now),t+dur); } } continue; }
         let tied_into2=origin.is_some()||{ let ss=self.sstate.get(&sid).unwrap(); ss.tied_midi.get(&(voice.clone(),midi_now))==Some(&t) };
         if tie{ if let Some(ss)=self.sstate.get_mut(&sid){ ss.tied_midi.insert((voice.clone(),midi_now),t+dur); } }
         if skip_slot{ continue; }
         let entry=self.slots.entry(vid.clone()).or_default(); let cur=entry.get(&t).copied().unwrap_or(true); entry.insert(t,cur&&tied_into2);
       }
     }
   }
   Ok(())
 }
 pub fn check_lyrics(&mut self,text:&str,heads:&BTreeMap<F,bool>,number:i128,src:Src){
   let entries=lyric_entries(text); if entries.is_empty(){return;}
   let tied:Vec<bool>=heads.values().copied().collect();
   let mut i=0usize; let mut ok=true;
   for e in &entries{ while e!="+"&&i<tied.len()&&tied[i]{ i+=1; } ok=ok&&i<tied.len(); i+=1; }
   if !ok||!tied[i..].iter().all(|x|*x){ self.warn("W201",&format!("lyric bar {} has {} syllables, holds and skips for {} notes",number,entries.len(),tied.iter().filter(|x|**x==false).count()),src); }
 }
 pub fn check_hairpins(&mut self)->Res<()>{
   let part_staff_ids:Vec<Vec<String>>=self.parts.iter().map(|p|p.staff_ids.clone()).collect();
   for pi in 0..self.parts.len(){
     let mut opened:Option<Src>=None;
     for rec in &self.records{ let mut marks:Vec<(F,String,i128,Src)>=vec![]; for sid in &part_staff_ids[pi]{ if let Some(o)=rec.out(sid){ marks.extend(o.dyn_.clone()); } } marks.sort_by(|a,b|a.0.cmp(&b.0)); for (_,kind,_,src) in marks{ if kind=="cresc"||kind=="dim"{ opened=Some(src); } else { opened=None; } } }
     if let Some(src)=opened{ return self.fail("E306","hairpin is still open at the end of the piece; end it with \\! or a dynamic",src); }
   }
   Ok(())
 }
 pub fn check_tab_links(&mut self)->Res<()>{
   if !self.tabs.values().any(|v|v.iter().any(|(_,_,tech,_)|!tech.is_empty())){ return Ok(()); }
   let order=self.play_order()?;
   let mut waiting:HashMap<(String,i128),(usize,usize)>=HashMap::new(); let mut linked:HashSet<(usize,usize)>=HashSet::new(); let mut seen:HashMap<(usize,usize),(String,Src)>=HashMap::new();
   for g in order{ let mut entries=self.tabs.get(&g).cloned().unwrap_or_default(); entries.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1))); for (k,(_,string,tech,src)) in entries.iter().enumerate(){ if let Some(w)=waiting.remove(string){ linked.insert(w); } if !tech.is_empty(){ waiting.insert(string.clone(),(g,k)); seen.insert((g,k),(tech.clone(),src.clone())); } } }
   let mut keys:Vec<(usize,usize)>=seen.keys().copied().collect(); keys.sort();
   for key in keys{ if !linked.contains(&key){ let (tech,src)=seen.get(&key).unwrap().clone(); return self.fail("E307",&format!("tab technique {:?} has no next note on the same string",tech),src); } }
   Ok(())
 }
 pub fn free_length(&mut self,els:&[Element])->Res<F>{
   let mut total=F::zero();
   for e in els{ if let Element::Item(it)=e{ if it.dur.is_none()&&it.kind!="mrest"{ return self.fail("E106","weights in free time need \\len, for example \\len 5/4",self.cur_src.clone()); } if let Some(d)=it.dur{ total+=d; } } }
   if total.is_zero(){ return self.fail("E106","a free-time bar needs absolute values or \\len",self.cur_src.clone()); }
   Ok(total)
 }
pub fn render_seq(&mut self,els:&[Element],t0:F,length:F,vs:usize,vid:&str,out:&mut BarOut,stidx:usize,top:bool,allow_short:bool,lenient:bool,tie_last:bool,tail_next:bool)->Res<F>{
   // timed: Vec<(Item,weight,dur)>
   let mut timed:Vec<(Item,F,Option<F>)>=vec![];
   let mut seq:Vec<(bool,usize,Option<Element>)>=vec![]; // (is_item, timed_idx, event)
   for e in els{
     match e{
       Element::Item(it)=>{
         if it.kind=="hold"{
           if !timed.is_empty()&&timed.last().unwrap().2.is_none(){ timed.last_mut().unwrap().1+=F::one(); continue; }
           let mut c=Item::new("cont",it.col); c.tie=it.tie; timed.push((c,F::one(),None));
         } else { timed.push((it.clone(),it.weight,it.dur)); }
         seq.push((true,timed.len()-1,None));
       }
       _=>{ seq.push((false,0,Some(e.clone()))); }
     }
   }
   let mut abs_total=F::zero(); for (_,_,d) in &timed{ if let Some(d)=d{ abs_total+=*d; } }
   let mut wsum=F::zero(); for (_,w,d) in &timed{ if d.is_none(){ wsum+=*w; } }
   let mut rem=length-abs_total; let mut used=length;
   if lenient{ if rem<F::zero(){ rem=F::zero(); } }
   else{
     if rem<F::zero(){ return self.fail("E101",&format!("bar overflows by {} (absolute values total {}, bar is {})",-rem,abs_total,length),self.cur_src.clone()); }
     if wsum.is_zero()&&rem>F::zero(){ if top&&allow_short{ used=abs_total; rem=F::zero(); } else { return self.fail("E102",&format!("bar is short by {} and has no weighted item to fill it",rem),self.cur_src.clone()); } }
   }
   let share_of=|idx:usize,timed:&[(Item,F,Option<F>)]|->F{ let (_,w,d)=&timed[idx]; if let Some(d)=d{*d}else if !wsum.is_zero(){ rem*(*w)/wsum } else {F::zero()} };
   let mut t=t0; let last_idx=if timed.is_empty(){usize::MAX}else{timed.len()-1};
   let mut skip:HashSet<usize>=HashSet::new();
   for pos in 0..seq.len(){
     if !seq[pos].0{
       let ev=seq[pos].2.clone().unwrap();
       self.apply_event(&ev,t,vs,vid,out,stidx)?;
       continue;
     }
     let x=seq[pos].1;
     let share=share_of(x,&timed);
     if skip.contains(&x){ t+=share; continue; }
     self.trem2_ctx=None;
     { let it=&timed[x].0;
       if (it.kind=="note"||it.kind=="chord")&&it.attach.iter().any(|c|c.name.starts_with("trem2:")){
         for pos2 in pos+1..seq.len(){
           if !seq[pos2].0{continue;}
           let y=seq[pos2].1; let cand=&timed[y].0;
           if cand.kind!="note"&&cand.kind!="chord"{ break; }
           self.trem2_ctx=Some((cand.clone(),share+share_of(y,&timed)));
           skip.insert(y); break;
         }
       }
     }
     let nxt=if x==last_idx{ tail_next } else {
       let mut found=false;
       for pos2 in pos+1..seq.len(){ if seq[pos2].0{ let cand=&timed[seq[pos2].1].0; if sounding_item(cand){ found=true; break; } } }
       found
     };
     let it=timed[x].0.clone();
     self.render_item(&it,t,share,vs,vid,out,stidx,tie_last&&x==last_idx,nxt)?;
     self.trem2_ctx=None;
     t+=share;
   }
   Ok(used)
 }
 pub fn apply_event(&mut self,e:&Element,t:F,vs:usize,vid:&str,out:&mut BarOut,stidx:usize)->Res<()>{
   match e{
     Element::Grace{kind,elements,..}=>{ self.vstates[vs].pending_graces.push((kind.clone(),elements.clone())); Ok(()) }
     Element::Cmd(c)=>self.command(c,t,vs,out,stidx),
     Element::Item(_)=>Ok(())
   }
 }
 pub fn command(&mut self,c:&Cmd,t:F,vs:usize,out:&mut BarOut,stidx:usize)->Res<()>{
   let n=c.name.clone(); let src=self.pos(c.col); let sid=self.staves[stidx].id.clone(); let _=sid;
   if let Some(v)=dyn_level(&n){ out.dyn_.push((t,"level".to_string(),v,src)); return Ok(()); }
   if let Some(v)=sudden(&n){ self.vstates[vs].pending_accent+=v; if n=="fp"||n=="sfp"{ out.dyn_.push((t,"level".to_string(),dyn_level("f").unwrap(),src.clone())); out.dyn_.push((t+F::new(1,4096),"level".to_string(),dyn_level("p").unwrap(),src)); } return Ok(()); }
   if n=="<"||n=="cresc"{ out.dyn_.push((t,"cresc".to_string(),0,src)); return Ok(()); }
   if n==">"||n=="dim"||n=="decresc"{ out.dyn_.push((t,"dim".to_string(),0,src)); return Ok(()); }
   if n=="!"{ out.dyn_.push((t,"end".to_string(),0,src)); return Ok(()); }
   if n=="ped"{ out.cc.push((t,64,127)); return Ok(()); }
   if n=="pedup"{ out.cc.push((t,64,0)); return Ok(()); }
   if n=="pedchange"{ out.cc.push((t,64,0)); out.cc.push((t+F::new(1,256),64,127)); return Ok(()); }
   if n=="una"{ out.cc.push((t,67,127)); return Ok(()); }
   if n=="tre"{ out.cc.push((t,67,0)); return Ok(()); }
   if let Some(o)=ottava(&n){ self.vstates[vs].ottava=o; return Ok(()); }
   if n=="key"{ let alts=key_alts(&c.args,&src)?; self.defer(t,"key",UnsettledKind::Key(alts)); return Ok(()); }
   if n=="tempo"{ let q=parse_tempo(&c.args,&src)?; out.tempo.push((t,q)); self.g_tempo=q; return Ok(()); }
   if n=="clef"&&!c.args.is_empty()&&!CLEFS.contains(&c.args[0].as_str()){ return Err(self.unknown("E303","clef",&c.args[0].clone(),CLEFS,src)); }
   if n=="("||n==")"{ let phrase=true; return self.slur(vs,phrase,if n=="("{1}else{0},if n==")"{1}else{0},src); }
   if n.starts_with("rsntrpush:"){ let suf=&n["rsntrpush:".len()..]; let body=suf.strip_prefix('-').unwrap_or(suf); if !body.is_empty()&&body.chars().all(|c|c.is_ascii_digit()){ if let Ok(v)=suf.parse::<i128>(){ self.vstates[vs].trstack.push(v); } return Ok(()); } }
   if n=="rsntrpop"{ self.vstates[vs].trstack.pop(); return Ok(()); }
   if (TIMING_PLAIN.contains(&n.as_str())&&n!="ring")||timing_param(&n).is_some(){
     if let Some((kind,param))=timing_param(&n){
       if (kind=="trem"||kind=="trem2")&&!TREM_DENOMS.contains(&param){ return self.fail("E303",&format!("bad tremolo denominator :{}",param),src); }
       if kind=="rasgueado"&&!(1..=16).contains(&param){ return self.fail("E303",&format!("rasgueado repeats must be between 1 and 16, found :{}",param),src); }
     }
     return Ok(());
   }
   if n=="release"{ self.vstates[vs].pending_release=true; return Ok(()); }
   if let Some(f)=fermata_factor(&n){ self.vstates[vs].pending_fermata=Some(f); return Ok(()); }
   if n=="ghost"{ self.vstates[vs].pending_ghost=true; return Ok(()); }
   if n=="pm"{ self.vstates[vs].pending_pm=true; return Ok(()); }
   if n=="ring"{ self.vstates[vs].pending_ring=true; return Ok(()); }
   if n=="chunk"{ self.vstates[vs].pending_chunk=true; return Ok(()); }
   if n=="pick.down"{ self.vstates[vs].pending_pick=5; return Ok(()); }
   if n=="pick.up"{ self.vstates[vs].pending_pick=-5; return Ok(()); }
   if let Some(v)=vel_value(&n){ self.vstates[vs].pending_vel=Some(v); return Ok(()); }
   if n=="atempo"{ out.curves.push((t,"atempo".to_string(),None)); return Ok(()); }
   if let Some((kind,target))=parse_curve(&n){
     if let Some(tg)=target{ if !(1.0..=2000.0).contains(&tg){ return self.fail("E303",&format!("tempo curve target must be between 1 and 2000, found {:?}",n),src); } }
     out.curves.push((t,kind,target)); return Ok(());
   }
   if n=="feel"{ let f=parse_feel(&c.args,&src)?; self.feel=f; out.feel_changes.push((t,f)); return Ok(()); }
   if n.starts_with("x-")||is_ignored_command(&n){ return Ok(()); }
   // rit/rall/accel without target handled by parse_curve; also bare names in ignored?
   self.fail("E302",&format!("unknown command \\{}",n),src)
 }
 pub fn slur(&mut self,vs:usize,phrase:bool,opens:i128,closes:i128,src:Src)->Res<()>{
   for _ in 0..opens{ let idx=self.slurs.len(); self.slurs.push((src.clone(),false)); if phrase{self.vstates[vs].phrases.push(idx);}else{self.vstates[vs].slurs.push(idx);} }
   for _ in 0..closes{
     let popped=if phrase{self.vstates[vs].phrases.pop()}else{self.vstates[vs].slurs.pop()};
     match popped{ Some(idx)=>{ self.slurs[idx].1=true; } None=>return self.fail("E305","slur closed without being opened",src) }
   }
   Ok(())
 }
 pub fn take_fermata(&mut self,out:&mut BarOut,t:F,share:F,vs:usize){
   if let Some(f)=self.vstates[vs].pending_fermata{ if share>F::zero(){ out.fermatas.push((t,t+share,f)); self.vstates[vs].pending_fermata=None; } }
 }
 pub fn member_mods(&mut self,attach:&[Cmd],arts:&[String],t:F,vs:usize,out:&mut BarOut,stidx:usize)->Res<MemberMods>{
   let mut m=MemberMods::default(); m.arts=arts.to_vec();
   for c in attach{
     match c.name.as_str(){
       "ghost"=>m.ghost=true, "pm"=>m.pm=true, "ring"=>m.ring=true, "chunk"=>m.chunk=true,
       _ if vel_value(&c.name).is_some()=>m.vel=vel_value(&c.name),
       "pick.down"=>{m.pick=5;m.pick_set=true;} "pick.up"=>{m.pick=-5;m.pick_set=true;}
       _ if sudden(&c.name).is_some()=>m.accent+=sudden(&c.name).unwrap(),
       _=>{ self.command(c,t,vs,out,stidx)?; }
     }
   }
   Ok(m)
 }
 pub fn render_item(&mut self,it:&Item,t_in:F,share_in:F,vs:usize,vid:&str,out:&mut BarOut,stidx:usize,force_tie:bool,next_hint:bool)->Res<()>{
   let src=self.pos(it.col);
   self.slur(vs,false,it.slur_open,0,src.clone())?;
   let (mut t,mut share)=(t_in,share_in);
   let mut steal=F::zero();
   let k=it.kind.as_str();
   if !self.vstates[vs].pending_graces.is_empty()&&["note","chord","group","voices"].contains(&k){
     let pending=std::mem::take(&mut self.vstates[vs].pending_graces);
     let fracs:Vec<F>=pending.iter().map(|(gk,_)|match gk.as_str(){"acc"=>F::new(1,8),"app"=>F::new(1,2),_=>F::new(1,4)}).collect();
     let total_frac: F=fracs.iter().copied().fold(F::zero(),|a,b|a+b);
     let cap=F::new(3,4); let scale=if total_frac>cap{cap/total_frac}else{F::one()};
     let saved_last=self.vstates[vs].last_notes.clone();
     let outer=self.grace_at; let mut gt=t;
     for ((gk,els),fr) in pending.iter().zip(fracs.iter()){
       let _=gk; let gshare=share*(*fr)*scale;
       if gshare>F::zero(){ self.grace_at=Some(if let Some(o)=outer{o}else{t}); let els2=els.clone(); let vid_g=format!("{}/grace",vid); self.render_seq(&els2,gt,gshare,vs,&vid_g,out,stidx,false,false,true,false,false)?; }
       gt+=gshare;
     }
     self.grace_at=outer; self.vstates[vs].last_notes=saved_last.clone(); self.vstates[vs].pending_graces=vec![];
     steal=gt-t;
     let mut tied_in=false;
     if k=="note"{ if let Some(pt)=&it.pitch{ if pt.kind==PitchKind::Pitch{ tied_in=saved_last.iter().any(|&pi|{let p=&self.arena[pi]; p.tie&&p.spell.as_ref().map(|(st,_)|st.letter==pt.letter&&st.octave==pt.octave).unwrap_or(false)}); } } }
     else if k=="chord"{ let toks:Vec<&PitchTok>=it.members.iter().map(|m|&m.0).filter(|pt|pt.kind==PitchKind::Pitch).collect(); tied_in=saved_last.iter().any(|&pi|{let p=&self.arena[pi]; p.tie&&p.spell.as_ref().map(|(st,_)|toks.iter().any(|tk|st.letter==tk.letter&&st.octave==tk.octave)).unwrap_or(false)}); }
     if tied_in{ steal=F::zero(); } else { t=gt; share=share-steal; }
   }
   for c in it.attach.clone(){ self.command(&c,t,vs,out,stidx)?; }
   let tie=it.tie||force_tie;
   let mut trem2:Option<(Vec<(Resolved,bool)>,F)>=None;
   if it.attach.iter().any(|c|c.name.starts_with("trem2:"))&&(k=="note"||k=="chord"){
     match self.trem2_ctx.clone(){ Some((partner,total))=>{ let prs=self.rs_of(&partner,t,vs,vid,stidx)?; trem2=Some((prs,total-steal)); } None=>return self.fail("E303","\\trem2 needs a following note or chord to tremble with",src.clone()) }
   }
   match k{
     "note"=>{ let pt=it.pitch.clone().unwrap(); let r=self.resolve(&pt,t,vs,vid,stidx)?; self.emit(out,t,share,vec![(r,tie)],it,vs,vid,stidx,trem2,next_hint,None)?; }
     "chord"=>{ let mut rs=vec![]; let mut mods=vec![]; for (pt,mtie,mattach,marts) in &it.members{ mods.push(self.member_mods(mattach,marts,t,vs,out,stidx)?); rs.push((self.resolve(pt,t,vs,vid,stidx)?,*mtie||tie)); } self.emit(out,t,share,rs,it,vs,vid,stidx,trem2,next_hint,Some(mods))?; }
     "rest"|"mrest"=>{ self.take_fermata(out,t,share,vs); self.vstates[vs].last_notes=vec![]; }
     "group"=>{ self.take_fermata(out,t,share,vs); self.render_seq(&it.children.clone(),t,share,vs,vid,out,stidx,false,false,false,tie,next_hint)?; }
     "cue"=>{ self.take_fermata(out,t,share,vs); let mut tmp=BarOut::default(); let vid2=format!("{}/cue",vid); let ch=it.children.clone(); self.render_seq(&ch,t,share,vs,&vid2,&mut tmp,stidx,false,false,false,false,false)?; self.vstates[vs].last_notes=vec![]; }
     "voices"=>{ self.take_fermata(out,t,share,vs);
       let (base_tr,base_ott)=(self.vstates[vs].trstack.clone(),self.vstates[vs].ottava);
       for (idx,layer) in it.layers.iter().enumerate(){
         if idx==0{ let lvs=vs; self.render_seq(layer,t,share,lvs,vid,out,stidx,false,false,false,tie&&idx==0,next_hint&&idx==0)?; }
         else { let lvid=format!("{}/L{}",vid,idx+1); let lvs=self.vs_idx(&lvid); self.vstates[lvs].trstack=base_tr.clone(); self.vstates[lvs].ottava=base_ott; self.vstates[lvs].pending_graces=vec![]; let layer2=layer.clone(); self.render_seq(&layer2,t,share,lvs,&lvid,out,stidx,false,false,false,false,false)?; }
       }
     }
     "cont"=>{ self.take_fermata(out,t,share,vs); let prev=self.vstates[vs].last_notes.clone(); let mut new=vec![];
       for &pi in &prev{ self.arena[pi].tie=true; let mut nn=self.arena[pi].clone(); nn.off=t; nn.dur=share; nn.tie=tie; nn.accent=0; nn.vid=vid.to_string(); nn.src=Some(src.clone()); nn.tie_src=if tie{Some(src.clone())}else{None}; nn.spell=None; nn.origin=Some(pi); let nidx=self.arena.len(); self.arena.push(nn); self.defer(t,"note",UnsettledKind::Note(nidx)); new.push(nidx); }
       out.notes.extend(new.iter().copied()); self.vstates[vs].last_notes=new;
     }
     _=>{}
   }
   self.slur(vs,false,0,it.slur_close,src)?;
   Ok(())
 }
 pub fn rs_of(&mut self,item:&Item,t:F,vs:usize,vid:&str,stidx:usize)->Res<Vec<(Resolved,bool)>>{
   if item.kind=="note"{ let pt=item.pitch.clone().unwrap(); return Ok(vec![(self.resolve(&pt,t,vs,vid,stidx)?,item.tie)]); }
   let mut out=vec![]; for (pt,mtie,_,_) in &item.members{ out.push((self.resolve(pt,t,vs,vid,stidx)?,*mtie||item.tie)); } Ok(out)
 }
 pub fn resolve(&mut self,pt:&PitchTok,t:F,vs:usize,vid:&str,stidx:usize)->Res<Resolved>{
   let src=self.pos(pt.col);
   match pt.kind{
     PitchKind::Drum=>{ let midi=*self.kit.get(&pt.name).unwrap_or(&0); Ok(Resolved{midi,cents:0,dead:false,tech:String::new(),spell:None,src}) }
     PitchKind::Tab=>{
       let tun=self.staves[stidx].tuning.clone().unwrap_or_else(||{ let s=tunings("guitar").unwrap(); s.split(',').map(|x|note_to_midi(x,&self.cur_src).unwrap()).collect() });
       let idx=tun.len() as i128-pt.string;
       if idx<0||idx>=tun.len() as i128{ return self.fail("E303",&format!("string {} does not exist on this tuning",pt.string),src); }
       let midi=tun[idx as usize]+self.staves[stidx].capo+pt.fret.unwrap_or(0);
       if !(0..=127).contains(&midi){ return self.fail("E303",&format!("fret {} is outside the MIDI range (note number {})",pt.fret.unwrap_or(0),midi),src); }
       let at=self.grace_at.unwrap_or(t);
       let vkey=(voice_of_str(vid),pt.string);
       self.tabs.entry(self.bar).or_default().push((at,vkey,pt.tech.clone(),src.clone()));
       Ok(Resolved{midi,cents:0,dead:pt.fret.is_none(),tech:pt.tech.clone(),spell:None,src})
     }
     PitchKind::Pitch=>{
       let mut cents=pt.cents.clamp(-BEND_RANGE,BEND_RANGE);
       if cents!=pt.cents{ let nm=format!("{}{}{}",NOTE_LETTERS.chars().nth(pt.letter).unwrap(),pt.acc.clone().unwrap_or_default(),pt.octave); self.warn("W304",&format!("{} is {:+} cents, beyond the pitch bend range; it plays at {:+} cents",nm,pt.cents,cents),src.clone()); }
       let base=12*(pt.octave+1)+LETTER_SEMIS[pt.letter]+self.vstates[vs].ottava+self.vstates[vs].trstack.iter().sum::<i128>()+self.parts[self.staves[stidx].part_idx].transpose+self.g_transpose;
       Ok(Resolved{midi:0,cents,dead:false,tech:String::new(),spell:Some((pt.clone(),base)),src})
     }
   }
 }
pub fn bend_cents(&mut self,name:&str,prefix:&str,src:&Src)->i128{
   let rest=&name[prefix.len()..];
   let amt: f64=if rest.is_empty(){1.0}else{rest.parse::<f64>().unwrap_or(1.0)};
   // python F(rest) handles fractions like 1/2 too
   let amt=if rest.contains('/'){ let p:Vec<&str>=rest.split('/').collect(); if p.len()==2{ p[0].parse::<f64>().unwrap_or(1.0)/p[1].parse::<f64>().unwrap_or(1.0)}else{amt} } else {amt};
   let cents=round_half_even_f64(amt*100.0) as i128;
   let clamped=cents.clamp(-BEND_RANGE,BEND_RANGE);
   if clamped!=cents{ self.warn("W304",&format!("\\{} bends {:+} cents, beyond the pitch bend range; it plays at {:+} cents",name,cents,clamped),src.clone()); }
   clamped
 }
 pub fn make_atoms(&mut self,rs:&[(Resolved,bool)],it:&Item,vs:usize,tag:&str,mods_list:Option<&Vec<MemberMods>>,base_gate:F,accent:i128,p_ghost:bool,p_pm:bool,p_ring:bool,p_chunk:bool,p_vel:Option<i128>,p_pick:i128,harm_off:i128,names:&HashSet<String>)->Res<Vec<Atom>>{
   let mut atoms=vec![];
   for (i,((r,mtie))) in rs.iter().enumerate(){
     let mods_empty=MemberMods::default();
     let mods=if tag=="a"{ mods_list.and_then(|l|l.get(i)).unwrap_or(&mods_empty) } else { &mods_empty };
     let mut gate=base_gate;
     let mut note_accent=accent+mods.accent;
     let mut arts:Vec<String>=it.arts.clone(); arts.extend(mods.arts.clone());
     if arts.iter().any(|a|a=="="){ if gate<F::one(){gate=F::one();} }
     for a in &arts{
       if let Some(g)=artic_gate(a){ if a!="="{ if g<gate{gate=g;} } }
       else if a==">"{ note_accent+=15; }
       else if a=="^"{ note_accent+=25; if F::new(3,4)<gate{gate=F::new(3,4);} }
     }
     if mods.ring||p_ring||(tag=="a"&&names.contains("ring")){ if gate<F::one(){gate=F::one();} }
     if mods.pm||p_pm||(tag=="a"&&names.contains("pm")){ if F::new(1,2)<gate{gate=F::new(1,2);} }
     let is_chunk=mods.chunk||p_chunk;
     if is_chunk&&!r.dead{ if F::new(1,4)<gate{gate=F::new(1,4);} }
     let mut mult=if mods.ghost||p_ghost||(tag=="a"&&names.contains("ghost")){0.5}else{1.0};
     if is_chunk&&!r.dead{ mult*=0.4; }
     if tag=="a"&&names.contains("stopped"){ if F::new(1,2)<gate{gate=F::new(1,2);} mult*=0.8; }
     if tag=="a"&&names.contains("open"){ gate=F::one(); }
     if tag=="a"&&names.contains("tap"){ note_accent+=15; gate=F::one(); }
     note_accent+=if mods.pick_set{mods.pick}else{p_pick};
     let note_vel=if mods.vel.is_some(){mods.vel}else{p_vel};
     let (mut g,mut m)=(gate,mult);
     if ["h","p","/"].contains(&r.tech.as_str()){ g=gate_legato(); }
     if r.dead{ m*=0.4; if F::new(1,4)<g{g=F::new(1,4);} }
     let pt_i:Option<PitchTok>=if tag=="a"&&it.kind=="chord"{ it.members.get(i).map(|x|x.0.clone()) } else if tag=="a"{ it.pitch.clone() } else {None};
     let tab_string=pt_i.as_ref().filter(|p|p.kind==PitchKind::Tab).map(|p|p.string).unwrap_or(0);
     let (mut smidi,mut sharm)=(r.midi,0i128);
     if tag=="a"{
       if r.spell.is_none()&&!r.dead&&pt_i.as_ref().map(|p|p.kind!=PitchKind::Drum).unwrap_or(false){ smidi=r.midi+harm_off; if !(0..=127).contains(&smidi){ return Err(RSNError::new("E303",&format!("pitch is outside the MIDI range (note number {})",smidi),&r.src.file,r.src.line,r.src.col)); } }
       sharm=if r.spell.is_some()&&!r.dead{harm_off}else{0};
     }
     let _=vs;
     atoms.push(Atom{key:(tag.to_string(),i as i128),midi:smidi,cents:r.cents,gate:g,mult:m,tie:*mtie,src:r.src.clone(),spell:r.spell.clone(),accent:note_accent,vel:note_vel,tab_string,tech:r.tech.clone(),bend_env:vec![],harm_off:sharm,gliss:false});
   }
   Ok(atoms)
 }
 pub fn emit(&mut self,out:&mut BarOut,t:F,share:F,rs:Vec<(Resolved,bool)>,it:&Item,vs:usize,vid:&str,stidx:usize,trem2_in:Option<(Vec<(Resolved,bool)>,F)>,next_hint:bool,mods_list:Option<Vec<MemberMods>>)->Res<()>{
   let accent={ let a=self.vstates[vs].pending_accent; self.vstates[vs].pending_accent=0; a };
   let (p_ghost,p_pm,p_ring,p_chunk,p_vel,p_pick)={
     let v=&mut self.vstates[vs]; let x=(v.pending_ghost,v.pending_pm,v.pending_ring,v.pending_chunk,v.pending_vel,v.pending_pick);
     v.pending_ghost=false; v.pending_pm=false; v.pending_ring=false; v.pending_chunk=false; v.pending_vel=None; v.pending_pick=0; x };
   if share<=F::zero(){ return Ok(()); }
   self.take_fermata(out,t,share,vs);
   let names_list:Vec<String>=it.attach.iter().map(|c|c.name.clone()).collect();
   let names:HashSet<String>=names_list.iter().cloned().collect();
   let base_gate=if !self.vstates[vs].slurs.is_empty(){gate_slur()}else{gate_normal()};
   let src0=self.pos(it.col);
   let harm_off=harm_off_of(&names_list);
   let pt_single=if it.kind=="note"&&rs.len()==1{it.pitch.clone()}else{None};
   let mut bend_key=0i128;
   if let Some(pt)=&pt_single{ if pt.kind==PitchKind::Tab{bend_key=pt.string;} }
   else if it.kind=="chord"&&!it.members.is_empty()&&it.members[0].0.kind==PitchKind::Tab{ bend_key=it.members[0].0.string; }
   let mut bend_env:Vec<(F,i128)>=vec![]; let mut prebend_c:Option<i128>=None;
   for nm in &names_list{
     if nm.starts_with("prebend"){ let c=self.bend_cents(nm,"prebend",&src0); prebend_c=Some(c); bend_env=vec![(F::zero(),c)]; self.vstates[vs].bend_state.insert(bend_key,c); }
     else if nm.starts_with("bend"){ let c=self.bend_cents(nm,"bend",&src0); bend_env=vec![(F::zero(),0),(F::new(1,2),c),(F::one(),c)]; }
     else if nm=="scoop"{ bend_env=vec![(F::zero(),-BEND_RANGE),(F::new(1,4),0),(F::one(),0)]; }
     else if nm=="fall"{ bend_env=vec![(F::zero(),0),(F::new(3,4),0),(F::one(),-BEND_RANGE)]; }
   }
   if self.vstates[vs].pending_release{
     self.vstates[vs].pending_release=false;
     if let Some(pc)=prebend_c{ bend_env=vec![(F::zero(),pc),(F::new(3,4),pc),(F::one(),0)]; self.vstates[vs].bend_state.remove(&bend_key); }
     else if let Some(amt)=self.vstates[vs].bend_state.remove(&bend_key){ bend_env=vec![(F::zero(),amt),(F::new(1,2),0),(F::one(),0)]; }
   }
   if names.contains("vib"){ bend_env=vib_env(&bend_env,share); }
   let (mut orn_name,mut orn_acc)=(None::<String>,None::<String>);
   for nm in &names_list{
     if nm.starts_with("trill"){ let r=&nm[5..]; if r.is_empty()||r=="#"||r=="b"||r=="n"{ orn_name=Some("trill".to_string()); orn_acc=if r.is_empty(){None}else{Some(r.to_string())}; } }
     else if ["mordent","prall","turn","invturn"].contains(&nm.as_str()){ orn_name=Some(nm.clone()); }
   }
   let mut tied_into=false;
   if let Some(pt)=&pt_single{
     for &pi in &self.vstates[vs].last_notes.clone(){
       let p=&self.arena[pi]; if !p.tie{continue;}
       if pt.kind==PitchKind::Pitch&&p.spell.is_some(){ let st=&p.spell.as_ref().unwrap().0; tied_into=tied_into||(st.letter==pt.letter&&st.octave==pt.octave); }
       else if pt.kind==PitchKind::Tab{ tied_into=tied_into||p.midi==rs[0].0.midi; }
     }
   }
   // ornament
   let orn_applies=orn_name.is_some()&&pt_single.is_some()&&rs.len()==1&&!rs[0].0.dead&&!tied_into&&matches!(pt_single.as_ref().unwrap().kind,PitchKind::Pitch|PitchKind::Tab)&&trem2_in.is_none();
   if orn_applies{
     let orn_name=orn_name.unwrap(); let pt=pt_single.clone().unwrap();
     let mut atoms0=self.make_atoms(&rs,it,vs,"a",mods_list.as_ref(),base_gate,accent,p_ghost,p_pm,p_ring,p_chunk,p_vel,p_pick,harm_off,&names)?;
     atoms0[0].bend_env=bend_env.clone();
     let (r0,tie)=rs[0].clone(); let midi=r0.midi; let cents=r0.cents; let _dead=r0.dead; let tech=r0.tech.clone(); let spell=r0.spell.clone(); let src=r0.src.clone();
     let tab_string=if pt.kind==PitchKind::Tab{pt.string}else{0};
     let segs=orn_segments(&orn_name,share,next_hint);
     let mut merged:Vec<(F,F,String)>=vec![];
     for (o,d,r) in segs{ if !merged.is_empty()&&merged.last().unwrap().2==r{ let last=merged.last_mut().unwrap(); last.1+=d; } else {merged.push((o,d,r));} }
     let mut seg_notes:Vec<(String,usize)>=vec![];
     for (si,(o,d,role)) in merged.iter().enumerate(){
       let seg_tie=tie&&si==merged.len()-1&&role=="main";
       let (smidi,sspell,scents,sharm)=if role=="main"{ let mut sm=midi; if spell.is_none()&&pt.kind==PitchKind::Tab&&!_dead{sm=midi+harm_off;} (sm,spell.clone(),cents,harm_off) }
         else if pt.kind==PitchKind::Pitch{ let atok=aux_tok(&pt,if role=="upper"{1}else{-1},if orn_name=="trill"&&role=="upper"{orn_acc.clone()}else{None}); let rr=self.resolve(&atok,t+*o,vs,vid,stidx)?; (rr.midi,rr.spell.clone(),rr.cents,0) }
         else { let mut sm=midi+(if role=="upper"{1}else{-1}); if !(0..=127).contains(&sm){sm=midi;} (sm,None,0,0) };
       let mut nev=NoteEv::base(t+*o,*d,smidi,F::one(),atoms0[0].accent,atoms0[0].mult,seg_tie,vid,&self.staves[stidx].id.clone());
       nev.cents=scents; nev.src=Some(src.clone()); nev.tie_src=if seg_tie{Some(src.clone())}else{None}; nev.spell=sspell; nev.tab_string=tab_string; nev.tech=if si==0{tech.clone()}else{String::new()}; nev.harm_off=sharm; nev.orn=true; nev.orn_head=si==0; nev.vel_override=atoms0[0].vel; nev.gate=F::one();
       if si==0{ nev.bend_env=bend_env.clone(); }
       let nidx=self.arena.len(); self.arena.push(nev); self.defer(t+*o,"note",UnsettledKind::Note(nidx));
       out.notes.push(nidx); seg_notes.push((role.clone(),nidx));
     }
     let mains:Vec<usize>=seg_notes.iter().filter(|(r,_)|r=="main").map(|(_,i)|*i).collect();
     self.vstates[vs].last_notes=vec![*mains.last().unwrap_or(&seg_notes.last().unwrap().1)];
     return Ok(());
   }
   let mut atoms=self.make_atoms(&rs,it,vs,"a",mods_list.as_ref(),base_gate,accent,p_ghost,p_pm,p_ring,p_chunk,p_vel,p_pick,harm_off,&names)?;
   for (i,a) in atoms.iter_mut().enumerate(){ if i==0{a.bend_env=bend_env.clone();} if names.contains("gliss")&&rs.len()==1&&!rs[0].0.dead&&i==0{a.gliss=true;} }
   let mut inst:Vec<(Atom,F,F,i128,f64,bool,bool)>=vec![]; // atom, off,dur,accent_delta,mult_factor,tie,skip
   let mut last_group="a".to_string();
   let (mut trem_d,mut ras_n)=(None::<i128>,None::<i128>);
   for nm in &names{ if let Some((kind,param))=timing_param(nm){ if kind=="trem2"||kind=="trem"{trem_d=Some(param);} else if kind=="rasgueado"{ras_n=Some(param);} } }
   if names.contains("rasgueado")&&ras_n.is_none(){ ras_n=Some(3); }
   if let Some(d)=trem_d{ if !TREM_DENOMS.contains(&d){ return self.fail("E303",&format!("bad tremolo denominator :{}",d),src0); } }
   if let Some(n)=ras_n{ if !(1..=16).contains(&n){ return self.fail("E303",&format!("rasgueado repeats must be between 1 and 16, found :{}",n),src0); } }
   if trem_d.is_some()&&trem2_in.is_some(){
     let (prs,total)=trem2_in.clone().unwrap();
     let patoms=self.make_atoms(&prs,it,vs,"b",None,base_gate,accent,p_ghost,p_pm,p_ring,p_chunk,p_vel,p_pick,harm_off,&names)?;
     let segs=segments_fn(total,F::new(1,trem_d.unwrap()),2);
     last_group=if (segs.len() as i128-1)%2==0{"a".to_string()}else{"b".to_string()};
     for (si,(rel,dur)) in segs.iter().enumerate(){ let group=if si%2==0{&atoms}else{&patoms}; for a in group{ inst.push((a.clone(),t+*rel,*dur,0,1.0,if si==segs.len()-1{a.tie}else{false},si>0)); } }
   } else if let Some(d)=trem_d{
     let segs=segments_fn(share,F::new(1,d),1);
     for (si,(rel,dur)) in segs.iter().enumerate(){ for a in &atoms{ inst.push((a.clone(),t+*rel,*dur,0,1.0,if si==segs.len()-1{a.tie}else{false},si>0)); } }
   } else if let Some(rn)=ras_n{
     let sub=share/F::int(rn);
     let ordered=order_atoms(&atoms,false);
     let pos_of:HashMap<(String,i128),usize>=ordered.iter().enumerate().map(|(i,a)|(a.key.clone(),i)).collect();
     let mut step=F::zero();
     if atoms.len()>1{ let ms=ms_to_share(30,self.g_tempo); let cap=(sub/F::new(2,1))/F::int((atoms.len()-1) as i128); step=if ms<cap{ms}else{cap}; }
     for rep in 0..rn{ let factor=(1.0-0.08*(rep as f64)).max(0.75); for a in &atoms{ let hp=*pos_of.get(&a.key).unwrap() as i128; inst.push((a.clone(),t+F::int(rep)*sub+F::int(hp)*step,sub-F::int(hp)*step,-4*hp,factor,if rep==rn-1{a.tie}else{false},!(rep==0&&hp==0))); } }
   } else if names.contains("buzz"){
     let segs=segments_fn(share,F::new(1,32),2);
     for (si,(rel,dur)) in segs.iter().enumerate(){ for a in &atoms{ inst.push((a.clone(),t+*rel,*dur,0,1.0,if si==segs.len()-1{a.tie}else{false},si>0)); } }
   } else if names.contains("roll"){
     let weights=[4i128,4,2,2,1,1,1]; let wsum:i128=weights.iter().sum(); let mut rel=F::zero();
     let mut bounds=vec![]; for w in weights{ bounds.push((rel,share*F::int(w)/F::int(wsum))); rel+=share*F::int(w)/F::int(wsum); }
     for (si,(r0,dur)) in bounds.iter().enumerate(){ let factor=0.7+0.45*(si as f64/((bounds.len()-1) as f64)); for a in &atoms{ inst.push((a.clone(),t+*r0,*dur,0,factor,if si==bounds.len()-1{a.tie}else{false},si>0)); } }
   } else if names.contains("flam")||names.contains("drag"){
     let (hits,total_steal)=if names.contains("drag"){ let ts=min_frac(F::new(1,16),share/F::new(4,1)); (vec![(F::zero(),ts/F::new(2,1),0.6),(ts/F::new(2,1),ts/F::new(2,1),0.8)],ts) } else { let ts=min_frac(F::new(1,32),share/F::new(4,1)); (vec![(F::zero(),ts,0.7)],ts) };
     for (rel,dur,factor) in &hits{ for a in &atoms{ inst.push((a.clone(),t+*rel,*dur,0,*factor,false,true)); } }
     for a in &atoms{ inst.push((a.clone(),t+total_steal,share-total_steal,0,1.0,a.tie,false)); }
   } else if names.iter().any(|n|["arpeggio","arpeggio.up","arpeggio.down","strum","strum.down","strum.up"].contains(&n.as_str())){
     let low_first=!(names.contains("arpeggio.down")||names.contains("strum.up"));
     let is_strum=names.contains("strum")||names.contains("strum.down")||names.contains("strum.up");
     let ordered=order_atoms(&atoms,!low_first);
     let pos_of:HashMap<(String,i128),usize>=ordered.iter().enumerate().map(|(i,a)|(a.key.clone(),i)).collect();
     let mut step=F::zero();
     if atoms.len()>1{ let ms=ms_to_share(30,self.g_tempo); let cap=(share/F::new(2,1))/F::int((atoms.len()-1) as i128); step=if ms<cap{ms}else{cap}; }
     for a in &atoms{ let hp=*pos_of.get(&a.key).unwrap() as i128; inst.push((a.clone(),t+F::int(hp)*step,share-F::int(hp)*step,if is_strum{-4*hp}else{0},1.0,a.tie,hp>0)); }
   } else {
     for a in &atoms{ inst.push((a.clone(),t,share,0,1.0,a.tie,false)); }
   }
   let mut notes_idx=vec![]; let mut last_by:HashMap<(String,i128),usize>=HashMap::new();
   let mut bend_done=false; let mut gliss_done:HashSet<(String,i128)>=HashSet::new();
   for (atom,off,dur,adelta,mfac,mtie,skip) in inst{
     let benv=if !atom.bend_env.is_empty()&&!bend_done{ bend_done=true; atom.bend_env.clone() } else {vec![]};
     let gl=atom.gliss&&!gliss_done.contains(&atom.key); gliss_done.insert(atom.key.clone());
     let mut nev=NoteEv::base(off,dur,atom.midi,atom.gate,atom.accent+adelta,atom.mult*mfac,mtie,vid,&self.staves[stidx].id.clone());
     nev.cents=atom.cents; nev.src=Some(atom.src.clone()); nev.tie_src=if mtie{Some(atom.src.clone())}else{None}; nev.spell=atom.spell.clone(); nev.skip_slot=skip; nev.vel_override=atom.vel; nev.bend_env=benv; nev.tab_string=atom.tab_string; nev.tech=atom.tech.clone(); nev.harm_off=atom.harm_off; nev.gliss=gl;
     let nidx=self.arena.len(); self.arena.push(nev); self.defer(off,"note",UnsettledKind::Note(nidx));
     notes_idx.push(nidx); last_by.insert(atom.key.clone(),nidx);
   }
   out.notes.extend(notes_idx.iter().copied());
   if last_group=="a"{ self.vstates[vs].last_notes=atoms.iter().map(|a|last_by[&a.key]).collect(); }
   else { let mut v:Vec<usize>=last_by.iter().filter(|((tag,_),_)|tag==&last_group).map(|(_,i)|*i).collect(); v.sort(); if v.is_empty(){ let n=atoms.len(); self.vstates[vs].last_notes=notes_idx[notes_idx.len().saturating_sub(n)..].to_vec(); } else {self.vstates[vs].last_notes=v;} }
   Ok(())
 }
pub fn build(&mut self)->Res<Vec<u8>>{
   let mut v=self.build_stems(StemMode::All)?;
   Ok(v.remove(0).1)
 }
pub fn build_stems(&mut self, mode:StemMode)->Res<Vec<(StemInfo,Vec<u8>)>>{
   let order=self.play_order()?;
   // channel assignment for parts (python in build after dynamics; do here, same result)
   {
     let mut nxt=0i128;
     let staff_kinds:Vec<Vec<String>>=self.parts.iter().map(|p|p.staff_ids.iter().map(|sid|{self.staves.iter().find(|s|&s.id==sid).map(|s|s.kind.clone()).unwrap_or_default()}).collect()).collect();
     let mut warn_srcs:Vec<Src>=vec![];
     for (pi,p) in self.parts.iter_mut().enumerate(){
       if staff_kinds[pi].iter().any(|k|k=="perc"){ p.channel=9; }
       else { if nxt==9{nxt+=1;} if nxt>15{ warn_srcs.push(p.src.clone().unwrap_or(Src::at("rsn",1))); nxt=0; } p.channel=nxt; nxt+=1; }
     }
     for s in warn_srcs{ self.warn("W304","more than 15 pitched parts; channels are shared",s); }
   }
   let mut total_notes=0usize;
   for &g in &order{ for (_,o) in &self.records[g].outs{ total_notes+=o.notes.len(); } }
   if total_notes>MAX_NOTES{ let src=self.bars[0].src.clone().unwrap_or(Src::at(&self.path.clone(),1)); return self.fail("E203",&format!("the piece plays more than {} notes, repeats included",MAX_NOTES),src); }
   // expand into working notes (clones of arena)
   #[derive(Clone)] struct WN{ n:NoteEv }
   let mut notes:Vec<NoteEv>=vec![];
   let mut ccs:Vec<(F,usize,i128,i128)>=vec![]; // t, part_idx, cc, val
   let mut tempos:Vec<(F,f64)>=vec![]; let mut sigs:Vec<(F,(i128,i128))>=vec![];
   let mut dynmap:HashMap<usize,Vec<(F,i128,String,i128)>>=HashMap::new(); // part_idx -> (t,seq,kind,val)
   let mut cur_tempo:Option<f64>=None; let mut cur_sig:Option<(i128,i128)>=None; let mut seqno=0i128;
   let mut tempo_src:Vec<(F,i128,String,f64)>=vec![]; let mut curve_src:Vec<(F,i128,String,Option<f64>)>=vec![]; let mut tempo_seq=0i128;
   let mut ferm_spans:Vec<(F,F,F)>=vec![];
   let mut stime:HashMap<String,F>=self.staves.iter().map(|s|(s.id.clone(),F::zero())).collect();
   let conductor_id=self.staves[0].id.clone();
   for &g in &order{
     let rec=self.records[g].clone();
     let t0=*stime.get(&conductor_id).unwrap();
     if cur_tempo!=Some(rec.tempo){ tempos.push((t0,rec.tempo)); tempo_src.push((t0,tempo_seq,"set".to_string(),rec.tempo)); tempo_seq+=1; cur_tempo=Some(rec.tempo); }
     if let Some(sig)=rec.sig{ if cur_sig!=Some(sig){ sigs.push((t0,sig)); cur_sig=Some(sig); } }
     let mut feel_changes_set:Vec<(F,Feel)>=vec![];
     for (_,o) in &rec.outs{ for fc in &o.feel_changes{ if !feel_changes_set.contains(fc){ feel_changes_set.push(fc.clone()); } } }
     feel_changes_set.sort_by(|a,b|a.0.cmp(&b.0).then(fmt_opt_feel(&a.1).cmp(&fmt_opt_feel(&b.1))));
     // helper fm closure as function
     for st in self.staves.clone(){
       let base=*stime.get(&st.id).unwrap();
       if let Some(out)=rec.out(&st.id){
         let fm=|off:F|->F{ let mut feel=rec.feel; for (foff,fval) in &feel_changes_set{ if off>=*foff{ feel=*fval; } else {break;} } base+swing_map(off,feel) };
         for &nidx in &out.notes{ let mut nn=self.arena[nidx].clone(); nn.start=fm(nn.off); nn.end=fm(nn.off+nn.dur); nn.part_idx=Some(st.part_idx); nn.absorbed=false; notes.push(nn); }
         for (off,kind,val,_src) in &out.dyn_{ dynmap.entry(st.part_idx).or_default().push((fm(*off),seqno,kind.clone(),*val)); seqno+=1; }
         for (off,cc,val) in &out.cc{ ccs.push((fm(*off),st.part_idx,*cc,*val)); }
         for (off,q) in &out.tempo{ tempos.push((fm(*off),*q)); tempo_src.push((fm(*off),tempo_seq,"set".to_string(),*q)); tempo_seq+=1; cur_tempo=Some(*q); }
         for (off,kind,target) in &out.curves{ curve_src.push((fm(*off),tempo_seq,kind.clone(),*target)); tempo_seq+=1; }
         for (a,b,factor) in &out.fermatas{ ferm_spans.push((fm(*a),fm(*b),*factor)); }
       }
       let lenv=rec.lengths.iter().find(|(s,_)|s==&st.id).map(|(_,v)|v.unwrap_or(F::one())).unwrap_or(F::one());
       stime.insert(st.id.clone(),base+lenv);
     }
   }
   let end_time=stime.values().copied().max().unwrap_or(F::zero());
   if !curve_src.is_empty(){ tempos=expand_tempo_curves(&tempo_src,&curve_src,end_time); }
   if !ferm_spans.is_empty(){ tempos=apply_fermata_dips(&tempos,&ferm_spans); }
   // ties
   notes.sort_by(|a,b|a.start.cmp(&b.start).then(a.midi.cmp(&b.midi)));
   let mut index:HashMap<(String,i128,F),usize>=HashMap::new();
   for (i,n) in notes.iter().enumerate(){ index.entry((n.vid.clone(),n.midi,n.start)).or_insert(i); index.entry((voice_of_str(&n.vid),n.midi,n.start)).or_insert(i); }
   let mut merged_idx:Vec<usize>=vec![]; let mut absorbed:HashSet<usize>=HashSet::new();
   let mut loose:HashMap<(String,i128,i128,i128),Src>=HashMap::new(); let mut joined:HashSet<(String,i128,i128,i128)>=HashSet::new();
   for i in 0..notes.len(){
     if absorbed.contains(&i){ continue; }
     let (mut last_len,mut last_gate,mut end)=(notes[i].end-notes[i].start,notes[i].gate,notes[i].end);
     let mut cur=i;
     loop{
       if !notes[cur].tie{ break; }
       let m=index.get(&(notes[i].vid.clone(),notes[i].midi,end)).copied().or_else(||index.get(&(voice_of_str(&notes[i].vid),notes[i].midi,end)).copied());
       if let Some(ts)=&notes[cur].tie_src{
         let wkey=(ts.file.clone(),ts.line,ts.col,notes[cur].midi);
         if m.is_none(){ loose.entry(wkey.clone()).or_insert_with(||ts.clone()); } else { joined.insert(wkey); }
       }
       match m{ None=>break, Some(mi)=>{ if mi==cur||absorbed.contains(&mi){break;} absorbed.insert(mi); last_len=notes[mi].end-notes[mi].start; last_gate=notes[mi].gate; end=notes[mi].end; cur=mi; } }
     }
     notes[i].sound_end=end-last_len*(F::one()-last_gate);
     merged_idx.push(i);
   }
   let mut loose_keys:Vec<_>=loose.keys().cloned().collect(); loose_keys.sort();
   for wkey2 in loose_keys{ if !joined.contains(&wkey2){ let s=loose.get(&wkey2).unwrap().clone(); return self.fail("E105","tie has no following note of the same pitch in its voice",s); } }
   let mut merged:Vec<NoteEv>=merged_idx.iter().map(|&i|notes[i].clone()).collect();
   // tab h/p and gliss/slide
   {
     // by_start map (part_idx,start)->indices in merged
     let mut by_start:HashMap<(usize,F),Vec<usize>>=HashMap::new();
     for (i,m) in merged.iter().enumerate(){ by_start.entry((m.part_idx.unwrap_or(0),m.start)).or_default().push(i); }
     let next_at=|merged:&Vec<NoteEv>,by_start:&HashMap<(usize,F),Vec<usize>>,n:&NoteEv,pred:&dyn Fn(&NoteEv)->bool|->Option<usize>{
       let cs=by_start.get(&(n.part_idx.unwrap_or(0),n.end))?; let mut cand:Vec<usize>=cs.iter().copied().filter(|&i|pred(&merged[i])).collect(); cand.sort_by_key(|&i|merged[i].midi); cand.first().copied()
     };
     for i in 0..merged.len(){
       if merged[i].tech=="/"&&merged[i].tab_string!=0&&merged[i].bend_env.is_empty(){
         let ts=merged[i].tab_string; let tgt=next_at(&merged,&by_start,&merged[i].clone(),&|m:&NoteEv|m.tab_string==ts);
         if let Some(ti)=tgt{ let delta=((merged[ti].midi-merged[i].midi)*100).clamp(-BEND_RANGE,BEND_RANGE); merged[i].bend_env=(0..=8).map(|k|(F::new(k,8),round_half_even_f64(delta as f64*(k as f64)/8.0) as i128)).collect(); }
       }
       if merged[i].gliss&&merged[i].bend_env.is_empty(){
         let vv=voice_of_str(&merged[i].vid.clone()); let tgt=next_at(&merged,&by_start,&merged[i].clone(),&|m:&NoteEv|voice_of_str(&m.vid)==vv);
         if let Some(ti)=tgt{ let delta=((merged[ti].midi-merged[i].midi)*100).clamp(-BEND_RANGE,BEND_RANGE); merged[i].bend_env=(0..=8).map(|k|(F::new(k,8),round_half_even_f64(delta as f64*(k as f64)/8.0) as i128)).collect(); }
       }
     }
     let mut removed:HashSet<usize>=HashSet::new();
     for i in 0..merged.len(){
       if removed.contains(&i){continue;}
       let mut tech=merged[i].tech.clone(); let mut pending:Vec<(F,i128)>=vec![];
       while (tech=="h"||tech=="p")&&merged[i].tab_string!=0{
         let ts=merged[i].tab_string;
         let tgt={ let cs=by_start.get(&(merged[i].part_idx.unwrap_or(0),merged[i].end)); cs.and_then(|cs|{ let mut cand:Vec<usize>=cs.iter().copied().filter(|&j|merged[j].tab_string==ts&&!removed.contains(&j)).collect(); cand.sort_by_key(|&j|merged[j].midi); cand.first().copied() }) };
         let ti=match tgt{Some(x)=>x,None=>break};
         removed.insert(ti);
         let delta=((merged[ti].midi-merged[i].midi)*100).clamp(-BEND_RANGE,BEND_RANGE);
         pending.push((merged[ti].start,delta));
         for (frac,cents) in merged[ti].bend_env.clone(){ pending.push((merged[ti].start+frac*(merged[ti].end-merged[ti].start),(delta+cents).clamp(-BEND_RANGE,BEND_RANGE))); }
         let new_end=merged[ti].end; let new_sound=merged[ti].sound_end; let add_dur=merged[ti].dur+(merged[i].end-merged[i].start);
         merged[i].end=new_end; merged[i].sound_end=new_sound; merged[i].dur=add_dur;
         tech=merged[ti].tech.clone();
       }
       if !pending.is_empty(){
         let span=merged[i].sound_end-merged[i].start;
         if span>F::zero(){ let start_i=merged[i].start; for (tt,c) in pending{ merged[i].bend_env.push(((tt-start_i)/span,c)); } merged[i].bend_env.sort_by(|a,b|a.0.cmp(&b.0)); }
       }
     }
     if !removed.is_empty(){ merged=merged.into_iter().enumerate().filter(|(i,_)|!removed.contains(i)).map(|(_,n)|n).collect(); }
   }
   // dynamics velocities
   let mut vel_fns:HashMap<usize,VelFn>=HashMap::new();
   for p in &self.parts{ let marks=dynmap.get(&p_idx_of(&self.parts,p)).cloned().unwrap_or_default(); vel_fns.insert(p_idx_of(&self.parts,p),velocity_fn(&marks,end_time)); }
   for n in &mut merged{
     let pi=n.part_idx.unwrap_or(0);
     let base_vel=if let Some(v)=n.vel_override{v as f64}else{vel_fns.get(&pi).map(|f|f.eval(n.start)).unwrap_or(DEFAULT_VELOCITY)};
     let v=base_vel*n.mult+n.accent as f64;
     n.vel=(round_half_even_f64(v) as i128).clamp(1,127);
   }
   for p in self.parts.clone(){
     let pi=p_idx_of(&self.parts,&p);
     let marks=dynmap.get(&pi).cloned().unwrap_or_default(); if marks.is_empty(){continue;}
     let fnv=vel_fns.get(&pi).unwrap();
     let mut times:BTreeSet<F>=marks.iter().map(|m|m.0).collect();
     for (a,b,_,_) in &fnv.ramps{ let mut tt=*a+F::new(1,4); while tt<*b{ times.insert(tt); tt+=F::new(1,4); } }
     for tt in times{ let val=(round_half_even_f64(fnv.eval(tt)) as i128).clamp(1,127); ccs.push((tt,pi,11,val)); }
   }
   let tick=|t:F|->i128{ (t*F::int(4*PPQ)).round_half_even() };
   let mut ev0:Vec<(i128,i128,Vec<u8>)>=vec![(0,0,meta(0x03,self.title.clone().unwrap_or_else(||"RSN".to_string()).as_bytes()))];
   for (t,q) in &tempos{ let us=((60000000.0/q).round() as i128).min(0xFFFFFF); ev0.push((tick(*t),1,meta(0x51,&[(us>>16)as u8,(us>>8)as u8,us as u8]))); }
   for (t,(num,den)) in &sigs{ if den&(den-1)==0&&*num<=255&&*den<=128{ let dd=((*den as f64).log2()) as u8; ev0.push((tick(*t),1,meta(0x58,&[*num as u8,dd,24,8]))); } }
   // Stem units: All/ByPart = one track per part; ByStaff = one track per (part, staff).
   let mut units:Vec<(usize,Option<String>)>=vec![];
   for p in &self.parts{
     let pi=p_idx_of(&self.parts,p);
     if mode==StemMode::ByStaff{
       if p.staff_ids.is_empty(){ units.push((pi,None)); }
       for sid in &p.staff_ids{ units.push((pi,Some(sid.clone()))); }
     } else { units.push((pi,None)); }
   }
   let mut unit_tracks:Vec<Vec<(i128,i128,Vec<u8>)>>=vec![];
   let mut infos:Vec<StemInfo>=vec![];
   for (pi,staff_id) in &units{
     let pi=*pi;
     let p=&self.parts[pi]; let ch=p.channel;
     let track_name=match staff_id{ None=>p.name.clone(), Some(sid)=>format!("{}/{}",p.name,sid) };
     let mut ev:Vec<(i128,i128,Vec<u8>)>=vec![(0,-2,meta(0x03,track_name.as_bytes()))];
     if ch!=9{ ev.push((0,-1,vec![0xC0|(ch as u8),p.program as u8])); }
     let in_unit=|n:&NoteEv| n.part_idx==Some(pi) && staff_id.as_ref().map_or(true,|sid| &n.staff==sid);
     let mut pn:Vec<&NoteEv>=merged.iter().filter(|n|in_unit(n)).collect(); pn.sort_by(|a,b|a.start.cmp(&b.start).then(a.midi.cmp(&b.midi)));
     let stem_notes=pn.len();
     if ch!=9&&pn.iter().any(|n|n.cents!=0||!n.bend_env.is_empty()){ ev.push((0,-1,vec![0xB0|(ch as u8),101,0])); ev.push((0,-1,vec![0xB0|(ch as u8),100,1])); ev.push((0,-1,vec![0xB0|(ch as u8),6,2])); }
     let mut last_by_pitch:HashMap<i128,usize>=HashMap::new();
     let mut spans_mut:Vec<(i128,i128,i128)>=vec![];
     let mut pn_idx:Vec<usize>=merged.iter().enumerate().filter(|(_,n)|in_unit(n)).map(|(i,_)|i).collect();
     pn_idx.sort_by(|&a,&b|merged[a].start.cmp(&merged[b].start).then(merged[a].midi.cmp(&merged[b].midi)));
     for &mi in &pn_idx{
       let n=&merged[mi]; let on=tick(n.start); let mut off=tick(n.sound_end); if off<on+1{off=on+1;}
       if let Some(&prev_span)=last_by_pitch.get(&n.midi){ if spans_mut[prev_span].1>on{ spans_mut[prev_span].1=on; } }
       spans_mut.push((on,off,mi as i128)); last_by_pitch.insert(n.midi,spans_mut.len()-1);
     }
     for (on,off,mi) in &spans_mut{
       let n=&merged[*mi as usize]; if off<=on{continue;}
       if n.cents!=0||!n.bend_env.is_empty(){
         let bb=|cents:i128|->Vec<u8>{ let cc=cents.clamp(-BEND_RANGE,BEND_RANGE); let bend=(8192+round_half_even_f64(cc as f64/BEND_RANGE as f64*8192.0) as i128).clamp(0,16383); vec![0xE0|(ch as u8),(bend&0x7F) as u8,(bend>>7) as u8] };
         if n.cents!=0{ ev.push((*on,1,bb(n.cents))); }
         for (frac,cents) in &n.bend_env{ ev.push((*on+round_half_even_f64(frac.to_f64()*((off-on) as f64)) as i128,1,bb(*cents))); }
         ev.push((*off,1,vec![0xE0|(ch as u8),0x00,0x40]));
       }
       ev.push((*on,2,vec![0x90|(ch as u8),n.midi as u8,n.vel as u8]));
       ev.push((*off,0,vec![0x80|(ch as u8),n.midi as u8,0]));
     }
     for (t,pi2,cc,val) in &ccs{ if *pi2==pi{ ev.push((tick(*t),1,vec![0xB0|(ch as u8),*cc as u8,*val as u8])); } }
     unit_tracks.push(ev);
     infos.push(StemInfo{part_id:p.id.clone(),staff_id:staff_id.clone(),name:track_name,notes:stem_notes});
   }
   self.stats_notes=merged.len(); self.stats_tracks=unit_tracks.len()+1; self.stats_bars_played=order.len(); self.stats_bars_written=self.bars.len();
   let mut secs=0.0f64; let mut last_t=F::zero(); let mut q=120.0f64;
   let mut sorted_tempos=tempos.clone(); sorted_tempos.sort_by(|a,b|a.0.cmp(&b.0));
   for (t,qq) in sorted_tempos{ secs+=(t-last_t).to_f64()*4.0*60.0/q; last_t=t; q=qq; }
   secs+=(end_time-last_t).to_f64()*4.0*60.0/q; self.stats_seconds=secs; self.stats_end_tick=tick(end_time);
   if mode==StemMode::All{
     let mut tracks=vec![ev0]; tracks.extend(unit_tracks);
     let info=StemInfo{part_id:String::new(),staff_id:None,name:String::new(),notes:self.stats_notes};
     return Ok(vec![(info,write_smf(&tracks))]);
   }
   let mut out:Vec<(StemInfo,Vec<u8>)>=vec![];
   for (info,ev) in infos.into_iter().zip(unit_tracks.into_iter()){ out.push((info,write_smf(&[ev0.clone(),ev]))); }
   Ok(out)
 }
}
pub fn p_idx_of(parts:&[Part],p:&Part)->usize{ parts.iter().position(|x|x.id==p.id).unwrap_or(0) }
pub fn fmt_opt_feel(f:&Feel)->String{ match f{None=>"None".to_string(),Some((a,b))=>format!("({}, {})",a,b)} }
#[derive(Clone,Debug)]
pub struct VelFn{ pub levels_t:Vec<F>, pub levels_v:Vec<f64>, pub ramps:Vec<(F,F,f64,f64)> }
impl VelFn{ pub fn eval(&self,t:F)->f64{ for (a,b,v0,v1) in &self.ramps{ if *a<=t&&t<*b&&b>a{ return v0+(v1-v0)*((t-*a)/(*b-*a)).to_f64(); } } let mut idx=0; for (i,lt) in self.levels_t.iter().enumerate(){ if *lt<=t{idx=i;} } self.levels_v[idx.min(self.levels_v.len()-1)] } }
pub fn velocity_fn(marks:&[(F,i128,String,i128)],end_time:F)->VelFn{
 let mut levels_t=vec![F::new(-1,1)]; let mut levels_v=vec![DEFAULT_VELOCITY];
 let mut ramps=vec![]; let mut cur=DEFAULT_VELOCITY; let mut open:Option<(F,f64,String)>=None;
 let mut sorted=marks.to_vec(); sorted.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
 for (t,_,kind,val) in &sorted{
   if kind=="level"{ if let Some(o)=&open{ ramps.push((o.0,*t,o.1,*val as f64)); open=None; } cur=*val as f64; levels_t.push(*t); levels_v.push(cur); }
   else if kind=="cresc"||kind=="dim"{
     if let Some(o)=&open{ let step=if o.2=="cresc"{HAIRPIN_STEP}else{-HAIRPIN_STEP}; let target=(o.1+step as f64).clamp(1.0,127.0); ramps.push((o.0,*t,o.1,target)); cur=target; levels_t.push(*t); levels_v.push(target); open=None; }
     open=Some((*t,cur,kind.clone()));
   } else if kind=="end"{
     if let Some(o)=&open{ let step=if o.2=="cresc"{HAIRPIN_STEP}else{-HAIRPIN_STEP}; let target=(o.1+step as f64).clamp(1.0,127.0); ramps.push((o.0,*t,o.1,target)); cur=target; levels_t.push(*t); levels_v.push(target); open=None; }
   }
 }
 if let Some(o)=&open{ let step=if o.2=="cresc"{HAIRPIN_STEP}else{-HAIRPIN_STEP}; let target=(o.1+step as f64).clamp(1.0,127.0); ramps.push((o.0,end_time,o.1,target)); }
 VelFn{levels_t,levels_v,ramps}
}
pub fn expand_tempo_curves(sets:&[(F,i128,String,f64)],curves:&[(F,i128,String,Option<f64>)],end_time:F)->Vec<(F,f64)>{
 let mut seen:Vec<(F,String,Option<f64>)>=vec![]; let mut uniq=vec![];
 for c in curves{ let k=(c.0,c.2.clone(),c.3); if !seen.contains(&k){ seen.push(k); uniq.push(c.clone()); } }
 #[derive(Clone)] struct Ev{ t:F, seq:i128, kind:String, val:Option<f64> }
 let mut events:Vec<Ev>=vec![];
 for s in sets{ events.push(Ev{t:s.0,seq:s.1,kind:"set".to_string(),val:Some(s.3)}); }
 for c in &uniq{ events.push(Ev{t:c.0,seq:c.1,kind:c.2.clone(),val:c.3}); }
 events.sort_by(|a,b|a.t.cmp(&b.t).then(a.seq.cmp(&b.seq)));
 let mut out_t:Vec<(F,f64)>=vec![]; let mut cur:Option<f64>=None; let mut active:Option<(F,f64,String,Option<f64>,f64)>=None; let mut last_saved:Option<f64>=None;
 let default_target=|kind:&str,start_q:f64|->f64{ start_q*(if kind=="accel"{1.25}else{0.75}) };
 for ev in events{
   if let Some(act)=&active{
     let eff=if let Some(tg)=act.3{tg} else if ev.kind=="set"{ev.val.unwrap()} else if ev.kind=="atempo"{act.4} else {default_target(&act.2,act.1)};
     if ev.t>act.0{ let mut tt=act.0+F::new(1,4); while tt<ev.t{ let q=act.1+(eff-act.1)*((tt-act.0)/(ev.t-act.0)).to_f64(); out_t.push((tt,q.clamp(1.0,2000.0))); tt+=F::new(1,4); } }
     cur=Some(eff); active=None;
   }
   if ev.kind=="set"{ out_t.push((ev.t,ev.val.unwrap())); cur=ev.val; }
   else if ev.kind=="atempo"{ let q=last_saved.or(cur); if let Some(q)=q{ out_t.push((ev.t,q)); cur=Some(q); } }
   else { if cur.is_none(){cur=Some(120.0);} let c=cur.unwrap(); active=Some((ev.t,c,ev.kind.clone(),ev.val,c)); last_saved=Some(c); }
 }
 if let Some(act)=&active{ let eff=if let Some(tg)=act.3{tg}else{default_target(&act.2,act.1)}; if end_time>act.0{ let mut tt=act.0+F::new(1,4); while tt<end_time{ let q=act.1+(eff-act.1)*((tt-act.0)/(end_time-act.0)).to_f64(); out_t.push((tt,q.clamp(1.0,2000.0))); tt+=F::new(1,4); } } }
 out_t
}
pub fn apply_fermata_dips(tempos:&[(F,f64)],spans:&[(F,F,F)])->Vec<(F,f64)>{
 let mut merged:Vec<(F,F,F)>=vec![];
 let mut sorted=spans.to_vec(); sorted.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
 for (a,b,f) in sorted{ if b<=a{continue;} if !merged.is_empty()&&a<merged.last().unwrap().1{ let last=merged.last_mut().unwrap(); if b>last.1{last.1=b;} if f>last.2{last.2=f;} } else {merged.push((a,b,f));} }
 let mut pairs:Vec<(usize,(F,f64))>=tempos.iter().cloned().enumerate().collect(); pairs.sort_by(|a,b|a.1.0.cmp(&b.1.0).then(a.0.cmp(&b.0)));
 let times:Vec<F>=pairs.iter().map(|p|p.1.0).collect(); let ordered:Vec<f64>=pairs.iter().map(|p|p.1.1).collect();
 let tempo_at=|tt:F|->f64{ let mut vals:Vec<f64>=vec![]; for (i,t) in times.iter().enumerate(){ if *t<=tt{vals.push(ordered[i]);} } vals.last().copied().unwrap_or_else(||ordered.first().copied().unwrap_or(120.0)) };
 let starts:HashSet<F>=merged.iter().map(|m|m.0).collect();
 let kept:Vec<(F,f64)>=tempos.iter().filter(|(t,_)|!starts.contains(t)).cloned().collect();
 let mut extra=vec![];
 for (a,b,f) in &merged{ let restore_q=tempo_at(*b); extra.push((*a,tempo_at(*a)/f.to_f64())); if !kept.iter().any(|(t,q)|t==b&&*q==restore_q){ extra.push((*b,restore_q)); } }
 kept.into_iter().chain(extra).collect()
}
pub fn vlq(mut n:i128)->Vec<u8>{ let mut out=vec![(n&0x7F) as u8]; n>>=7; while n!=0{ out.push(((n&0x7F) as u8)|0x80); n>>=7; } out.reverse(); out }
pub fn meta(kind:u8,data:&[u8])->Vec<u8>{ let mut v=vec![0xFF,kind]; v.extend(vlq(data.len() as i128)); v.extend(data.iter().copied()); v }
pub fn write_smf(tracks:&[Vec<(i128,i128,Vec<u8>)>])->Vec<u8>{
 let mut data:Vec<u8>=vec![]; data.extend(b"MThd"); data.extend((6i32).to_be_bytes()); data.extend((1i16).to_be_bytes()); data.extend((tracks.len() as u16).to_be_bytes()); data.extend((PPQ as u16).to_be_bytes());
 for events in tracks{
   let mut evs=events.clone(); evs.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
   let mut body:Vec<u8>=vec![]; let mut last=0i128;
   for (t,_,b) in &evs{ body.extend(vlq(t-last)); body.extend(b.iter().copied()); last=*t; }
   body.extend(vlq(0)); body.extend([0xFF,0x2F,0x00]);
   data.extend(b"MTrk"); data.extend((body.len() as u32).to_be_bytes()); data.extend(body);
 }
 data
}
pub const REMOVED_MSG:&str="every note carries its own octave number (c4, f#3), so there is no default octave";
pub fn contains_long_number(s:&str)->bool{ let mut run=0; for c in s.chars(){ if c.is_ascii_digit(){run+=1; if run>=1000{return true;}} else {run=0;} } false }
pub fn closest_match(v:&str,known:&[&str])->Option<String>{
 // simple Levenshtein <=? difflib cutoff 0.6; approximate prefix/lev
 let mut best:Option<(i128,String)>=None;
 for k in known{ let d=lev(v,k); let m=v.len().max(k.len()) as i128; if m==0{continue;} if (m-d)*10>=6*m{ if best.as_ref().map(|(bd,_)|d<*bd).unwrap_or(true){ best=Some((d,k.to_string())); } } }
 best.map(|(_,k)|k)
}
fn lev(a:&str,b:&str)->i128{ let a:Vec<char>=a.chars().collect(); let b:Vec<char>=b.chars().collect(); let mut prev:Vec<i128>=(0..=b.len() as i128).collect(); for i in 1..=a.len(){ let mut cur=vec![i as i128]; for j in 1..=b.len(){ cur.push((prev[j]+1).min(cur[j-1]+1).min(prev[j-1]+if a[i-1]==b[j-1]{0}else{1})); } prev=cur; } prev[b.len()] }
pub fn is_reserved_id(w:&str)->bool{ if w=="ch"||w=="fb"{return true;} if w.starts_with("ly")&&w[2..].chars().all(|c|c.is_ascii_digit()){return true;} if w.starts_with('v')&&w.len()>1&&w[1..].chars().all(|c|c.is_ascii_digit()){return true;} false }
pub fn valid_id_part(s:&str)->bool{ let mut cs=s.chars(); match cs.next(){Some(c) if c.is_ascii_alphabetic()=>{},_=>return false} s.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-') }
pub fn valid_id_staff(s:&str)->bool{ for part in s.split('.'){ if part.is_empty(){return false;} let mut cs=part.chars(); if !cs.next().unwrap().is_ascii_alphabetic(){return false;} if !part.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return false;} } true }
pub fn interval_value(key:&str)->Option<i128>{ match key{"m2"=>Some(1),"M2"=>Some(2),"m3"=>Some(3),"M3"=>Some(4),"P4"=>Some(5),"A4"=>Some(6),"d5"=>Some(6),"P5"=>Some(7),"m6"=>Some(8),"M6"=>Some(9),"m7"=>Some(10),"M7"=>Some(11),"P8"=>Some(12),_=>{
   // plain digits handled by caller? key is q+num; if q empty, num parse
   if !key.is_empty()&&key.chars().all(|c|c.is_ascii_digit()){ key.parse().ok() } else {None}
 } } }
pub fn find_nav(text:&str)->Vec<(String,String)>{
 let mut out=vec![]; let chars:Vec<char>=text.chars().collect(); let mut i=0;
 while i<chars.len(){
   if chars[i]=='\\'{
     let mut j=i+1; let start=j;
     while j<chars.len()&&chars[j].is_ascii_alphabetic(){j+=1;}
     let name:String=chars[start..j].iter().collect();
     if ["segno","tocoda","coda","fine","dc","ds"].contains(&name.as_str()){
       let mut k=j; while k<chars.len()&&(chars[k]=='.'){ k+=1; while k<chars.len()&&chars[k].is_ascii_lowercase(){k+=1;} }
       let suffix:String=chars[j..k].iter().collect();
       // ensure not followed by word/. handled roughly
       out.push((name,suffix)); i=k; continue;
     }
     i=j; continue;
   }
   i+=1;
 }
 out
}