//! Transcription locale avec Whisper.cpp. Aucun son ne quitte la machine.
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use super::find_tool;
use crate::errors::AppError;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Line {
    /// Secondes depuis le début de la vidéo.
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Transcript {
    pub version: u32,
    pub language: String,
    pub model: String,
    /// Nom du MP4 transcrit, pour repérer une transcription devenue ancienne.
    pub source: String,
    pub segments: Vec<Line>,
}

fn fail(message: impl Into<String>) -> AppError {
    AppError::Capture(message.into())
}

/// Modèles `ggml-*.bin` installés, du plus petit au plus grand.
pub fn models(folder: &Path) -> Vec<String> {
    let mut found: Vec<(u64, String)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let valid = name.starts_with("ggml-") && name.ends_with(".bin");
            valid.then(|| Some((entry.metadata().ok()?.len(), name)))?
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

fn file(project: &Path) -> PathBuf {
    project.join("transcript").join("transcript.json")
}

pub fn load(project: &Path) -> Result<Option<Transcript>, AppError> {
    match std::fs::read(file(project)) {
        Ok(bytes) => Ok(Some(
            serde_json::from_slice(&bytes).map_err(std::io::Error::from)?,
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Écriture complète puis renommage : une coupure ne laisse jamais un fichier tronqué.
fn store(project: &Path, transcript: &Transcript) -> Result<(), AppError> {
    let target = file(project);
    let partial = target.with_extension("part");
    let json = serde_json::to_vec_pretty(transcript).map_err(std::io::Error::from)?;
    std::fs::create_dir_all(project.join("transcript"))?;
    std::fs::write(&partial, json)?;
    std::fs::rename(partial, target)?;
    Ok(())
}

/// Seul le texte est modifiable ; les horodatages restent ceux de Whisper.
pub fn correct(project: &Path, index: usize, text: &str) -> Result<(), AppError> {
    let mut transcript = load(project)?.ok_or(AppError::NotFound)?;
    let line = transcript
        .segments
        .get_mut(index)
        .ok_or(AppError::NotFound)?;
    line.text = text.trim().to_string();
    store(project, &transcript)
}

#[derive(Deserialize)]
struct Raw {
    result: RawResult,
    transcription: Vec<RawLine>,
}
#[derive(Deserialize)]
struct RawResult {
    language: String,
}
#[derive(Deserialize)]
struct RawLine {
    offsets: Offsets,
    text: String,
}
#[derive(Deserialize)]
struct Offsets {
    from: u64,
    to: u64,
}

/// Lance Whisper sur le son de la vidéo : langue détectée et passages horodatés.
fn recognise(
    video: &Path,
    model: &Path,
    project: &Path,
    extra: &[&str],
    progress: impl Fn(f64),
) -> Result<(String, Vec<Line>), AppError> {
    let ffmpeg = find_tool("ffmpeg").ok_or_else(|| fail("FFmpeg est introuvable"))?;
    let whisper = find_tool("whisper-cli")
        .ok_or_else(|| fail("Whisper est introuvable (brew install whisper.cpp)"))?;
    let folder = project.join("transcript");
    std::fs::create_dir_all(&folder)?;
    let audio = folder.join("audio.wav");
    let output = folder.join("whisper");
    let raw_file = folder.join("whisper.json");

    let extracted = Command::new(ffmpeg)
        .args(["-v", "error", "-y", "-nostdin", "-i"])
        .arg(video)
        .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
        .arg(&audio)
        .status()?;
    if !extracted.success() {
        return Err(fail("la vidéo n'a pas de piste audio lisible"));
    }

    let mut child = Command::new(whisper)
        .arg("-m")
        .arg(model)
        .args(["-l", "fr", "-oj", "-pp", "-np"])
        .args(extra)
        .arg("-of")
        .arg(&output)
        .arg("-f")
        .arg(&audio)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let errors = child.stderr.take().ok_or(AppError::StateUnavailable)?;
    let mut last = String::new();
    for line in BufReader::new(errors).lines().map_while(Result::ok) {
        if let Some((_, percent)) = line.split_once("progress =") {
            if let Ok(percent) = percent.trim().trim_end_matches('%').parse::<f64>() {
                progress((percent / 100.0).clamp(0.0, 0.99));
            }
        } else if !line.trim().is_empty() {
            last = line;
        }
    }
    let status = child.wait()?;
    let _ = std::fs::remove_file(&audio);
    if !status.success() {
        return Err(fail(format!("transcription échouée : {last}")));
    }

    // Whisper peut couper un caractère accentué entre deux segments : on tolère l'UTF-8 invalide.
    let bytes = std::fs::read(&raw_file)?;
    let raw: Raw =
        serde_json::from_str(&String::from_utf8_lossy(&bytes)).map_err(std::io::Error::from)?;
    let _ = std::fs::remove_file(raw_file);
    let segments = raw
        .transcription
        .into_iter()
        .map(|line| Line {
            start: line.offsets.from as f64 / 1000.0,
            end: line.offsets.to as f64 / 1000.0,
            text: line.text.trim().to_string(),
        })
        .filter(|line| !line.text.is_empty())
        .collect();
    Ok((raw.result.language, segments))
}

fn words_file(project: &Path) -> PathBuf {
    project.join("transcript").join("words.json")
}

/// Instants mot par mot, pour les coupes serrées et les sous-titres animés.
pub fn transcribe_words(
    video: &Path,
    model: &Path,
    project: &Path,
    progress: impl Fn(f64),
) -> Result<(), AppError> {
    // L'amorce encourage Whisper à écrire les hésitations au lieu de les effacer.
    let extra = [
        "-ml",
        "1",
        "-sow",
        "--prompt",
        "Euh, alors, hum, euh, donc...",
    ];
    let (language, mut segments) = recognise(video, model, project, &extra, progress)?;
    super::dynamic::trim_to_speech(&mut segments, &crate::claude::silences_of(video, 0.45));
    let words = Transcript {
        version: 1,
        language,
        model: String::new(),
        source: video
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        segments,
    };
    let json = serde_json::to_vec(&words).map_err(std::io::Error::from)?;
    std::fs::write(words_file(project), json)?;
    Ok(())
}

/// Mots reconnus pour cette vidéo ; vide s'ils n'ont pas été demandés.
pub fn words(project: &Path, source: &str) -> Vec<Line> {
    std::fs::read(words_file(project))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Transcript>(&bytes).ok())
        .filter(|w| w.source == source)
        .map_or_else(Vec::new, |w| w.segments)
}

/// Transcrit la vidéo. Une transcription précédente est conservée sous `transcript.previous.json`.
pub fn transcribe(
    video: &Path,
    model: &Path,
    project: &Path,
    progress: impl Fn(f64),
) -> Result<(), AppError> {
    let (language, segments) = recognise(video, model, project, &[], progress)?;
    let transcript = Transcript {
        version: 1,
        language,
        model: model
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        source: video
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        segments,
    };
    if file(project).is_file() {
        std::fs::copy(
            file(project),
            project.join("transcript/transcript.previous.json"),
        )?;
    }
    store(project, &transcript)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcribes_french_speech_then_keeps_corrections() {
        let home = std::env::var("HOME").unwrap();
        let folder = PathBuf::from(home)
            .join("Library/Application Support/local.personalcoursestudio/models");
        let (Some(model), Some(_), Some(ffmpeg)) = (
            models(&folder).first().map(|name| folder.join(name)),
            find_tool("whisper-cli"),
            find_tool("ffmpeg"),
        ) else {
            eprintln!("Whisper, modèle ou FFmpeg absent : test ignoré");
            return;
        };
        let base = std::env::temp_dir().join(format!("pcs-whisper-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let speech = base.join("speech.aiff");
        assert!(Command::new("/usr/bin/say")
            .args(["-v", "Thomas", "-o"])
            .arg(&speech)
            .arg("Bonjour et bienvenue dans ce cours sur les réseaux.")
            .status()
            .unwrap()
            .success());
        let video = base.join("cours.m4a");
        assert!(Command::new(ffmpeg)
            .args(["-v", "error", "-y", "-i"])
            .arg(&speech)
            .arg(&video)
            .status()
            .unwrap()
            .success());

        let project = base.join("project");
        assert!(load(&project).unwrap().is_none());
        transcribe(&video, &model, &project, |_| {}).unwrap();
        let first = load(&project).unwrap().unwrap();
        let text = first.segments[0].text.to_lowercase();
        assert!(text.contains("bienvenue"), "{text}");
        assert!(first.segments[0].end > first.segments[0].start);

        correct(&project, 0, "  Texte corrigé  ").unwrap();
        assert!(correct(&project, 99, "x").is_err());
        let fixed = load(&project).unwrap().unwrap();
        assert_eq!(fixed.segments[0].text, "Texte corrigé");
        assert_eq!(fixed.segments[0].start, first.segments[0].start);

        // Une nouvelle transcription garde la version corrigée de côté.
        transcribe(&video, &model, &project, |_| {}).unwrap();
        let previous =
            std::fs::read_to_string(project.join("transcript/transcript.previous.json")).unwrap();
        assert!(previous.contains("Texte corrigé"));
        std::fs::remove_dir_all(base).unwrap();
    }
}
