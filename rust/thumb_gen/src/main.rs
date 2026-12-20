//! thumb_gen — fast thumbnail extractor for the SED panel.
//!
//! Usage: thumb_gen.exe <jobs.json> [progress.json]
//!
//! Jobs JSON:  {"jobs":[{"idx":0,"seekSec":1.05,"srcPath":"...","outPath":"..."}]}
//! stdout:     {"ok":true,"results":[{"idx":0,"ok":true,"path":"..."}]}
//! progress:   {"done":n,"total":N,"elapsedSec":x,"fps":r,"etaSec":y}
//!
//! Two extraction strategies:
//! - Dense batches (one source, seek times increasing, average gap <= 1s):
//!   decode the source once in chunks with ffmpeg's `select` filter, which is
//!   ~4x faster than seeking per frame because it skips the repeated
//!   keyframe->target decode. Staged frames are copied out as they appear.
//! - Everything else: one ffmpeg input seek per frame (~0.3-0.7s per frame).

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const DENSE_MIN_JOBS: usize = 16;
const DENSE_MAX_AVG_GAP: f64 = 1.0;
const DENSE_CHUNK_JOBS: usize = 64; // select() expression stays under ffmpeg's parser limit
const DENSE_CHUNK_SPAN: f64 = 45.0; // seconds of video decoded per chunk
const STAGE_POLL: Duration = Duration::from_millis(80);

struct Job {
    idx: i64,
    seek: f64,
    src: String,
    out: String,
}

struct Progress<'a> {
    path: &'a str,
    total: usize,
    done: usize,
    start: Instant,
}

impl Progress<'_> {
    fn bump(&mut self, n: usize) {
        self.done += n;
        if !self.path.is_empty() {
            write_progress(self.path, self.done, self.total, self.start.elapsed().as_secs_f64());
        }
    }
}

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
    let mut prog = Progress {
        path: &progress_path,
        total,
        done: 0,
        start: Instant::now(),
    };
    let mut ok = vec![false; total];
    let mut paths = vec![String::new(); total];
    let mut handled = vec![false; total];

    if dense_candidate(&jobs) {
        if let Some(fps) = probe_fps(&ffmpeg, &jobs[0].src) {
            handled = extract_dense(&ffmpeg, &jobs, fps, &mut prog, &mut ok, &mut paths);
        }
    }

    // Per-frame seek path: all jobs for sparse batches, plus dense leftovers.
    for i in 0..total {
        if handled[i] {
            continue;
        }
        let job = &jobs[i];
        let good = !job.src.is_empty()
            && !job.out.is_empty()
            && extract(&ffmpeg, &job.src, job.seek, &job.out);
        ok[i] = good;
        if good {
            paths[i] = job.out.clone();
        }
        prog.bump(1);
    }

    let results: Vec<serde_json::Value> = (0..total)
        .map(|i| serde_json::json!({"idx": jobs[i].idx, "ok": ok[i], "path": paths[i]}))
        .collect();
    println!(
        "{}",
        serde_json::json!({"ok": true, "engine": "ffmpeg", "results": results})
    );
}

fn dense_candidate(jobs: &[Job]) -> bool {
    if jobs.len() < DENSE_MIN_JOBS {
        return false;
    }
    let src = &jobs[0].src;
    if src.is_empty() || !Path::new(src).is_file() {
        return false;
    }
    if jobs.iter().any(|j| j.src != *src) {
        return false;
    }
    if jobs.windows(2).any(|w| w[1].seek < w[0].seek) {
        return false;
    }
    let span = jobs[jobs.len() - 1].seek - jobs[0].seek;
    span / (jobs.len() - 1) as f64 <= DENSE_MAX_AVG_GAP
}

// Global frame index ffmpeg's accurate `-ss` would land on for time t.
fn frame_at(t: f64, fps: f64) -> i64 {
    ((t * fps) - 1e-6).ceil().max(0.0) as i64
}

// Decode the source once in chunks; each chunk selects its target frames by
// frame number and writes them to a staging dir, where they are copied to the
// job's outPath as soon as they appear. Returns which jobs were handled;
// failed chunks are left for the per-frame seek loop.
fn extract_dense(
    ffmpeg: &str,
    jobs: &[Job],
    fps: f64,
    prog: &mut Progress,
    ok: &mut [bool],
    paths: &mut [String],
) -> Vec<bool> {
    let mut handled = vec![false; jobs.len()];
    let mut seq = 0usize;
    let mut start = 0usize;

    while start < jobs.len() {
        let x = jobs[start].seek.max(0.0);
        let mut end = start + 1;
        while end < jobs.len()
            && end - start < DENSE_CHUNK_JOBS
            && jobs[end].seek - x <= DENSE_CHUNK_SPAN
        {
            end += 1;
        }

        // Unique target frame numbers -> the jobs that want that frame.
        let n0 = frame_at(x, fps);
        let mut targets: Vec<(i64, Vec<usize>)> = Vec::new();
        for gi in start..end {
            let k = (frame_at(jobs[gi].seek, fps) - n0).max(0);
            match targets.last_mut() {
                Some(last) if last.0 == k => last.1.push(gi),
                _ => targets.push((k, vec![gi])),
            }
        }

        let dur = targets.last().unwrap().0 as f64 / fps + 2.0;
        let expr: Vec<String> = targets.iter().map(|(k, _)| format!("eq(n\\,{k})")).collect();
        let vf = format!("select='{}',scale=320:-2", expr.join("+"));

        seq += 1;
        let dir = std::env::temp_dir().join(format!("sed_tg_{}_{}", std::process::id(), seq));
        let _ = fs::remove_dir_all(&dir);
        if fs::create_dir_all(&dir).is_err() {
            start = end;
            continue;
        }
        let pattern = dir.join("f_%06d.jpg");

        let mut cmd = Command::new(ffmpeg);
        cmd.arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-nostdin")
            .arg("-ss")
            .arg(format!("{:.3}", x))
            .arg("-t")
            .arg(format!("{:.3}", dur))
            .arg("-i")
            .arg(&jobs[start].src)
            .arg("-an")
            .arg("-vf")
            .arg(&vf)
            .arg("-fps_mode")
            .arg("passthrough")
            .arg("-q:v")
            .arg("4")
            .arg("-y")
            .arg(&pattern)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(_) => {
                let _ = fs::remove_dir_all(&dir);
                start = end;
                continue;
            }
        };

        let mut next = 0usize;
        loop {
            let status = child.try_wait();
            let exited = matches!(status, Ok(Some(_)));
            // On failure the last file may be truncated, so leave it (and any
            // remaining targets) to the per-seek loop below.
            let clean_exit = matches!(status, Ok(Some(s)) if s.success());
            let nums = list_staged(&dir);
            // While ffmpeg runs, the highest-numbered file may still be open.
            let ready = if clean_exit { nums.len() } else { nums.len().saturating_sub(1) };
            let upto = ready.min(targets.len());
            while next < upto {
                let file = dir.join(format!("f_{:06}.jpg", nums[next]));
                let good = fs::metadata(&file).map(|m| m.len() > 100).unwrap_or(false);
                for &gi in &targets[next].1 {
                    let out = &jobs[gi].out;
                    if good && !out.is_empty() {
                        if let Some(par) = Path::new(out).parent() {
                            let _ = fs::create_dir_all(par);
                        }
                        if fs::copy(&file, out).is_ok()
                            && fs::metadata(out).map(|m| m.len() > 100).unwrap_or(false)
                        {
                            ok[gi] = true;
                            paths[gi] = out.clone();
                            handled[gi] = true;
                        }
                    }
                    prog.bump(1);
                }
                next += 1;
            }
            if exited {
                break;
            }
            sleep(STAGE_POLL);
        }

        let _ = fs::remove_dir_all(&dir);
        start = end;
    }
    handled
}

fn list_staged(dir: &Path) -> Vec<u32> {
    let mut nums: Vec<u32> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name();
                let s = name.to_string_lossy();
                s.strip_prefix("f_")
                    .and_then(|r| r.strip_suffix(".jpg"))
                    .and_then(|n| n.parse::<u32>().ok())
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    nums.sort_unstable();
    nums
}

// Parse the video frame rate from ffmpeg's stream banner ("... 60 fps, ...").
fn probe_fps(ffmpeg: &str, src: &str) -> Option<f64> {
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-i")
        .arg(src)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().ok()?;
    let text = String::from_utf8_lossy(&out.stderr);
    for line in text.lines() {
        if !line.contains("Video:") {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        for w in tokens.windows(2) {
            if w[1] == "fps," || w[1] == "fps" {
                if let Ok(v) = w[0].parse::<f64>() {
                    if v > 1.0 {
                        return Some(v);
                    }
                }
            }
        }
    }
    None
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
fn parse_jobs(raw: &[u8]) -> Result<Vec<Job>, String> {
    let text = String::from_utf8_lossy(raw);
    let text = text.trim_start_matches('\u{feff}');
    let data: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("JSON parse error: {e}"))?;
    let arr = data["jobs"].as_array().cloned().unwrap_or_default();
    Ok(arr
        .iter()
        .enumerate()
        .map(|(i, j)| Job {
            idx: j["idx"].as_i64().unwrap_or(i as i64),
            seek: j["seekSec"].as_f64().unwrap_or(0.0),
            src: j["srcPath"].as_str().unwrap_or("").to_string(),
            out: j["outPath"].as_str().unwrap_or("").to_string(),
        })
        .collect())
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
        assert_eq!(jobs[0].idx, 0);
        assert_eq!(jobs[0].seek, 1.5);
        assert!(parse_jobs(b"{bad").is_err());

        let p: serde_json::Value = serde_json::from_str(&progress_json(2, 10, 1.0)).unwrap();
        assert_eq!(p["done"], 2);
        assert!((p["etaSec"].as_f64().unwrap() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn frame_index_matches_seek_grid() {
        assert_eq!(frame_at(0.0, 60.0), 0);
        assert_eq!(frame_at(100.0, 60.0), 6000);
        assert_eq!(frame_at(100.01, 60.0), 6001);
        assert_eq!(frame_at(100.0 - 1e-9, 60.0), 6000);
    }

    #[test]
    fn dense_candidate_requires_single_monotonic_source() {
        let mk = |seek: f64, src: &str| Job {
            idx: 0,
            seek,
            src: src.to_string(),
            out: String::new(),
        };
        let src = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        let dense: Vec<Job> = (0..20).map(|i| mk(i as f64 * 0.6, &src)).collect();
        assert!(dense_candidate(&dense));
        let sparse: Vec<Job> = (0..20).map(|i| mk(i as f64 * 5.0, &src)).collect();
        assert!(!dense_candidate(&sparse));
        let unsorted = vec![mk(5.0, &src), mk(1.0, &src)];
        assert!(!dense_candidate(&unsorted));
        let two_sources = vec![mk(0.0, &src), mk(0.5, "other.mp4")];
        assert!(!dense_candidate(&two_sources));
    }
}
