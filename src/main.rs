use rsn::convert::Converter;
use std::process::exit;

fn print_help(){
 eprintln!("rsn - RSN tools\n\nUSAGE:\n  rsn midi <input.rsn> [-o out.mid] [--check] [--realize-chords]\n  rsn abc <input.abc> [-o out.rsn] [--tune N] [--midi] [--stdout]\n  rsn ly <input.rsn> [-o out.ly] [--paper a4|a5|letter]\n  rsn pdf <input.rsn> [-o out.pdf] [--png] [--paper a4|a5|letter]\n  rsn audio <input.rsn> [-o out.wav] [--soundfont plugin.vst3] [--impl vst] [--reverb WET] [--loudnorm LUFS] [--config FILE] [--realize-chords] [--stems-dir DIR [--by-staff] [--stem-names auto|part-id] [--soundfont-for PART=PATH ...] [--impl-for PART=ENGINE ...] [--gain-for PART=GAIN ...] [--mix-out FILE]]\n  rsn transcribe <audio> --slug SLUG [--out-root DIR] [--sheetsage2 PATH] [--python PATH] [--max-seconds N] [--device cpu|cuda] [--threads N] [--force]\n  rsn pipeline <audio> --slug SLUG [--out-root DIR] [--sheetsage2 PATH] [--python PATH] [--max-seconds N] [--device cpu|cuda] [--threads N] [--force] [--skip-pdf] [--skip-audio] [--soundfont PATH] [--soundfont-for PART=PATH ...] [--impl vst] [--config FILE] [--impl-for PART=ENGINE ...] [--gain-for PART=GAIN ...] [--mix-out FILE] [--by-staff]\n  rsn renumber <input.rsn> [-o out.rsn]\n");
}
fn parse_args(args:&[String])->(Vec<String>,Option<String>,bool,Option<String>,bool){
 let mut pos=vec![]; let mut out=None; let mut check=false; let mut impl_arg=None; let mut realize_chords=false;
 let mut i=0;
 while i<args.len(){
   match args[i].as_str(){
     "-o"|"--output"=>{ i+=1; if i<args.len(){ out=Some(args[i].clone()); } }
     "--check"=>{ check=true; }
     "--realize-chords"=>{ realize_chords=true; }
     "--impl"=>{ i+=1; if i<args.len(){ impl_arg=Some(args[i].clone()); } }
     s if s.starts_with("--output=")=>{ out=Some(s["--output=".len()..].to_string()); }
     s if s.starts_with("--impl=")=>{ impl_arg=Some(s["--impl=".len()..].to_string()); }
     "-h"|"--help"=>{ print_help(); exit(0); }
     s=>pos.push(s.to_string()),
   }
   i+=1;
 }
 (pos,out,check,impl_arg,realize_chords)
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
   "transcribe"=>{ exit(run_transcribe(&args[2..])); }
   "pipeline"=>{ exit(run_pipeline(&args[2..])); }
   "renumber"=>{ exit(run_renumber(&args[2..])); }
   "--version"|"-V"|"version"=>{ println!("rsn {}", env!("CARGO_PKG_VERSION")); }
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
    let run = |extra: &[&str]| -> Option<std::process::Output> {
        let mut cmd = std::process::Command::new(&lilypond);
        for a in extra { cmd.arg(a); }
        cmd.arg("-o").arg(&out_prefix).arg(&ly_path);
        cmd.output().ok()
    };
    let proc = match run(&[]) {
        Some(p) => p,
        None => {
            let _ = std::fs::remove_dir_all(&td);
            eprintln!("lilypond failed to spawn for {}: {}", input, lilypond.display());
            return 1;
        }
    };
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
        let proc2 = match run(&["--png"]) {
            Some(p) => p,
            None => {
                let _ = std::fs::remove_dir_all(&td);
                eprintln!("lilypond failed to spawn for {}: {}", input, lilypond.display());
                return 1;
            }
        };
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

enum Rend { Vst(std::path::PathBuf, Option<String>) }
fn rend_name(r: &Rend) -> String {
    match r { Rend::Vst(p, _) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() }
}
struct StemRenderOpts {
    default_sf: Option<String>,
    sf_overrides: Vec<(String, String)>,
    impl_overrides: Vec<(String, String)>,
    gain_overrides: Vec<(String, f64)>,
    impl_arg: Option<String>,
    config: Option<rsn::audiocfg::AudioCfg>,
    mix_out: Option<String>,
    reverb: Option<f64>,
    loudnorm: Option<f64>,
}

fn header_val(fields: &std::collections::HashMap<String, String>, key: &str) -> Option<String> {
    fields.get(key).map(|v| {
        let t = v.trim();
        if t.len() >= 2
            && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
        {
            t[1..t.len() - 1].to_string()
        } else {
            t.to_string()
        }
    })
}

fn valid_impl(v: &str, ctx: &str) -> Result<String, (i32, String)> {
    if v == "vst" {
        Ok(v.to_string())
    } else {
        Err((2, format!("rsn audio: {}: invalid impl {:?} (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", ctx, v)))
    }
}

fn parse_gain(v: &str, ctx: &str) -> Result<f64, (i32, String)> {
    match v.trim().parse::<f64>() {
        Ok(g) if g.is_finite() && g >= 0.0 => Ok(g),
        _ => Err((2, format!("rsn audio: {}: invalid gain {:?} (expected a non-negative number)", ctx, v))),
    }
}

/// Resolve one stem's (soundfont, impl) from CLI > RSN header > global
/// config [parts] instrument > CLI base > global [defaults] > inference.

/// A config preset (Decent Sampler state) only applies to the plugin
/// it was authored for: the paired soundfont from the same profile /
/// [defaults], or any DecentSampler.vst3 bundle by name. Applying a
/// Decent state to a different plugin (e.g. sfizz via --soundfont)
/// fails loudly in the helper; applying none renders silence. A
/// preset without a paired soundfont applies unconditionally.
fn preset_paired_ok(font: &str, paired: Option<String>) -> bool {
    match paired {
        None => true,
        Some(p) => {
            let font_e = rsn::audiocfg::expand_home(font);
            let paired_e = rsn::audiocfg::expand_home(&p);
            if font_e == paired_e { return true; }
            let base = |s: &str| s.rsplit('/').next().unwrap_or(s).to_lowercase();
            base(&font_e) == base(&paired_e) && base(&font_e).contains("decentsampler")
        }
    }
}

fn resolve_stem_font_impl(
    part: &str,
    opts: &StemRenderOpts,
    fields: &std::collections::HashMap<String, String>,
) -> Result<(String, Option<String>, Option<String>), (i32, String)> {
    let cfg = opts.config.as_ref();
    let header_instrument = header_val(fields, &format!("audio.{}.instrument", part));
    let cfg_instrument = cfg.and_then(|c| c.part_instrument(part));
    let instrument_font = |name: &str, ctx: &str| -> Result<Option<String>, (i32, String)> {
        match cfg {
            Some(c) => Ok(c.instrument(name).1),
            None => Err((2, format!("rsn audio: {}: instrument {:?} needs a config file with [instruments.{}] (pass --config or set ~/.config/reson8/config.toml)", ctx, name, name))),
        }
    };
    // Font selection, tracking the source: an instrument profile's
    // impl only applies when that profile also supplied the font.
    // A font from an explicit layer (--soundfont-for, RSN header
    // soundfont, CLI --soundfont) falls through to extension
    // inference instead of inheriting some other profile's impl.
    let mut font_src = "";
    let mut font: Option<String> = opts
        .sf_overrides
        .iter()
        .rev()
        .find(|(p, _)| p == part)
        .map(|(_, v)| v.clone());
    if font.is_some() { font_src = "explicit"; }
    if font.is_none() {
        if let Some(f) = header_val(fields, &format!("audio.{}.soundfont", part)).map(|v| rsn::audiocfg::expand_home(&v)) {
            font = Some(f);
            font_src = "explicit";
        }
    }
    if font.is_none() {
        if let Some(name) = &header_instrument {
            // Surface unknown-instrument errors here (as before).
            font = instrument_font(name, &format!("audio.{}.instrument", part))?;
            if font.is_some() { font_src = "header-instrument"; }
        }
    }
    if font.is_none() {
        if let Some(f) = &opts.default_sf {
            font = Some(f.clone());
            font_src = "explicit";
        }
    }
    if font.is_none() {
        if let Some(name) = &cfg_instrument {
            if let Some(c) = cfg {
                font = c.instrument(name).1;
                if font.is_some() { font_src = "cfg-instrument"; }
            }
        }
    }
    if font.is_none() {
        font = cfg.and_then(|c| c.defaults_soundfont());
        if font.is_some() { font_src = "defaults"; }
    }
    let font = match font {
        Some(f) => f,
        None => {
            return Err((2, "rsn audio: --soundfont <plugin.vst3> is required to render audio (or set audio.soundfont in the RSN header, or defaults.soundfont/parts in ~/.config/reson8/config.toml; see --config)".to_string()))
        }
    };
    let header_instrument_impl = if font_src == "header-instrument" {
        match &header_instrument {
            Some(name) => cfg.and_then(|c| c.instrument(name).0),
            None => None,
        }
    } else { None };
    let cfg_instrument_impl = if font_src == "cfg-instrument" {
        match &cfg_instrument {
            Some(name) => cfg.and_then(|c| c.instrument(name).0),
            None => None,
        }
    } else { None };
    let impl_found: Option<String> = opts
        .impl_overrides
        .iter()
        .rev()
        .find(|(p, _)| p == part)
        .map(|(_, v)| v.clone())
        .or_else(|| header_val(fields, &format!("audio.{}.impl", part)))
        .or_else(|| header_instrument_impl)
        .or_else(|| opts.impl_arg.clone())
        .or_else(|| cfg_instrument_impl)
        .or_else(|| cfg.and_then(|c| c.defaults_impl()));
    let impl_resolved = match impl_found {
        Some(v) => Some(valid_impl(&v, &format!("audio config for part {:?}", part))?),
        None => None,
    };
    // Preset resolution is independent of where the font came from:
    // an explicit --soundfont must not suppress the preset (that
    // renders the plugin's empty default patch silently).
    let preset = header_val(fields, &format!("audio.{}.preset", part))
        .or_else(|| header_instrument.as_ref().and_then(|n| cfg.and_then(|c| if preset_paired_ok(&font, c.instrument(n).1) { c.instrument_preset(n) } else { None })))
        .or_else(|| cfg_instrument.as_ref().and_then(|n| cfg.and_then(|c| if preset_paired_ok(&font, c.instrument(n).1) { c.instrument_preset(n) } else { None })))
        .or_else(|| cfg.and_then(|c| if preset_paired_ok(&font, c.defaults_soundfont()) { c.defaults_preset() } else { None }));
    Ok((font, impl_resolved, preset))
}
fn resolve_stem_gain(
    part: &str,
    opts: &StemRenderOpts,
    fields: &std::collections::HashMap<String, String>,
) -> Result<f64, (i32, String)> {
    if let Some((_, g)) = opts.gain_overrides.iter().rev().find(|(p, _)| p == part) {
        return Ok(*g);
    }
    if let Some(v) = header_val(fields, &format!("audio.{}.gain", part)) {
        return parse_gain(&v, &format!("audio.{}.gain", part));
    }
    if let Some(cfg) = opts.config.as_ref() {
        if let Some(raw) = cfg.part_gain_raw(part) {
            return parse_gain(&raw, &format!("{}: gains.{}", cfg.source.display(), part));
        }
        let instrument = header_val(fields, &format!("audio.{}.instrument", part))
            .or_else(|| cfg.part_instrument(part));
        if let Some(name) = instrument {
            if let Some(g) = cfg.instrument_gain(&name) {
                if g.is_finite() && g >= 0.0 {
                    return Ok(g);
                }
            }
        }
    }
    Ok(1.0)
}

fn find_vst_helper() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("RSN_VST_RENDER") {
        if !p.is_empty() { return Some(std::path::PathBuf::from(rsn::audiocfg::expand_home(&p))); }
    }
    let exe_name = if cfg!(windows) { "rsn-vst-render.exe" } else { "rsn-vst-render" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join(exe_name);
            if cand.is_file() { return Some(cand); }
        }
    }
    which(exe_name)
}
fn resolve_renderer(impl_arg: Option<&str>, sf: &str, preset: Option<&str>) -> Result<Rend, (i32, String)> {
    if let Some(v) = impl_arg {
        if v != "vst" {
            return Err((2, format!("rsn audio: invalid impl {:?} (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", v)));
        }
    }
    if impl_arg == Some("vst") || (impl_arg.is_none() && sf.to_lowercase().ends_with(".vst3")) {
        return match find_vst_helper() {
            Some(p) => Ok(Rend::Vst(p, preset.map(|s| s.to_string()))),
            None => Err((1, "rsn audio: VST rendering needs the rsn-vst-render helper (build rsn with --features vst, put rsn-vst-render next to the rsn binary or on PATH, or set RSN_VST_RENDER)".to_string())),
        };
    }
    let lower = sf.to_lowercase();
    if lower.ends_with(".sfz") || lower.ends_with(".sf2") || lower.ends_with(".vst3") {
        Err((2, format!("rsn audio: only .vst3 plugins are supported now (sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst with a .vst3 plugin); got soundfont {:?}", sf)))
    } else {
        Err((2, format!("rsn audio: cannot infer a renderer for soundfont {:?}; only .vst3 plugins are supported now — pass --impl vst with a .vst3 plugin (sfizz/fluidsynth rendering was removed)", sf)))
    }
}
fn render_wav(rend: &Rend, sf: &str, mid_path: &std::path::Path, outpath: &std::path::Path) -> std::io::Result<std::process::Output> {
    match rend {
        Rend::Vst(bin, preset) => {
            let mut cmd = std::process::Command::new(bin);
            cmd.arg("--plugin").arg(sf)
                .arg("--midi").arg(mid_path)
                .arg("--wav").arg(outpath)
                .arg("--rate").arg("48000");
            if let Some(p) = preset { cmd.arg("--preset").arg(p); }
            cmd.output()
        },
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
    let mut realize_chords = false;
    let mut stem_names = "auto".to_string();
    let mut sf_overrides_raw: Vec<String> = vec![];
    let mut impl_overrides_raw: Vec<String> = vec![];
    let mut gain_overrides_raw: Vec<String> = vec![];
    let mut config_arg: Option<String> = None;
    let mut mix_out: Option<String> = None;
    let mut reverb_raw: Option<String> = None;
    let mut loudnorm_raw: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => { i += 1; if i < args.len() { out = Some(args[i].clone()); } else { eprintln!("rsn audio: argument -o/--output: expected one argument"); return 2; } }
            "--impl" => { i += 1; if i < args.len() { impl_arg = Some(args[i].clone()); } }
            "--soundfont" => { i += 1; if i < args.len() { soundfont = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --soundfont: expected one argument"); return 2; } }
            "--stems-dir" => { i += 1; if i < args.len() { stems_dir = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --stems-dir: expected one argument"); return 2; } }
            "--stem-names" => { i += 1; if i < args.len() { stem_names = args[i].clone(); } else { eprintln!("rsn audio: argument --stem-names: expected one argument"); return 2; } }
            "--soundfont-for" => { i += 1; if i < args.len() { sf_overrides_raw.push(args[i].clone()); } else { eprintln!("rsn audio: argument --soundfont-for: expected one argument"); return 2; } }
            "--impl-for" => { i += 1; if i < args.len() { impl_overrides_raw.push(args[i].clone()); } else { eprintln!("rsn audio: argument --impl-for: expected one argument"); return 2; } }
            "--gain-for" => { i += 1; if i < args.len() { gain_overrides_raw.push(args[i].clone()); } else { eprintln!("rsn audio: argument --gain-for: expected one argument"); return 2; } }
            "--config" => { i += 1; if i < args.len() { config_arg = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --config: expected one argument"); return 2; } }
            "--mix-out" => { i += 1; if i < args.len() { mix_out = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --mix-out: expected one argument"); return 2; } }
            "--reverb" => { i += 1; if i < args.len() { reverb_raw = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --reverb: expected one argument"); return 2; } }
            "--loudnorm" => { i += 1; if i < args.len() { loudnorm_raw = Some(args[i].clone()); } else { eprintln!("rsn audio: argument --loudnorm: expected one argument"); return 2; } }
            "--by-staff" => { by_staff = true; }
            "--realize-chords" => { realize_chords = true; }
            s if s.starts_with("--output=") => { out = Some(s["--output=".len()..].to_string()); }
            s if s.starts_with("--impl=") => { impl_arg = Some(s["--impl=".len()..].to_string()); }
            s if s.starts_with("--soundfont=") => { soundfont = Some(s["--soundfont=".len()..].to_string()); }
            s if s.starts_with("--stems-dir=") => { stems_dir = Some(s["--stems-dir=".len()..].to_string()); }
            s if s.starts_with("--stem-names=") => { stem_names = s["--stem-names=".len()..].to_string(); }
            s if s.starts_with("--soundfont-for=") => { sf_overrides_raw.push(s["--soundfont-for=".len()..].to_string()); }
            s if s.starts_with("--impl-for=") => { impl_overrides_raw.push(s["--impl-for=".len()..].to_string()); }
            s if s.starts_with("--gain-for=") => { gain_overrides_raw.push(s["--gain-for=".len()..].to_string()); }
            s if s.starts_with("--config=") => { config_arg = Some(s["--config=".len()..].to_string()); }
            s if s.starts_with("--mix-out=") => { mix_out = Some(s["--mix-out=".len()..].to_string()); }
            s if s.starts_with("--reverb=") => { reverb_raw = Some(s["--reverb=".len()..].to_string()); }
            s if s.starts_with("--loudnorm=") => { loudnorm_raw = Some(s["--loudnorm=".len()..].to_string()); }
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
        if im != "vst" {
            eprintln!("rsn audio: error: argument --impl: invalid choice: '{}' (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", im);
            return 2;
        }
    }
    let mut reverb_wet: Option<f64> = None;
    if let Some(v) = &reverb_raw {
        match v.trim().parse::<f64>() {
            Ok(x) if x.is_finite() && (0.0..=1.0).contains(&x) => reverb_wet = Some(x),
            _ => { eprintln!("rsn audio: error: argument --reverb: invalid value {:?} (expected a wet amount in 0..1, e.g. 0.3)", v); return 2; }
        }
    }
    let mut loudnorm_target: Option<f64> = None;
    if let Some(v) = &loudnorm_raw {
        match v.trim().parse::<f64>() {
            Ok(x) if x.is_finite() && (-36.0..=0.0).contains(&x) => loudnorm_target = Some(x),
            _ => { eprintln!("rsn audio: error: argument --loudnorm: invalid value {:?} (expected a LUFS target in -36..0, e.g. -14)", v); return 2; }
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
    let mut impl_overrides: Vec<(String, String)> = vec![];
    for raw in &impl_overrides_raw {
        match raw.split_once('=') {
            Some((part, eng)) if !part.is_empty() && !eng.is_empty() => {
                if eng != "vst" {
                    eprintln!("rsn audio: error: argument --impl-for: invalid choice: '{}' (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", eng);
                    return 2;
                }
                impl_overrides.push((part.to_string(), eng.to_string()));
            }
            _ => { eprintln!("rsn audio: error: argument --impl-for: expected PART=ENGINE, got {:?}", raw); return 2; }
        }
    }
    let mut gain_overrides: Vec<(String, f64)> = vec![];
    for raw in &gain_overrides_raw {
        match raw.split_once('=') {
            Some((part, g)) if !part.is_empty() && !g.is_empty() => {
                match parse_gain(g, &format!("--gain-for {}", part)) {
                    Ok(v) => gain_overrides.push((part.to_string(), v)),
                    Err((code, msg)) => { eprintln!("{}", msg); return code; }
                }
            }
            _ => { eprintln!("rsn audio: error: argument --gain-for: expected PART=GAIN, got {:?}", raw); return 2; }
        }
    }
    if stems_dir.is_some() && out.is_some() {
        eprintln!("rsn audio: error: -o/--output cannot be combined with --stems-dir (stems are written one file per stem into the stems directory)");
        return 2;
    }
    if mix_out.is_some() && stems_dir.is_none() {
        eprintln!("rsn audio: error: --mix-out only applies with --stems-dir (mix the rendered stems into one WAV)");
        return 2;
    }
    if (reverb_wet.is_some() || loudnorm_target.is_some()) && stems_dir.is_some() && mix_out.is_none() {
        eprintln!("rsn audio: error: --reverb/--loudnorm post-process the final mix and need --mix-out with --stems-dir (stems stay dry)");
        return 2;
    }
    let config = match rsn::audiocfg::load_config(config_arg.as_deref()) {
        Ok(c) => c,
        Err(msg) => { eprintln!("{}", msg); return 2; }
    };
    if let Some(dir) = &stems_dir {
        let opts = StemRenderOpts {
            default_sf: soundfont.clone(),
            sf_overrides,
            impl_overrides,
            gain_overrides,
            impl_arg: impl_arg.clone(),
            config,
            mix_out: mix_out.clone(),
            reverb: reverb_wet,
            loudnorm: loudnorm_target,
        };
        return run_audio_stems(&input, dir, by_staff, &stem_names, &opts, realize_chords);
    }
    if !sf_overrides.is_empty() {
        eprintln!("rsn audio: error: --soundfont-for only applies with --stems-dir");
        return 2;
    }
    if !impl_overrides.is_empty() {
        eprintln!("rsn audio: error: --impl-for only applies with --stems-dir");
        return 2;
    }
    if !gain_overrides.is_empty() {
        eprintln!("rsn audio: error: --gain-for only applies with --stems-dir");
        return 2;
    }
    // Single mix: load the converter first so RSN header audio.soundfont /
    // audio.impl can supply defaults when no flag/config font is given.
    let mut conv = match Converter::from_path(&input) {
        Ok(c) => c,
        Err(e) => {
            if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
            eprintln!("{}", e.format()); return 1;
        }
    };
    let fields = conv.fields.clone();
    let sf = match soundfont.clone()
        .or_else(|| header_val(&fields, "audio.soundfont").map(|v| rsn::audiocfg::expand_home(&v)))
        .or_else(|| config.as_ref().and_then(|c| c.defaults_soundfont()))
    {
        Some(s) => s,
        None => {
            eprintln!("rsn audio: --soundfont <plugin.vst3> is required to render audio (no default plugin is bundled; or set audio.soundfont in the RSN header or defaults.soundfont in ~/.config/reson8/config.toml, see --config); rsn-vst-render helper available: {}",
                find_vst_helper().is_some());
            return 2;
        }
    };
    let base_impl: Option<String> = match impl_arg.clone()
        .or_else(|| header_val(&fields, "audio.impl"))
        .or_else(|| config.as_ref().and_then(|c| c.defaults_impl()))
    {
        Some(v) => match valid_impl(&v, "audio.impl") {
            Ok(x) => Some(x),
            Err((code, msg)) => { eprintln!("{}", msg); return code; }
        },
        None => None,
    };
    // As in stem resolution: an explicit --soundfont supplies the
    // plugin, the config preset still applies (else silent render).
    let preset_single = header_val(&fields, "audio.preset")
        .or_else(|| config.as_ref().and_then(|c| if preset_paired_ok(&sf, c.defaults_soundfont()) { c.defaults_preset() } else { None }));
    let rend = match resolve_renderer(base_impl.as_deref(), &sf, preset_single.as_deref()) {
        Ok(r) => r,
        Err((code, msg)) => { eprintln!("{}", msg); return code; }
    };
    let rend_name = rend_name(&rend);
    if !std::path::Path::new(&sf).exists() {
        eprintln!("{}: No such file or directory", sf);
        return 2;
    }
    conv.realize_chords = realize_chords;    let data = match conv.convert() {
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
            if reverb_wet.is_some() || loudnorm_target.is_some() {
                if let Err(e) = rsn::post::apply_in_place(std::path::Path::new(&outpath), reverb_wet, loudnorm_target) {
                    eprintln!("{}", e);
                    return 1;
                }
                println!("post\t{}\treverb={:?} loudnorm={:?}", outpath, reverb_wet, loudnorm_target);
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
fn run_audio_stems(input: &str, dir: &str, by_staff: bool, stem_names: &str, opts: &StemRenderOpts, realize_chords: bool) -> i32 {
    let mut conv = match Converter::from_path(input) {
        Ok(c) => c,
        Err(e) => {
            if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
            eprintln!("{}", e.format()); return 1;
        }
    };
    let fields = conv.fields.clone();
    conv.realize_chords = realize_chords;
    let stems = match conv.convert_stems(by_staff) {
        Ok(s) => s,
        Err(e) => { eprintln!("{}", e.format()); return 1; }
    };
    for w in &conv.warnings.clone() { eprintln!("{}", w); }
    let mut known_parts: Vec<String> = vec![];
    for (info, _) in &stems { if !known_parts.contains(&info.part_id) { known_parts.push(info.part_id.clone()); } }
    for (part, _) in &opts.sf_overrides {
        if !known_parts.contains(part) {
            eprintln!("rsn audio: error: --soundfont-for: unknown part {:?} (known parts: {})", part, known_parts.join(", "));
            return 2;
        }
    }
    for (part, _) in &opts.impl_overrides {
        if !known_parts.contains(part) {
            eprintln!("rsn audio: error: --impl-for: unknown part {:?} (known parts: {})", part, known_parts.join(", "));
            return 2;
        }
    }
    for (part, _) in &opts.gain_overrides {
        if !known_parts.contains(part) {
            eprintln!("rsn audio: error: --gain-for: unknown part {:?} (known parts: {})", part, known_parts.join(", "));
            return 2;
        }
    }
    // RSN header audio.<part>.<setting> for a part that does not exist is a typo, not a silent ignore.
    let mut header_keys: Vec<&String> = fields.keys().collect();
    header_keys.sort();
    for key in header_keys {
        let comps: Vec<&str> = key.split('.').collect();
        if comps.len() == 3 && comps[0] == "audio" && !known_parts.contains(&comps[1].to_string()) {
            eprintln!("rsn audio: error: header {}: unknown part {:?} (known parts: {})", key, comps[1], known_parts.join(", "));
            return 2;
        }
    }
    // Resolve soundfont + engine per part, and gains per stem, before rendering.
    let mut resolved: std::collections::HashMap<String, (String, Option<String>, Option<String>)> = std::collections::HashMap::new();
    for info_part in stems.iter().map(|(i, _)| i.part_id.clone()) {
        if resolved.contains_key(&info_part) { continue; }
        match resolve_stem_font_impl(&info_part, opts, &fields) {
            Ok(v) => { resolved.insert(info_part, v); }
            Err((code, msg)) => { eprintln!("{}", msg); return code; }
        }
    }
    let mut gains: Vec<f64> = Vec::with_capacity(stems.len());
    for (info, _) in &stems {
        match resolve_stem_gain(&info.part_id, opts, &fields) {
            Ok(g) => gains.push(g),
            Err((code, msg)) => { eprintln!("{}", msg); return code; }
        }
    }
    let mut rends: Vec<((String, Option<String>, Option<String>), Rend)> = vec![];
    for key in resolved.values() {
        if rends.iter().any(|(k, _)| k == key) { continue; }
        match resolve_renderer(key.1.as_deref(), &key.0, key.2.as_deref()) {
            Ok(r) => rends.push((key.clone(), r)),
            Err((code, msg)) => { eprintln!("{}", msg); return code; }
        }
        if !std::path::Path::new(&key.0).exists() {
            eprintln!("{}: No such file or directory", key.0);
            return 2;
        }
    }
    let rend_for = |key: &(String, Option<String>, Option<String>)| -> &Rend { &rends.iter().find(|(k, _)| k == key).unwrap().1 };
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("{}: {}", dir, e);
        return 2;
    }
    let td = match make_temp_dir("rsnaudiostems") {
        Ok(d) => d,
        Err(e) => { eprintln!("{}: {}", input, e); return 2; }
    };
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut rendered: Vec<(std::path::PathBuf, String)> = vec![];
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
        let key = resolved.get(&info.part_id).unwrap();
        let rend = rend_for(key);
        let font = &key.0;
        match render_wav(rend, font, &mid_path, &wav_path) {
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
        rendered.push((wav_path, info.part_id.clone()));
    }
    let _ = std::fs::remove_dir_all(&td);
    if let Some(mix_out) = &opts.mix_out {
        let stems_for_mix: Vec<(std::path::PathBuf, f64)> = rendered
            .iter()
            .enumerate()
            .map(|(i, (p, _))| (p.clone(), gains[i]))
            .collect();
        match rsn::audiocfg::mix_wavs(&stems_for_mix, std::path::Path::new(mix_out)) {
            Ok(info) => {
                if info.scale < 1.0 {
                    eprintln!("rsn audio: warning: mix peak {:.4} exceeds 0.99; scaled by {:.4} to avoid clipping (lower a --gain-for/config gain to keep levels)", info.peak, info.scale);
                }
                if opts.reverb.is_some() || opts.loudnorm.is_some() {
                    if let Err(e) = rsn::post::apply_in_place(std::path::Path::new(mix_out), opts.reverb, opts.loudnorm) {
                        eprintln!("{}", e);
                        return 1;
                    }
                }
                println!("mix\t{}\tframes={}\tpeak={:.4}\tscale={:.4}", mix_out, info.frames, info.peak, info.scale);
                if opts.reverb.is_some() || opts.loudnorm.is_some() {
                    println!("post\t{}\treverb={:?} loudnorm={:?}", mix_out, opts.reverb, opts.loudnorm);
                }
            }
            Err(msg) => { eprintln!("{}", msg); return 1; }
        }
    }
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
fn write_text_atomic(path: &str, text: &str) -> std::io::Result<()> {
    // Python write_text: temp file beside the target, mode preserved, atomic replace.
    let p = std::path::Path::new(path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let dir = p.parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_path_buf()).unwrap_or_else(|| std::path::PathBuf::from("."));
    let stem = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "rsn".to_string());
    let tmp = dir.join(format!(".{}.tmp{}", stem, std::process::id()));
    std::fs::write(&tmp, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(p) {
            let mode = meta.permissions().mode() & 0o777;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode));
        }
    }
    std::fs::rename(&tmp, p)
}

fn run_renumber(args: &[String]) -> i32 {
    let mut pos: Vec<String> = vec![];
    let mut out: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                if i < args.len() { out = Some(args[i].clone()); } else { eprintln!("rsn renumber: argument -o/--output: expected one argument"); return 2; }
            }
            s if s.starts_with("--output=") => { out = Some(s["--output=".len()..].to_string()); }
            "-h" | "--help" => { print_help(); return 0; }
            s if s.starts_with('-') && s.len() > 1 => { eprintln!("rsn renumber: error: unrecognized arguments: {}", s); return 2; }
            s => pos.push(s.to_string()),
        }
        i += 1;
    }
    if pos.is_empty() { eprintln!("rsn renumber: missing input"); return 2; }
    if pos.len() > 1 { eprintln!("rsn renumber: error: unrecognized arguments: {}", pos[1..].join(" ")); return 2; }
    let input = pos[0].clone();
    let text = match std::fs::read_to_string(&input) {
        Ok(t) => t,
        Err(e) => { eprintln!("{}: {}", input, strerror(&e)); return 2; }
    };
    let fixed: String = if rsn::renumber::is_legacy(&text) {
        match rsn::renumber::renumber_text(&text) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}:{}:1 error RSN-E301: {}", input, e.line, e.message);
                return 1;
            }
        }
    } else {
        // RSN 1.0 has no explicit bar numbers (bars are positional), so
        // renumbering is the identity. Validate it like `midi --check`
        // would, and copy the bytes unchanged.
        let mut conv = match Converter::from_text(&input, &text) {
            Ok(c) => c,
            Err(e) => {
                if e.code == "IO" { eprintln!("{}: {}", input, e.message); return 2; }
                eprintln!("{}", e.format());
                return 1;
            }
        };
        if let Err(e) = conv.convert() {
            eprintln!("{}", e.format());
            return 1;
        }
        text.clone()
    };
    let dest = out.unwrap_or_else(|| input.clone());
    let in_place = dest == input;
    if in_place && fixed == text {
        return 0;
    }
    match write_text_atomic(&dest, &fixed) {
        Ok(()) => {
            println!("wrote {} ({} bytes)", dest, fixed.len());
            0
        }
        Err(e) => { eprintln!("{}: {}", dest, strerror(&e)); 2 }
    }
}
fn run_midi(args:&[String])->i32{
 let (pos,out,check,_,realize_chords)=parse_args(args);
 if pos.is_empty(){ eprintln!("rsn midi: missing input"); return 2; }
 let input=&pos[0];
 let mut conv=match Converter::from_path(input){ Ok(c)=>c, Err(e)=>{ if e.code=="IO"{ eprintln!("{}: {}",input,e.message); return 2; } eprintln!("{}",e.format()); return 1; } };
 conv.realize_chords=realize_chords;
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
// --- transcribe / pipeline -------------------------------------------------

#[derive(Clone)]
struct SlugOpts {
    audio: String,
    slug: String,
    out_root: std::path::PathBuf,
    sheetsage2_arg: Option<String>,
    python_arg: Option<String>,
    max_seconds: Option<String>,
    device: Option<String>,
    threads: Option<String>,
    force: bool,
    skip_pdf: bool,
    skip_audio: bool,
    soundfont: Option<String>,
    soundfont_for: Vec<(String, String)>,
    impl_arg: Option<String>,
    by_staff: bool,
    config_arg: Option<String>,
    impl_overrides: Vec<(String, String)>,
    gain_overrides: Vec<(String, f64)>,
    mix_out: Option<String>,
}

fn home_dir() -> std::path::PathBuf {
    if let Some(h) = std::env::var_os("HOME") {
        if !h.is_empty() { return std::path::PathBuf::from(h); }
    }
    std::path::PathBuf::from("/")
}

fn expand_tilde(s: &str) -> std::path::PathBuf {
    if s == "~" {
        home_dir()
    } else if let Some(rest) = s.strip_prefix("~/") {
        home_dir().join(rest)
    } else {
        std::path::PathBuf::from(s)
    }
}

fn default_out_root() -> std::path::PathBuf {
    home_dir().join("Projects").join("reson8-studio").join("songs")
}

fn resolve_sheetsage2(arg: &Option<String>) -> std::path::PathBuf {
    if let Some(a) = arg {
        if !a.is_empty() { return expand_tilde(a); }
    }
    if let Ok(v) = std::env::var("RSN_SHEETSAGE2") {
        if !v.is_empty() { return expand_tilde(&v); }
    }
    home_dir().join("Projects").join("sheetsage2-cpu")
}

fn resolve_python(arg: &Option<String>) -> String {
    if let Some(a) = arg {
        if !a.is_empty() { return a.clone(); }
    }
    if let Ok(v) = std::env::var("RSN_PYTHON") {
        if !v.is_empty() { return v; }
    }
    "python3".to_string()
}

fn slug_dir_of(opts: &SlugOpts) -> std::path::PathBuf {
    opts.out_root.join(&opts.slug)
}

fn parse_slug_args(args: &[String], cmd: &str, pipeline: bool) -> Result<SlugOpts, i32> {
    let mut pos: Vec<String> = vec![];
    let mut slug: Option<String> = None;
    let mut out_root: Option<String> = None;
    let mut sheetsage2_arg: Option<String> = None;
    let mut python_arg: Option<String> = None;
    let mut max_seconds: Option<String> = None;
    let mut device: Option<String> = None;
    let mut threads: Option<String> = None;
    let mut force = false;
    let mut skip_pdf = false;
    let mut skip_audio = false;
    let mut soundfont: Option<String> = None;
    let mut soundfont_for_raw: Vec<String> = vec![];
    let mut impl_arg: Option<String> = None;
    let mut by_staff = false;
    let mut config_arg: Option<String> = None;
    let mut impl_for_raw: Vec<String> = vec![];
    let mut gain_for_raw: Vec<String> = vec![];
    let mut mix_out: Option<String> = None;

    let value_flags = ["--slug", "--out-root", "--sheetsage2", "--python", "--max-seconds", "--device", "--threads"];
    let pipeline_value_flags = ["--soundfont", "--soundfont-for", "--impl", "--config", "--impl-for", "--gain-for", "--mix-out"];

    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        if a == "-h" || a == "--help" {
            print_help();
            return Err(0);
        }
        if let Some((key, val)) = a.split_once('=') {
            if key.starts_with("--") {
                match key {
                    "--slug" => slug = Some(val.to_string()),
                    "--out-root" => out_root = Some(val.to_string()),
                    "--sheetsage2" => sheetsage2_arg = Some(val.to_string()),
                    "--python" => python_arg = Some(val.to_string()),
                    "--max-seconds" => max_seconds = Some(val.to_string()),
                    "--device" => device = Some(val.to_string()),
                    "--threads" => threads = Some(val.to_string()),
                    "--soundfont" if pipeline => soundfont = Some(val.to_string()),
                    "--soundfont-for" if pipeline => soundfont_for_raw.push(val.to_string()),
                    "--impl" if pipeline => impl_arg = Some(val.to_string()),
                    "--config" if pipeline => config_arg = Some(val.to_string()),
                    "--impl-for" if pipeline => impl_for_raw.push(val.to_string()),
                    "--gain-for" if pipeline => gain_for_raw.push(val.to_string()),
                    "--mix-out" if pipeline => mix_out = Some(val.to_string()),
                    _ => {
                        eprintln!("rsn {}: error: unrecognized arguments: {}", cmd, a);
                        return Err(2);
                    }
                }
                i += 1;
                continue;
            }
        }
        match a.as_str() {
            "--force" => force = true,
            "--skip-pdf" if pipeline => skip_pdf = true,
            "--skip-audio" if pipeline => skip_audio = true,
            "--by-staff" if pipeline => by_staff = true,
            s if value_flags.contains(&s) || (pipeline && pipeline_value_flags.contains(&s)) => {
                i += 1;
                if i >= args.len() {
                    eprintln!("rsn {}: argument {}: expected one argument", cmd, s);
                    return Err(2);
                }
                let v = args[i].clone();
                match s {
                    "--slug" => slug = Some(v),
                    "--out-root" => out_root = Some(v),
                    "--sheetsage2" => sheetsage2_arg = Some(v),
                    "--python" => python_arg = Some(v),
                    "--max-seconds" => max_seconds = Some(v),
                    "--device" => device = Some(v),
                    "--threads" => threads = Some(v),
                    "--soundfont" => soundfont = Some(v),
                    "--soundfont-for" => soundfont_for_raw.push(v),
                    "--impl" => impl_arg = Some(v),
                    "--config" => config_arg = Some(v),
                    "--impl-for" => impl_for_raw.push(v),
                    "--gain-for" => gain_for_raw.push(v),
                    "--mix-out" => mix_out = Some(v),
                    _ => { eprintln!("rsn {}: error: unrecognized arguments: {:?}", cmd, s); return Err(2); }
                }
            }
            s if s.starts_with('-') && s.len() > 1 => {
                eprintln!("rsn {}: error: unrecognized arguments: {}", cmd, s);
                return Err(2);
            }
            s => pos.push(s.to_string()),
        }
        i += 1;
    }
    if pos.is_empty() {
        eprintln!("rsn {}: missing input", cmd);
        return Err(2);
    }
    if pos.len() > 1 {
        eprintln!("rsn {}: error: unrecognized arguments: {}", cmd, pos[1..].join(" "));
        return Err(2);
    }
    let slug = match slug {
        Some(s) if !s.is_empty() => s,
        _ => {
            eprintln!("rsn {}: --slug is required (pass --slug SLUG)", cmd);
            return Err(2);
        }
    };
    if slug == "." || slug == ".." || slug.contains('/') || slug.contains('\\') {
        eprintln!("rsn {}: error: argument --slug: invalid slug {:?} (must be a plain directory name, no path separators)", cmd, slug);
        return Err(2);
    }
    if let Some(d) = &device {
        if d != "cpu" && d != "cuda" {
            eprintln!("rsn {}: error: argument --device: invalid choice: '{}' (choose from 'cpu', 'cuda')", cmd, d);
            return Err(2);
        }
    }
    if let Some(m) = &max_seconds {
        match m.parse::<f64>() {
            Ok(v) if v.is_finite() && v >= 0.0 => {}
            _ => {
                eprintln!("rsn {}: error: argument --max-seconds: invalid value: '{}' (expected a non-negative number)", cmd, m);
                return Err(2);
            }
        }
    }
    if let Some(t) = &threads {
        match t.parse::<u64>() {
            Ok(v) if v > 0 => {}
            _ => {
                eprintln!("rsn {}: error: argument --threads: invalid value: '{}' (expected a positive integer)", cmd, t);
                return Err(2);
            }
        }
    }
    if let Some(im) = &impl_arg {
        if im != "vst" {
            eprintln!("rsn {}: error: argument --impl: invalid choice: '{}' (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", cmd, im);
            return Err(2);
        }
    }
    let mut soundfont_for: Vec<(String, String)> = vec![];
    for raw in &soundfont_for_raw {
        match raw.split_once('=') {
            Some((part, p)) if !part.is_empty() && !p.is_empty() => soundfont_for.push((part.to_string(), p.to_string())),
            _ => {
                eprintln!("rsn {}: error: argument --soundfont-for: expected PART=PATH, got {:?}", cmd, raw);
                return Err(2);
            }
        }
    }
    let mut impl_overrides: Vec<(String, String)> = vec![];
    for raw in &impl_for_raw {
        match raw.split_once('=') {
            Some((part, eng)) if !part.is_empty() && !eng.is_empty() && eng == "vst" => impl_overrides.push((part.to_string(), eng.to_string())),
            Some((part, eng)) if !part.is_empty() && !eng.is_empty() => {
                eprintln!("rsn {}: error: argument --impl-for: invalid choice: '{}' (choose from 'vst'; sfizz/fluidsynth rendering was removed — use Decent Sampler via --impl vst)", cmd, eng);
                return Err(2);
            }
            _ => {
                eprintln!("rsn {}: error: argument --impl-for: expected PART=ENGINE, got {:?}", cmd, raw);
                return Err(2);
            }
        }
    }
    let mut gain_overrides: Vec<(String, f64)> = vec![];
    for raw in &gain_for_raw {
        match raw.split_once('=') {
            Some((part, g)) if !part.is_empty() && !g.is_empty() => {
                match parse_gain(g, &format!("--gain-for {}", part)) {
                    Ok(v) => gain_overrides.push((part.to_string(), v)),
                    Err((code, msg)) => { eprintln!("{}", msg); return Err(code); }
                }
            }
            _ => {
                eprintln!("rsn {}: error: argument --gain-for: expected PART=GAIN, got {:?}", cmd, raw);
                return Err(2);
            }
        }
    }
    Ok(SlugOpts {
        audio: pos[0].clone(),
        slug,
        out_root: match &out_root {
            Some(r) if !r.is_empty() => expand_tilde(r),
            _ => default_out_root(),
        },
        sheetsage2_arg,
        python_arg,
        max_seconds,
        device,
        threads,
        force,
        skip_pdf,
        skip_audio,
        soundfont,
        soundfont_for,
        impl_arg,
        by_staff,
        config_arg,
        impl_overrides,
        gain_overrides,
        mix_out,
    })
}

fn list_dir_names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            names.push(e.file_name().to_string_lossy().to_string());
        }
    }
    names.sort();
    names
}

fn do_transcribe(opts: &SlugOpts) -> Result<(), (i32, String)> {
    let sheetsage2_dir = resolve_sheetsage2(&opts.sheetsage2_arg);
    let script = sheetsage2_dir.join("run_transcribe.py");
    let python = resolve_python(&opts.python_arg);

    let mut problems: Vec<String> = vec![];
    if !std::path::Path::new(&opts.audio).is_file() {
        problems.push(format!("audio file not found: {} (pass an existing audio file as the first argument)", opts.audio));
    }
    if !sheetsage2_dir.is_dir() {
        problems.push(format!("SheetSage2 directory not found: {} (set --sheetsage2 PATH or the RSN_SHEETSAGE2 env var; default ~/Projects/sheetsage2-cpu)", sheetsage2_dir.display()));
    } else if !script.is_file() {
        problems.push(format!("SheetSage2 runner not found: {} (set --sheetsage2 PATH or the RSN_SHEETSAGE2 env var to a SheetSage2 checkout containing run_transcribe.py)", script.display()));
    }
    let python_ok = if python.contains('/') {
        std::path::Path::new(&python).is_file()
    } else {
        which(&python).is_some()
    };
    if !python_ok {
        problems.push(format!("Python interpreter not found: {} (set --python PATH or the RSN_PYTHON env var, or install Python and put it on PATH)", python));
    }
    if !problems.is_empty() {
        let numbered: Vec<String> = problems.iter().enumerate().map(|(idx, p)| format!("  {}. {}", idx + 1, p)).collect();
        return Err((1, format!("cannot run SheetSage2 transcription:\n{}", numbered.join("\n"))));
    }

    let slug_dir = slug_dir_of(opts);
    let staging = slug_dir.join(".transcribe-tmp");
    let keep = |msg: String| -> (i32, String) {
        (1, format!("{}; staging kept at {}", msg, staging.display()))
    };
    if let Err(e) = std::fs::create_dir_all(&slug_dir) {
        return Err((1, format!("cannot create {}: {}", slug_dir.display(), e)));
    }
    if staging.exists() {
        if let Err(e) = std::fs::remove_dir_all(&staging) {
            return Err((1, format!("cannot clear staging directory {}: {}", staging.display(), e)));
        }
    }
    if let Err(e) = std::fs::create_dir_all(&staging) {
        return Err((1, format!("cannot create staging directory {}: {}", staging.display(), e)));
    }

    let mut cmd = std::process::Command::new(&python);
    cmd.arg(&script).arg(&opts.audio).arg("--output").arg(&staging);
    if let Some(m) = &opts.max_seconds { cmd.arg("--max-seconds").arg(m); }
    if let Some(d) = &opts.device { cmd.arg("--device").arg(d); }
    if let Some(t) = &opts.threads { cmd.arg("--threads").arg(t); }
    match cmd.status() {
        Ok(status) => {
            if !status.success() {
                return Err(keep(format!("SheetSage2 transcription failed (exit {})", status.code().unwrap_or(-1))));
            }
        }
        Err(e) => {
            return Err(keep(format!("failed to run Python interpreter {} on {}: {}", python, script.display(), e)));
        }
    }

    let score_path = staging.join("score.abc");
    let score_bytes = std::fs::read(&score_path).unwrap_or_default();
    if score_bytes.is_empty() {
        let names = list_dir_names(&staging);
        let listing = if names.is_empty() { "(empty)".to_string() } else { names.join(", ") };
        return Err(keep(format!("SheetSage2 finished but {} is missing or empty; staging contents: [{}]", score_path.display(), listing)));
    }

    let abc_dir = slug_dir.join("abc");
    if let Err(e) = std::fs::create_dir_all(&abc_dir) {
        return Err(keep(format!("cannot create {}: {}", abc_dir.display(), e)));
    }
    let abc_target = abc_dir.join(format!("{}.abc", opts.slug));
    if abc_target.is_file() {
        match std::fs::read(&abc_target) {
            Ok(existing) if existing == score_bytes => {
                println!("note: {} already exists and is identical; kept", abc_target.display());
            }
            Ok(_) if !opts.force => {
                return Err(keep(format!("{} already exists, refusing to overwrite original (use --force to replace)", abc_target.display())));
            }
            Ok(_) => {
                if let Err(e) = std::fs::copy(&score_path, &abc_target) {
                    return Err(keep(format!("cannot install {}: {}", abc_target.display(), e)));
                }
            }
            Err(e) => {
                return Err(keep(format!("cannot read existing {}: {}", abc_target.display(), e)));
            }
        }
    } else if let Err(e) = std::fs::copy(&score_path, &abc_target) {
        return Err(keep(format!("cannot install {}: {}", abc_target.display(), e)));
    }

    let transcribe_dir = slug_dir.join("transcribe");
    if let Err(e) = std::fs::create_dir_all(&transcribe_dir) {
        return Err(keep(format!("cannot create {}: {}", transcribe_dir.display(), e)));
    }
    let mut artifacts: Vec<std::path::PathBuf> = vec![];
    for name in ["melody.mid", "structure.lab", "tokens.json", "tokens.txt"] {
        let src = staging.join(name);
        if src.is_file() {
            let dest = transcribe_dir.join(name);
            if let Err(e) = std::fs::copy(&src, &dest) {
                return Err(keep(format!("cannot install {}: {}", dest.display(), e)));
            }
            artifacts.push(dest);
        }
    }

    if let Err(e) = std::fs::remove_dir_all(&staging) {
        eprintln!("warning: could not remove staging directory {}: {}", staging.display(), e);
    }
    println!("slug\t{}", opts.slug);
    println!("abc\t{}\tbytes={}", abc_target.display(), score_bytes.len());
    for a in &artifacts {
        let bytes = std::fs::metadata(a).map(|m| m.len()).unwrap_or(0);
        println!("transcribe\t{}\tbytes={}", a.display(), bytes);
    }
    Ok(())
}

fn run_transcribe(args: &[String]) -> i32 {
    let opts = match parse_slug_args(args, "transcribe", false) {
        Ok(o) => o,
        Err(code) => return code,
    };
    match do_transcribe(&opts) {
        Ok(()) => 0,
        Err((code, msg)) => {
            eprintln!("rsn transcribe: {}", msg);
            code
        }
    }
}

fn abc_to_rsn(abc_path: &std::path::Path, rsn_path: &std::path::Path, force: bool) -> Result<(), String> {
    let text = std::fs::read_to_string(abc_path)
        .map_err(|e| format!("{}: {}", abc_path.display(), e))?;
    let abc_str = abc_path.to_string_lossy().to_string();
    let tunes = rsn::abc::convert_abc(&text, &abc_str, None);
    if tunes.is_empty() {
        return Err(format!("{}: no tunes found", abc_path.display()));
    }
    if tunes.len() > 1 {
        return Err(format!("{}: {} tunes found; pipeline expects a single-tune ABC file", abc_path.display(), tunes.len()));
    }
    let tune = &tunes[0];
    for w in &tune.warnings { eprintln!("{}", w); }
    if let Some(parent) = rsn_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {}", parent.display(), e))?;
    }
    if rsn_path.is_file() {
        let existing = std::fs::read(rsn_path).map_err(|e| format!("{}: {}", rsn_path.display(), e))?;
        if existing == tune.rsn.as_bytes() {
            println!("note: {} already exists and is identical; kept", rsn_path.display());
            return Ok(());
        }
        if !force {
            return Err(format!("{} already exists, refusing to overwrite original (use --force to replace)", rsn_path.display()));
        }
    }
    std::fs::write(rsn_path, &tune.rsn).map_err(|e| format!("{}: {}", rsn_path.display(), e))?;
    println!("Wrote {}: {}", rsn_path.display(), tune.title);
    Ok(())
}

fn rsn_to_midi_file(rsn_path: &std::path::Path, mid_path: &std::path::Path) -> Result<(), String> {
    let rsn_str = rsn_path.to_string_lossy().to_string();
    let mut conv = match Converter::from_path(&rsn_str) {
        Ok(c) => c,
        Err(e) => {
            if e.code == "IO" { return Err(format!("{}: {}", rsn_str, e.message)); }
            return Err(e.format());
        }
    };
    let data = match conv.convert() {
        Ok(d) => d,
        Err(e) => return Err(e.format()),
    };
    for w in &conv.warnings { eprintln!("{}", w); }
    if let Some(parent) = mid_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {}", parent.display(), e))?;
    }
    std::fs::write(mid_path, &data).map_err(|e| format!("{}: cannot write the MIDI file: {}", mid_path.display(), e))?;
    println!("Wrote {}: {} notes, {} bars played ({} written), {:.1} s", mid_path.display(), conv.stats_notes, conv.stats_bars_played, conv.stats_bars_written, conv.stats_seconds);
    Ok(())
}

fn run_pipeline(args: &[String]) -> i32 {
    let opts = match parse_slug_args(args, "pipeline", true) {
        Ok(o) => o,
        Err(code) => return code,
    };
    let slug_dir = slug_dir_of(&opts);
    let abc_path = slug_dir.join("abc").join(format!("{}.abc", opts.slug));
    let rsn_path = slug_dir.join("rsn").join(format!("{}.rsn", opts.slug));
    let mid_path = slug_dir.join("rsn").join(format!("{}.mid", opts.slug));
    let pdf_path = slug_dir.join("pdf").join(format!("{}.pdf", opts.slug));
    let audio_dir = slug_dir.join("audio");

    println!("[1/5] transcribe");
    if let Err((_, msg)) = do_transcribe(&opts) {
        eprintln!("rsn pipeline: stage 1 (transcribe) failed: {}", msg);
        return 1;
    }

    println!("[2/5] abc -> rsn");
    if let Err(msg) = abc_to_rsn(&abc_path, &rsn_path, opts.force) {
        eprintln!("rsn pipeline: stage 2 (abc -> rsn) failed: {}", msg);
        return 1;
    }

    println!("[3/5] midi");
    if let Err(msg) = rsn_to_midi_file(&rsn_path, &mid_path) {
        eprintln!("rsn pipeline: stage 3 (midi) failed: {}", msg);
        return 1;
    }

    if opts.skip_pdf {
        println!("[4/5] pdf: skipped (--skip-pdf)");
    } else if which("lilypond").is_none() {
        println!("[4/5] pdf: skipped (lilypond not found on PATH)");
        eprintln!("warning: lilypond not found on PATH; skipping pdf stage (install LilyPond (https://lilypond.org) to render PDFs, or use rsn ly to write the .ly file)");
    } else {
        println!("[4/5] pdf");
        if let Some(parent) = pdf_path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("rsn pipeline: stage 4 (pdf) failed: cannot create {}: {}", parent.display(), e);
                return 1;
            }
        }
        let code = run_pdf(&[rsn_path.to_string_lossy().to_string(), "-o".to_string(), pdf_path.to_string_lossy().to_string()]);
        if code != 0 {
            eprintln!("rsn pipeline: stage 4 (pdf) failed: rsn pdf exited with code {}", code);
            return 1;
        }
    }

    if opts.skip_audio {
        println!("[5/5] audio: skipped (--skip-audio)");
    } else if opts.soundfont.is_none() && !rsn::audiocfg::any_config_available(opts.config_arg.as_deref()) {
        println!("[5/5] audio: skipped (no --soundfont supplied)");
        eprintln!("warning: --soundfont not supplied and no audio config found; skipping audio stems stage (pass --soundfont PATH, --config FILE, or set ~/.config/reson8/config.toml)");
    } else {
        println!("[5/5] audio");
        let cfg = match rsn::audiocfg::load_config(opts.config_arg.as_deref()) {
            Ok(c) => c,
            Err(msg) => {
                eprintln!("rsn pipeline: stage 5 (audio) failed: {}", msg);
                return 1;
            }
        };
        let stem_opts = StemRenderOpts {
            default_sf: opts.soundfont.clone(),
            sf_overrides: opts.soundfont_for.clone(),
            impl_overrides: opts.impl_overrides.clone(),
            gain_overrides: opts.gain_overrides.clone(),
            impl_arg: opts.impl_arg.clone(),
            config: cfg,
            mix_out: opts.mix_out.clone(),
            reverb: None,
            loudnorm: None,
        };
        let code = run_audio_stems(
            &rsn_path.to_string_lossy(),
            &audio_dir.to_string_lossy(),
            opts.by_staff,
            "auto",
            &stem_opts,
            false,
        );
        if code != 0 {
            eprintln!("rsn pipeline: stage 5 (audio) failed: rsn audio stems exited with code {}", code);
            return 1;
        }
    }

    println!("slug\t{}", opts.slug);
    println!("abc\t{}", abc_path.display());
    println!("rsn\t{}", rsn_path.display());
    println!("midi\t{}", mid_path.display());
    if pdf_path.is_file() {
        println!("pdf\t{}", pdf_path.display());
    }
    if audio_dir.is_dir() {
        println!("audio\t{}", audio_dir.display());
    }
    0
}