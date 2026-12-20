//! thumb_gen — fast thumbnail extractor for the SED panel.
//!
//! Usage: thumb_gen.exe <jobs.json> [progress.json]
//!
//! Jobs JSON:  {"jobs":[{"idx":0,"seekSec":1.05,"srcPath":"...","outPath":"..."}]}
//! stdout:     {"ok":true,"results":[{"idx":0,"ok":true,"path":"..."}]}
//! progress:   {"done":n,"total":N,"elapsedSec":x,"fps":r,"etaSec":y}
//!
//! Each frame is one ffmpeg input seek (fast, accurate) — measured ~0.65s
//! per frame on a 1440p AV1 file, where cv2 random seek took ~20s.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        fail("No jobs file argument");
    }
    let progress_path = args.get(2).cloned().unwrap_or_default();

    let raw = match fs::read(&args[1]) {
        Ok(b) => b,
        Err(e) => fail(&format!("Cannot read jobs file: {e}")),
    };
    let jobs = match parse_jobs(&raw) {
        Ok(j) => j,
        Err(e) => fail(&e),
    };
    if jobs.is_empty() {
        println!("{}", serde_json::json!({"ok": true, "results": []}));
        return;
    }

    let ffmpeg = ffmpeg_path();
    let total = jobs.len();
    let start = Instant::now();
    let mut results = Vec::with_capacity(total);

    for (i, job) in jobs.iter().enumerate() {
        let idx = job["idx"].as_i64().unwrap_or(i as i64);
        let src = job["srcPath"].as_str().unwrap_or("");
        let out = job["outPath"].as_str().unwrap_or("");
        let seek = job["seekSec"].as_f64().unwrap_or(0.0);

        let ok = !src.is_empty() && !out.is_empty() && extract(&ffmpeg, src, seek, out);
        results.push(serde_json::json!({
            "idx": idx,
            "ok": ok,
            "path": if ok { out } else { "" }
        }));

        if !progress_path.is_empty() {
            write_progress(&progress_path, i + 1, total, start.elapsed().as_secs_f64());
        }
    }

    println!(
        "{}",
        serde_json::json!({"ok": true, "engine": "ffmpeg", "results": results})
    );
}

fn extract(ffmpeg: &str, src: &str, seek: f64, out: &str) -> bool {
    if let Some(dir) = Path::new(out).parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::remove_file(out);

    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-ss")
        .arg(format!("{:.3}", seek.max(0.0)))
        .arg("-i")
        .arg(src)
        .arg("-frames:v")
        .arg("1")
        .arg("-vf")
        .arg("scale=320:-2")
        .arg("-q:v")
        .arg("4")
        .arg("-y")
        .arg(out)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
    ok && fs::metadata(out).map(|m| m.len() > 100).unwrap_or(false)
}

// AE writes UTF-8 with BOM — serde_json rejects it, so strip first.
fn parse_jobs(raw: &[u8]) -> Result<Vec<serde_json::Value>, String> {
    let text = String::from_utf8_lossy(raw);
    let text = text.trim_start_matches('\u{feff}');
    let data: serde_json::Value = serde_json::from_str(text)
        .map_err(|e| format!("JSON parse error: {e}"))?;
    Ok(data["jobs"].as_array().cloned().unwrap_or_default())
}

fn write_progress(path: &str, done: usize, total: usize, elapsed: f64) {
    let _ = fs::write(path, progress_json(done, total, elapsed));
}

fn progress_json(done: usize, total: usize, elapsed: f64) -> String {
    let fps = if elapsed > 0.0 { done as f64 / elapsed } else { 0.0 };
    let eta = if fps > 0.0 { (total - done) as f64 / fps } else { 0.0 };
    serde_json::json!({
        "done": done,
        "total": total,
        "elapsedSec": elapsed,
        "fps": fps,
        "etaSec": eta
    })
    .to_string()
}

// Sidecar next to this exe (py/ffmpeg.exe); PATH is only a dev fallback.
fn ffmpeg_path() -> String {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("ffmpeg.exe");
            if p.exists() {
                return p.to_string_lossy().into_owned();
            }
        }
    }
    "ffmpeg".to_string()
}

fn fail(msg: &str) -> ! {
    println!("{}", serde_json::json!({"ok": false, "msg": msg}));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bom_jobs_and_computes_eta() {
        let jobs = parse_jobs(b"\xEF\xBB\xBF{\"jobs\":[{\"idx\":0,\"seekSec\":1.5}]}").unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0]["seekSec"], 1.5);
        assert!(parse_jobs(b"{bad").is_err());

        let p: serde_json::Value = serde_json::from_str(&progress_json(2, 10, 1.0)).unwrap();
        assert_eq!(p["done"], 2);
        assert!((p["etaSec"].as_f64().unwrap() - 4.0).abs() < 1e-9);
    }
}
