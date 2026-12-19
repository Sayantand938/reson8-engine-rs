use rsn::convert::Converter;
use std::process::exit;

fn print_help(){
 eprintln!("rsn - RSN tools\n\nUSAGE:\n  rsn midi <input.rsn> [-o out.mid] [--check]\n  rsn abc <input.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]\n  rsn ly <input.rsn> [-o out.ly] [--paper a4|a5|letter]\n  rsn pdf <input.rsn> [-o out.pdf] [--png] [--paper a4|a5|letter]\n  rsn audio <input.rsn> [-o out.wav] [--soundfont file.sfz|file.sf2] [--impl sfizz|fluidsynth] [--stems-dir DIR [--by-staff] [--stem-names auto|part-id] [--soundfont-for PART=PATH ...]]\n");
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
fn main(){
 let args:Vec<String>=std::env::args().collect();
 if args.len()<2{ print_help(); exit(2); }
 let cmd=args[1].as_str();
 match cmd{
   "midi"=>{ exit(run_midi(&args[2..])); }
   "abc"=>{ exit(run_abc(&args[2..])); }
   "ly"=>{ exit(run_ly(&args[2..])); }
   "pdf"=>{ exit(run_pdf(&args[2..])); }
   "audio"=>{ exit(run_audio(&args[2..])); }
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
fn which(prog: &str) -> Option<std::path::PathBuf> {
    let pathvar = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&pathvar) {
        let cand = dir.join(prog);
        if is_executable_file(&cand) { return Some(cand); }
    }
    None
}
#[cfg(unix)]
fn is_executable_file(p: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}
#[cfg(not(unix))]
fn is_executable_file(p: &std::path::Path) -> bool {
    std::fs::metadata(p).map(|m| m.is_file()).unwrap_or(false)
}

fn make_temp_dir(prefix: &str) -> std::io::Result<std::path::PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{}-{}-{}", prefix, std::process::id(), nanos));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn tail_lines(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

fn combined_output(o: &std::process::Output) -> String {
    let mut s = String::from_utf8_lossy(&o.stdout).to_string();
    s.push_str(&String::from_utf8_lossy(&o.stderr));
    s
}

fn run_pdf(args: &[String]) -> i32 {
    let mut pos: Vec<String> = vec![];
    let mut out: Option<String> = None;
    let mut paper = "a4".to_string();
    let mut png = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => { i += 1; if i < args.len() { out = Some(args[i].clone()); } else { eprintln!("rsn pdf: argument -o/--output: expected one argument"); return 2; } }
            "--paper" => { i += 1; if i < args.len() { paper = args[i].clone(); } else { eprintln!("rsn pdf: argument --paper: expected one argument"); return 2; } }
            "--png" => { png = true; }
            s if s.starts_with("--output=") => { out = Some(s["--output=".len()..].to_string()); }
            s if s.starts_with("--paper=") => { paper = s["--paper=".len()..].to_string(); }
            "-h" | "--help" => { print_help(); return 0; }
            s if s.starts_with('-') && s.len() > 1 => { eprintln!("rsn pdf: error: unrecognized arguments: {}", s); return 2; }
            s => pos.push(s.to_string()),
        }
        i += 1;
    }
    if pos.is_empty() { eprintln!("rsn pdf: missing input"); return 2; }
    if pos.len() > 1 { eprintln!("rsn pdf: error: unrecognized arguments: {}", pos[1..].join(" ")); return 2; }
    if !["a4", "a5", "letter", "screen"].contains(&paper.as_str()) {
        eprintln!("rsn pdf: error: argument --paper: invalid choice: '{}' (choose from 'a4', 'a5', 'letter', 'screen')", paper);
        return 2;
    }
    let input = pos[0].clone();
    // Python checks for lilypond before converting (RuntimeError precedence).
    let lilypond = match which("lilypond") {
        Some(p) => p,
        None => {
            eprintln!("lilypond not found on PATH; install LilyPond (https://lilypond.org) to render PDFs, or use rsn ly to write the .ly file without it");
            return 1;
        }
    };
    let (ly_text, warnings) = match rsn::ly::convert(&input, &paper) {
        Ok(v) => v,
        Err(rsn::ly::LyError::Rsn(e)) => {
            if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
            eprintln!("{}", e.format()); return 1;
        }
        Err(rsn::ly::LyError::BadPaper(m)) => { eprintln!("{}", m); return 2; }
    };
    for w in &warnings { eprintln!("{}", w); }
    let output = out.unwrap_or_else(|| format!("{}.pdf", strip_ext(&input)));
    let out_path = std::path::Path::new(&output);
    let abs_out: std::path::PathBuf = if out_path.is_absolute() {
        out_path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(out_path)
    };
    let out_prefix = strip_ext(&abs_out.to_string_lossy());
    let stem = out_path.file_stem().map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "score".to_string());
    let td = match make_temp_dir("rsn2pdf") {
        Ok(d) => d,
        Err(e) => { eprintln!("{}: {}", input, e); return 2; }
    };
    let ly_path = td.join(format!("{}.ly", stem));
    if let Err(e) = std::fs::write(&ly_path, &ly_text) {
        let _ = std::fs::remove_dir_all(&td);
        eprintln!("{}: {}", input, e);
        return 2;
    }
    let pdf_path = format!("{}.pdf", out_prefix);
    let run = |extra: &[&str]| -> std::process::Output {
        let mut cmd = std::process::Command::new(&lilypond);
        for a in extra { cmd.arg(a); }
        cmd.arg("-o").arg(&out_prefix).arg(&ly_path);
        cmd.output().expect("failed to spawn lilypond")
    };
    let proc = run(&[]);
    let code = proc.status.code().unwrap_or(-1);
    if code != 0 || !std::path::Path::new(&pdf_path).is_file() {
        let tail = tail_lines(&combined_output(&proc), 30);
        if std::path::Path::new(&pdf_path).is_file() {
            let _ = std::fs::remove_file(&pdf_path);
        }
        let _ = std::fs::remove_dir_all(&td);
        eprintln!("lilypond failed for {} (exit {}):\n{}", input, code, tail);
        return 1;
    }
    if png {
        let proc2 = run(&["--png"]);
        let code2 = proc2.status.code().unwrap_or(-1);
        if code2 != 0 {
            let tail = tail_lines(&combined_output(&proc2), 30);
            let _ = std::fs::remove_dir_all(&td);
            eprintln!("lilypond --png failed for {} (exit {}):\n{}", input, code2, tail);
            return 1;
        }
    }
    let _ = std::fs::remove_dir_all(&td);
    println!("Wrote {}", output);
    0
}

enum Rend { Sfizz(std::path::PathBuf), Fluid(std::path::PathBuf) }
fn rend_name(r: &Rend) -> String {
    match r { Rend::Sfizz(p) | Rend::Fluid(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() }
}
fn resolve_renderer(impl_arg: Option<&str>, sf: &str) -> Result<Rend, (i32, String)> {
    let want_sfizz = match impl_arg {
        Some("sfizz") => true,
        Some("fluidsynth") => false,
        _ => sf.to_lowercase().ends_with(".sfz"),
    };
    if want_sfizz {
        match which("sfizz_render").or_else(|| which("sfizz")) {
            Some(p) => Ok(Rend::Sfizz(p)),
            None => Err((1, "rsn audio: sfizz_render not found on PATH; install sfizz_render (or fluidsynth with an .sf2 soundfont) to render audio".to_string())),
        }
    } else if sf.to_lowercase().ends_with(".sf2") || impl_arg == Some("fluidsynth") {
        match which("fluidsynth") {
            Some(p) => Ok(Rend::Fluid(p)),
            None => Err((1, "rsn audio: fluidsynth not found on PATH; install fluidsynth to render audio".to_string())),
        }
    } else {
        Err((2, format!("rsn audio: cannot infer a renderer for soundfont {:?}; pass --impl sfizz (for .sfz) or --impl fluidsynth (for .sf2)", sf)))
    }
}
fn render_wav(rend: &Rend, sf: &str, mid_path: &std::path::Path, outpath: &std::path::Path) -> std::io::Result<std::process::Output> {
    match rend {
        Rend::Sfizz(bin) => std::process::Command::new(bin)
            .arg("--sfz").arg(sf)
            .arg("--midi").arg(mid_path)
            .arg("--wav").arg(outpath)
            .output(),
        Rend::Fluid(bin) => std::process::Command::new(bin)
            .arg("-ni")
            .arg("-F").arg(outpath)
            .arg(sf)
            .arg(mid_path)
            .output(),
    }
}
fn sanitize_stem_name(s: &str) -> String {
    let mut out: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect();
    while out.starts_with('.') { out.remove(0); }
    if out.is_empty() { out = "stem".to_string(); }
    out
}
fn run_audio(args: &[String]) -> i32 {
    let mut pos: Vec<String> = vec![];
    let mut out: Option<String> = None;
    let mut impl_arg: Option<String> = None;
    let mut soundfont: Option<String> = None;
    let mut stems_dir: Option<String> = None;
    let mut by_staff = false;
    let mut stem_names = "auto".to_string();
    let mut sf_overrides_raw: Vec<String> = vec![];
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => { i += 1; if i < args.len() { out = Some(args[i].clone()); } else { eprintln!("rsn audio: argument -o/--output: expected one argument"); return 2; } }
            "--impl" => { i += 1; if i < args.len() { impl_arg = Some(args[i].clone()); } }
            "--soundfont" => { i += 1; if i < args.len() { soundfont = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --soundfont: expected one argument"); return 2; } }
            "--stems-dir" => { i += 1; if i < args.len() { stems_dir = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --stems-dir: expected one argument"); return 2; } }
            "--stem-names" => { i += 1; if i < args.len() { stem_names = args[i].clone(); } else { eprintln!("rsn audio: argument --stem-names: expected one argument"); return 2; } }
            "--soundfont-for" => { i += 1; if i < args.len() { sf_overrides_raw.push(args[i].clone()); } else { eprintln!("rsn audio: argument --soundfont-for: expected one argument"); return 2; } }
            "--by-staff" => { by_staff = true; }
            s if s.starts_with("--output=") => { out = Some(s["--output=".len()..].to_string()); }
            s if s.starts_with("--impl=") => { impl_arg = Some(s["--impl=".len()..].to_string()); }
            s if s.starts_with("--soundfont=") => { soundfont = Some(s["--soundfont=".len()..].to_string()); }
            s if s.starts_with("--stems-dir=") => { stems_dir = Some(s["--stems-dir=".len()..].to_string()); }
            s if s.starts_with("--stem-names=") => { stem_names = s["--stem-names=".len()..].to_string(); }
            s if s.starts_with("--soundfont-for=") => { sf_overrides_raw.push(s["--soundfont-for=".len()..].to_string()); }
            "-h" | "--help" => { print_help(); return 0; }
            s if s.starts_with('-') && s.len() > 1 => { eprintln!("rsn audio: error: unrecognized arguments: {}", s); return 2; }
            s => pos.push(s.to_string()),
        }
        i += 1;
    }
    if pos.is_empty() { eprintln!("rsn audio: missing input"); return 2; }
    if pos.len() > 1 { eprintln!("rsn audio: error: unrecognized arguments: {}", pos[1..].join(" ")); return 2; }
    let input = pos[0].clone();
    if let Some(im) = &impl_arg {
        if im != "sfizz" && im != "fluidsynth" {
            eprintln!("rsn audio: error: argument --impl: invalid choice: '{}' (choose from 'sfizz', 'fluidsynth')", im);
            return 2;
        }
    }
    if stem_names != "auto" && stem_names != "part-id" {
        eprintln!("rsn audio: error: argument --stem-names: invalid choice: '{}' (choose from 'auto', 'part-id')", stem_names);
        return 2;
    }
    if by_staff && stem_names == "part-id" {
        eprintln!("rsn audio: error: --stem-names part-id cannot be combined with --by-staff (per-staff stems would collide); use --stem-names auto");
        return 2;
    }
    let mut sf_overrides: Vec<(String, String)> = vec![];
    for raw in &sf_overrides_raw {
        match raw.split_once('=') {
            Some((part, p)) if !part.is_empty() && !p.is_empty() => sf_overrides.push((part.to_string(), p.to_string())),
            _ => { eprintln!("rsn audio: error: argument --soundfont-for: expected PART=PATH, got {:?}", raw); return 2; }
        }
    }
    if stems_dir.is_some() && out.is_some() {
        eprintln!("rsn audio: error: -o/--output cannot be combined with --stems-dir (stems are written one file per stem into the stems directory)");
        return 2;
    }
    let sf = match &soundfont {
        Some(s) => s.clone(),
        None => {
            eprintln!("rsn audio: --soundfont <file.sfz|file.sf2> is required to render audio (no default soundfont is bundled); binaries on PATH: sfizz_render={}, fluidsynth={}",
                which("sfizz_render").is_some(), which("fluidsynth").is_some());
            return 2;
        }
    };
    if let Some(dir) = &stems_dir {
        return run_audio_stems(&input, dir, by_staff, &stem_names, &sf, &sf_overrides, impl_arg.as_deref());
    }
    if !sf_overrides.is_empty() {
        eprintln!("rsn audio: error: --soundfont-for only applies with --stems-dir");
        return 2;
    }
    let rend = match resolve_renderer(impl_arg.as_deref(), &sf) {
        Ok(r) => r,
        Err((code, msg)) => { eprintln!("{}", msg); return code; }
    };
    let rend_name = rend_name(&rend);
    if !std::path::Path::new(&sf).is_file() {
        eprintln!("{}: No such file or directory", sf);
        return 2;
    }
    // Render MIDI to a temp file.
    let mut conv = match Converter::from_path(&input) {
        Ok(c) => c,
        Err(e) => {
            if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
            eprintln!("{}", e.format()); return 1;
        }
    };
    let data = match conv.convert() {
        Ok(d) => d,
        Err(e) => { eprintln!("{}", e.format()); return 1; }
    };
    for w in &conv.warnings.clone() { eprintln!("{}", w); }
    let td = match make_temp_dir("rsnaudio") {
        Ok(d) => d,
        Err(e) => { eprintln!("{}: {}", input, e); return 2; }
    };
    let mid_path = td.join("score.mid");
    if let Err(e) = std::fs::write(&mid_path, &data) {
        let _ = std::fs::remove_dir_all(&td);
        eprintln!("{}: {}", input, e);
        return 2;
    }
    let outpath = out.unwrap_or_else(|| format!("{}.wav", strip_ext(&input)));
    let proc = render_wav(&rend, &sf, &mid_path, std::path::Path::new(&outpath));
    let _ = std::fs::remove_dir_all(&td);
    match proc {
        Ok(o) => {
            let code = o.status.code().unwrap_or(-1);
            if code != 0 || !std::path::Path::new(&outpath).is_file() {
                let tail = tail_lines(&combined_output(&o), 30);
                eprintln!("{} failed for {} (exit {}):\n{}", rend_name, input, code, tail);
                return 1;
            }
            println!("Wrote {}", outpath);
            0
        }
        Err(e) => {
            eprintln!("rsn audio: {}: {}", rend_name, e);
            1
        }
    }
}
fn run_audio_stems(input: &str, dir: &str, by_staff: bool, stem_names: &str, default_sf: &str, sf_overrides: &[(String, String)], impl_arg: Option<&str>) -> i32 {
    let mut conv = match Converter::from_path(input) {
        Ok(c) => c,
        Err(e) => {
            if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
            eprintln!("{}", e.format()); return 1;
        }
    };
    let stems = match conv.convert_stems(by_staff) {
        Ok(s) => s,
        Err(e) => { eprintln!("{}", e.format()); return 1; }
    };
    for w in &conv.warnings.clone() { eprintln!("{}", w); }
    // Validate --soundfont-for parts before rendering anything.
    let mut known_parts: Vec<String> = vec![];
    for (info, _) in &stems { if !known_parts.contains(&info.part_id) { known_parts.push(info.part_id.clone()); } }
    for (part, _) in sf_overrides {
        if !known_parts.contains(part) {
            eprintln!("rsn audio: error: --soundfont-for: unknown part {:?} (known parts: {})", part, known_parts.join(", "));
            return 2;
        }
    }
    let font_for = |part_id: &str| -> String {
        let mut font = default_sf.to_string();
        for (p, path) in sf_overrides { if p == part_id { font = path.clone(); } }
        font
    };
    // Resolve a renderer per distinct soundfont used, and check the files exist.
    let mut fonts: Vec<String> = vec![];
    for (info, _) in &stems { let f = font_for(&info.part_id); if !fonts.contains(&f) { fonts.push(f); } }
    let mut rends: Vec<(String, Rend)> = vec![];
    for f in &fonts {
        match resolve_renderer(impl_arg, f) {
            Ok(r) => rends.push((f.clone(), r)),
            Err((code, msg)) => { eprintln!("{}", msg); return code; }
        }
        if !std::path::Path::new(f).is_file() {
            eprintln!("{}: No such file or directory", f);
            return 2;
        }
    }
    let rend_for = |f: &str| -> &Rend { &rends.iter().find(|(x, _)| x == f).unwrap().1 };
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("{}: {}", dir, e);
        return 2;
    }
    let td = match make_temp_dir("rsnaudiostems") {
        Ok(d) => d,
        Err(e) => { eprintln!("{}: {}", input, e); return 2; }
    };
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (idx, (info, midi)) in stems.iter().enumerate() {
        let base_raw = if stem_names == "part-id" {
            info.part_id.clone()
        } else if by_staff {
            let suffix = match &info.staff_id {
                Some(sid) => sid.strip_prefix(&format!("{}.", info.part_id)).unwrap_or(sid.as_str()).to_string(),
                None => info.part_id.clone(),
            };
            format!("{}-{}", info.part_id, suffix)
        } else {
            info.part_id.clone()
        };
        let mut base = sanitize_stem_name(&base_raw);
        if used_names.contains(&base) {
            let mut n = 2;
            loop {
                let cand = format!("{}-{}", base, n);
                if !used_names.contains(&cand) { base = cand; break; }
                n += 1;
            }
        }
        used_names.insert(base.clone());
        let wav_path = std::path::Path::new(dir).join(format!("{}.wav", base));
        let mid_path = td.join(format!("stem{}.mid", idx));
        if let Err(e) = std::fs::write(&mid_path, midi) {
            let _ = std::fs::remove_dir_all(&td);
            eprintln!("{}: {}", input, e);
            return 2;
        }
        let font = font_for(&info.part_id);
        let rend = rend_for(&font);
        match render_wav(rend, &font, &mid_path, &wav_path) {
            Ok(o) => {
                let code = o.status.code().unwrap_or(-1);
                if code != 0 || !wav_path.is_file() {
                    let tail = tail_lines(&combined_output(&o), 30);
                    let _ = std::fs::remove_dir_all(&td);
                    eprintln!("{} failed for {} (stem {} , exit {}):\n{}", rend_name(rend), input, base, code, tail);
                    return 1;
                }
            }
            Err(e) => {
                let _ = std::fs::remove_dir_all(&td);
                eprintln!("rsn audio: {}: {}", rend_name(rend), e);
                return 1;
            }
        }
        let bytes = std::fs::metadata(&wav_path).map(|m| m.len()).unwrap_or(0);
        println!("stem\t{}\tnotes={}\twav={}\tbytes={}", base, info.notes, wav_path.to_string_lossy(), bytes);
    }
    let _ = std::fs::remove_dir_all(&td);
    0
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