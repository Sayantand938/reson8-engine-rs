use rsn::convert::Converter;
use std::process::exit;

fn print_help(){
 eprintln!("rsn - RSN tools\n\nUSAGE:\n  rsn midi <input.rsn> [-o out.mid] [--check]\n  rsn abc <input.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]\n  rsn ly <input.rsn> [-o out.ly] [--paper a4|a5|letter]\n  rsn pdf <input.rsn> [-o out.pdf]              (not yet ported)\n  rsn audio <input.rsn> [-o out.wav] [--impl sfizz|fluidsynth]  (not yet ported)\n");
}
fn parse_args(args:&[String])->(Vec<String>,Option<String>,bool,Option<String>){
 let mut pos=vec![]; let mut out=None; let mut check=false; let mut impl_arg=None;
 let mut i=0;
 while i<args.len(){
   match args[i].as_str(){
     "-o"|"--output"=>{ i+=1; if i<args.len(){ out=Some(args[i].clone()); } }
     "--check"=>{ check=true; }
     "--impl"=>{ i+=1; if i<args.len(){ impl_arg=Some(args[i].clone()); } }
     s if s.starts_with("--output=")=>{ out=Some(s["--output=".len()..].to_string()); }
     s if s.starts_with("--impl=")=>{ impl_arg=Some(s["--impl=".len()..].to_string()); }
     "-h"|"--help"=>{ print_help(); exit(0); }
     s=>pos.push(s.to_string()),
   }
   i+=1;
 }
 (pos,out,check,impl_arg)
}
fn stub(cmd:&str)->i32{ eprintln!("rsn {}: not yet ported",cmd); 1 }
fn main(){
 let args:Vec<String>=std::env::args().collect();
 if args.len()<2{ print_help(); exit(2); }
 let cmd=args[1].as_str();
 match cmd{
   "midi"=>{ exit(run_midi(&args[2..])); }
   "abc"=>{ exit(run_abc(&args[2..])); }
   "ly"=>{ exit(run_ly(&args[2..])); }
   "pdf"=>{ let (pos,out,_,_)=parse_args(&args[2..]);
     if pos.is_empty(){ eprintln!("rsn pdf: missing input"); exit(2); }
     // Structure intended: render .ly (currently stub), then shell to lilypond:
     //   let ly = <output .ly or temp>; Command::new("lilypond").arg("-o").arg(out).arg(ly)
     // Until ly exists, report not yet ported (no lilypond invocation).
     let _=out; exit(stub("pdf")); }
   "audio"=>{ let (pos,out,_,impl_arg)=parse_args(&args[2..]);
     if pos.is_empty(){ eprintln!("rsn audio: missing input"); exit(2); }
     // Intended: render .mid (via midi), then shell to sfizz/fluidsynth:
     //   Command::new(impl_arg.unwrap_or("fluidsynth"))...
     let _=(out,impl_arg); exit(stub("audio")); }
   "-h"|"--help"|"help"=>{ print_help(); }
   _=>{ eprintln!("rsn: unknown subcommand {:?}",cmd); print_help(); exit(2); }
 }
}

fn strerror(e:&std::io::Error)->String{
 use std::io::ErrorKind;
 match e.kind(){
   ErrorKind::NotFound=>"No such file or directory".to_string(),
   ErrorKind::PermissionDenied=>"Permission denied".to_string(),
   ErrorKind::AlreadyExists=>"File exists".to_string(),
   _=>e.to_string(),
 }
}
fn run_ly(args:&[String])->i32{
 let mut pos:Vec<String>=vec![];
 let mut out:Option<String>=None;
 let mut paper="a4".to_string();
 let mut i=0;
 while i<args.len(){
   match args[i].as_str(){
     "-o"|"--output"=>{ i+=1; if i<args.len(){ out=Some(args[i].clone()); } else { eprintln!("rsn ly: argument -o/--output: expected one argument"); return 2; } }
     "--paper"=>{ i+=1; if i<args.len(){ paper=args[i].clone(); } else { eprintln!("rsn ly: argument --paper: expected one argument"); return 2; } }
     s if s.starts_with("--output=")=>{ out=Some(s["--output=".len()..].to_string()); }
     s if s.starts_with("--paper=")=>{ paper=s["--paper=".len()..].to_string(); }
     "-h"|"--help"=>{ print_help(); return 0; }
     s if s.starts_with('-') && s.len()>1 =>{ eprintln!("rsn ly: error: unrecognized arguments: {}", s); return 2; }
     s=>pos.push(s.to_string()),
   }
   i+=1;
 }
 if pos.is_empty(){ eprintln!("rsn ly: missing input"); return 2; }
 if pos.len()>1{ eprintln!("rsn ly: error: unrecognized arguments: {}", pos[1..].join(" ")); return 2; }
 if !["a4","a5","letter","screen"].contains(&paper.as_str()){
   eprintln!("rsn ly: error: argument --paper: invalid choice: '{}' (choose from 'a4', 'a5', 'letter', 'screen')", paper);
   return 2;
 }
 let input=&pos[0];
 let (ly_text,warnings)=match rsn::ly::convert(input,&paper){
   Ok(v)=>v,
   Err(rsn::ly::LyError::Rsn(e))=>{
     if e.code=="IO"{ eprintln!("{}: {}",input,e.message); return 2; }
     eprintln!("{}",e.format()); return 1;
   }
   Err(rsn::ly::LyError::BadPaper(m))=>{ eprintln!("{}",m); return 2; }
 };
 for w in &warnings{ eprintln!("{}",w); }
 let outpath=out.unwrap_or_else(||format!("{}.ly",strip_ext(input)));
 match std::fs::write(&outpath,&ly_text){
   Ok(_)=>{ println!("Wrote {}",outpath); 0 }
   Err(e)=>{ eprintln!("{}: cannot write the LilyPond file: {}",outpath,strerror(&e)); 2 }
 }
}
fn run_abc(args:&[String])->i32{
 let mut pos:Vec<String>=vec![];
 let mut out:Option<String>=None;
 let mut tune:Option<String>=None;
 let mut midi=false; let mut stdout_flag=false;
 let mut i=0;
 while i<args.len(){
   match args[i].as_str(){
     "-o"|"--output"=>{ i+=1; if i<args.len(){ out=Some(args[i].clone()); } }
     "--tune"=>{ i+=1; if i<args.len(){ tune=Some(args[i].clone()); } }
     "--midi"=>{ midi=true; }
     "--stdout"=>{ stdout_flag=true; }
     "-h"|"--help"=>{ print_help(); return 0; }
     s if s.starts_with("--output=")=>{ out=Some(s["--output=".len()..].to_string()); }
     s if s.starts_with("--tune=")=>{ tune=Some(s["--tune=".len()..].to_string()); }
     s=>pos.push(s.to_string()),
   }
   i+=1;
 }
 if pos.is_empty(){ eprintln!("rsn abc: missing input"); return 2; }
 let input=pos[0].clone();
 let text=match std::fs::read(&input){
   Ok(bytes)=>String::from_utf8_lossy(&bytes).to_string(),
   Err(e)=>{
     use std::io::ErrorKind;
     let msg=match e.kind(){
       ErrorKind::NotFound=>format!("[Errno 2] No such file or directory: '{}'",input),
       ErrorKind::PermissionDenied=>format!("[Errno 13] Permission denied: '{}'",input),
       _=>format!("{}",e),
     };
     eprintln!("{}: {}",input,msg); return 2;
   }
 };
 let tunes=rsn::abc::convert_abc(&text,&input,tune.as_deref());
 if tunes.is_empty(){
   if let Some(t)=&tune{ eprintln!("{}: no tunes found with X:{}",input,t); } else { eprintln!("{}: no tunes found",input); }
   return 1;
 }
 let mut status=0;
 let base_src=out.clone().unwrap_or_else(||input.clone());
 let base=strip_ext(&base_src);
 let numbers:Vec<String>=tunes.iter().map(|t|t.number.clone()).collect();
 let names=rsn::abc::output_names(&base,&numbers);
 for (k,t) in tunes.iter().enumerate(){
   for w in &t.warnings{ eprintln!("{}",w); }
   if stdout_flag{
     print!("{}",t.rsn);
     if k+1<tunes.len(){ println!(); }
     continue;
   }
   let outpath=names[k].clone();
   if tunes.len()>1 && outpath!=format!("{}-{}.rsn",base,t.number){
     eprintln!("{}: warning: X:{} is repeated or not usable in a file name; written to {}",input,t.number,outpath);
   }
   if let Err(e)=std::fs::write(&outpath,&t.rsn){ eprintln!("{}: {}",outpath,e); return 2; }
   let mut msg=format!("Wrote {}: {}",outpath,t.title);
   if midi{
     match Converter::from_path(&outpath){
       Ok(mut conv)=>{
         match conv.convert(){
           Ok(data)=>{
             let mid=format!("{}.mid",strip_ext(&outpath));
             match std::fs::write(&mid,&data){
               Ok(_)=>{ msg+=&format!(" -> {} ({} notes)",mid,conv.stats_notes); }
               Err(e)=>{ eprintln!("{}: {}",mid,e); status=1; }
             }
           }
           Err(e)=>{ eprintln!("{}",e.format()); status=1; }
         }
       }
       Err(e)=>{ if e.code=="IO"{ eprintln!("{}: {}",outpath,e.message); } else { eprintln!("{}",e.format()); } status=1; }
     }
   }
   println!("{}",msg);
 }
 status
}
fn strip_ext(p:&str)->String{
 let slash=p.rfind('/').map(|x|x+1).unwrap_or(0);
 match p[slash..].rfind('.'){
   Some(d) if d>0=>p[..slash+d].to_string(),
   _=>p.to_string(),
 }
}
fn run_midi(args:&[String])->i32{
 let (pos,out,check,_)=parse_args(args);
 if pos.is_empty(){ eprintln!("rsn midi: missing input"); return 2; }
 let input=&pos[0];
 let mut conv=match Converter::from_path(input){ Ok(c)=>c, Err(e)=>{ if e.code=="IO"{ eprintln!("{}: {}",input,e.message); return 2; } eprintln!("{}",e.format()); return 1; } };
 let data=match conv.convert(){ Ok(d)=>d, Err(e)=>{ eprintln!("{}",e.format()); return 1; } };
 for w in &conv.warnings{ eprintln!("{}",w); }
 let summary=format!("{} notes, {} bars played ({} written), {:.1} s",conv.stats_notes,conv.stats_bars_played,conv.stats_bars_written,conv.stats_seconds);
 if check{ println!("{}: valid; {}",input,summary); return 0; }
 let outpath=out.unwrap_or_else(||{
   let p=std::path::Path::new(input); let stem=p.file_stem().map(|s|s.to_string_lossy().to_string()).unwrap_or_else(||"song".to_string());
   let dir=p.parent().map(|d|d.to_path_buf()).unwrap_or_default(); dir.join(format!("{}.mid",stem)).to_string_lossy().to_string()
 });
 match std::fs::write(&outpath,&data){ Ok(_)=>{ println!("Wrote {}: {}",outpath,summary); 0 } Err(e)=>{ eprintln!("{}: cannot write the MIDI file: {}",outpath,e); 2 } }
}