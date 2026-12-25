//! Lecture des métadonnées et miniatures avec FFmpeg. Les arguments sont construits ici uniquement.
pub mod compose;
pub mod dynamic;
pub mod edit;
#[cfg(test)]
mod long_tests;
pub mod subtitles;
pub mod timeline;
pub mod transcribe;
pub mod transitions;

use std::path::{Path, PathBuf};
use std::process::Command;

/// Une application lancée depuis le Finder n'a pas le PATH du terminal : on cherche aux endroits connus.
pub fn find_tool(name: &str) -> Option<PathBuf> {
    [
        "/opt/homebrew/opt/ffmpeg/bin",
        "/opt/homebrew/opt/whisper.cpp/bin",
        "/opt/homebrew/bin",
        "/usr/local/bin",
    ]
    .iter()
    .map(|folder| Path::new(folder).join(name))
    .find(|path| path.is_file())
}

pub fn duration_ms(video: &Path) -> Option<i64> {
    let output = Command::new(find_tool("ffprobe")?)
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(video)
        .output()
        .ok()?;
    let seconds: f64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    Some((seconds * 1000.0).round() as i64)
}

/// Image prise à une seconde, ou à la première image si la vidéo est plus courte.
pub fn thumbnail(video: &Path, target: &Path) -> bool {
    let Some(ffmpeg) = find_tool("ffmpeg") else {
        return false;
    };
    ["1", "0"].iter().any(|position| {
        let ran = Command::new(&ffmpeg)
            .args(["-v", "error", "-y", "-ss", position, "-i"])
            .arg(video)
            .args(["-frames:v", "1", "-vf", "scale=480:-2"])
            .arg(target)
            .status();
        ran.is_ok_and(|status| status.success()) && target.is_file()
    })
}
