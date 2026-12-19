use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn bin() -> &'static str { env!("CARGO_BIN_EXE_rsn") }

fn run(args: &[String]) -> Output { Command::new(bin()).args(args).env("RSN_CONFIG", "").output().unwrap() }

fn combined(out: &Output) -> String {
    let mut s = String::from_utf8_lossy(&out.stdout).to_string();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    s
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn tmpdir(name: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let d = std::env::temp_dir().join(format!("rsn-transcribe-pipeline-{}-{}-{}-{}", std::process::id(), name, nanos, n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const ABC1: &str = "X:1\nT:Stub Tune\nM:4/4\nL:1/4\nQ:1/4=120\nK:C\nV:1 name=\"Melody\"\nC D E F|G A B c|]\n";
const ABC2: &str = "X:1\nT:Stub Tune Two\nM:4/4\nL:1/4\nQ:1/4=120\nK:C\nV:1 name=\"Melody\"\nE F G A|B c d e|]\n";

const STUB_SCRIPT: &str = r#"import argparse
from pathlib import Path

ap = argparse.ArgumentParser()
ap.add_argument("audio")
ap.add_argument("--output", required=True)
ap.add_argument("--max-seconds", default=None)
ap.add_argument("--device", default=None)
ap.add_argument("--threads", default=None)
args = ap.parse_args()

out = Path(args.output)
out.mkdir(parents=True, exist_ok=True)
here = Path(__file__).resolve().parent
default_abc = "X:1\nT:Stub Tune\nM:4/4\nL:1/4\nQ:1/4=120\nK:C\nC D E F|G A B c|]\n"
score_file = here / "stub-score.abc"
(out / "score.abc").write_text(score_file.read_text() if score_file.is_file() else default_abc)
header = b"MThd" + (6).to_bytes(4, "big") + (0).to_bytes(2, "big") + (1).to_bytes(2, "big") + (96).to_bytes(2, "big")
events = b"\x00\xff\x51\x03\x07\xa1\x20" + b"\x00\xc0\x00" + b"\x00\x90\x3c\x64" + b"\x81\x00\x80\x3c\x00" + b"\x00\xff\x2f\x00"
track = b"MTrk" + len(events).to_bytes(4, "big") + events
(out / "melody.mid").write_bytes(header + track)
(out / "structure.lab").write_text("0.0 1.0 verse\n")
(out / "tokens.txt").write_text("stub tokens\n")
print("stub transcribe done", flush=True)
"#;

/// (root, fake sheetsage2 dir, audio path, out-root)
fn make_fixture(name: &str, abc: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let root = tmpdir(name);
    let fake = root.join("fake-sheetsage2");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(fake.join("run_transcribe.py"), STUB_SCRIPT).unwrap();
    std::fs::write(fake.join("stub-score.abc"), abc).unwrap();
    let audio = root.join("input.wav");
    std::fs::write(&audio, b"fake audio bytes\n").unwrap();
    let out_root = root.join("songs");
    (root, fake, audio, out_root)
}

fn python_for_stub() -> String {
    let cand = Path::new("/tmp/opencode/rsn-venv/bin/python");
    if cand.is_file() {
        cand.to_string_lossy().to_string()
    } else {
        "python3".to_string()
    }
}

fn transcribe_args(fake: &Path, audio: &Path, out_root: &Path, slug: &str) -> Vec<String> {
    vec![
        audio.to_string_lossy().to_string(),
        "--slug".to_string(),
        slug.to_string(),
        "--out-root".to_string(),
        out_root.to_string_lossy().to_string(),
        "--sheetsage2".to_string(),
        fake.to_string_lossy().to_string(),
        "--python".to_string(),
        python_for_stub(),
    ]
}

fn on_path(prog: &str) -> bool {
    if let Ok(p) = std::env::var("PATH") {
        for dir in std::env::split_paths(&p) {
            if dir.join(prog).is_file() { return true; }
        }
    }
    false
}

#[test]
fn stub_transcribe_installs_abc_and_transcribe_artifacts() {
    let (_root, fake, audio, out_root) = make_fixture("transcribe", ABC1);
    let slug = "stub-song";
    let targs = transcribe_args(&fake, &audio, &out_root, slug);
    let out = run(&["transcribe".to_string()].iter().chain(targs.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&out);
    assert_eq!(out.status.code(), Some(0), "{}", text);
    let slug_dir = out_root.join(slug);
    let abc_path = slug_dir.join("abc").join(format!("{}.abc", slug));
    assert_eq!(std::fs::read_to_string(&abc_path).unwrap(), ABC1);
    assert!(text.contains(&format!("slug\t{}", slug)));
    assert!(text.contains(&format!("abc\t{}", abc_path.display())));
    assert!(text.contains("bytes="));
    for name in ["melody.mid", "structure.lab", "tokens.txt"] {
        let p = slug_dir.join("transcribe").join(name);
        assert!(p.is_file(), "missing {}", p.display());
        assert!(text.contains(&p.display().to_string()), "manifest missing {}", name);
    }
    assert_eq!(std::fs::read_to_string(slug_dir.join("transcribe").join("tokens.txt")).unwrap(), "stub tokens\n");
    assert!(!slug_dir.join(".transcribe-tmp").exists(), "staging should be removed on success");
}

#[test]
fn stub_pipeline_produces_rsn_and_midi() {
    let (_root, fake, audio, out_root) = make_fixture("pipeline", ABC1);
    let slug = "stub-pipeline";
    let mut args = transcribe_args(&fake, &audio, &out_root, slug);
    args.push("--skip-pdf".to_string());
    args.push("--skip-audio".to_string());
    let out = run(&["pipeline".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&out);
    assert_eq!(out.status.code(), Some(0), "{}", text);
    for stage in ["[1/5]", "[2/5]", "[3/5]", "[4/5]", "[5/5]"] {
        assert!(text.contains(stage), "missing stage {} in:\n{}", stage, text);
    }
    let slug_dir = out_root.join(slug);
    let rsn_path = slug_dir.join("rsn").join(format!("{}.rsn", slug));
    let mid_path = slug_dir.join("rsn").join(format!("{}.mid", slug));
    assert!(rsn_path.is_file() && std::fs::metadata(&rsn_path).unwrap().len() > 0);
    let mid = std::fs::read(&mid_path).unwrap();
    assert!(mid.len() > 14 && &mid[0..4] == b"MThd", "not a MIDI file: {:?}", mid_path);
    assert!(!slug_dir.join("pdf").join(format!("{}.pdf", slug)).exists());
    assert!(!slug_dir.join("audio").exists());
}

#[test]
fn missing_sheetsage2_dir_reports_numbered_error() {
    let (root, _fake, audio, out_root) = make_fixture("missing-ss2", ABC1);
    let missing = root.join("no-such-sheetsage2");
    let mut args = transcribe_args(&missing, &audio, &out_root, "missing-song");
    let out = run(&["transcribe".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&out);
    args.clear();
    assert_eq!(out.status.code(), Some(1), "{}", text);
    assert!(text.contains("1."), "expected numbered error:\n{}", text);
    assert!(text.contains("RSN_SHEETSAGE2"), "expected remedy naming env var:\n{}", text);
    assert!(text.contains("--sheetsage2"), "expected remedy naming flag:\n{}", text);
    assert!(text.contains(&missing.display().to_string()));
    assert!(!out_root.join("missing-song").join(".transcribe-tmp").exists());
}

#[test]
fn transcribe_missing_python_reports_numbered_error() {
    let (root, fake, audio, out_root) = make_fixture("missing-python", ABC1);
    let bogus = root.join("no-such-python").to_string_lossy().to_string();
    let mut args = transcribe_args(&fake, &audio, &out_root, "no-python-song");
    // replace the python path (last arg)
    let last = args.len() - 1;
    args[last] = bogus;
    let out = run(&["transcribe".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&out);
    assert_eq!(out.status.code(), Some(1), "{}", text);
    assert!(text.contains("1."));
    assert!(text.contains("Python interpreter not found"), "{}", text);
    assert!(text.contains("RSN_PYTHON"), "{}", text);
}

#[test]
fn transcribe_refuses_to_overwrite_differing_abc() {
    let (_root, fake, audio, out_root) = make_fixture("refuse-overwrite", ABC1);
    let slug = "keep-original";
    let args = transcribe_args(&fake, &audio, &out_root, slug);
    let first = run(&["transcribe".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    assert_eq!(first.status.code(), Some(0), "{}", combined(&first));

    // Stub now produces a different score on the next run.
    std::fs::write(fake.join("stub-score.abc"), ABC2).unwrap();
    let second = run(&["transcribe".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&second);
    assert_eq!(second.status.code(), Some(1), "{}", text);
    assert!(text.contains("already exists, refusing to overwrite original (use --force to replace)"), "{}", text);
    let abc_path = out_root.join(slug).join("abc").join(format!("{}.abc", slug));
    assert_eq!(std::fs::read_to_string(&abc_path).unwrap(), ABC1, "original abc must be unchanged");
    assert!(out_root.join(slug).join(".transcribe-tmp").exists(), "staging kept for inspection on failure");
}

#[test]
fn pipeline_is_resumable_on_second_run() {
    let (_root, fake, audio, out_root) = make_fixture("resumable", ABC1);
    let slug = "resume-song";
    let mut args = transcribe_args(&fake, &audio, &out_root, slug);
    args.push("--skip-pdf".to_string());
    args.push("--skip-audio".to_string());
    let full: Vec<String> = ["pipeline".to_string()].iter().chain(args.iter()).cloned().collect();
    let first = run(&full);
    assert_eq!(first.status.code(), Some(0), "{}", combined(&first));
    let second = run(&full);
    let text = combined(&second);
    assert_eq!(second.status.code(), Some(0), "{}", text);
    assert!(text.contains("identical; kept"), "second run should keep identical outputs:\n{}", text);
    let slug_dir = out_root.join(slug);
    assert!(slug_dir.join("rsn").join(format!("{}.rsn", slug)).is_file());
    assert!(slug_dir.join("rsn").join(format!("{}.mid", slug)).is_file());
}

#[test]
fn pipeline_pdf_renders_when_lilypond_present() {
    if !on_path("lilypond") { return; }
    let (_root, fake, audio, out_root) = make_fixture("pipeline-pdf", ABC1);
    let slug = "pdf-song";
    let mut args = transcribe_args(&fake, &audio, &out_root, slug);
    args.push("--skip-audio".to_string());
    let out = run(&["pipeline".to_string()].iter().chain(args.iter()).cloned().collect::<Vec<String>>());
    let text = combined(&out);
    assert_eq!(out.status.code(), Some(0), "{}", text);
    let pdf_path = out_root.join(slug).join("pdf").join(format!("{}.pdf", slug));
    assert!(pdf_path.is_file() && std::fs::metadata(&pdf_path).unwrap().len() > 0, "missing pdf: {}", text);
}