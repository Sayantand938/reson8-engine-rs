use crate::frac::Fraction as F;
use crate::model::*;
use std::collections::HashMap;

pub fn unquote(s:&str)->String{
 if s.len()>=2 && s.starts_with('"') && s.ends_with('"'){
   let inner=&s[1..s.len()-1]; let mut out=String::new(); let mut ch=inner.chars();
   while let Some(c)=ch.next(){ if c=='\\'{ if let Some(n)=ch.next(){ out.push(n);} } else {out.push(c);} }
   out
 } else { s.to_string() }
}
pub fn yaml_string(v:&str)->String{
 let v=v.trim();
 if v.starts_with('"'){
   // find closing quote handling escapes
   let mut i=1; let bytes:Vec<char>=v.chars().collect();
   while i<bytes.len(){ if bytes[i]=='\\'{i+=2;continue;} if bytes[i]=='"'{break;} i+=1; }
   if i<bytes.len(){ let tok:String=bytes[..=i].iter().collect(); return serde_like_json(&tok); }
 }
 if v.starts_with('\''){
   let mut out=String::new(); let mut closed=false;
   let mut ch=v[1..].chars().peekable();
   while let Some(c)=ch.next(){
     if c=='\''{
       if ch.peek()==Some(&'\''){ ch.next(); out.push('\''); }
       else { closed=true; break; }
     } else { out.push(c); }
   }
   if closed{ return out; }
 }
 // strip trailing comment " #..."
 if let Some(p)=v.find(" #"){ return v[..p].to_string(); }
 v.to_string()
}
fn serde_like_json(tok:&str)->String{
 let inner=&tok[1..tok.len()-1]; let mut out=String::new(); let mut ch=inner.chars().peekable();
 while let Some(c)=ch.next(){
   if c!='\\'{ out.push(c); continue; }
   match ch.next(){
     Some('n')=>out.push('\n'), Some('t')=>out.push('\t'), Some('r')=>out.push('\r'),
     Some('b')=>out.push('\u{8}'), Some('f')=>out.push('\u{c}'),
     Some('u')=>{
       let hex1:String=ch.by_ref().take(4).collect();
       let cp1=u32::from_str_radix(&hex1,16).ok();
       let mut pushed=false;
       if let Some(cp)=cp1{
         if (0xD800..0xDC00).contains(&cp){
           // possible surrogate pair: \uXXXX follows
           let save:Vec<char>=ch.clone().collect();
           if save.len()>=6&&save[0]=='\\'&&save[1]=='u'{
             let hex2:String=save[2..6].iter().collect();
             if let Ok(cp2)=u32::from_str_radix(&hex2,16){
               if (0xDC00..0xE000).contains(&cp2){
                 let c=0x10000+((cp-0xD800)<<10)+(cp2-0xDC00);
                 if let Some(cc)=char::from_u32(c){ out.push(cc); pushed=true; }
                 for _ in 0..6{ ch.next(); }
               }
             }
           }
         }
         if !pushed{ if let Some(cc)=char::from_u32(cp){ out.push(cc); pushed=true; } }
       }
       if !pushed{ out.push('u'); out.push_str(&hex1); }
     }
     Some(x)=>out.push(x), None=>{}
   }
 }
 out
}pub fn note_to_midi(s:&str,src:&Src)->Res<i128>{
 let s=s.trim();
 // ([a-g])(##|#|bb|b|n)?(-?\d+)
 let bytes:Vec<char>=s.chars().collect();
 if bytes.is_empty() || !('a'..='g').contains(&bytes[0]) { return Err(RSNError::new("E303",&format!("expected a pitch such as c5 or f#2, found {:?}",s),&src.file,src.line,src.col)); }
 let letter=NOTE_LETTERS.find(bytes[0]).unwrap();
 let mut i=1; let mut acc=None;
 for a in ["##","bb","#","b","n"]{ if s[i..].starts_with(a){ acc=Some(a.to_string()); i+=a.len(); break; } }
 let rest=&s[i..];
 if rest.is_empty() || !rest.chars().all(|c|c.is_ascii_digit()||c=='-') || rest=="-" { return Err(RSNError::new("E303",&format!("expected a pitch such as c5 or f#2, found {:?}",s),&src.file,src.line,src.col)); }
 let oct:i128=rest.parse().map_err(|_|RSNError::new("E303",&format!("expected a pitch such as c5 or f#2, found {:?}",s),&src.file,src.line,src.col))?;
 let midi=12*(oct+1)+LETTER_SEMIS[letter]+acc.as_deref().map(acc_value).unwrap_or(0);
 if !(0..=127).contains(&midi){ return Err(RSNError::new("E303",&format!("pitch {:?} is outside the MIDI range",s),&src.file,src.line,src.col)); }
 Ok(midi)
}
pub fn key_alts(vals:&[String],src:&Src)->Res<Vec<i128>>{
 let mut alts=vec![0i128;7];
 if vals.is_empty(){ return Err(RSNError::new("E303","key needs a value",&src.file,src.line,src.col)); }
 let first=&vals[0];
 if first.starts_with('['){
   let joined=vals.join(" "); let inner=joined.trim_matches(|c|c=='['||c==']');
   for nm in inner.split_whitespace(){
     let b:Vec<char>=nm.chars().collect();
     if b.is_empty()||!('a'..='g').contains(&b[0]){ return Err(RSNError::new("E303",&format!("bad custom key entry {:?}",nm),&src.file,src.line,src.col)); }
     let acc=&nm[1..]; if !["##","#","bb","b","n"].contains(&acc){ return Err(RSNError::new("E303",&format!("bad custom key entry {:?}",nm),&src.file,src.line,src.col)); }
     alts[NOTE_LETTERS.find(b[0]).unwrap()]=acc_value(acc);
   } return Ok(alts);
 }
 if first=="none"{ return Ok(alts); }
 // ([A-G])(#|b)?(m)?
 let chars:Vec<char>=first.chars().collect();
 if chars.is_empty()||!('A'..='Z').contains(&chars[0])||major_fifths(chars[0]).is_none(){ return Err(RSNError::new("E303",&format!("bad key {:?}",first),&src.file,src.line,src.col)); }
 let mut idx=1; let mut acc=0i128;
 if idx<chars.len()&&chars[idx]=='#'{acc=7;idx+=1;} else if idx<chars.len()&&chars[idx]=='b'{acc=-7;idx+=1;}
 let mut minor=false;
 if idx<chars.len()&&chars[idx]=='m'{minor=true;idx+=1;}
 if idx!=chars.len(){ return Err(RSNError::new("E303",&format!("bad key {:?}",first),&src.file,src.line,src.col)); }
 let mut fifths=major_fifths(chars[0]).unwrap()+acc;
 let mut mode=if minor{Some("minor".to_string())}else{None};
 for v in &vals[1..]{ if is_mode(v){ mode=Some(v.clone()); } }
 if let Some(m)=mode{ fifths+=mode_shift(&m).unwrap(); }
 Ok(alts_for_fifths(fifths).to_vec())
}
pub fn parse_time(v:&str,src:&Src)->Res<TimeSig>{
 if v=="C"{ return Ok(TimeSig::Sig(4,4)); }
 if v=="C|"||v=="C\\|"{ return Ok(TimeSig::Sig(2,2)); }
 if v=="none"{ return Ok(TimeSig::Free); }
 // (\d+(?:\+\d+)*)/(\d+)
 let err=||RSNError::new("E303",&format!("bad time signature {:?}",v),&src.file,src.line,src.col);
 let (numstr,denstr)=v.split_once('/').ok_or_else(err)?;
 if numstr.is_empty()||denstr.is_empty()||!denstr.chars().all(|c|c.is_ascii_digit()){ return Err(err()); }
 let mut num=0i128;
 for p in numstr.split('+'){ if p.is_empty()||!p.chars().all(|c|c.is_ascii_digit()){ return Err(err()); } num+=p.parse::<i128>().map_err(|_|err())?; }
 let den: i128=denstr.parse().map_err(|_|err())?;
 if !(num>0&&num<=10000&&den>0&&den<=10000){ return Err(err()); }
 Ok(TimeSig::Sig(num,den))
}
pub fn parse_gchord(v:&str,src:&Src)->Res<Option<String>>{
 let p=yaml_string(v);
 if p=="none"{ return Ok(None); }
 if p.is_empty()||!p.chars().all(|c| matches!(c,'b'|'c'|'f'|'z')){
   return Err(RSNError::new("E303",&format!("midi.gchord: invalid pattern {:?} (use b/c/f/z, one character per eighth note, or none)",v),&src.file,src.line,src.col));
 }
 Ok(Some(p))
}
pub fn parse_tempo(vals:&[String],src:&Src)->Res<f64>{
 let v=vals.get(0).cloned().unwrap_or_default();
 // (?:([whqes])(\.*)=)?(\d+(?:\.\d+)?)
 let chars:Vec<char>=v.chars().collect(); let mut i=0; let mut beat=F::new(1,4);
 if !chars.is_empty()&&"whqes".contains(chars[0]){
   // lookahead pattern letter dots? =
   let mut j=1; let mut dots=0; while j<chars.len()&&chars[j]=='.'{dots+=1;j+=1;}
   if j<chars.len()&&chars[j]=='='{
     beat=match chars[0]{'w'=>F::one(),'h'=>F::new(1,2),'q'=>F::new(1,4),'e'=>F::new(1,8),'s'=>F::new(1,16),_=>F::new(1,4)};
     beat=beat*(F::one()*F::new(2,1) - F::new(1, 2i128.pow(dots as u32)))/F::one(); // 2 - 1/2^dots times? python: beat *= 2 - F(1,2**len) ; for dots=0 =>1
     // correction: above formula when dots=0 gives beat*(2-1)=beat ok
     i=j+1;
   }
 }
 let numstr:String=chars[i..].iter().collect();
 let valid=!numstr.is_empty()&&numstr.chars().all(|c|c.is_ascii_digit()||c=='.')&&numstr.matches('.').count()<=1;
 if !valid{ return Err(RSNError::new("E303",&format!("bad tempo {:?}",vals.join(" ")),&src.file,src.line,src.col)); }
 let val:f64=numstr.parse().map_err(|_|RSNError::new("E303",&format!("bad tempo {:?}",vals.join(" ")),&src.file,src.line,src.col))?;
 let q=val*(beat.to_f64()/0.25);
 if !(1.0..=2000.0).contains(&q){ return Err(RSNError::new("E303",&format!("tempo must be between 1 and 2000, found {:?}",vals.get(0).cloned().unwrap_or_default()),&src.file,src.line,src.col)); }
 Ok(q)
}
pub fn parse_feel(vals:&[String],src:&Src)->Res<Feel>{
 if vals.is_empty(){ return Err(RSNError::new("E303","feel needs a value such as swing8 or straight",&src.file,src.line,src.col)); }
 if vals[0]=="straight"{ return Ok(None); }
 let m=vals[0].strip_prefix("swing");
 let n:i128=match m{ Some(x) if !x.is_empty()&&x.chars().all(|c|c.is_ascii_digit())=>x.parse().map_err(|_|RSNError::new("E303",&format!("unknown feel {:?}",vals[0]),&src.file,src.line,src.col))?, _=>return Err(RSNError::new("E303",&format!("unknown feel {:?}",vals[0]),&src.file,src.line,src.col)) };
 if !(1..=128).contains(&n){ return Err(RSNError::new("E303",&format!("unknown feel {:?}",vals[0]),&src.file,src.line,src.col)); }
 let mut ratio=F::new(2,1);
 if vals.len()>1{ let parts:Vec<&str>=vals[1].split(':').collect(); if parts.len()!=2||!parts.iter().all(|p|!p.is_empty()&&p.chars().all(|c|c.is_ascii_digit())){ return Err(RSNError::new("E303",&format!("bad swing ratio {:?}",vals[1]),&src.file,src.line,src.col)); }
   let a:i128=parts[0].parse().map_err(|_|RSNError::new("E303",&format!("bad swing ratio {:?}",vals[1]),&src.file,src.line,src.col))?; let b:i128=parts[1].parse().map_err(|_|RSNError::new("E303",&format!("bad swing ratio {:?}",vals[1]),&src.file,src.line,src.col))?; if a==0||b==0{ return Err(RSNError::new("E303",&format!("bad swing ratio {:?}",vals[1]),&src.file,src.line,src.col)); } ratio=F::new(a,b); }
 Ok(Some((F::new(1,n),ratio)))
}
pub fn parse_fraction_str(v:&str,src:&Src)->Res<F>{
 let ok=!v.is_empty()&&v.chars().all(|c|c.is_ascii_digit()||c=='.'||c=='/')&&(v.matches('.').count()<=1)&&(v.matches('/').count()<=1)&&!(v.contains('.')&&v.contains('/'));
 let x=if ok{F::parse(v)}else{None};
 let x=match x{Some(x)=>x,None=>return Err(RSNError::new("E303",&format!("expected a fraction such as 1/4, found {:?}",v),&src.file,src.line,src.col))};
 if x>F::int(10000){ return Err(RSNError::new("E303",&format!("length {:?} is too long",v),&src.file,src.line,src.col)); }
 if x<=F::zero(){ return Err(RSNError::new("E303",&format!("length must be positive, found {:?}",v),&src.file,src.line,src.col)); }
 Ok(x)
}
pub fn int_value(v:&str,what:&str,src:&Src)->Res<i128>{ v.parse::<i128>().map_err(|_|RSNError::new("E303",&format!("{} must be a whole number, found {:?}",what,v),&src.file,src.line,src.col)) }
pub fn program_for(value:&str)->Option<i128>{
 if !value.is_empty()&&value.chars().all(|c|c.is_ascii_digit()){ let n:i128=value.parse().ok()?; if (1..=128).contains(&n){ return Some(n-1); } }
 gm_lookup(value)
}
pub fn swing_map(off:F,feel:Feel)->F{
 let (unit,ratio)=match feel{None=>return off,Some(x)=>x};
 let pair=unit*F::new(2,1); let k=off.floor_div(pair); let kf=F::int(k);
 let r=off-kf*pair; let first=pair*ratio/(ratio+F::one());
 let r2=if r<=unit{ r*first/unit } else { first+(r-unit)*(pair-first)/unit };
 kf*pair+r2
}
pub fn ms_to_share(ms:i128,qpm:f64)->F{ F::int(ms)*F::parse(&qpm.to_string()).unwrap_or(F::int(120))/F::int(240000) }

pub fn strip_comments(text:&str,file:&str,line_offset:i128)->Res<String>{
 let chars:Vec<char>=text.chars().collect(); let n=chars.len(); let mut out=String::new(); let mut i=0; let mut in_str=false;
 while i<n{ let c=chars[i];
  if in_str{ out.push(c); if c=='\\'&&i+1<n{ out.push(chars[i+1]); i+=2; continue; } if c=='"'{in_str=false;} i+=1; continue; }
  if c=='"'{ in_str=true; out.push(c); i+=1; continue; }
  if c=='/'&&i+1<n&&chars[i+1]=='/'{ while i<n&&chars[i]!='\n'{i+=1;} continue; }
  if c=='/'&&i+1<n&&chars[i+1]=='*'{ let start=i; let mut j=i+2; let mut found=false; while j+1<n{ if chars[j]=='*'&&chars[j+1]=='/'{found=true;break;} j+=1; }
    if !found{ let upto:String=chars[..start].iter().collect(); return Err(RSNError::new("E304","unterminated block comment",file,line_offset+upto.matches('\n').count() as i128+1,1)); }
    let seg:String=chars[start..j+2].iter().collect(); out.push_str(&"\n".repeat(seg.matches('\n').count())); i=j+2; continue; }
  out.push(c); i+=1; }
 Ok(out)
}
pub fn read_text(path:&str)->Res<String>{
 let data=std::fs::read(path).map_err(|e|RSNError::new("IO",&e.to_string(),path,0,1))?;
 match String::from_utf8(data){ Ok(t)=>Ok(t.replace("\r\n","\n").replace('\r',"\n")), Err(e)=>{
   let valid=e.utf8_error().valid_up_to(); let bytes=e.into_bytes(); let badbyte=bytes.get(valid).copied().unwrap_or(0); let good=String::from_utf8_lossy(&bytes[..valid]).to_string();
   Err(RSNError::new("E301",&format!("the file is not UTF-8 text (byte 0x{:02x}); save it as UTF-8",badbyte),path,good.matches('\n').count() as i128+1, (good.len()-good.rfind('\n').map(|p|p+1).unwrap_or(0)) as i128+1))
 } }
}
pub fn remove_quoted(s:&str)->String{
 let mut out=String::new(); let mut ch=s.chars().peekable();
 while let Some(c)=ch.next(){ if c=='"'{ out.push('x'); while let Some(d)=ch.next(){ if d=='\\'{let _=ch.next();} else if d=='"'{break;} } } else {out.push(c);} }
 out
}
pub fn load_source(path:&str,stack:&[String])->Res<(Vec<(String,Src)>,Vec<(String,Src)>)>{
 load_source_text(path,None,stack)
}
pub fn load_source_text(path:&str,text_in:Option<String>,stack:&[String])->Res<(Vec<(String,Src)>,Vec<(String,Src)>)>{
 let mut text=match text_in{ Some(t)=>t, None=>read_text(path)? };
 if text.starts_with('\u{feff}'){ text=text[1..].to_string(); }
 let raw:Vec<String>=text.split('\n').map(|s|s.to_string()).collect();
 let mut frontmatter=vec![]; let mut start=0usize;
 if stack.is_empty(){
   let stripped_full=strip_comments(&text,path,0)?; let stripped:Vec<&str>=stripped_full.split('\n').collect();
   let idx=stripped.iter().position(|l|!l.trim().is_empty());
   let idx=match idx{Some(i)=>i,None=>return Err(RSNError::new("E301","empty file",path,1,1))};
   let first=stripped[idx].trim();
   // rsn\s+(\d+)\.(\d+)
   let ok={
     let parts:Vec<&str>=first.split_whitespace().collect();
     parts.len()==2&&parts[0]=="rsn"&&{let p:Vec<&str>=parts[1].split('.').collect(); p.len()==2&&p.iter().all(|x|!x.is_empty()&&x.chars().all(|c|c.is_ascii_digit()))}
   };
   if !ok{ return Err(RSNError::new("E301","the first line must be \"rsn 1.0\"",path,idx as i128+1,1)); }
   let ver=first.split_whitespace().nth(1).unwrap(); let major: i128=ver.split('.').next().unwrap().parse().unwrap();
   if major!=1{ return Err(RSNError::new("E405",&format!("unknown major version {}",major),path,idx as i128+1,1)); }
   start=idx+1;
   let mut k=start; while k<raw.len()&&raw[k].trim().is_empty(){k+=1;}
   if k<raw.len()&&raw[k].trim()=="---"{
     let end=(k+1..raw.len()).find(|&j|raw[j].trim()=="---");
     let end=match end{Some(e)=>e,None=>return Err(RSNError::new("E301","frontmatter has no closing ---",path,k as i128+1,1))};
     for j in k+1..end{ frontmatter.push((raw[j].clone(),Src::new(path,j as i128+1,1))); }
     start=end+1;
   }
 }
 let body_text=raw[start..].join("\n");
 let body=strip_comments(&body_text,path,start as i128)?;
 let mut out=vec![];
 let here=std::path::Path::new(path).canonicalize().map(|p|p.to_string_lossy().to_string()).unwrap_or_else(|_|path.to_string());
 let base_dir=std::path::Path::new(path).parent().map(|p|p.to_path_buf()).unwrap_or_default();
 for (n,line) in body.split('\n').enumerate(){
   let src=Src::new(path,(start+n+1) as i128,1);
   let t=line.trim();
   if t.starts_with("include"){
     // include "file" full match approx
     if let Some(rest)=t.strip_prefix("include"){
       let rest=rest.trim();
       if rest.starts_with('"')&&rest.ends_with('"')&&rest.len()>=2{
         let inc_name=unquote(rest);
         let inc_path=base_dir.join(&inc_name);
         let key=inc_path.canonicalize().map(|p|p.to_string_lossy().to_string()).unwrap_or_else(|_|inc_path.to_string_lossy().to_string());
         if key==here||stack.iter().any(|s|s==&key){ return Err(RSNError::new("E404",&format!("circular include of {:?}",inc_name),&src.file,src.line,src.col)); }
         if !inc_path.is_file(){ return Err(RSNError::new("E404",&format!("included file {:?} not found",inc_name),&src.file,src.line,src.col)); }
         let mut new_stack=stack.to_vec(); new_stack.push(here.clone());
         let (sub,_)=load_source(&inc_path.to_string_lossy(),&new_stack)?;
         out.extend(sub); continue;
       }
     }
   }
   out.push((line.to_string(),src));
 }
 Ok((out,frontmatter))
}

// ---- barlines ----
pub fn read_barline(s:&[char],i:usize)->Option<(String,usize)>{
 let starts=|p:&str,j:usize|{ let pc:Vec<char>=p.chars().collect(); j+pc.len()<=s.len()&&s[j..j+pc.len()]==pc[..] };
 if starts(":|:",i){ return Some((":|:".to_string(),i+3)); }
 if starts(":|",i){ let j=i+2;
   if j<s.len()&&s[j]=='x'{ let mut k=j+1; while k<s.len()&&s[k].is_ascii_digit(){k+=1;} if k>j+1{ return Some((format!(":|x{}",s[j+1..k].iter().collect::<String>()),k)); } }
   let mut k=j; while k<s.len()&&(s[k].is_ascii_digit()||s[k]==','){k+=1;}
   // BAR_VOLTA = (\d+(?:,\d+)*)(?=\s|$)
   if k>j{ let tok:String=s[j..k].iter().collect(); if valid_volta(&tok){ return Some((format!(":|{}",tok),k)); } }
   return Some((":|".to_string(),j));
 }
 if starts("|:",i){ return Some(("|:".to_string(),i+2)); }
 for base in ["||","|]","|"]{ if starts(base,i){ let j=i+base.len(); let mut k=j; while k<s.len()&&(s[k].is_ascii_digit()||s[k]==','){k+=1;} if k>j{ let tok:String=s[j..k].iter().collect(); if valid_volta(&tok){ return Some((format!("{}{}",base,tok),k)); } } return Some((base.to_string(),j)); } }
 None
}
fn valid_volta(tok:&str)->bool{ tok.split(',').all(|p|!p.is_empty()&&p.chars().all(|c|c.is_ascii_digit())) }
pub fn combine_barlines(a:&str,b:&str,src:&Src)->Res<String>{
 if a=="|"{ return Ok(b.to_string()); }
 if b=="|"{ return Ok(a.to_string()); }
 if a==":|"&&b=="|:"{ return Ok(":|:".to_string()); }
 if b.starts_with('|')&&b.len()>1&&b[1..].chars().all(|c|c.is_ascii_digit()||c==',')&&(a==":|"||a=="||"||a=="|]"){ return Ok(format!("{}{}",a,&b[1..])); }
 Err(RSNError::new("E301",&format!("bar lines {:?} and {:?} cannot be combined",a,b),&src.file,src.line,src.col))
}
pub fn split_bars(body:&str,src:&Src,col0:i128,text_mode:bool)->Res<(Vec<String>,Vec<(String,i128)>)>{
 let s:Vec<char>=body.chars().collect(); let n=s.len(); let mut barlines:Vec<String>=vec![]; let mut bars:Vec<(String,i128)>=vec![];
 let mut i=0usize; let mut depth=0i128; let mut cur:Option<usize>=None;
 while i<n{ let c=s[i];
  if c=='"'{ let mut j=i+1; while j<n&&s[j]!='"'{ j+=if s[j]=='\\'{2}else{1}; } i=j+1; continue; }
  if depth==0&&(c=='|'||(c==':'&&i+1<n&&s[i+1]=='|' )){
    let (tok,j)=match read_barline(&s,i){ Some(v)=>v, None=>return Err(RSNError::new("E301","expected a bar line",&src.file,src.line,col0+i as i128)) };
    if let Some(cur_i)=cur{ let seg:String=s[cur_i..i].iter().collect(); if !seg.trim().is_empty()||text_mode{ bars.push((seg,col0+cur_i as i128)); barlines.push(tok); } else { let last=barlines.len()-1; let combined=combine_barlines(&barlines[last].clone(),&tok,&Src::new(&src.file,src.line,col0+i as i128))?; barlines[last]=combined; } }
    else { barlines.push(tok); }
    i=j; cur=Some(j); continue;
  }
  if c=='['||c=='{'{ depth+=1; } else if c==']'||c=='}'{ depth-=1; } else if cur.is_none()&&!c.is_whitespace(){ return Err(RSNError::new("E301","a music line must start with a bar line",&src.file,src.line,col0+i as i128)); }
  i+=1; }
 if let Some(cur_i)=cur{ let rest:String=s[cur_i..].iter().collect(); if !rest.trim().is_empty(){ return Err(RSNError::new("E301","a music line must end with a bar line",&src.file,src.line,col0+cur_i as i128)); } }
 Ok((barlines,bars))
}
pub fn expand_multirests(barlines:&[String],bars:&[(String,Src)])->Res<(Vec<String>,Vec<(String,Src)>)>{
 let mut nl=vec![barlines[0].clone()]; let mut nb=vec![];
 for (k,(text,src)) in bars.iter().enumerate(){
   let t=text.trim(); let m=t.starts_with("R*")&&t[2..].chars().all(|c|c.is_ascii_digit())&&t.len()>2;
   let count:i128=if m{t[2..].parse().unwrap_or(0)}else{1};
   if !(1..=MAX_REST_BARS as i128).contains(&count)||nb.len() as i128+count>MAX_BARS as i128{ return Err(RSNError::new("E303",&format!("a multi-bar rest holds 1 to {} bars, and a file at most {}; found {:?}",MAX_REST_BARS,MAX_BARS,t),&src.file,src.line,src.col)); }
   for c in 0..count{ nb.push((if m{"R".to_string()}else{text.clone()},src.clone())); nl.push(if c<count-1{"|".to_string()}else{barlines[k+1].clone()}); }
 }
 Ok((nl,nb))
}
#[derive(Clone,Debug)]
pub struct BarlineInfo{ pub start:bool, pub end:i128, pub volta:Option<Vec<i128>>, pub kind:String }
pub fn barline_info(tok:&str)->BarlineInfo{
 let mut info=BarlineInfo{start:false,end:0,volta:None,kind:"|".to_string()};
 if tok=="|:"{ info.start=true; }
 else if tok==":|:"{ info.start=true; info.end=2; }
 else if let Some(rest)=tok.strip_prefix(":|"){ if let Some(x)=rest.strip_prefix('x'){ info.end=x.parse().unwrap_or(2); } else { info.end=2; if !rest.is_empty(){ info.volta=Some(rest.split(',').filter_map(|x|x.parse().ok()).collect()); } } }
 else { let kind=if tok.starts_with("||"){"||"}else if tok.starts_with("|]"){"|]"}else{"|"};
   info.kind=kind.to_string(); let rest=&tok[kind.len()..]; if !rest.is_empty(){ info.volta=Some(rest.split(',').filter_map(|x|x.parse().ok()).collect()); } }
 info
}
pub fn is_ignored_command(n:&str)->bool{
 if ["fermata","fermata.short","fermata.long","mordent","prall","turn","invturn","arpeggio","up","down","open","stopped","x","diamond","slash","gliss","scoop","fall","rit","rall","accel","atempo","break","pagebreak","stemup","stemdown","stemauto","nobeam","dashed","segno","coda","tocoda","fine","flam","drag","roll","release","vib","ring","tap","ghost","pm","clef","time","len","staff","(",")"].contains(&n){return true;}
 if n.starts_with("trill"){ let r=&n[5..]; return r.is_empty()||r=="#"||r=="b"||r=="n"; }
 if n.starts_with("trem:"){ return n[5..].chars().all(|c|c.is_ascii_digit())&&!n[5..].is_empty(); }
 if n.starts_with('s')&&n.len()>1&&n[1..].chars().all(|c|c.is_ascii_digit()){return true;}
 if n.chars().all(|c|c.is_ascii_digit())&&!n.is_empty(){return true;}
 if n.starts_with("harm"){ let r=&n[4..]; return r.is_empty()||r.chars().all(|c|c.is_ascii_digit()); }
 if n.starts_with("dc")||n.starts_with("ds"){ return true; }
 if n.starts_with("bend")||n.starts_with("prebend"){ return true; }
 false
}
pub fn lyric_entries(text:&str)->Vec<String>{
 let cleaned=remove_quoted(text); let mut out=vec![];
 for tok in cleaned.split_whitespace(){
   if tok.chars().all(|c|c=='_'||c=='*')&&!tok.is_empty(){ for c in tok.chars(){ out.push(c.to_string()); } }
   else { for syl in tok.split('-'){ if !syl.is_empty(){ out.push(if syl.starts_with('+'){"+".to_string()}else{"s".to_string()}); } } }
 }
 out
}
fn symbol_suffix_start(tok:&str)->usize{
 // (?:@\d+(?:[./]\d+)?|:\d+\.*)?(?:[!*]\d+)?$  find start of suffix
 let chars:Vec<char>=tok.chars().collect(); let n=chars.len();
 // try find '@' or ':' that starts suffix to end matching pattern
 for i in 0..n{ if chars[i]=='@'||chars[i]==':'{ let cand=&tok[tok.char_indices().nth(i).map(|(b,_)|b).unwrap_or(0)..]; if symbol_suffix_match(cand){ return i; } } }
 // also trailing !N/*N without @:
 let mut i=n; while i>0&&chars[i-1].is_ascii_digit(){i-=1;} if i>0&&(chars[i-1]=='!'||chars[i-1]=='*')&&i<n{ return i-1; }
 n
}
fn symbol_suffix_match(s:&str)->bool{
 // (@\d+([./]\d+)?|: \d+\.*)?([!*]\d+)?  full
 let mut rest=s;
 if let Some(r)=rest.strip_prefix('@'){ let mut i=0; let rc:Vec<char>=r.chars().collect(); while i<rc.len()&&rc[i].is_ascii_digit(){i+=1;} if i==0{return false;} if i<rc.len()&&(rc[i]=='.'||rc[i]=='/'){ i+=1; let st=i; while i<rc.len()&&rc[i].is_ascii_digit(){i+=1;} if st==i{return false;} } rest=&r[byte_idx(r,i)..]; }
 else if let Some(r)=rest.strip_prefix(':'){ let mut i=0; let rc:Vec<char>=r.chars().collect(); while i<rc.len()&&rc[i].is_ascii_digit(){i+=1;} if i==0{return false;} while i<rc.len()&&rc[i]=='.'{i+=1;} rest=&r[byte_idx(r,i)..]; }
 if rest.is_empty(){return true;}
 if (rest.starts_with('!')||rest.starts_with('*'))&&rest.len()>1&&rest[1..].chars().all(|c|c.is_ascii_digit()){return true;}
 false
}
fn byte_idx(s:&str,char_i:usize)->usize{ s.char_indices().nth(char_i).map(|(b,_)|b).unwrap_or(s.len()) }
fn chord_starts(chars:&[char],pos:usize,prefix:&str)->bool{
  let p:Vec<char>=prefix.chars().collect();
  pos+p.len()<=chars.len() && chars[pos..pos+p.len()]==p[..]
}
fn chord_part_ends(chars:&[char],pos:usize)->Vec<usize>{
  let mut ends=vec![];
  if chord_starts(chars,pos,"sus"){ ends.push(pos+3); if pos+3<chars.len()&&(chars[pos+3]=='2'||chars[pos+3]=='4'){ ends.push(pos+4);} }
  if chord_starts(chars,pos,"add"){ let mut j=pos+3; while j<chars.len()&&chars[j].is_ascii_digit(){j+=1;} if j>pos+3{ for e in pos+4..=j{ends.push(e);} } }
  for pre in ["","#","b","add","no"]{
    if pre.is_empty()||chord_starts(chars,pos,pre){
      let mut j=pos+pre.chars().count(); let ds=j;
      while j<chars.len()&&chars[j].is_ascii_digit(){j+=1;}
      if j>ds{ for e in ds+1..=j{ends.push(e);} }
    }
  }
  ends.sort(); ends.dedup(); ends
}
fn chord_parts_closure(chars:&[char],start:usize)->Vec<usize>{
  let mut seen=vec![start]; let mut frontier=vec![start];
  while let Some(p)=frontier.pop(){
    for e in chord_part_ends(chars,p){ if !seen.contains(&e){ seen.push(e); frontier.push(e);} }
  }
  seen
}
fn chord_paren_ends(chars:&[char],pos:usize)->Vec<usize>{
  let mut out=vec![];
  if pos>=chars.len()||chars[pos]!='(' { return out; }
  fn rec(chars:&[char],p:usize,out:&mut Vec<usize>){
    for e in chord_part_ends(chars,p){
      if e<chars.len()&&chars[e]==')'{ out.push(e+1); }
      if e<chars.len()&&chars[e]==','{ rec(chars,e+1,out); }
    }
  }
  rec(chars,pos+1,&mut out);
  out
}
fn chord_slash_ends(chars:&[char],pos:usize)->Vec<usize>{
  let mut out=vec![];
  if pos<chars.len()&&chars[pos]=='/'{
    let i=pos+1;
    if i<chars.len()&&('A'..='G').contains(&chars[i]){
      out.push(i+1);
      if i+1<chars.len()&&(chars[i+1]=='#'||chars[i+1]=='b'){ out.push(i+2); }
    }
  }
  out
}
fn is_chord_symbol(tok:&str)->bool{
 let chars:Vec<char>=tok.chars().collect();
 if chars.is_empty()||!('A'..='G').contains(&chars[0]){ return false; }
 let mut roots=vec![1usize];
 if chars.len()>1&&(chars[1]=='#'||chars[1]=='b'){ roots.push(2); }
 let qualities=["mmaj7","maj7","m7b5","m7","m6","m","dim7","dim","aug","sus2","sus4","sus","7","6","5"];
 for root in roots{
   let mut starts=vec![root];
   for q in qualities{ if chord_starts(&chars,root,q){ starts.push(root+q.chars().count()); } }
   for st in starts{
     for p in chord_parts_closure(&chars,st){
       if p==chars.len(){ return true; }
       for pe in chord_paren_ends(&chars,p){
         if pe==chars.len(){ return true; }
         for se in chord_slash_ends(&chars,pe){ if se==chars.len(){ return true; } }
       }
       for se in chord_slash_ends(&chars,p){ if se==chars.len(){ return true; } }
     }
   }
 }
 false
}
fn is_figure(tok:&str)->bool{
 let is_acc=|c:char| c=='#'||c=='b'||c=='n';
 for part in tok.split('/'){
   let cs:Vec<char>=part.chars().collect();
   if cs.is_empty(){ return false; }
   if cs.len()==1&&is_acc(cs[0]){ continue; }
   let mut i=0;
   if is_acc(cs[i]){ i+=1; }
   let ds=i;
   while i<cs.len()&&cs[i].is_ascii_digit(){ i+=1; }
   if i==ds{ return false; }
   if i<cs.len()&&is_acc(cs[i]){ i+=1; }
   if i!=cs.len(){ return false; }
 }
 true
}
pub fn bad_symbols(text:&str,kind:&str)->Vec<(String,i128)>{
 let mut out=vec![];
 // tokens = quoted or \S+
 let mut i=0; let chars:Vec<char>=text.chars().collect();
 while i<chars.len(){
   while i<chars.len()&&chars[i].is_whitespace(){i+=1;} if i>=chars.len(){break;}
   let start=i;
   if chars[i]=='"'{ i+=1; while i<chars.len()&&chars[i]!='"'{ i+=if chars[i]=='\\'{2}else{1}; } i+=1; }
   else { while i<chars.len()&&!chars[i].is_whitespace(){i+=1;} }
   let mut tok:String=chars[start..i].iter().collect();
   if tok.starts_with('['){ tok=tok[1..].to_string(); }
   loop{ let si=symbol_suffix_start(&tok); tok=tok[..byte_idx(&tok,si)].to_string(); if !tok.ends_with(']'){break;} tok=tok[..tok.len()-1].to_string(); }
   if tok.is_empty()||tok=="_"||tok=="r"||tok=="s"||tok=="R"||(kind=="ch"&&tok=="N.C."){ continue; }
   let valid=if kind=="ch"{is_chord_symbol(&tok)}else{is_figure(&tok)};
   if !valid{ out.push((tok,start as i128)); }
 }
 out
}
pub fn symbol_top_items(text:&str)->Vec<String>{
 let mut items=vec![]; let mut cur=String::new(); let mut depth=0i128; let mut quoted=false; let mut chars=text.chars().peekable();
 while let Some(c)=chars.next(){
   if quoted{ cur.push(c); if c=='\\'{ if let Some(n)=chars.next(){cur.push(n);} } else if c=='"'{quoted=false;} continue; }
   match c{ '"'=>{quoted=true;cur.push(c);} '['=>{depth+=1;cur.push(c);} ']'=>{depth=(depth-1).max(0);cur.push(c);} c if c.is_whitespace()&&depth==0=>{ if !cur.is_empty(){items.push(cur.clone());cur.clear();} } _=>cur.push(c) }
 }
 if !cur.is_empty(){items.push(cur);}
 items
}
pub fn symbol_bar_beats(text:&str)->(bool,F){
 let mut total=F::zero(); let mut have=false;
 for tok0 in symbol_top_items(text){
   if tok0=="_"{ if have{ total+=F::one(); } continue; }
   have=true;
   let tok=if tok0.ends_with(']')&&!tok0.contains('@')&&!tok0.trim_start_matches('[').contains(':'){ tok0.trim_end_matches(']').to_string() } else {tok0.clone()};
   // parse suffix (?:@w|:n dots)?([!*]N)?$ at end (search from end)
   let (weight,dur,dots,rep_op,rep_n)=parse_symbol_rhythm(&tok);
   let beats=if let Some(w)=weight{ w } else if let Some(d)=dur{ F::new(4,d)*(F::new(2,1)-F::new(1,2i128.pow(dots as u32))) } else if rep_op==Some('!'){ F::int(rep_n) } else { return (true,total); };
   let mut beats=beats;
   if rep_op==Some('!')&&(weight.is_some()||dur.is_some()){ beats=beats*F::int(rep_n); }
   total+=beats;
 }
 (!have,total)
}
fn parse_symbol_rhythm(tok:&str)->(Option<F>,Option<i128>,i128,Option<char>,i128){
 // find @ or : suffix: try positions
 let chars:Vec<char>=tok.chars().collect();
 for i in 0..chars.len(){
   if chars[i]=='@'||chars[i]==':'{ let cand:String=chars[i..].iter().collect(); if let Some(res)=parse_rhythm_cand(&cand){ return res; } }
 }
 (None,None,0,None,0)
}
fn parse_rhythm_cand(s:&str)->Option<(Option<F>,Option<i128>,i128,Option<char>,i128)>{
 let mut rest=s; let mut weight=None; let mut dur=None; let mut dots=0i128;
 if let Some(r)=rest.strip_prefix('@'){ let mut i=0; let rc:Vec<char>=r.chars().collect(); while i<rc.len()&&(rc[i].is_ascii_digit()||rc[i]=='.'||rc[i]=='/'){i+=1;} if i==0{return None;} weight=F::parse(&r[..byte_idx(r,i)]); rest=&r[byte_idx(r,i)..]; }
 else if let Some(r)=rest.strip_prefix(':'){ let mut i=0; let rc:Vec<char>=r.chars().collect(); while i<rc.len()&&rc[i].is_ascii_digit(){i+=1;} if i==0{return None;} dur=r[..i].parse().ok(); while i<rc.len()&&rc[i]=='.'{dots+=1;i+=1;} rest=&r[byte_idx(r,i)..]; }
 if rest.is_empty(){ return Some((weight,dur,dots,None,0)); }
 if (rest.starts_with('!')||rest.starts_with('*'))&&rest.len()>1&&rest[1..].chars().all(|c|c.is_ascii_digit()){ return Some((weight,dur,dots,Some(rest.chars().next().unwrap()),rest[1..].parse().ok()?)); }
 None
}
pub fn dir_tokenize(s:&str)->Vec<String>{
 let chars:Vec<char>=s.chars().collect(); let n=chars.len(); let mut out=vec![]; let mut i=0;
 while i<n{
   while i<n&&chars[i].is_whitespace(){i+=1;} if i>=n{break;}
   let start=i;
   // quoted?
   if chars[i]=='"'{ i+=1; while i<n&&chars[i]!='"'{ i+=if chars[i]=='\\'{2}else{1}; } if i<n{i+=1;} out.push(chars[start..i].iter().collect()); continue; }
   if chars[i]=='['{ let mut j=i; while j<n&&chars[j]!=']'{j+=1;} if j<n{j+=1;} out.push(chars[start..j].iter().collect()); i=j; continue; }
   while i<n&&!chars[i].is_whitespace(){ 
     if chars[i]=='"'{ i+=1; while i<n&&chars[i]!='"'{ i+=if chars[i]=='\\'{2}else{1}; } if i<n{i+=1;} }
     else {i+=1;}
   }
   out.push(chars[start..i].iter().collect());
 }
 out
}
// labeled / unlabeled lines
pub fn try_unlabeled(text:&str)->Option<(String,usize,Option<String>)>{
 let chars:Vec<char>=text.chars().collect(); let n=chars.len(); let mut i=0;
 while i<n&&chars[i].is_whitespace(){i+=1;}
 let start_num=i; while i<n&&chars[i].is_ascii_digit(){i+=1;}
 let number=if i>start_num{Some(chars[start_num..i].iter().collect())}else{None};
 while i<n&&chars[i].is_whitespace(){i+=1;}
 if i<n&&(chars[i]=='|'||(chars[i]==':'&&i+1<n&&chars[i+1]=='|')){ Some((chars[i..].iter().collect(),i,number)) } else {None}
}
pub fn try_labeled(text:&str)->Option<(String,String,usize,Option<String>)>{
 let chars:Vec<char>=text.chars().collect(); let n=chars.len(); let mut i=0;
 while i<n&&chars[i].is_whitespace(){i+=1;}
 if i>=n||!chars[i].is_ascii_alphabetic(){return None;}
 let start=i; i+=1;
 while i<n&&(chars[i].is_alphanumeric()||chars[i]=='_'||chars[i]=='-'){i+=1;}
 loop{
   if i<n&&chars[i]=='.'{
     let mut j=i+1; if j<n&&chars[j].is_ascii_alphanumeric(){ j+=1; while j<n&&(chars[j].is_alphanumeric()||chars[j]=='_'||chars[j]=='-'){j+=1;} i=j; continue; }
   }
   break;
 }
 let label:String=chars[start..i].iter().collect();
 while i<n&&chars[i].is_whitespace(){i+=1;}
 if i>=n||chars[i]!=':'{return None;}
 i+=1; while i<n&&chars[i].is_whitespace(){i+=1;}
 let num_start=i; while i<n&&chars[i].is_ascii_digit(){i+=1;}
 let number=if i>num_start{Some(chars[num_start..i].iter().collect::<String>())}else{None};
 while i<n&&chars[i].is_whitespace(){i+=1;}
 if i<n&&(chars[i]=='|'||(chars[i]==':'&&i+1<n&&chars[i+1]=='|')){ Some((label,chars[i..].iter().collect(),i,number)) } else {None}
}