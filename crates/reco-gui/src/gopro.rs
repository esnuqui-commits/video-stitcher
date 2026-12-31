//! Turn an exported GoPro Max 360 video into the court-only panorama the built-in calibration expects.
//!
//! Stabilised 360 exports drift slowly in yaw. The drift is measured on a band above the court,
//! then a moving 150 x 60 degree crop cancels it.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const COLS: usize = 1344;
const ROWS: usize = 12;
const STEP_SECS: f64 = 10.0;
/// Largest yaw change searched between samples, in columns (about 6 degrees).
const SEARCH: i64 = 24;

fn even(value: f64) -> i64 {
    (value / 2.0).round() as i64 * 2
}

/// Prefer the converter shipped next to the app; fall back to `PATH` for development builds.
fn tool(name: &str) -> Command {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let bundled = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|folder| folder.join(&file)))
        .filter(|path| path.is_file());
    #[allow(unused_mut)]
    let mut command = Command::new(bundled.unwrap_or_else(|| PathBuf::from(&file)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command.stdin(Stdio::null());
    command
}

fn probe(video: &Path) -> Result<(f64, f64, f64), String> {
    let output = tool("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0"])
        .args(["-show_entries", "stream=width,height:format=duration"])
        .args(["-of", "json"])
        .arg(video)
        .output()
        .map_err(|e| format!("Cannot start ffprobe: {e}"))?;
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "This file is not a readable video".to_string())?;
    let stream = &json["streams"][0];
    let duration = json["format"]["duration"]
        .as_str()
        .and_then(|text| text.parse().ok());
    match (
        stream["width"].as_f64(),
        stream["height"].as_f64(),
        duration,
    ) {
        (Some(w), Some(h), Some(d)) => Ok((w, h, d)),
        _ => Err("This file is not a readable video".into()),
    }
}

/// Sum of absolute differences with `b` shifted by `shift` columns, wrapping around the sphere.
fn cost(a: &[u8], b: &[u8], shift: i64) -> u64 {
    let shift = shift.rem_euclid(COLS as i64) as usize;
    a.chunks_exact(COLS)
        .zip(b.chunks_exact(COLS))
        .map(|(a, b)| {
            a.iter()
                .zip(b[shift..].iter().chain(&b[..shift]))
                .map(|(x, y)| u64::from(x.abs_diff(*y)))
                .sum::<u64>()
        })
        .sum()
}

/// Accumulated drift of each sample, in sample columns.
fn drift(frames: &[Vec<u8>]) -> Vec<f64> {
    let mut positions = vec![0.0_f64];
    let (mut reference, mut base) = (&frames[0], 0.0_f64);
    for frame in &frames[1..] {
        let centre = (positions[positions.len() - 1] - base).round() as i64;
        let costs: Vec<f64> = (centre - SEARCH..=centre + SEARCH)
            .map(|shift| cost(reference, frame, shift) as f64)
            .collect();
        let best = (0..costs.len())
            .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
            .unwrap_or(SEARCH as usize);
        let mut fraction = 0.0;
        if best > 0 && best + 1 < costs.len() {
            let curve = costs[best - 1] - 2.0 * costs[best] + costs[best + 1];
            if curve > 0.0 {
                fraction = 0.5 * (costs[best - 1] - costs[best + 1]) / curve;
            }
        }
        let position = base + (centre - SEARCH + best as i64) as f64 + fraction;
        positions.push(position);
        if (position - base).abs() > 40.0 {
            (reference, base) = (frame, position);
        }
    }
    positions
}

fn sample(video: &Path, height: f64, seconds: f64) -> Option<Vec<u8>> {
    let filter = format!(
        "crop=iw:{}:0:{},scale={COLS}:{ROWS}:flags=area,format=gray",
        even(height * 25.0 / 180.0),
        even(height * 60.0 / 180.0)
    );
    let mut bytes = tool("ffmpeg")
        .args(["-v", "error", "-noaccurate_seek", "-ss"])
        .arg(format!("{seconds:.2}"))
        .arg("-i")
        .arg(video)
        .args(["-an", "-frames:v", "1", "-vf", &filter])
        .args(["-f", "rawvideo", "-"])
        .output()
        .ok()?
        .stdout;
    bytes.truncate(COLS * ROWS);
    (bytes.len() == COLS * ROWS).then_some(bytes)
}

fn measure(
    video: &Path,
    height: f64,
    duration: f64,
    cancel: &AtomicBool,
    progress: &(impl Fn(f32) + Sync),
) -> Result<Vec<f64>, String> {
    let count = ((duration - 2.0).max(0.0) / STEP_SECS) as usize + 1;
    let frames = Mutex::new(vec![None; count]);
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= count || cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let frame = sample(video, height, index as f64 * STEP_SECS);
                    frames.lock().unwrap_or_else(|e| e.into_inner())[index] = frame;
                    progress((done.fetch_add(1, Ordering::Relaxed) + 1) as f32 / count as f32);
                }
            });
        }
    });
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    let mut frames = frames.into_inner().unwrap_or_else(|e| e.into_inner());
    while frames.len() > 1 && frames.last().is_some_and(Option::is_none) {
        frames.pop();
    }
    let frames: Vec<_> = frames
        .into_iter()
        .collect::<Option<_>>()
        .ok_or("Some parts of the video could not be read")?;
    Ok(drift(&frames))
}

/// Prepare `video` and return the new file, written next to it. The source is never modified.
pub(crate) fn prepare(
    video: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(f32) + Sync,
) -> Result<PathBuf, String> {
    let (width, height, duration) = probe(video)?;
    if width != 2.0 * height {
        return Err(format!(
            "This video is {width}x{height}. Export it from GoPro Player as 360 / equirectangular (twice as wide as tall)."
        ));
    }
    if (width, height) != (5376.0, 2688.0) {
        return Err(format!(
            "This video is {width}x{height}. Export it from GoPro Player at 5376x2688."
        ));
    }
    let gain = width / COLS as f64;
    let drift: Vec<f64> = measure(video, height, duration, cancel, &|p| progress(p * 0.2))?
        .into_iter()
        .map(|p| p * gain)
        .collect();
    log::info!(
        "GoPro yaw drift: {:.1} degrees",
        drift[drift.len() - 1] * 360.0 / width
    );

    let (w, h, y) = (
        even(width * 150.0 / 360.0),
        even(height * 60.0 / 180.0),
        even(height * 68.0 / 180.0),
    );
    let limit = width - w as f64;
    let crop_x = |seconds: f64| {
        let at = seconds / STEP_SECS;
        // Past the last sample, keep the latest rate until the video ends.
        let i = (at as usize).min(drift.len().saturating_sub(2));
        let j = (i + 1).min(drift.len() - 1);
        let moved = drift[i] + (drift[j] - drift[i]) * (at - i as f64);
        even((limit / 2.0 + moved).clamp(0.0, limit))
    };
    let first = crop_x(0.0);
    let mut last = first;
    let mut commands = format!("0.0 crop x {first};\n");
    for tick in 1..=(duration * 10.0) as usize {
        let seconds = tick as f64 / 10.0;
        let x = crop_x(seconds);
        if x != last {
            commands.push_str(&format!("{seconds:.1} crop x {x};\n"));
            last = x;
        }
    }

    let folder = video.parent().unwrap_or(Path::new("."));
    let stem = video.file_stem().unwrap_or_default().to_string_lossy();
    let output = folder.join(format!("{stem} - campo.mp4"));
    let partial = folder.join(format!("{stem} - campo.partial.mp4"));
    // A relative name keeps drive letters and spaces out of the filter syntax.
    let scratch = std::env::temp_dir().join(format!("reco-gopro-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&scratch).map_err(|e| format!("Cannot create {scratch:?}: {e}"))?;
    let result = std::fs::write(scratch.join("c.txt"), commands)
        .map_err(|e| format!("Cannot write crop commands: {e}"))
        .and_then(|()| {
            let filter = format!("sendcmd=f=c.txt,crop={w}:{h}:{first}:{y}");
            let mut error = String::new();
            for (input, encoder) in encoders() {
                let mut command = tool("ffmpeg");
                command
                    .current_dir(&scratch)
                    .args(["-v", "error", "-nostats", "-progress", "pipe:1", "-y"])
                    .args(input)
                    .arg("-i")
                    .arg(std::path::absolute(video).unwrap_or_else(|_| video.into()))
                    .args(["-map", "0:v:0", "-map", "0:a:0?", "-vf", &filter])
                    .args(encoder)
                    .args(["-c:a", "aac", "-movflags", "+faststart"])
                    .arg(std::path::absolute(&partial).unwrap_or_else(|_| partial.clone()));
                match convert(command, duration, cancel, &|p| progress(0.2 + p * 0.8)) {
                    Ok(()) => return Ok(()),
                    Err(e) => error = e,
                }
                if cancel.load(Ordering::Relaxed) {
                    return Err("Cancelled".into());
                }
                log::warn!("GoPro conversion attempt failed: {error}");
            }
            Err(error)
        });
    let _ = std::fs::remove_dir_all(&scratch);
    if let Err(error) = result {
        let _ = std::fs::remove_file(&partial);
        return Err(error);
    }
    std::fs::rename(&partial, &output).map_err(|e| format!("Cannot save {output:?}: {e}"))?;
    Ok(output)
}

type Args = &'static [&'static str];

/// Hardware first on macOS, then the software encoder that works everywhere.
fn encoders() -> Vec<(Args, Args)> {
    let software: (Args, Args) = (
        &[],
        &[
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "19", "-pix_fmt", "yuv420p",
        ],
    );
    let hardware: (Args, Args) = (
        &["-hwaccel", "videotoolbox"],
        &[
            "-c:v",
            "hevc_videotoolbox",
            "-b:v",
            "30M",
            "-tag:v",
            "hvc1",
            "-pix_fmt",
            "yuv420p",
        ],
    );
    if cfg!(target_os = "macos") {
        vec![hardware, software]
    } else {
        vec![software]
    }
}

fn convert(
    mut command: Command,
    duration: f64,
    cancel: &AtomicBool,
    progress: &impl Fn(f32),
) -> Result<(), String> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Cannot start ffmpeg: {e}"))?;
    let stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(mut stderr) = stderr {
            let _ = stderr.read_to_end(&mut text);
        }
        String::from_utf8_lossy(&text).into_owned()
    });
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                break;
            }
            if let Some(us) = line.strip_prefix("out_time_us=")
                && let Ok(us) = us.trim().parse::<f64>()
            {
                progress((us / 1e6 / duration).clamp(0.0, 1.0) as f32);
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let errors = errors.join().unwrap_or_default();
    if status.success() {
        Ok(())
    } else {
        Err(errors
            .lines()
            .last()
            .unwrap_or("The conversion failed")
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_follows_a_shifting_panorama_past_the_reference_change() {
        let texture = |x: usize| (128.0 + 100.0 * (x as f64 * 0.05).sin()) as u8;
        // A whole number of periods would be ambiguous; add a unique landmark.
        let scene: Vec<u8> = (0..COLS)
            .map(|x| {
                if (600..640).contains(&x) {
                    255
                } else {
                    texture(x)
                }
            })
            .collect();
        let frames: Vec<Vec<u8>> = (0..20)
            .map(|i| {
                let mut row = scene.clone();
                row.rotate_right(i * 15);
                row.repeat(ROWS)
            })
            .collect();
        let measured = drift(&frames);
        assert!((measured[19] - 285.0).abs() < 1.0, "{measured:?}");
    }

    /// `RECO_GOPRO_SAMPLE=video.mp4 cargo test -- --ignored prepares_a_real_export`
    #[test]
    #[ignore = "needs a 5376x2688 video"]
    fn prepares_a_real_export() {
        let video = PathBuf::from(std::env::var("RECO_GOPRO_SAMPLE").unwrap());
        let output = prepare(&video, &AtomicBool::new(false), |p| eprintln!("{p:.2}")).unwrap();
        let (w, h, _) = probe(&output).unwrap();
        assert_eq!((w, h), (2240.0, 896.0));
    }
}
