//! Applique des coupes validées à une copie de la vidéo. La source n'est que lue.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::compose::{fail, probe, run, tool, verify};
use super::dynamic::{self, Look};
use super::find_tool;
use super::transitions::{self, Transition};
use crate::errors::AppError;

/// Passages conservés après retrait des coupes (chevauchements fusionnés).
pub fn kept_ranges(duration: f64, cuts: &[(f64, f64)]) -> Result<Vec<(f64, f64)>, AppError> {
    if cuts.is_empty() {
        return Err(AppError::Invalid("aucune coupe acceptée".into()));
    }
    let mut sorted = cuts.to_vec();
    if sorted.iter().any(|&(start, end)| {
        !(start.is_finite()
            && end.is_finite()
            && start >= 0.0
            && end <= duration + 0.05
            && end - start >= 0.1)
    }) {
        return Err(AppError::Invalid(
            "coupe hors de la vidéo ou de moins de 0,1 s".into(),
        ));
    }
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut kept = Vec::new();
    let mut position = 0.0_f64;
    for (start, end) in sorted {
        if start - position >= 0.1 {
            kept.push((position, start));
        }
        position = position.max(end);
    }
    if duration - position >= 0.1 {
        kept.push((position, duration));
    }
    if kept.iter().map(|(a, b)| b - a).sum::<f64>() < 1.0 {
        return Err(AppError::Invalid(
            "les coupes retirent presque toute la vidéo".into(),
        ));
    }
    Ok(kept)
}

pub struct Overlay {
    pub image: PathBuf,
    /// Instants dans la vidéo montée.
    pub start: f64,
    pub end: f64,
}

pub enum Subtitles {
    None,
    /// Piste activable dans le lecteur (fichier SRT).
    Track(PathBuf),
    /// Incrustés dans l'image (liste d'images au format ffconcat).
    Burned(PathBuf),
}

#[derive(Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Quality {
    #[serde(rename = "source")]
    Source,
    #[serde(rename = "1080p")]
    Full,
    #[serde(rename = "720p")]
    Half,
}

impl Quality {
    fn height(self) -> Option<u32> {
        match self {
            Quality::Source => None,
            Quality::Full => Some(1080),
            Quality::Half => Some(720),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Quality::Source => "source",
            Quality::Full => "1080p",
            Quality::Half => "720p",
        }
    }
}

/// Un visuel : apparition et disparition en fondu, zoom léger facultatif.
/// Un fondu absent sert à enchaîner les étapes d'un même visuel.
pub struct Insert {
    pub image: PathBuf,
    pub start: f64,
    pub end: f64,
    /// Centre, en fractions de l'image.
    pub centre: (f64, f64),
    pub zoom: bool,
    pub fade_in: bool,
    pub fade_out: bool,
}

/// Moments d'un visuel construit en `count` étapes : début, fin, fondu d'entrée, fondu de sortie.
/// Chaque étape reste affichée pendant que la suivante apparaît par-dessus.
pub fn reveal_steps(start: f64, end: f64, count: usize) -> Vec<(f64, f64, bool, bool)> {
    let gap = ((end - start) * 0.6 / count.max(1) as f64).min(1.5);
    (0..count)
        .map(|i| {
            let from = start + gap * i as f64;
            let last = i + 1 == count;
            let to = if last {
                end
            } else {
                (from + gap + 0.4).min(end)
            };
            (from, to, true, last)
        })
        .collect()
}

pub struct Options {
    pub inserts: Vec<Insert>,
    pub transitions: Vec<Transition>,
    pub overlays: Vec<Overlay>,
    pub subtitles: Subtitles,
    pub quality: Quality,
    pub look: Look,
    /// Phrases fortes, en secondes de la source.
    pub strong: Vec<(f64, f64)>,
}

/// Instant de la vidéo montée correspondant à un instant de la source.
pub fn output_time(kept: &[(f64, f64)], time: f64) -> f64 {
    kept.iter().map(|&(a, b)| (time.min(b) - a).max(0.0)).sum()
}

/// Instant de la source affiché à un instant de la vidéo montée.
fn source_time(kept: &[(f64, f64)], time: f64) -> f64 {
    let mut left = time;
    for &(a, b) in kept {
        if left <= b - a {
            return a + left;
        }
        left -= b - a;
    }
    kept.last().map_or(0.0, |&(_, b)| b)
}

/// Passages de la source formant l'intervalle `from`–`to` de la vidéo montée.
pub fn window(kept: &[(f64, f64)], from: f64, to: f64) -> Vec<(f64, f64)> {
    let mut done = 0.0;
    let mut parts = Vec::new();
    for &(a, b) in kept {
        let start = a + (from - done).max(0.0);
        let end = (a + (to - done)).min(b);
        if end - start >= 0.05 {
            parts.push((start, end));
        }
        done += b - a;
    }
    parts
}

/// Position, après coupes, d'un passage de la source ; `None` s'il est entièrement retiré.
pub fn output_range(kept: &[(f64, f64)], start: f64, duration: f64) -> Option<(f64, f64)> {
    let (from, to) = (
        output_time(kept, start),
        output_time(kept, start + duration),
    );
    (to - from >= 0.1).then_some((from, to))
}

fn has_audio(video: &Path) -> bool {
    find_tool("ffprobe")
        .and_then(|ffprobe| {
            Command::new(ffprobe)
                .args([
                    "-v",
                    "error",
                    "-select_streams",
                    "a",
                    "-show_entries",
                    "stream=index",
                    "-of",
                    "csv=p=0",
                ])
                .arg(video)
                .output()
                .ok()
        })
        .is_some_and(|output| !output.stdout.is_empty())
}

fn graph(
    kept: &[(f64, f64)],
    audio: bool,
    options: &Options,
    planned: &[Transition],
    size: (u32, u32),
) -> String {
    let mut parts = Vec::new();
    let mut joined = String::new();
    for (i, (start, end)) in kept.iter().enumerate() {
        // Un passage gardé peut compter plusieurs plans ; le son reste d'un seul tenant.
        let shots = dynamic::shots(&[(*start, *end)], &options.strong, options.look.punch);
        let mut pieces = String::new();
        for (j, shot) in shots.iter().enumerate() {
            // L'alternance des zooms suit le rang du passage gardé.
            let zoom = if options.look.punch && i % 2 == 1 && shot.zoom < 1.12 {
                1.12
            } else {
                shot.zoom
            };
            let name = if shots.len() == 1 {
                format!("v{i}")
            } else {
                format!("v{i}_{j}")
            };
            parts.push(format!(
                "[0:v]trim=start={:.3}:end={:.3},setpts=PTS-STARTPTS{}[{name}]",
                shot.start,
                shot.end,
                dynamic::framing(&options.look, zoom, size)
            ));
            pieces.push_str(&format!("[{name}]"));
        }
        if shots.len() > 1 {
            parts.push(format!("{pieces}concat=n={}:v=1:a=0[v{i}]", shots.len()));
        }
        joined.push_str(&format!("[v{i}]"));
        if audio {
            // Fondus très courts : pas de claquement à la jointure.
            let fade_out = (end - start - 0.02).max(0.0);
            parts.push(format!(
                "[0:a]atrim=start={start:.3}:end={end:.3},asetpts=PTS-STARTPTS,afade=t=in:d=0.02,afade=t=out:st={fade_out:.3}:d=0.02[a{i}]"
            ));
            joined.push_str(&format!("[a{i}]"));
        }
    }
    let n = kept.len();
    let volume = transitions::audio_filters(planned);
    let sound = if volume.is_empty() { "a" } else { "cut" };
    parts.push(if audio {
        format!("{joined}concat=n={n}:v=1:a=1[base][{sound}]")
    } else {
        format!("{joined}concat=n={n}:v=1:a=0[base]")
    });
    if audio && !volume.is_empty() {
        parts.push(format!("[cut]{volume}[a]"));
    }

    // Entrées : la vidéo, puis les visuels, les titres, les images de raccord et les sous-titres.
    for (i, insert) in options.inserts.iter().enumerate() {
        let length = insert.end - insert.start;
        let fade = (length / 4.0).min(0.4);
        let mut chain = format!("[{}:v]format=rgba", i + 1);
        if insert.fade_in {
            chain += &format!(",fade=t=in:st=0:d={fade:.3}:alpha=1");
        }
        if insert.fade_out {
            chain += &format!(",fade=t=out:st={:.3}:d={fade:.3}:alpha=1", length - fade);
        }
        if insert.zoom {
            chain +=
                &format!(",scale=w='trunc(iw*(1+0.05*min(t/{length:.3},1))/2)*2':h=-2:eval=frame");
        }
        parts.push(format!("{chain},setpts=PTS+{:.3}/TB[in{i}]", insert.start));
    }
    let titles_from = options.inserts.len() + 1;
    for (i, overlay) in options.overlays.iter().enumerate() {
        let length = overlay.end - overlay.start;
        let fade = (length / 4.0).min(0.3);
        parts.push(format!(
            "[{}:v]format=rgba,fade=t=in:st=0:d={fade:.3}:alpha=1,fade=t=out:st={:.3}:d={fade:.3}:alpha=1,setpts=PTS+{:.3}/TB[ti{i}]",
            titles_from + i,
            length - fade,
            overlay.start
        ));
    }
    let mut still = titles_from + options.overlays.len();
    for (i, t) in planned.iter().enumerate() {
        let input = t.kind.needs_still().then(|| {
            still += 1;
            still - 1
        });
        parts.push(transitions::layer(t, input, size, &format!("tr{i}")));
    }

    let mut last = "base".to_string();
    // Chaque étape superpose `layer` au résultat précédent.
    let mut over = |parts: &mut Vec<String>, layer: String, placement: String| {
        let next = format!("s{}", parts.len());
        parts.push(format!("[{last}][{layer}]overlay={placement}[{next}]"));
        last = next;
    };
    // Les transitions d'abord : textes et visuels restent lisibles par-dessus.
    for (i, t) in planned.iter().enumerate() {
        over(&mut parts, format!("tr{i}"), transitions::placement(t));
    }
    for (i, insert) in options.inserts.iter().enumerate() {
        over(
            &mut parts,
            format!("in{i}"),
            format!(
                "x=main_w*{:.3}-overlay_w/2:y=main_h*{:.3}-overlay_h/2:eval=frame:eof_action=pass",
                insert.centre.0, insert.centre.1
            ),
        );
    }
    for i in 0..options.overlays.len() {
        // Titres en haut à gauche : les sous-titres et la webcam sont en bas.
        over(
            &mut parts,
            format!("ti{i}"),
            "x=main_w*0.04:y=main_h*0.06:eof_action=pass".into(),
        );
    }
    if matches!(options.subtitles, Subtitles::Burned(_)) {
        // En vertical, le bas de l'écran est couvert par les boutons des réseaux.
        let lift = if options.look.vertical { 0.18 } else { 0.02 };
        over(
            &mut parts,
            format!("{still}:v"),
            format!("x=0:y=main_h-overlay_h-main_h*{lift}"),
        );
    }
    let height = match options.quality.height() {
        // En vertical, la qualité désigne la largeur.
        Some(side) if options.look.vertical => format!("scale='min(iw,{side})':-2"),
        Some(height) => format!("scale=-2:'min(ih,{height})'"),
        None => "null".into(),
    };
    parts.push(format!("[{last}]{height}[v]"));
    parts.join(";")
}

/// Dernière image avant chaque raccord, extraite de la source dans des fichiers temporaires.
fn stills(
    ffmpeg: &Path,
    video: &Path,
    kept: &[(f64, f64)],
    planned: &[Transition],
    framing: &str,
    target: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
    for t in planned.iter().filter(|t| t.kind.needs_still()) {
        let file = target.with_extension(format!("raccord-{}.png", written.len()));
        let at = source_time(kept, (t.at - 0.05).max(0.0));
        written.push(file.clone());
        let status = Command::new(ffmpeg)
            .args([
                "-v",
                "error",
                "-y",
                "-nostdin",
                "-ss",
                &format!("{at:.3}"),
                "-i",
            ])
            .arg(video)
            .args(["-frames:v", "1", "-vf"])
            .arg(if framing.is_empty() {
                "null"
            } else {
                framing.trim_start_matches(',')
            })
            .arg(&file)
            .status()?;
        if !status.success() || !file.is_file() {
            return Err(fail("image de raccord impossible à extraire"));
        }
    }
    Ok(())
}

/// Écrit `target` (qui ne doit pas exister), vérifié avant d'être renommé.
pub fn render(
    video: &Path,
    kept: &[(f64, f64)],
    options: &Options,
    target: &Path,
    progress: impl Fn(f64),
) -> Result<(), AppError> {
    let ffmpeg = tool("ffmpeg")?;
    if target.exists() {
        return Err(fail("le fichier de destination existe déjà"));
    }
    let partial = target.with_extension("part");
    let audio = has_audio(video);
    let total: f64 = kept.iter().map(|(a, b)| b - a).sum();
    let planned = transitions::plan(&options.transitions, total)?;
    let (size, _) = probe(video).ok_or_else(|| fail("vidéo illisible"))?;
    let size = if options.look.vertical {
        dynamic::VERTICAL
    } else {
        size
    };
    let framing = dynamic::framing(&options.look, 1.0, size);
    let mut raccords = Vec::new();
    if let Err(error) = stills(
        &ffmpeg,
        video,
        kept,
        &planned,
        &framing,
        target,
        &mut raccords,
    ) {
        raccords.iter().for_each(|f| drop(std::fs::remove_file(f)));
        return Err(error);
    }
    let mut command = Command::new(&ffmpeg);
    command
        .args(["-v", "error", "-y", "-nostdin", "-i"])
        .arg(video);
    for insert in &options.inserts {
        command
            .args(["-loop", "1", "-framerate", "30", "-t"])
            .arg(format!("{:.3}", insert.end - insert.start))
            .arg("-i")
            .arg(&insert.image);
    }
    for overlay in &options.overlays {
        command
            .args(["-loop", "1", "-framerate", "30", "-t"])
            .arg(format!("{:.3}", overlay.end - overlay.start))
            .arg("-i")
            .arg(&overlay.image);
    }
    for (file, t) in raccords
        .iter()
        .zip(planned.iter().filter(|t| t.kind.needs_still()))
    {
        command
            .args(["-loop", "1", "-framerate", "30", "-t"])
            .arg(format!("{:.3}", t.duration))
            .arg("-i")
            .arg(file);
    }
    match &options.subtitles {
        Subtitles::Burned(list) => {
            command.args(["-f", "concat", "-safe", "0", "-i"]).arg(list);
        }
        Subtitles::Track(srt) => {
            command.arg("-i").arg(srt);
        }
        Subtitles::None => {}
    }
    command
        .arg("-filter_complex")
        .arg(graph(kept, audio, options, &planned, size))
        .args(["-map", "[v]", "-c:v", "h264_videotoolbox", "-b:v"])
        .arg(if matches!(options.quality, Quality::Half) {
            "3M"
        } else {
            "6M"
        });
    if audio {
        command.args(["-map", "[a]", "-c:a", "aac", "-b:a", "160k"]);
    }
    if matches!(options.subtitles, Subtitles::Track(_)) {
        let input = options.inserts.len() + options.overlays.len() + raccords.len() + 1;
        command
            .args(["-map", &format!("{input}:s"), "-c:s", "mov_text"])
            .args(["-metadata:s:s:0", "language=fre"]);
    }
    // La durée est bornée : une image superposée ne doit pas prolonger la vidéo.
    command.args(["-t", &format!("{total:.3}")]);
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
    let result = run(command, total, &progress).and_then(|()| verify(&ffmpeg, &partial, total));
    raccords.iter().for_each(|f| drop(std::fs::remove_file(f)));
    match result {
        Ok(()) => Ok(std::fs::rename(&partial, target)?),
        Err(error) => {
            let _ = std::fs::remove_file(&partial);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::duration_ms;
    use crate::media::subtitles::{concat_list, srt, Cue};

    #[test]
    fn computes_kept_ranges_and_rejects_bad_cuts() {
        let kept = kept_ranges(10.0, &[(6.0, 8.0), (2.0, 4.0), (3.0, 5.0)]).unwrap();
        assert_eq!(kept, [(0.0, 2.0), (5.0, 6.0), (8.0, 10.0)]);
        for bad in [
            &[][..],
            &[(4.0, 3.0)],
            &[(-1.0, 2.0)],
            &[(2.0, 11.0)],
            &[(0.0, 10.0)],
        ] {
            assert!(kept_ranges(10.0, bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn renders_a_shorter_copy_and_leaves_the_source_alone() {
        let Some(ffmpeg) = find_tool("ffmpeg") else {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        };
        let base = std::env::temp_dir().join(format!("pcs-edit-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let source = base.join("source.mp4");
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
                "sine=d=8",
                "-shortest",
                "-pix_fmt",
                "yuv420p"
            ])
            .arg(&source)
            .status()
            .unwrap()
            .success());
        let original = std::fs::read(&source).unwrap();
        let target = base.join("monte.mp4");
        let kept = kept_ranges(8.0, &[(2.0, 5.0)]).unwrap();
        // Une image rouge sert de titre, de 4 à 7 s dans la source, soit 2 à 4 s après la coupe.
        let image = base.join("titre.png");
        assert!(Command::new(find_tool("ffmpeg").unwrap())
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=red:s=200x60",
                "-frames:v",
                "1"
            ])
            .arg(&image)
            .status()
            .unwrap()
            .success());
        let (start, end) = output_range(&kept, 4.0, 3.0).unwrap();
        assert_eq!((start, end), (2.0, 4.0));
        assert!(output_range(&kept, 2.5, 1.0).is_none());
        let mut options = Options {
            inserts: Vec::new(),
            transitions: Vec::new(),
            overlays: vec![Overlay { image, start, end }],
            subtitles: Subtitles::None,
            quality: Quality::Source,
            look: Look::default(),
            strong: Vec::new(),
        };
        render(&source, &kept, &options, &target, |_| {}).unwrap();
        // Couleur d'un point situé dans le titre.
        let pixel = |at: &str| {
            Command::new(find_tool("ffmpeg").unwrap())
                .args(["-v", "error", "-ss", at, "-i"])
                .arg(&target)
                .args([
                    "-frames:v",
                    "1",
                    "-vf",
                    "crop=2:2:60:30",
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgb24",
                    "-",
                ])
                .output()
                .unwrap()
                .stdout
        };
        let red = |p: &[u8]| p[0] > 200 && p[1] < 60 && p[2] < 60;
        assert!(red(&pixel("3")), "titre visible");
        assert!(!red(&pixel("1")), "titre absent avant");
        assert!((duration_ms(&target).unwrap() - 5000).abs() < 200);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        assert!(
            render(&source, &kept, &options, &target, |_| {}).is_err(),
            "pas d'écrasement"
        );

        // Sous-titres incrustés (bande verte de 1 à 3 s) et qualité réduite.
        let strips = base.join("strips");
        std::fs::create_dir_all(&strips).unwrap();
        for (name, color) in [("0.png", "black@0.0"), ("1.png", "green")] {
            assert!(Command::new(find_tool("ffmpeg").unwrap())
                .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
                .arg(format!("color={color}:s=320x40,format=rgba"))
                .args(["-frames:v", "1"])
                .arg(strips.join(name))
                .status()
                .unwrap()
                .success());
        }
        let cue = Cue {
            start: 1.0,
            end: 3.0,
            text: "Bonjour".into(),
            active: None,
        };
        std::fs::write(
            strips.join("list.txt"),
            concat_list(std::slice::from_ref(&cue)),
        )
        .unwrap();
        options.subtitles = Subtitles::Burned(strips.join("list.txt"));
        options.overlays.clear();
        let burned = base.join("incruste.mp4");
        render(&source, &kept, &options, &burned, |_| {}).unwrap();
        let green = |at: &str| {
            let p = Command::new(find_tool("ffmpeg").unwrap())
                .args(["-v", "error", "-ss", at, "-i"])
                .arg(&burned)
                .args(["-frames:v", "1", "-vf", "crop=2:2:20:215"])
                .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
                .output()
                .unwrap()
                .stdout;
            p[0] < 40 && p[1] > 90 && p[2] < 40
        };
        assert!((duration_ms(&burned).unwrap() - 5000).abs() <= 100);
        // Un sous-titre qui touche la fin ne doit pas allonger la vidéo.
        let last = Cue {
            start: 4.0,
            end: 5.0,
            text: "Fin".into(),
            active: None,
        };
        std::fs::write(
            strips.join("end.txt"),
            concat_list(std::slice::from_ref(&last)),
        )
        .unwrap();
        let late = base.join("fin.mp4");
        options.subtitles = Subtitles::Burned(strips.join("end.txt"));
        render(&source, &kept, &options, &late, |_| {}).unwrap();
        assert!((duration_ms(&late).unwrap() - 5000).abs() <= 100);
        assert!(green("2"), "sous-titre visible");
        assert!(
            !green("0.5") && !green("4"),
            "sous-titre absent hors de son temps"
        );

        // Piste activable à partir d'un fichier SRT.
        let srt_file = base.join("s.srt");
        std::fs::write(&srt_file, srt(&[cue])).unwrap();
        options.subtitles = Subtitles::Track(srt_file);
        options.quality = Quality::Half;
        let tracked = base.join("piste.mp4");
        render(&source, &kept, &options, &tracked, |_| {}).unwrap();
        let streams = Command::new(find_tool("ffprobe").unwrap())
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_name,height",
                "-of",
                "csv=p=0",
            ])
            .arg(&tracked)
            .output()
            .unwrap();
        let streams = String::from_utf8_lossy(&streams.stdout);
        assert!(
            streams.contains("mov_text") && streams.contains("240"),
            "{streams}"
        );
        // Visuel rouge au centre droit, avec fondu et zoom, de 1 à 4 s.
        options.subtitles = Subtitles::None;
        options.quality = Quality::Source;
        options.inserts = vec![Insert {
            image: base.join("titre.png"),
            start: 1.0,
            end: 4.0,
            centre: (0.74, 0.45),
            zoom: true,
            fade_in: true,
            fade_out: true,
        }];
        let visual = base.join("visuel.mp4");
        render(&source, &kept, &options, &visual, |_| {}).unwrap();
        assert!((duration_ms(&visual).unwrap() - 5000).abs() <= 100);
        let red_at = |at: &str| {
            let p = Command::new(find_tool("ffmpeg").unwrap())
                .args(["-v", "error", "-ss", at, "-i"])
                .arg(&visual)
                .args(["-frames:v", "1", "-vf", "crop=2:2:236:108"])
                .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
                .output()
                .unwrap()
                .stdout;
            p[0] > 200 && p[1] < 60 && p[2] < 60
        };
        assert!(red_at("2.5"), "visuel visible");
        assert!(
            !red_at("0.5") && !red_at("4.5"),
            "visuel absent hors de son temps"
        );
        assert!(!red_at("1.02"), "fondu à l'apparition");
        std::fs::remove_dir_all(base).unwrap();
    }

    /// Source d'une couleur unie par passage : rouge 0-4 s, bleu 4-8 s.
    #[test]
    fn transitions_keep_the_duration_and_reveal_the_next_shot() {
        use crate::media::transitions::{scene_changes, Audio, Kind};
        let Some(ffmpeg) = find_tool("ffmpeg") else {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        };
        let base = std::env::temp_dir().join(format!("pcs-trans-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let source = base.join("source.mp4");
        assert!(Command::new(&ffmpeg)
            .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
            .arg("color=red:s=320x240:r=30:d=4[a];color=blue:s=320x240:r=30:d=4[b];[a][b]concat")
            .args([
                "-f",
                "lavfi",
                "-i",
                "sine=d=8",
                "-shortest",
                "-pix_fmt",
                "yuv420p"
            ])
            .arg(&source)
            .status()
            .unwrap()
            .success());
        let changes = scene_changes(&source).unwrap();
        assert!(
            changes.len() == 1 && (changes[0] - 4.0).abs() < 0.1,
            "{changes:?}"
        );

        let kept = [(0.0, 8.0)];
        let rgb = |video: &Path, at: f64, x: u32| {
            Command::new(&ffmpeg)
                .args(["-v", "error", "-ss", &format!("{at}"), "-i"])
                .arg(video)
                .args([
                    "-frames:v",
                    "1",
                    "-vf",
                    &format!("format=rgb24,crop=1:1:{x}:120"),
                ])
                .args(["-f", "rawvideo", "-"])
                .output()
                .unwrap()
                .stdout
        };
        let rgb_at = |video: &Path, at: f64, x: u32, y: u32| {
            Command::new(&ffmpeg)
                .args(["-v", "error", "-ss", &format!("{at}"), "-i"])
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
        };
        // Volume moyen en dB sur un court passage.
        let loudness = |video: &Path, at: f64| -> f64 {
            let output = Command::new(&ffmpeg)
                .args(["-hide_banner", "-ss", &format!("{at}"), "-t", "0.1", "-i"])
                .arg(video)
                .args(["-vn", "-af", "volumedetect", "-f", "null", "-"])
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stderr).into_owned();
            let value = text.split_once("mean_volume:").unwrap().1;
            value.split_whitespace().next().unwrap().parse().unwrap()
        };
        let render_one = |kind: Kind, at: f64, audio: Audio| {
            let target = base.join(format!("{kind:?}-{at}-{audio:?}.mp4"));
            let options = Options {
                inserts: Vec::new(),
                transitions: vec![Transition {
                    kind,
                    at,
                    duration: 1.0,
                    audio,
                }],
                overlays: Vec::new(),
                subtitles: Subtitles::None,
                quality: Quality::Source,
                look: Look::default(),
                strong: Vec::new(),
            };
            render(&source, &kept, &options, &target, |_| {}).unwrap();
            assert!(
                (duration_ms(&target).unwrap() - 8000).abs() <= 100,
                "{kind:?}"
            );
            target
        };
        for kind in [
            Kind::Dissolve,
            Kind::Slide,
            Kind::Wipe,
            Kind::ZoomIn,
            Kind::ZoomOut,
        ] {
            let video = render_one(kind, 4.0, Audio::Keep);
            let before = rgb(&video, 3.5, 160);
            let middle = rgb(&video, 4.5, if kind == Kind::Wipe { 300 } else { 40 });
            let after = rgb(&video, 5.5, 40);
            assert!(
                before[0] > 180 && before[2] < 80,
                "{kind:?} avant : {before:?}"
            );
            assert!(
                middle[0] > 40,
                "{kind:?} : l'ancien plan reste visible : {middle:?}"
            );
            assert!(
                after[2] > 180 && after[0] < 80,
                "{kind:?} après : {after:?}"
            );
        }
        // Le volet et le glissement découvrent le nouveau plan d'un côté.
        let wipe = base.join("Wipe-4-Keep.mp4");
        assert!(rgb(&wipe, 4.5, 40)[2] > 180);
        let slide = base.join("Slide-4-Keep.mp4");
        assert!(rgb(&slide, 4.5, 300)[2] > 180);

        let opening = render_one(Kind::FadeIn, 0.0, Audio::Keep);
        assert!(rgb(&opening, 0.0, 160)[0] < 40 && rgb(&opening, 2.0, 160)[0] > 180);
        let closing = render_one(Kind::FadeOut, 8.0, Audio::Fade);
        assert!(rgb(&closing, 7.9, 160)[2] < 60 && rgb(&closing, 6.0, 160)[2] > 180);
        assert!(loudness(&closing, 7.88) < loudness(&closing, 6.0) - 8.0);
        let faded = render_one(Kind::Dissolve, 4.0, Audio::Fade);
        assert!(loudness(&faded, 3.95) < loudness(&faded, 2.0) - 8.0);
        assert!((loudness(&faded, 6.0) - loudness(&faded, 2.0)).abs() < 2.0);
        // Tout ensemble, avec une coupe : visuel, titre, transitions et sous-titres.
        let kept = [(0.0, 3.0), (5.0, 8.0)];
        let picture = base.join("vert.png");
        assert!(Command::new(&ffmpeg)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=green:s=60x40"
            ])
            .args(["-frames:v", "1"])
            .arg(&picture)
            .status()
            .unwrap()
            .success());
        let srt = base.join("s.srt");
        std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,000\nBonjour\n").unwrap();
        std::fs::write(base.join("0.png"), std::fs::read(&picture).unwrap()).unwrap();
        let strips = base.join("list.txt");
        std::fs::write(&strips, "ffconcat version 1.0\nfile '0.png'\nduration 6\n").unwrap();
        let t = |kind, at| Transition {
            kind,
            at,
            duration: 0.6,
            audio: Audio::Fade,
        };
        for (name, subtitles) in [
            ("piste", Subtitles::Track(srt)),
            ("incruste", Subtitles::Burned(strips)),
        ] {
            let options = Options {
                inserts: vec![Insert {
                    image: picture.clone(),
                    start: 1.0,
                    end: 5.0,
                    centre: (0.75, 0.3),
                    zoom: false,
                    fade_in: true,
                    fade_out: true,
                }],
                transitions: vec![
                    t(Kind::FadeIn, 0.0),
                    t(Kind::Slide, 3.0),
                    t(Kind::FadeOut, 6.0),
                ],
                overlays: vec![Overlay {
                    image: picture.clone(),
                    start: 1.0,
                    end: 4.0,
                }],
                subtitles,
                quality: Quality::Half,
                look: Look::default(),
                strong: Vec::new(),
            };
            let target = base.join(format!("tout-{name}.mp4"));
            render(&source, &kept, &options, &target, |_| {}).unwrap();
            assert!((duration_ms(&target).unwrap() - 6000).abs() <= 100);
            let title = rgb_at(&target, 2.0, 30, 30);
            let visual = rgb_at(&target, 2.0, 240, 72);
            for p in [title, visual] {
                assert!(p[1] > 90 && p[0] < 60, "{name} : {p:?}");
            }
        }
        // Extrait d'aperçu à cheval sur la coupe.
        let part = window(&kept, 1.5, 4.5);
        assert_eq!(part, [(1.5, 3.0), (5.0, 6.5)]);
        let options = Options {
            inserts: Vec::new(),
            transitions: vec![t(Kind::Dissolve, 1.5)],
            overlays: Vec::new(),
            subtitles: Subtitles::None,
            quality: Quality::Half,
            look: Look::default(),
            strong: Vec::new(),
        };
        let clip = base.join("apercu.mp4");
        render(&source, &part, &options, &clip, |_| {}).unwrap();
        assert!((duration_ms(&clip).unwrap() - 3000).abs() <= 100);
        let mixed = rgb_at(&clip, 1.8, 160, 120);
        assert!(
            mixed[0] > 40 && mixed[2] > 40,
            "fondu à la jointure : {mixed:?}"
        );
        // Aucune image temporaire ne reste.
        assert!(!std::fs::read_dir(&base)
            .unwrap()
            .flatten()
            .any(|f| f.file_name().to_string_lossy().contains("raccord")));
        std::fs::remove_dir_all(base).unwrap();
    }

    /// Source 16:9 à trois bandes : rouge, vert, bleu.
    #[test]
    fn dynamic_style_renders_vertical_with_zooms() {
        use crate::media::compose::probe;
        let Some(ffmpeg) = find_tool("ffmpeg") else {
            eprintln!("FFmpeg absent : test ignoré");
            return;
        };
        let base = std::env::temp_dir().join(format!("pcs-dyn-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let source = base.join("source.mp4");
        assert!(Command::new(&ffmpeg)
            .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
            .arg("color=green:s=640x360:r=30:d=8,drawbox=w=213:h=360:color=red:t=fill,drawbox=x=427:w=213:h=360:color=blue:t=fill")
            .args(["-f", "lavfi", "-i", "sine=d=8", "-shortest", "-pix_fmt", "yuv420p"])
            .arg(&source)
            .status()
            .unwrap()
            .success());
        let render_at = |focus: f64, name: &str| {
            let options = Options {
                inserts: Vec::new(),
                transitions: vec![Transition {
                    kind: crate::media::transitions::Kind::Dissolve,
                    at: 2.0,
                    duration: 0.6,
                    audio: Default::default(),
                }],
                overlays: Vec::new(),
                subtitles: Subtitles::None,
                quality: Quality::Half,
                look: Look {
                    vertical: true,
                    punch: true,
                    focus,
                },
                strong: vec![(5.0, 6.0)],
            };
            let target = base.join(name);
            render(
                &source,
                &[(0.0, 2.0), (3.0, 8.0)],
                &options,
                &target,
                |_| {},
            )
            .unwrap();
            target
        };
        for (focus, channel, name) in [(0.0, 0, "g.mp4"), (0.5, 1, "c.mp4"), (1.0, 2, "d.mp4")] {
            let video = render_at(focus, name);
            assert_eq!(probe(&video).unwrap().0, (720, 1280));
            assert!((duration_ms(&video).unwrap() - 7000).abs() <= 150);
            for at in ["1.0", "2.2", "4.5", "6.5"] {
                let p = Command::new(&ffmpeg)
                    .args(["-v", "error", "-ss", at, "-i"])
                    .arg(&video)
                    .args(["-frames:v", "1", "-vf", "format=rgb24,crop=1:1:360:640"])
                    .args(["-f", "rawvideo", "-"])
                    .output()
                    .unwrap()
                    .stdout;
                assert!(p[channel] > 90, "cadrage {focus} à {at} s : {p:?}");
            }
        }
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn reveals_a_visual_step_by_step() {
        let steps = reveal_steps(10.0, 20.0, 3);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0], (10.0, 11.9, true, false));
        assert_eq!(steps[2], (13.0, 20.0, true, true));
        assert_eq!(reveal_steps(0.0, 5.0, 1), [(0.0, 5.0, true, true)]);
    }

    #[test]
    fn refuses_impossible_or_overlapping_transitions() {
        use crate::media::transitions::{plan, Audio, Kind};
        let t = |kind, at, duration| Transition {
            kind,
            at,
            duration,
            audio: Audio::Keep,
        };
        assert!(plan(&[t(Kind::Dissolve, 0.0, 1.0)], 10.0).is_err());
        assert!(plan(&[t(Kind::Slide, 10.0, 1.0)], 10.0).is_err());
        assert!(plan(&[t(Kind::Wipe, 3.0, 9.0)], 10.0).is_err());
        assert!(plan(&[t(Kind::Wipe, 3.0, 1.0), t(Kind::Slide, 3.5, 1.0)], 10.0).is_err());
        assert!(plan(&[t(Kind::Cut, 3.0, 1.0)], 10.0).unwrap().is_empty());
        assert_eq!(
            window(&[(0.0, 2.0), (5.0, 9.0)], 1.0, 3.0),
            [(1.0, 2.0), (5.0, 6.0)]
        );
        assert_eq!(source_time(&[(0.0, 2.0), (5.0, 9.0)], 3.0), 6.0);
    }
}
