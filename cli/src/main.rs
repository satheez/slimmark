//! slimmark: the engine on the command line, for checks and size and speed benchmarks.
//!
//!   slimmark about
//!   slimmark compress [options] <files or folders>…
//!   slimmark bench [options] <folder>
//!
//! Options: --out <folder> (default: next to each file), --format same|jpeg|png|webp|avif|auto,
//! --quality <0-100>, --lossless, --target-kb <n>, --max <pixels> (fit inside n × n),
//! --settings '<json>' (the same JSON the apps send; options above override it).

use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};
use slimmark_core::{compress, Request, Settings};

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp", "gif", "heic", "heif", "avif"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("about") => {
            println!("{}", serde_json::to_string_pretty(&slimmark_core::about()).unwrap());
            0
        }
        Some("compress") => run(&args[1..], false),
        Some("bench") => run(&args[1..], true),
        _ => {
            eprintln!("usage: slimmark about | compress [options] <files>… | bench [options] <folder>");
            2
        }
    };
    std::process::exit(code);
}

fn run(args: &[String], bench: bool) -> i32 {
    let mut settings = json!({});
    let mut out: Option<PathBuf> = None;
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut next = || {
            i += 1;
            args.get(i).cloned().unwrap_or_default()
        };
        match a {
            "--out" => out = Some(PathBuf::from(next())),
            "--format" => settings["format"] = json!(next()),
            "--quality" => settings["quality"] = json!(next().parse::<u8>().unwrap_or(80)),
            "--lossless" => settings["mode"] = json!("lossless"),
            "--target-kb" => settings["targetKb"] = json!(next().parse::<u32>().unwrap_or(0)),
            "--max" => {
                let n = next().parse::<u32>().unwrap_or(1920);
                settings["resize"] = json!({"mode": "fit", "width": n, "height": n});
            }
            "--settings" => {
                let v: Value = serde_json::from_str(&next()).unwrap_or_else(|e| {
                    eprintln!("--settings is not valid JSON: {e}");
                    std::process::exit(2)
                });
                if let (Some(base), Some(extra)) = (settings.as_object_mut(), v.as_object()) {
                    for (k, val) in extra {
                        base.entry(k.clone()).or_insert(val.clone());
                    }
                }
            }
            _ => inputs.push(PathBuf::from(a)),
        }
        i += 1;
    }
    let s: Settings = match serde_json::from_value(settings) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Settings: {e}");
            return 2;
        }
    };
    let files = collect(&inputs);
    if files.is_empty() {
        eprintln!("No images found.");
        return 1;
    }
    let scratch = std::env::temp_dir().join(format!("slimmark-bench-{}", std::process::id()));
    let (mut total_in, mut total_out, mut failed) = (0u64, 0u64, 0);
    let all = Instant::now();
    for f in &files {
        let stem = f
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "image".into());
        let dir = if bench {
            scratch.clone()
        } else {
            out.clone().unwrap_or_else(|| f.parent().unwrap_or(Path::new(".")).to_path_buf())
        };
        let tmp = dir.join(format!("{stem}.slimmark-out"));
        let req = Request {
            source: f.to_string_lossy().into(),
            original: None,
            output: tmp.to_string_lossy().into(),
            settings: s.clone(),
            score: true,
        };
        match compress(&req) {
            Ok(r) => {
                let final_path = dir.join(format!("{stem}-min.{}", r.extension));
                if bench {
                    let _ = std::fs::remove_file(&tmp);
                } else if let Err(e) = std::fs::rename(&tmp, &final_path) {
                    eprintln!("{}: {e}", final_path.display());
                }
                total_in += r.original_bytes;
                total_out += r.output_bytes;
                println!(
                    "{:<40} {:>5} {:>10} → {:>10}  {:>6.1}%  score {:>5}  {:>5} ms{}",
                    truncate(&f.file_name().unwrap_or_default().to_string_lossy(), 40),
                    r.format,
                    r.original_bytes,
                    r.output_bytes,
                    r.saved_percent,
                    r.score.map(|v| format!("{v:.1}")).unwrap_or_else(|| "–".into()),
                    r.elapsed_ms,
                    if r.warnings.is_empty() {
                        String::new()
                    } else {
                        format!("  [{}]", r.warnings.join(", "))
                    }
                );
            }
            Err(e) => {
                failed += 1;
                println!("{:<40} failed: {e}", truncate(&f.display().to_string(), 40));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    let saved = if total_in > 0 {
        (total_in as f64 - total_out as f64) / total_in as f64 * 100.0
    } else {
        0.0
    };
    println!(
        "{} images, {} → {} bytes, {:.1}% smaller, {} failed, {:.1} s",
        files.len(),
        total_in,
        total_out,
        saved,
        failed,
        all.elapsed().as_secs_f64()
    );
    if failed > 0 {
        1
    } else {
        0
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n - 1).collect::<String>() + "…"
    }
}

fn collect(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in inputs {
        if p.is_dir() {
            if let Ok(rd) = std::fs::read_dir(p) {
                let mut kids: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
                kids.sort();
                out.extend(collect(&kids));
            }
        } else if p
            .extension()
            .map(|e| IMAGE_EXTENSIONS.contains(&e.to_string_lossy().to_ascii_lowercase().as_str()))
            .unwrap_or(false)
        {
            out.push(p.clone());
        }
    }
    out
}
