use crate::frac::Fraction as F;
use crate::model::*;
use std::collections::HashMap;

pub struct BarParser{ pub t:Vec<char>, pub i:usize, pub staff_kind:String, pub kit:HashMap<String,i128>, pub src:Src, pub depth:usize, pub repeated:usize }
impl BarParser{
 pub fn new(text:&str,staff_kind:&str,kit:HashMap<String,i128>,src:Src)->Self{ BarParser{t:text.chars().collect(),i:0,staff_kind:staff_kind.to_string(),kit,src,depth:0,repeated:0} }
 pub fn err(&self,code:&str,msg:&str)->RSNError{ self.err_at(code,msg,self.i) }
 pub fn err_at(&self,code:&str,msg:&str,idx:usize)->RSNError{ RSNError::new(code,msg,&self.src.file,self.src.line,self.src.col+idx as i128) }
 pub fn peek(&self,k:usize)->char{ self.t.get(self.i+k).copied().unwrap_or('\0') }
 pub fn peek_opt(&self,k:usize)->Option<char>{ self.t.get(self.i+k).copied() }
 pub fn ws(&mut self){ while self.i<self.t.len()&&self.t[self.i].is_whitespace(){self.i+=1;} }
 pub fn parse(&mut self)->Res<Vec<Element>>{ let els=self.seq("")?; if self.i<self.t.len(){ return Err(self.err("E301",&format!("unexpected {:?}",self.peek(0)))); } Ok(els) }
 pub fn seq(&mut self,terms:&str)->Res<Vec<Element>>{
   let mut out=vec![]; self.depth+=1; if self.depth>MAX_NESTING{ return Err(self.err("E303",&format!("groups are nested more than {} levels deep",MAX_NESTING))); }
   loop{ self.ws(); let c=self.peek_opt(0).unwrap_or('\0');
     if self.i>=self.t.len()||(!terms.is_empty()&&terms.contains(c)){ self.depth-=1; return Ok(out); }
     let mut els=self.element()?; out.append(&mut els);
   }
 }
 pub fn string_tok(&mut self)->Res<String>{
   if self.peek(0)!='"'{ return Err(self.err("E303","expected a quoted string")); }
   let start=self.i; let mut j=self.i+1;
   while j<self.t.len()&&self.t[j]!='"'{ j+=if self.t[j]=='\\'{2}else{1}; }
   if j>=self.t.len(){ return Err(self.err("E304","unterminated string")); }
   let s:String=self.t[start..=j].iter().collect(); self.i=j+1; Ok(s)
 }
 pub fn element(&mut self)->Res<Vec<Element>>{
   let mut slur=0i128; let mut phrasing:Vec<Element>=vec![];
   loop{
     if self.peek(0)=='(' { self.i+=1; slur+=1; }
     else if self.peek(0)=='\\'&&self.peek(1)=='(' { phrasing.push(Element::Cmd(Cmd{name:"(".to_string(),args:vec![],col:self.i as i128})); self.i+=2; }
     else {break;}
   }
   let c=self.peek_opt(0);
   if !phrasing.is_empty()&&slur==0&&(c.is_none()||c.unwrap().is_whitespace()){ return Ok(phrasing); }
   if slur==0&&c==Some('\\'){ let mut ev=self.command_event()?; let mut r=phrasing; r.append(&mut ev); return Ok(r); }
   if slur==0&&(c==Some('^')||c==Some('_'))&&self.peek(1)=='"'{ self.i+=1; let _=self.string_tok()?; return Ok(phrasing); }
   if c==Some('{'){ self.i+=1; let inner=self.seq("}")?; if self.peek(0)!='}'{ return Err(self.err("E303","unclosed {")); } self.i+=1; let mut r=phrasing; r.extend(inner); return Ok(r); }
   let mut item=self.core()?; item.slur_open+=slur; self.suffix(&mut item)?; let mut expanded=self.expand(item)?; let mut r=phrasing; r.append(&mut expanded); Ok(r)
 }
 pub fn core(&mut self)->Res<Item>{
   let c=self.peek(0); let col=self.i as i128;
   if c=='_'{ self.i+=1; return Ok(Item::new("hold",col)); }
   if c=='['{ return self.bracket(); }
   if c=='R'{ self.i+=1; if self.peek(0)=='*'{ return Err(self.err_at("E303","R*n must stand alone in its bar",col as usize)); } return Ok(Item::new("mrest",col)); }
   if c.is_ascii_digit(){
     // (\d+):(\d+)\[
     let mut j=self.i; while j<self.t.len()&&self.t[j].is_ascii_digit(){j+=1;}
     if j<self.t.len()&&self.t[j]==':'{ let mut k=j+1; while k<self.t.len()&&self.t[k].is_ascii_digit(){k+=1;} if k<self.t.len()&&self.t[k]=='['&&k>j+1{ self.i=k; return self.bracket(); } }
     if self.staff_kind=="tab"{ return self.tab_note(); }
     return Err(self.err_at("E303","unexpected number (string.fret notes need a tab staff)",col as usize));
   }
   if c=='\\'&&self.t[self.i..].iter().collect::<String>().starts_with("\\cue["){
     self.i+=5; let els=self.seq("]")?; if self.peek(0)!=']'{ return Err(self.err("E303","expected ']'")); } self.i+=1;
     let mut it=Item::new("cue",col); it.children=els.clone(); it.size=Self::count(&els); return Ok(it);
   }
   if c.is_ascii_alphabetic()&&c.is_lowercase(){
     if self.staff_kind=="perc"{
       let start=self.i; while self.i<self.t.len()&&self.t[self.i].is_ascii_lowercase(){self.i+=1;}
       let w:String=self.t[start..self.i].iter().collect();
       if w=="r"||w=="s"{ return Ok(Item::new("rest",col)); }
       if !self.kit.contains_key(&w){ return Err(self.err_at("E301",&format!("unknown drum name {:?}",w),col as usize)); }
       let mut it=Item::new("note",col); it.pitch=Some(PitchTok::drum(&w,col)); return Ok(it);
     }
     if (c=='r'||c=='s')&&!self.peek(1).is_ascii_alphabetic(){ self.i+=1; return Ok(Item::new("rest",col)); }
     if NOTE_LETTERS.contains(c){ return self.pitch_note(); }
   }
   if c=='~'{ return Err(self.err("E301","'~' is a tie and must follow a note; use 'r' for a rest")); }
   Err(self.err_at("E301",&format!("unknown token starting with {:?}",c),self.i))
 }
 pub fn expect(&mut self,ch:char)->Res<()>{ if self.peek(0)!=ch{ return Err(self.err("E303",&format!("expected {:?}",ch))); } self.i+=1; Ok(()) }
 pub fn pitch_note(&mut self)->Res<Item>{
   let col=self.i as i128; let letter=NOTE_LETTERS.find(self.peek(0)).unwrap(); self.i+=1;
   let mut acc=None;
   for a in ["##","bb","#","b","n"]{ if self.t[self.i..].iter().collect::<String>().starts_with(a){ acc=Some(a.to_string()); self.i+=a.len(); break; } }
   let caution=self.peek(0)=='?'; if caution{self.i+=1;}
   let start=self.i; while self.i<self.t.len()&&self.t[self.i].is_ascii_digit(){self.i+=1;}
   if start==self.i{
     let name=format!("{}{}",NOTE_LETTERS.chars().nth(letter).unwrap(),acc.clone().unwrap_or_default());
     if (self.peek(0)=='+'||self.peek(0)=='-')&&self.peek_opt(0).is_some(){ return Err(self.err_at("E308",&format!("octave marks + and - are not part of RSN; write the octave number, for example {}5",name),col as usize)); }
     return Err(self.err_at("E308",&format!("note {:?} needs an octave number, for example {}4",name,name),col as usize));
   }
   let octave:i128=self.t[start..self.i].iter().collect::<String>().parse().map_err(|_|self.err_at("E308","bad octave",col as usize))?;
   let mut cents=0i128;
   if self.peek(0)=='<'{
     let mut j=self.i+1; let mut neg=false; if j<self.t.len()&&(self.t[j]=='+'||self.t[j]=='-'){neg=self.t[j]=='-';j+=1;}
     let ds=j; while j<self.t.len()&&self.t[j].is_ascii_digit(){j+=1;}
     if j>ds&&j<self.t.len()&&self.t[j]=='>'{ let v:i128=self.t[ds..j].iter().collect::<String>().parse::<i128>().unwrap_or(0); cents=if neg{-v}else{v}; self.i=j+1; }
   }
   let mut it=Item::new("note",col); it.pitch=Some(PitchTok::pitch(letter,acc,octave,cents,caution,col)); Ok(it)
 }
 pub fn tab_note(&mut self)->Res<Item>{
   let col=self.i as i128;
   let mut j=self.i; while j<self.t.len()&&self.t[j].is_ascii_digit(){j+=1;}
   if j==self.i||j>=self.t.len()||self.t[j]!='.'{ return Err(self.err("E303","expected string.fret, for example 6.3")); }
   let string:i128=self.t[self.i..j].iter().collect::<String>().parse().map_err(|_|self.err("E303","expected string.fret, for example 6.3"))?;
   j+=1; let fs=j;
   // reparse: digits or x, optional h/p/
   let mut k=fs; if k<self.t.len()&&self.t[k]=='x'{k+=1;} else { while k<self.t.len()&&self.t[k].is_ascii_digit(){k+=1;} }
   if k==fs{ return Err(self.err("E303","expected string.fret, for example 6.3")); }
   let fret_str:String=self.t[fs..k].iter().collect();
   let mut tech_str="".to_string();
   if k<self.t.len()&&"hp/".contains(self.t[k]){ tech_str=self.t[k].to_string(); k+=1; }
   self.i=k;
   let fret=if fret_str=="x"{None}else{Some(fret_str.parse().map_err(|_|self.err("E303","expected string.fret, for example 6.3"))?)};
   let mut it=Item::new("note",col); it.pitch=Some(PitchTok::tab(string,fret,&tech_str,col)); Ok(it)
 }
 pub fn count(els:&[Element])->i128{ els.iter().map(|e|if let Element::Item(it)=e{it.size}else{0}).sum() }
 pub fn bracket(&mut self)->Res<Item>{
   let col=self.i as i128; self.i+=1; let mut layers:Vec<Vec<Element>>=vec![];
   loop{ layers.push(self.seq(",]")?); let c=self.peek(0);
     if c==','{self.i+=1;continue;}
     if c==']'{self.i+=1;break;}
     return Err(self.err_at("E303","unclosed [",col as usize));
   }
   if layers.len()==1{ let sz=Self::count(&layers[0]); let mut it=Item::new("group",col); it.children=layers.into_iter().next().unwrap(); it.size=sz; return Ok(it); }
   let is_chord=layers.iter().all(|l|{ let v:Vec<&Item>=l.iter().filter_map(|e|if let Element::Item(it)=e{ if it.kind!="hold"{Some(it)}else{None} }else{None}).collect(); v.len()==1&&v[0].kind=="note" });
   if is_chord{
     let mut members=vec![]; let mut pre=vec![]; let mut so=0; let mut sc=0;
     for layer in &layers{ for e in layer{ match e{ Element::Item(it) if it.kind=="note"=>{ members.push((it.pitch.clone().unwrap(),it.tie,it.attach.clone(),it.arts.clone())); so+=it.slur_open; sc+=it.slur_close; } Element::Cmd(c)=>pre.push(c.clone()), _=>{} } } }
     let mut it=Item::new("chord",col); it.members=members; it.attach=pre; it.slur_open=so; it.slur_close=sc; return Ok(it);
   }
   let mut it=Item::new("voices",col); it.size=layers.iter().map(|l|Self::count(l)).sum(); it.layers=layers; Ok(it)
 }
 pub fn suffix(&mut self,item:&mut Item)->Res<()>{
   if self.peek(0)==':'&&self.peek(1).is_ascii_digit(){
     let mut j=self.i+1; while j<self.t.len()&&self.t[j].is_ascii_digit(){j+=1;} let n:i128=self.t[self.i+1..j].iter().collect::<String>().parse().unwrap_or(0);
     if ![1,2,4,8,16,32,64].contains(&n){ return Err(self.err("E303",&format!("bad duration :{}",n))); }
     let mut dots=0; while j<self.t.len()&&self.t[j]=='.'{dots+=1;j+=1;}
     item.dur=Some(F::new(1,n)*(F::new(2,1)-F::new(1,2i128.pow(dots as u32)))); self.i=j;
   }
   if self.peek(0)=='@'{
     if item.dur.is_some(){ return Err(self.err("E103","an item cannot have both a duration and a weight")); }
     let mut j=self.i+1; while j<self.t.len()&&(self.t[j].is_ascii_digit()||self.t[j]=='.'||self.t[j]=='/'){j+=1;}
     if j==self.i+1{ return Err(self.err("E303","bad weight")); }
     let wstr:String=self.t[self.i+1..j].iter().collect();
     let w=F::parse(&wstr); let w=match w{Some(x)=>x,None=>return Err(self.err("E303","bad weight"))};
     if w<=F::zero(){ return Err(self.err("E104","weight must be positive")); }
     item.weight=w; self.i=j;
     if self.peek(0)==':'&&self.peek(1).is_ascii_digit(){ return Err(self.err("E103","an item cannot have both a duration and a weight")); }
   }
   while (self.peek(0)=='!'||self.peek(0)=='*')&&self.peek(1).is_ascii_digit(){
     let op=self.peek(0); let mut j=self.i+1; while j<self.t.len()&&self.t[j].is_ascii_digit(){j+=1;}
     let n:i128=self.t[self.i+1..j].iter().collect::<String>().parse().unwrap_or(0);
     if n<1{ return Err(self.err("E303","repeat count must be at least 1")); }
     item.reps.push((op,n)); self.i=j;
   }
   if self.peek(0)=='~'{ item.tie=true; self.i+=1; }
   loop{
     let mut matched=false;
     for a in ["''","='","'","=" ,">"]{ let ac:Vec<char>=a.chars().collect(); if self.t[self.i..self.i+ac.len().min(self.t.len()-self.i)]==ac[..]{ item.arts.push(a.to_string()); self.i+=ac.len(); matched=true; break; } }
     if matched{continue;}
     if self.peek(0)=='^'&&self.peek(1)!='"'{ item.arts.push("^".to_string()); self.i+=1; continue; }
     break;
   }
   loop{
     let c=self.peek(0);
     if c=='\\'&&self.peek_opt(1).is_some()&&!self.peek(1).is_whitespace(){ let cmd=self.command()?; item.attach.push(cmd); continue; }
     if c==')'{ item.slur_close+=1; self.i+=1; continue; }
     if (c=='^'||c=='_')&&self.peek(1)=='"'{ self.i+=1; let _=self.string_tok()?; continue; }
     break;
   }
   Ok(())
 }
 pub fn command(&mut self)->Res<Cmd>{
   let col=self.i as i128; self.i+=1; let c=self.peek(0);
   if !c.is_ascii_alphanumeric()&&"<>()!".contains(c){ self.i+=1; return Ok(Cmd{name:c.to_string(),args:vec![],col}); }
   let start=self.i;
   while self.i<self.t.len()&&(self.t[self.i].is_ascii_alphanumeric()||"#_:/.-".contains(self.t[self.i])){self.i+=1;}
   if start==self.i{ return Err(self.err("E301","expected a command name after '\\'")); }
   Ok(Cmd{name:self.t[start..self.i].iter().collect(),args:vec![],col})
 }
 pub fn arg_token(&mut self)->Res<String>{
   self.ws(); let c=self.peek(0);
   if self.i>=self.t.len(){ return Err(self.err("E303","missing argument")); }
   if c=='"'{ return self.string_tok(); }
   if c=='['{ let start=self.i; while self.i<self.t.len()&&self.t[self.i]!=']'{self.i+=1;} if self.i>=self.t.len(){ return Err(self.err("E303","unclosed [")); } self.i+=1; return Ok(self.t[start..self.i].iter().collect()); }
   let start=self.i; while self.i<self.t.len()&&!self.t[self.i].is_whitespace(){self.i+=1;}
   Ok(self.t[start..self.i].iter().collect())
 }
 pub fn command_event(&mut self)->Res<Vec<Element>>{
   let mut cmd=self.command()?; let n=cmd.name.clone();
   if ["grace","acc","app"].contains(&n.as_str())&&self.peek(0)=='['{ self.i+=1; let els=self.seq("]")?; self.expect(']')?; return Ok(vec![Element::Grace{kind:n,elements:els,col:cmd.col}]); }
   if n=="cue"&&self.peek(0)=='['{ self.i+=1; let els=self.seq("]")?; let mut it=Item::new("cue",cmd.col); it.size=Self::count(&els); it.children=els; self.expect(']')?; self.suffix(&mut it)?; return self.expand(it); }
   if ARG_COMMANDS.contains(&n.as_str()){
     cmd.args.push(self.arg_token()?);
     loop{ let save=self.i; self.ws();
       let start=self.i; while self.i<self.t.len()&&!self.t[self.i].is_whitespace(){self.i+=1;} let nxt:String=self.t[start..self.i].iter().collect();
       if n=="key"&&!nxt.is_empty()&&(is_mode(&nxt)||nxt.starts_with("cancel=")){ cmd.args.push(nxt); continue; }
       if n=="tempo"&&self.peek_at(start)=='"'{ self.i=start; cmd.args.push(self.string_tok()?); continue; }
       if n=="feel"&&{let p:Vec<&str>=nxt.split(':').collect(); p.len()==2&&p.iter().all(|x|!x.is_empty()&&x.chars().all(|c|c.is_ascii_digit()))}{ cmd.args.push(nxt); continue; }
       self.i=save; break;
     }
   } else if n.starts_with("x-"){
     let save=self.i; self.ws();
     let mut j=self.i;
     if j<self.t.len()&&self.t[j]=='"'{ j+=1; while j<self.t.len()&&self.t[j]!='"'{j+=if self.t[j]=='\\'{2}else{1};} if j<self.t.len(){j+=1;} self.i=j; }
     else { let ds=j; if j<self.t.len()&&(self.t[j]=='-'||self.t[j].is_ascii_digit()){ if self.t[j]=='-'{j+=1;} while j<self.t.len()&&(self.t[j].is_ascii_digit()||self.t[j]=='.'){j+=1;} if j>ds{self.i=j;} else {self.i=save;} } else {self.i=save;} }
   }
   Ok(vec![Element::Cmd(cmd)])
 }
 fn peek_at(&self,idx:usize)->char{ self.t.get(idx).copied().unwrap_or('\0') }
 pub fn expand(&mut self,mut item:Item)->Res<Vec<Element>>{
   let reps=std::mem::take(&mut item.reps);
   let orig_col=item.col as usize;
   let mut cur:Vec<Item>=vec![item];
   for (op,n) in reps{
     self.repeated+= (cur.iter().map(|it|it.size).sum::<i128>()*n) as usize;
     if self.repeated>MAX_BAR_ITEMS{ return Err(self.err_at("E303",&format!("repeats make more than {} items in this bar",MAX_BAR_ITEMS),orig_col)); }
     let mut new:Vec<Item>=vec![];
     for it in &cur{
       if op=='*'{
         let mut inner:Vec<Item>=vec![];
         for k in 0..n{ let mut c=it.clone(); if k<n-1{ c.tie=false; } c.dur=None; c.weight=F::one(); c.tie=if k==n-1{it.tie}else{false}; c.attach=vec![]; c.slur_open=0; c.slur_close=0; inner.push(c); }
         // python: inner copies have attach=[], tie False except last gets it.tie, dur=None weight=1
         let mut g=Item::new("group",it.col); g.children=inner.iter().map(|x|Element::Item(x.clone())).collect(); g.dur=it.dur; g.weight=it.weight; g.attach=it.attach.clone(); g.slur_open=it.slur_open; g.slur_close=it.slur_close; g.size=it.size*n; new.push(g);
       } else {
         for k in 0..n{ let mut c=it.clone(); c.attach=if k==0{it.attach.clone()}else{vec![]}; c.tie=if k==n-1{it.tie}else{false}; c.slur_open=if k==0{it.slur_open}else{0}; c.slur_close=if k==n-1{it.slur_close}else{0}; new.push(c); }
       }
     }
     cur=new;
   }
   Ok(cur.into_iter().map(Element::Item).collect())
 }
}