use rsn::convert::Converter;
use std::process::exit;

fn print_help(){
 eprintln!("rsn - RSN tools\n\nUSAGE:\n  rsn midi <input.rsn> [-o out.mid] [--check]\n  rsn abc <input.abc> [-o out.rsn] [--check]   (not yet ported)\n  rsn ly <input.rsn> [-o out.ly] [--check]      (not yet ported)\n  rsn pdf <input.rsn> [-o out.pdf]              (not yet ported)\n  rsn audio <input.rsn> [-o out.wav] [--impl sfizz|fluidsynth]  (not yet ported)\n");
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
   "abc"=>{ let (pos,_,_,_)=parse_args(&args[2..]); if pos.is_empty(){ eprintln!("rsn abc: missing input"); exit(2);} exit(stub("abc")); }
   "ly"=>{ let (pos,_,_,_)=parse_args(&args[2..]); if pos.is_empty(){ eprintln!("rsn ly: missing input"); exit(2);} exit(stub("ly")); }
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