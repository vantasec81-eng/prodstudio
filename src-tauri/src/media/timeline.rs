//! Repères visuels de la ligne de temps : forme d'onde et bande d'images. La vidéo n'est que lue.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::compose::{fail, tool};
use crate::errors::AppError;

const RATE: usize = 8000;
const PEAKS: usize = 4000;
/// Nombre d'images de la bande.
pub const FRAMES: usize = 40;

/// Niveau sonore maximal (0 à 1) par tranche régulière ; vide si la vidéo n'a pas de son.
pub fn peaks(video: &Path, duration: f64) -> Result<Vec<f32>, AppError> {
    let mut child = Command::new(tool("ffmpeg")?)
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(video)
        .args(["-vn", "-ac", "1", "-ar", "8000", "-f", "s16le", "pipe:1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut output = child.stdout.take().ok_or(AppError::StateUnavailable)?;
    // Lecture par blocs : une longue vidéo ne tient pas en mémoire.
    let per_peak = ((duration * RATE as f64) as usize / PEAKS).max(RATE / 50);
    let mut block = [0u8; 16 * 1024];
    let (mut peaks, mut max, mut count, mut carry) = (Vec::new(), 0u16, 0, None::<u8>);
    loop {
        let read = output.read(&mut block)?;
        if read == 0 {
            break;
        }
        for &byte in &block[..read] {
            let Some(low) = carry.take() else {
                carry = Some(byte);
                continue;
            };
            max = max.max(i16::from_le_bytes([low, byte]).unsigned_abs());
            count += 1;
            if count == per_peak {
                peaks.push(f32::from(max) / 32768.0);
                (max, count) = (0, 0);
            }
        }
    }
    child.wait()?;
    if count > 0 {
        peaks.push(f32::from(max) / 32768.0);
    }
    Ok(peaks)
}

/// Bande de `FRAMES` images réparties sur la vidéo, fabriquée une fois par version.
pub fn filmstrip(video: &Path, duration: f64, folder: &Path) -> Result<PathBuf, AppError> {
    let stem = video.file_stem().unwrap_or_default().to_string_lossy();
    let target = folder.join(format!("filmstrip-{stem}.jpg"));
    if target.is_file() {
        return Ok(target);
    }
    std::fs::create_dir_all(folder)?;
    let ffmpeg = tool("ffmpeg")?;
    let partial = target.with_extension("part");
    // Une recherche par image : bien plus rapide que de décoder toute la vidéo.
    let mut command = Command::new(&ffmpeg);
    command.args(["-v", "error", "-y", "-nostdin"]);
    let mut graph = String::new();
    for i in 0..FRAMES {
        let at = duration * (i as f64 + 0.5) / FRAMES as f64;
        command.args(["-ss", &format!("{at:.3}"), "-i"]).arg(video);
        graph.push_str(&format!("[{i}:v]scale=160:90,setsar=1[f{i}];"));
    }
    (0..FRAMES).for_each(|i| graph.push_str(&format!("[f{i}]")));
    graph.push_str(&format!("hstack=inputs={FRAMES}[out]"));
    let status = command
        .arg("-filter_complex")
        .arg(graph)
        .args([
            "-map",
            "[out]",
            "-frames:v",
            "1",
            "-q:v",
            "5",
            "-f",
            "mjpeg",
        ])
        .arg(&partial)
        .status()?;
    if !status.success() {
        let _ = std::fs::remove_file(&partial);
        return Err(fail("bande d'images impossible à créer"));
    }
    std::fs::rename(&partial, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_sound_and_builds_the_filmstrip() {
        let Some(ffmpeg) = crate::media::find_tool("ffmpeg") else {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        };
        let base = std::env::temp_dir().join(format!("pcs-timeline-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let video = base.join("v.mp4");
        // 4 s de son puis 4 s de silence.
        assert!(Command::new(ffmpeg)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=d=8:s=320x240:r=30"
            ])
            .args([
                "-f",
                "lavfi",
                "-i",
                "sine=d=4,apad=pad_dur=4",
                "-shortest",
                "-pix_fmt",
                "yuv420p"
            ])
            .arg(&video)
            .status()
            .unwrap()
            .success());
        let levels = peaks(&video, 8.0).unwrap();
        let half = levels.len() / 2;
        assert!(levels[..half - 5].iter().all(|&p| p > 0.05));
        assert!(levels[half + 5..].iter().all(|&p| p < 0.01));
        let strip = filmstrip(&video, 8.0, &base.join("edits")).unwrap();
        assert!(strip.metadata().unwrap().len() > 1000);
        std::fs::remove_dir_all(base).unwrap();
    }
}
