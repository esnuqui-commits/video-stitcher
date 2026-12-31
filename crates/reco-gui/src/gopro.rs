//! Turn an exported GoPro Max 360 video into the court-only panorama the built-in calibration expects.
//!
//! Stabilised 360 exports drift slowly in yaw. The drift is measured on a band above the court,
//! then a moving 150 x 60 degree crop cancels it. Several files of one match share the first
//! file's framing, so the court stays put across the joins.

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
        .map_err(|e| format!("No se pudo abrir ffprobe: {e}"))?;
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "Este archivo no es un vídeo que se pueda leer".to_string())?;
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
        _ => Err("Este archivo no es un vídeo que se pueda leer".into()),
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

/// Yaw offset of `frame` against `reference`, searched over the whole sphere, in columns.
fn align(reference: &[u8], frame: &[u8]) -> i64 {
    let half = COLS as i64 / 2;
    (-half..half)
        .min_by_key(|&shift| (cost(reference, frame, shift), shift.abs()))
        .unwrap_or(0)
}

/// GoPro names put the chapter before the recording (`GS020123`), so plain name order mixes matches.
pub(crate) fn sort_recordings(paths: &mut [PathBuf]) {
    paths.sort_by_key(|path| {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_uppercase();
        let digits = name.get(2..8).filter(|digits| {
            name.starts_with('G')
                && name.is_ascii()
                && digits.bytes().all(|byte| byte.is_ascii_digit())
        });
        match digits {
            Some(digits) => (format!("G{}{}", &digits[2..], &digits[..2]), name),
            None => (name.clone(), name),
        }
    });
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
) -> Result<Vec<Vec<u8>>, String> {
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
        return Err("Cancelado".into());
    }
    let mut frames = frames.into_inner().unwrap_or_else(|e| e.into_inner());
    while frames.len() > 1 && frames.last().is_some_and(Option::is_none) {
        frames.pop();
    }
    frames
        .into_iter()
        .collect::<Option<_>>()
        .ok_or("No se han podido leer partes del vídeo".into())
}

struct Clip<'a> {
    video: &'a Path,
    width: f64,
    height: f64,
    duration: f64,
    /// Whole-pixel yaw offset of the first frame against the first clip.
    offset: f64,
    /// Drift after that, in pixels, one value per `STEP_SECS`.
    drift: Vec<f64>,
}

/// Prepare `videos` in order and return the new files, each written next to its source.
/// The sources are never modified.
pub(crate) fn prepare(
    videos: &[PathBuf],
    cancel: &AtomicBool,
    progress: impl Fn(f32) + Sync,
) -> Result<Vec<PathBuf>, String> {
    let named = |video: &Path, error: String| {
        let name = video.file_name().unwrap_or_default().to_string_lossy();
        format!("{name}: {error}")
    };
    // Check every file before the slow work starts.
    let mut sizes = Vec::new();
    for video in videos {
        let (width, height, duration) = probe(video).map_err(|e| named(video, e))?;
        if width != 2.0 * height {
            return Err(named(
                video,
                format!(
                    "este vídeo es de {width}x{height}. Expórtalo con GoPro Player como 360 / equirectangular (el doble de ancho que de alto)."
                ),
            ));
        }
        if (width, height) != (5376.0, 2688.0) {
            return Err(named(
                video,
                format!(
                    "este vídeo es de {width}x{height}. Expórtalo con GoPro Player a 5376x2688."
                ),
            ));
        }
        sizes.push((width, height, duration));
    }
    let total: f64 = sizes.iter().map(|size| size.2).sum();

    let mut clips = Vec::new();
    let mut reference: Option<Vec<u8>> = None;
    let mut elapsed = 0.0;
    for (video, &(width, height, duration)) in videos.iter().zip(&sizes) {
        let step = |p: f32| progress(0.2 * ((elapsed + f64::from(p) * duration) / total) as f32);
        let frames =
            measure(video, height, duration, cancel, &step).map_err(|e| named(video, e))?;
        let gain = width / COLS as f64;
        let offset = reference
            .as_ref()
            .map_or(0, |reference| align(reference, &frames[0]));
        let drift: Vec<f64> = drift(&frames).into_iter().map(|p| p * gain).collect();
        log::info!(
            "GoPro yaw for {video:?}: starts at {:.1} degrees, drifts {:.1}",
            offset as f64 * 360.0 / COLS as f64,
            drift[drift.len() - 1] * 360.0 / width
        );
        reference.get_or_insert_with(|| frames[0].clone());
        clips.push(Clip {
            video,
            width,
            height,
            duration,
            offset: offset as f64 * gain,
            drift,
        });
        elapsed += duration;
    }

    let mut outputs = Vec::new();
    let mut elapsed = 0.0;
    for clip in &clips {
        let step = |p: f32| {
            progress(0.2 + 0.8 * ((elapsed + f64::from(p) * clip.duration) / total) as f32);
        };
        outputs.push(render(clip, cancel, &step).map_err(|e| named(clip.video, e))?);
        elapsed += clip.duration;
    }
    Ok(outputs)
}

fn render(clip: &Clip, cancel: &AtomicBool, progress: &impl Fn(f32)) -> Result<PathBuf, String> {
    let Clip {
        video,
        width,
        height,
        duration,
        offset,
        ref drift,
    } = *clip;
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
    std::fs::create_dir_all(&scratch).map_err(|e| format!("No se pudo crear {scratch:?}: {e}"))?;
    let result = std::fs::write(scratch.join("c.txt"), commands)
        .map_err(|e| format!("No se pudo guardar el recorte: {e}"))
        .and_then(|()| {
            // `hpos` rolls right, so undo a rightward offset with its complement.
            // Rolling first keeps the crop inside the frame whatever the offset.
            let roll = if offset == 0.0 {
                String::new()
            } else {
                format!("scroll=hpos={:.9},", (-offset).rem_euclid(width) / width)
            };
            let filter = format!("{roll}sendcmd=f=c.txt,crop={w}:{h}:{first}:{y}");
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
                match convert(command, duration, cancel, progress) {
                    Ok(()) => return Ok(()),
                    Err(e) => error = e,
                }
                if cancel.load(Ordering::Relaxed) {
                    return Err("Cancelado".into());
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
    std::fs::rename(&partial, &output)
        .map_err(|e| format!("No se pudo guardar {output:?}: {e}"))?;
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
        .map_err(|e| format!("No se pudo abrir ffmpeg: {e}"))?;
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
            .unwrap_or("Ha fallado la conversión")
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

    #[test]
    fn recordings_sort_by_number_then_chapter() {
        let mut names: Vec<PathBuf> = ["GS020123.mp4", "GS010124.mp4", "GS010123.mp4"]
            .map(PathBuf::from)
            .to_vec();
        sort_recordings(&mut names);
        assert_eq!(
            names,
            ["GS010123.mp4", "GS020123.mp4", "GS010124.mp4"].map(PathBuf::from)
        );
    }

    /// `RECO_GOPRO_SAMPLE="a.mp4;b.mp4" cargo test -- --ignored prepares_real_exports`
    #[test]
    #[ignore = "needs 5376x2688 videos"]
    fn prepares_real_exports() {
        let videos: Vec<PathBuf> = std::env::var("RECO_GOPRO_SAMPLE")
            .unwrap()
            .split(';')
            .map(PathBuf::from)
            .collect();
        let last = Mutex::new(0.0);
        let outputs = prepare(&videos, &AtomicBool::new(false), |p| {
            *last.lock().unwrap() = p;
        })
        .unwrap();
        assert_eq!(outputs.len(), videos.len());
        assert!(*last.lock().unwrap() > 0.9);
        for output in outputs {
            let (w, h, _) = probe(&output).unwrap();
            assert_eq!((w, h), (2240.0, 896.0));
        }
    }
}
