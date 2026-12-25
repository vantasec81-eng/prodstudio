//! Assemble les segments d'un enregistrement en un MP4. Les sources ne sont que lues ; le résultat
//! est écrit à part, vérifié, puis renommé.
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use super::{duration_ms, find_tool};
use crate::errors::AppError;

const FPS: u32 = 30;

struct Segment {
    screen: PathBuf,
    camera: Option<Camera>,
    duration: f64,
}

struct Camera {
    file: PathBuf,
    /// Retard de la webcam sur l'écran au début du segment, en secondes.
    offset: f64,
    has_audio: bool,
    size: (u32, u32),
}

#[derive(Deserialize, Default)]
struct Timing {
    camera_offset_s: Option<f64>,
    duration_s: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    corner: String,
    webcam_size: f64,
}

pub(super) fn fail(message: impl Into<String>) -> AppError {
    AppError::Capture(message.into())
}

pub(super) fn tool(name: &str) -> Result<PathBuf, AppError> {
    find_tool(name).ok_or_else(|| fail(format!("{name} est introuvable (brew install ffmpeg)")))
}

/// Largeur, hauteur et présence d'une piste audio ; `None` si le fichier est illisible.
pub(super) fn probe(file: &Path) -> Option<((u32, u32), bool)> {
    let output = Command::new(find_tool("ffprobe")?)
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type,width,height",
        ])
        .args(["-of", "compact"])
        .arg(file)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let field = |line: &str, key: &str| -> Option<u32> {
        line.split('|')
            .find_map(|part| part.strip_prefix(key)?.parse().ok())
    };
    let size = text
        .lines()
        .find_map(|line| Some((field(line, "width=")?, field(line, "height=")?)))?;
    Some((size, text.contains("codec_type=audio")))
}

/// Segments exploitables, dans l'ordre. Un segment interrompu (sans durée enregistrée) est mesuré.
fn segments(session: &Path) -> Vec<Segment> {
    (1..1000)
        .map(|number| (number, session.join(format!("screen-{number:03}.mov"))))
        .take_while(|(_, screen)| screen.is_file())
        .filter_map(|(number, screen)| {
            let timing: Timing = std::fs::read(session.join(format!("segment-{number:03}.json")))
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
            probe(&screen)?;
            let duration = timing
                .duration_s
                .or_else(|| duration_ms(&screen).map(|ms| ms as f64 / 1000.0))
                .filter(|seconds| *seconds > 0.1)?;
            let file = session.join(format!("camera-{number:03}.mov"));
            let camera = probe(&file).map(|(size, has_audio)| Camera {
                offset: timing.camera_offset_s.unwrap_or(0.0).clamp(0.0, duration),
                file,
                has_audio,
                size,
            });
            Some(Segment {
                screen,
                camera,
                duration,
            })
        })
        .collect()
}

/// Le dossier d'enregistrement le plus récent d'un cours, s'il contient une capture.
pub fn latest_session(course: &Path) -> Option<PathBuf> {
    std::fs::read_dir(course.join("source"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join("screen-001.mov").is_file())
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
}

fn even(value: f64) -> u32 {
    (value / 2.0).round().max(1.0) as u32 * 2
}

/// Masque blanc à coins arrondis, qui découpe la webcam.
fn mask(ffmpeg: &Path, target: &Path, width: u32, height: u32) -> Result<(), AppError> {
    let radius = width / 16;
    let formula = format!(
        "if(lte(hypot(max(0,max({radius}-X,X-(W-1-{radius}))),max(0,max({radius}-Y,Y-(H-1-{radius})))),{radius}),255,0)"
    );
    let status = Command::new(ffmpeg)
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!(
            "color=black:s={width}x{height},format=gray,geq=lum='{formula}'"
        ))
        .args(["-frames:v", "1", "-f", "image2", "-c:v", "png"])
        .arg(target)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(fail("préparation de l'incrustation impossible"))
    }
}

/// Construit le graphe de filtres. Entrées : écran puis webcam de chaque segment, masque en dernier.
fn filter_graph(
    segments: &[Segment],
    canvas: (u32, u32),
    webcam: (u32, u32),
    corner: &str,
    with_audio: bool,
) -> String {
    let (width, height) = canvas;
    let (cam_width, cam_height) = webcam;
    let margin = width / 60;
    let x = if corner.ends_with("left") {
        margin.to_string()
    } else {
        format!("W-w-{margin}")
    };
    let y = if corner.starts_with("top") {
        margin.to_string()
    } else {
        format!("H-h-{margin}")
    };

    let cameras = segments.iter().filter(|s| s.camera.is_some()).count();
    let mask_input: usize = segments.len() + cameras;
    let mut graph = Vec::new();
    if cameras > 0 {
        let outputs: String = (0..cameras).map(|i| format!("[m{i}]")).collect();
        graph.push(format!(
            "[{mask_input}:v]format=gray,split={cameras}{outputs}"
        ));
    }

    let (mut input, mut camera_index, mut joined) = (0, 0, String::new());
    for (i, segment) in segments.iter().enumerate() {
        let duration = segment.duration;
        let background = format!(
            "[{input}:v]fps={FPS},scale={width}:{height},setsar=1,tpad=stop_mode=clone:stop_duration={duration:.3},trim=duration={duration:.3},setpts=PTS-STARTPTS"
        );
        input += 1;
        match &segment.camera {
            None => graph.push(format!("{background},format=yuv420p[v{i}]")),
            Some(camera) => {
                graph.push(format!("{background}[bg{i}]"));
                graph.push(format!(
                    "[{input}:v]fps={FPS},scale={cam_width}:{cam_height},setsar=1,tpad=start_mode=clone:start_duration={:.3},format=rgba[c{i}]",
                    camera.offset
                ));
                graph.push(format!("[c{i}][m{camera_index}]alphamerge[r{i}]"));
                graph.push(format!(
                    "[bg{i}][r{i}]overlay={x}:{y}:eof_action=repeat,trim=duration={duration:.3},format=yuv420p[v{i}]"
                ));
            }
        }
        joined.push_str(&format!("[v{i}]"));
        if with_audio {
            match &segment.camera {
                Some(camera) if camera.has_audio => graph.push(format!(
                    "[{input}:a]aresample=48000,aformat=channel_layouts=mono,adelay={}:all=1,apad,atrim=duration={duration:.3},asetpts=PTS-STARTPTS[a{i}]",
                    (camera.offset * 1000.0).round() as u64
                )),
                _ => graph.push(format!(
                    "anullsrc=r=48000:cl=mono,atrim=duration={duration:.3}[a{i}]"
                )),
            }
            joined.push_str(&format!("[a{i}]"));
        }
        if segment.camera.is_some() {
            input += 1;
            camera_index += 1;
        }
    }

    let count = segments.len();
    if with_audio {
        graph.push(format!("{joined}concat=n={count}:v=1:a=1[v][mix]"));
        // Volume ramené à un niveau d'écoute courant, sans toucher aux sources.
        graph.push("[mix]loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000[a]".into());
    } else {
        graph.push(format!("{joined}concat=n={count}:v=1:a=0[v]"));
    }
    graph.join(";")
}

/// Produit `final/<session>.mp4` et renvoie son chemin. `progress` reçoit une valeur de 0 à 1.
pub fn compose(course: &Path, progress: impl Fn(f64)) -> Result<PathBuf, AppError> {
    let ffmpeg = tool("ffmpeg")?;
    tool("ffprobe")?;
    let session = latest_session(course).ok_or_else(|| fail("aucun enregistrement à composer"))?;
    let segments = segments(&session);
    if segments.is_empty() {
        return Err(fail("aucun segment lisible"));
    }
    let settings: Settings = std::fs::read(session.join("session.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Settings {
            corner: "bottom-right".into(),
            webcam_size: 0.22,
        });
    let (canvas, _) = probe(&segments[0].screen).ok_or_else(|| fail("écran illisible"))?;
    let source = segments
        .iter()
        .find_map(|s| s.camera.as_ref())
        .map_or((16, 9), |camera| camera.size);
    let cam_width = even(f64::from(canvas.0) * settings.webcam_size.clamp(0.1, 0.4));
    let webcam = (
        cam_width,
        even(f64::from(cam_width) * f64::from(source.1) / f64::from(source.0)),
    );
    let with_audio = segments
        .iter()
        .any(|s| s.camera.as_ref().is_some_and(|c| c.has_audio));

    let output_dir = course.join("final");
    std::fs::create_dir_all(&output_dir)?;
    let name = session
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| fail("dossier de session incorrect"))?;
    // Un MP4 existant n'est jamais écrasé.
    let target = (1..)
        .map(|n| match n {
            1 => output_dir.join(format!("{name}.mp4")),
            _ => output_dir.join(format!("{name}-{n}.mp4")),
        })
        .find(|path| !path.exists())
        .ok_or_else(|| fail("nom de fichier indisponible"))?;
    let partial = output_dir.join(format!("{name}.part"));
    let mask_file = output_dir.join(format!("{name}.mask"));

    let mut command = Command::new(&ffmpeg);
    command.args(["-v", "error", "-y", "-nostdin"]);
    for segment in &segments {
        command.arg("-i").arg(&segment.screen);
        if let Some(camera) = &segment.camera {
            command.arg("-i").arg(&camera.file);
        }
    }
    if segments.iter().any(|s| s.camera.is_some()) {
        mask(&ffmpeg, &mask_file, webcam.0, webcam.1)?;
        command
            .args(["-f", "image2", "-c:v", "png", "-i"])
            .arg(&mask_file);
    }
    command
        .arg("-filter_complex")
        .arg(filter_graph(
            &segments,
            canvas,
            webcam,
            &settings.corner,
            with_audio,
        ))
        .args(["-map", "[v]", "-c:v", "h264_videotoolbox", "-b:v", "6M"]);
    if with_audio {
        command.args(["-map", "[a]", "-c:a", "aac", "-b:a", "160k"]);
    }
    command
        .args([
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-f",
            "mp4",
        ])
        .arg(&partial)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let total: f64 = segments.iter().map(|s| s.duration).sum();
    let result = run(command, total, &progress).and_then(|()| verify(&ffmpeg, &partial, total));
    let _ = std::fs::remove_file(&mask_file);
    match result {
        Ok(()) => {
            std::fs::rename(&partial, &target)?;
            Ok(target)
        }
        Err(error) => {
            let _ = std::fs::remove_file(&partial);
            Err(error)
        }
    }
}

/// Convertit une vidéo venue d'ailleurs en MP4 lisible (1920 points au plus, 30 images/s).
/// Le fichier d'origine n'est que lu.
pub fn import(source: &Path, target: &Path, progress: impl Fn(f64)) -> Result<(), AppError> {
    let ffmpeg = tool("ffmpeg")?;
    let total = duration_ms(source).ok_or_else(|| fail("vidéo illisible"))? as f64 / 1000.0;
    if probe(source).is_none() {
        return Err(fail("ce fichier n'a pas d'image"));
    }
    if target.exists() {
        return Err(fail("le fichier de destination existe déjà"));
    }
    let partial = target.with_extension("part");
    let mut command = Command::new(&ffmpeg);
    command
        .args(["-v", "error", "-y", "-nostdin", "-i"])
        .arg(source)
        .args(["-map", "0:v:0", "-map", "0:a:0?", "-vf"])
        .arg(format!(
            "scale=w='min(1920,iw)':h='min(1920,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2,fps={FPS},setsar=1,format=yuv420p"
        ))
        .args(["-af", "loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000"])
        .args(["-c:v", "h264_videotoolbox", "-b:v", "8M", "-c:a", "aac", "-b:a", "160k"])
        .args(["-movflags", "+faststart", "-progress", "pipe:1", "-f", "mp4"])
        .arg(&partial)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let result = run(command, total, &progress).and_then(|()| verify(&ffmpeg, &partial, total));
    match result {
        Ok(()) => Ok(std::fs::rename(&partial, target)?),
        Err(error) => {
            let _ = std::fs::remove_file(&partial);
            Err(error)
        }
    }
}

pub(super) fn run(
    mut command: Command,
    total: f64,
    progress: &impl Fn(f64),
) -> Result<(), AppError> {
    let mut child = command.spawn()?;
    let mut errors = child.stderr.take().ok_or(AppError::StateUnavailable)?;
    // Lu à part : un tampon d'erreurs plein bloquerait FFmpeg.
    let collector = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = errors.read_to_string(&mut text);
        text
    });
    let output = child.stdout.take().ok_or(AppError::StateUnavailable)?;
    for line in BufReader::new(output).lines().map_while(Result::ok) {
        if let Some(done) = line
            .strip_prefix("out_time_us=")
            .and_then(|v| v.parse::<f64>().ok())
        {
            progress((done / 1e6 / total).clamp(0.0, 0.99));
        }
    }
    let status = child.wait()?;
    let errors = collector.join().unwrap_or_default();
    if status.success() {
        Ok(())
    } else {
        let last = errors.lines().last().unwrap_or("erreur inconnue");
        Err(fail(format!("composition échouée : {last}")))
    }
}

/// Durée attendue et décodage complet avant d'accepter le fichier.
pub(super) fn verify(ffmpeg: &Path, video: &Path, expected: f64) -> Result<(), AppError> {
    let duration = duration_ms(video).ok_or_else(|| fail("MP4 produit illisible"))? as f64 / 1000.0;
    if (duration - expected).abs() > 1.0 {
        return Err(fail(format!(
            "durée inattendue : {duration:.1} s au lieu de {expected:.1} s"
        )));
    }
    let decoded = Command::new(ffmpeg)
        .args(["-v", "error", "-xerror", "-nostdin", "-i"])
        .arg(video)
        .args(["-f", "null", "-"])
        .stderr(Stdio::null())
        .status()?;
    if decoded.success() {
        Ok(())
    } else {
        Err(fail("le MP4 produit ne se décode pas entièrement"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(args: &[&str], target: &Path) {
        let status = Command::new(find_tool("ffmpeg").unwrap())
            .args(["-v", "error", "-y"])
            .args(args)
            .args(["-pix_fmt", "yuv420p"])
            .arg(target)
            .status()
            .unwrap();
        assert!(status.success());
    }

    /// Couleur moyenne d'un pixel à l'instant `time`.
    fn pixel(video: &Path, time: &str, x: u32, y: u32) -> Vec<u8> {
        Command::new(find_tool("ffmpeg").unwrap())
            .args(["-v", "error", "-ss", time, "-i"])
            .arg(video)
            .args([
                "-frames:v",
                "1",
                "-vf",
                &format!("format=rgb24,crop=1:1:{x}:{y}"),
            ])
            .args(["-f", "rawvideo", "-"])
            .output()
            .unwrap()
            .stdout
    }

    #[test]
    fn imports_an_outside_video_without_touching_it() {
        if find_tool("ffmpeg").is_none() {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        }
        let base = std::env::temp_dir().join(format!("pcs-import-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        // Vidéo verticale trop grande, avec du son.
        let source = base.join("facecam.mov");
        make(
            &[
                "-f",
                "lavfi",
                "-i",
                "testsrc=d=2:s=1440x2560:r=60",
                "-f",
                "lavfi",
                "-i",
                "sine=d=2",
            ],
            &source,
        );
        let original = std::fs::read(&source).unwrap();
        let target = base.join("import.mp4");
        import(&source, &target, |_| {}).unwrap();
        assert_eq!(probe(&target).unwrap(), ((1080, 1920), true));
        assert!((duration_ms(&target).unwrap() - 2000).abs() < 200);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        assert!(
            import(&source, &target, |_| {}).is_err(),
            "pas d'écrasement"
        );
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn joins_segments_with_webcam_in_the_chosen_corner() {
        if find_tool("ffmpeg").is_none() {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        }
        let course = std::env::temp_dir().join(format!("pcs-compose-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&course);
        let session = course.join("source/s1");
        std::fs::create_dir_all(&session).unwrap();
        std::fs::write(
            session.join("session.json"),
            r#"{"corner":"top-left","webcamSize":0.25,"height":720}"#,
        )
        .unwrap();
        // Segment 1 : écran bleu, webcam rouge avec son. Segment 2 : interrompu, sans durée ni webcam.
        let screen = ["-f", "lavfi", "-i", "color=blue:s=640x360:r=10:d=2"];
        make(&screen, &session.join("screen-001.mov"));
        make(&screen, &session.join("screen-002.mov"));
        make(
            &[
                "-f",
                "lavfi",
                "-i",
                "color=red:s=320x180:r=30:d=1.8",
                "-f",
                "lavfi",
                "-i",
                "sine=d=1.8",
            ],
            &session.join("camera-001.mov"),
        );
        std::fs::write(
            session.join("segment-001.json"),
            r#"{"camera_offset_s":0.2,"duration_s":2.0}"#,
        )
        .unwrap();

        let video = compose(&course, |_| {}).unwrap();
        assert!((duration_ms(&video).unwrap() - 4000).abs() < 200);
        let (size, has_audio) = probe(&video).unwrap();
        assert_eq!((size, has_audio), ((640, 360), true));
        let webcam = pixel(&video, "1.0", 80, 50);
        assert!(
            webcam[0] > 180 && webcam[2] < 80,
            "webcam en haut à gauche : {webcam:?}"
        );
        let corner = pixel(&video, "1.0", 11, 11);
        assert!(corner[2] > 180, "coin arrondi transparent : {corner:?}");
        let second = pixel(&video, "3.0", 80, 50);
        assert!(second[2] > 180, "second segment sans webcam : {second:?}");

        // Une seconde composition n'écrase pas la première.
        let again = compose(&course, |_| {}).unwrap();
        assert!(again != video && video.is_file());
        assert_eq!(std::fs::read_dir(course.join("final")).unwrap().count(), 2);
        std::fs::remove_dir_all(course).unwrap();
    }
}
