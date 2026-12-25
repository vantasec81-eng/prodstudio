use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    claude, errors::AppError, library, media, media::dynamic, media::dynamic::Look, media::edit,
    media::subtitles, media::timeline, media::transcribe, AppState,
};

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Cut {
    id: String,
    start: f64,
    end: f64,
    reason: String,
    confidence: Option<f64>,
    impact: String,
    /// "claude" ou "manual"
    origin: String,
    /// Repère la proposition d'origine, même après modification.
    key: Option<String>,
    /// "pending", "accepted" ou "rejected"
    status: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Title {
    id: String,
    start: f64,
    duration: f64,
    text: String,
    /// "claude" ou "manual"
    origin: String,
    key: Option<String>,
    /// "pending", "accepted" ou "rejected"
    status: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Visual {
    id: String,
    /// "claude" ou "image" (importée).
    origin: String,
    key: Option<String>,
    status: String,
    zoom: bool,
    /// Éléments affichés l'un après l'autre.
    #[serde(default)]
    reveal: bool,
    /// Image importée, en `data:`.
    image: Option<String>,
    #[serde(flatten)]
    spec: claude::Visual,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Transition {
    id: String,
    /// "claude" ou "manual"
    origin: String,
    key: Option<String>,
    status: String,
    #[serde(flatten)]
    spec: claude::Transition,
}

impl Transition {
    /// La transition, placée dans la vidéo montée.
    fn placed(&self, kept: &[(f64, f64)]) -> media::transitions::Transition {
        media::transitions::Transition {
            kind: self.spec.kind,
            at: edit::output_time(kept, self.spec.start),
            duration: self.spec.duration,
            audio: self.spec.audio,
        }
    }
}

/// Ce que l'interface enregistre et fait exporter.
#[derive(Serialize, Deserialize)]
pub struct Montage {
    cuts: Vec<Cut>,
    titles: Vec<Title>,
    visuals: Vec<Visual>,
    #[serde(default)]
    transitions: Vec<Transition>,
    #[serde(default)]
    look: Look,
}

#[derive(Serialize, Deserialize)]
struct Draft {
    source: String,
    cuts: Vec<Cut>,
    #[serde(default)]
    titles: Vec<Title>,
    #[serde(default)]
    visuals: Vec<Visual>,
    #[serde(default)]
    transitions: Vec<Transition>,
    #[serde(default)]
    look: Look,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnView {
    instruction: String,
    reply: String,
    cuts: usize,
    titles: usize,
    rejected: usize,
}

#[derive(Serialize)]
pub struct Export {
    path: PathBuf,
    name: String,
    size: u64,
    /// Date UTC et résolution, telles qu'enregistrées en base.
    created: Option<String>,
    resolution: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleMode {
    None,
    /// Fichier SRT à côté de la vidéo.
    File,
    /// Piste activable dans la vidéo, et fichier SRT.
    Track,
    /// Texte incrusté dans l'image, et fichier SRT.
    Burned,
    /// Incrusté mot à mot, le mot prononcé en évidence, et fichier SRT.
    Animated,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditView {
    duration: f64,
    cuts: Vec<Cut>,
    titles: Vec<Title>,
    visuals: Vec<Visual>,
    turns: Vec<TurnView>,
    visual_reply: String,
    transitions: Vec<Transition>,
    transition_reply: String,
    look: Look,
    /// Vidéos exportées, la plus récente d'abord.
    exports: Vec<Export>,
}

struct Context {
    project: PathBuf,
    video: PathBuf,
    source: String,
}

fn context(state: &AppState, id: &str) -> Result<Context, AppError> {
    let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    let video = library::video(&db, &state.data_dir, id)?;
    Ok(Context {
        project: state.data_dir.join("Projects").join(id),
        source: video
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        video,
    })
}

fn exports(db: &Connection, project: &Path) -> Vec<Export> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(project.join("exports"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "mp4"))
        .collect();
    found.sort_by_key(|path| path.metadata().and_then(|m| m.modified()).ok());
    found.reverse();
    found
        .into_iter()
        .map(|path| {
            let recorded: Option<(String, String)> = db
                .query_row(
                    "SELECT created_at, resolution FROM exports WHERE file_path = ?1
                     ORDER BY created_at DESC LIMIT 1",
                    [path.to_string_lossy()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .ok();
            Export {
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                size: path.metadata().map_or(0, |m| m.len()),
                created: recorded.as_ref().map(|r| r.0.clone()),
                resolution: recorded.map(|r| r.1),
                path,
            }
        })
        .collect()
}

/// Fichier exporté désigné par son seul nom : jamais un chemin venu de l'interface.
fn export_file(state: &AppState, id: &str, name: &str) -> Result<PathBuf, AppError> {
    let context = context(state, id)?;
    let file = context.project.join("exports").join(name);
    if Path::new(name).file_name().is_some_and(|n| n == name) && file.is_file() {
        Ok(file)
    } else {
        Err(AppError::NotFound)
    }
}

#[tauri::command(async)]
pub fn reveal_export(state: State<'_, AppState>, id: String, name: String) -> Result<(), AppError> {
    std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(export_file(&state, &id, &name)?)
        .status()?;
    Ok(())
}

/// Copie dans Téléchargements, sans jamais écraser un fichier. Renvoie le nom créé.
#[tauri::command(async)]
pub fn copy_export(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<String, AppError> {
    let file = export_file(&state, &id, &name)?;
    let title = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        library::title(&db, &id)?.replace(['/', ':'], "-")
    };
    let downloads = app
        .path()
        .download_dir()
        .map_err(|_| AppError::StateUnavailable)?;
    for n in 1.. {
        let stem = if n == 1 {
            title.clone()
        } else {
            format!("{title} {n}")
        };
        let target = downloads.join(format!("{stem}.mp4"));
        let subtitles = file.with_extension("srt");
        if target.exists() || target.with_extension("srt").exists() {
            continue;
        }
        std::fs::copy(&file, &target)?;
        if subtitles.is_file() {
            std::fs::copy(subtitles, target.with_extension("srt"))?;
        }
        return Ok(format!("{stem}.mp4"));
    }
    Err(AppError::StateUnavailable)
}

fn kept_for(duration: f64, cuts: &[Cut]) -> Result<Vec<(f64, f64)>, AppError> {
    let ranges: Vec<(f64, f64)> = cuts
        .iter()
        .filter(|c| c.status == "accepted")
        .map(|c| (c.start, c.end))
        .collect();
    if ranges.is_empty() {
        Ok(vec![(0.0, duration)])
    } else {
        edit::kept_ranges(duration, &ranges)
    }
}

fn cues_for(context: &Context, kept: &[(f64, f64)]) -> Result<Vec<subtitles::Cue>, AppError> {
    let transcript = transcribe::load(&context.project)?
        .filter(|t| t.source == context.source)
        .ok_or_else(|| AppError::Invalid("transcrivez d'abord cette vidéo".into()))?;
    Ok(subtitles::cues(&transcript.segments, kept))
}

/// Sous-titres tels qu'ils tomberont dans la vidéo montée, pour dessiner leurs images.
#[tauri::command(async)]
pub fn subtitle_cues(
    state: State<'_, AppState>,
    id: String,
    cuts: Vec<Cut>,
    animated: bool,
) -> Result<Vec<subtitles::Cue>, AppError> {
    let context = context(&state, &id)?;
    let kept = kept_for(duration(&context.video)?, &cuts)?;
    if animated {
        animated_cues(&context, &kept)
    } else {
        cues_for(&context, &kept)
    }
}

fn animated_cues(context: &Context, kept: &[(f64, f64)]) -> Result<Vec<subtitles::Cue>, AppError> {
    let transcript = transcribe::load(&context.project)?
        .filter(|t| t.source == context.source)
        .ok_or_else(|| AppError::Invalid("transcrivez d'abord cette vidéo".into()))?;
    let words = transcribe::words(&context.project, &context.source);
    Ok(dynamic::captions(
        &dynamic::caption_words(&transcript.segments, &words),
        kept,
    ))
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG") && bytes.len() < 4_000_000
}

fn strips(project: &Path) -> PathBuf {
    project.join("edits/subtitle-images")
}

/// Image d'un sous-titre (0 : bande vide), reçue une à une avant l'export.
#[tauri::command(async)]
pub fn stage_subtitle(
    state: State<'_, AppState>,
    id: String,
    index: u32,
    png: Vec<u8>,
) -> Result<(), AppError> {
    let folder = strips(&context(&state, &id)?.project);
    if !is_png(&png) || index > 20_000 {
        return Err(AppError::Invalid("image de sous-titre invalide".into()));
    }
    if index == 0 && folder.is_dir() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join(format!("{index}.png")), png)?;
    Ok(())
}

fn claude_cut(proposal: claude::CutProposal) -> Cut {
    let key = format!("{:.2}-{:.2}", proposal.start, proposal.end);
    Cut {
        id: format!("claude-{key}"),
        start: proposal.start,
        end: proposal.end,
        reason: proposal.reason,
        confidence: Some(proposal.confidence),
        impact: proposal.impact,
        origin: "claude".into(),
        key: Some(key),
        status: "pending".into(),
    }
}

/// Brouillon enregistré, complété par les propositions de Claude pas encore vues.
fn draft(project: &Path, source: &str) -> Result<Montage, AppError> {
    // Des coupes faites sur une autre version de la vidéo ne sont plus valables.
    let saved: Option<Draft> = std::fs::read(project.join("edits/draft.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Draft>(&bytes).ok())
        .filter(|d| d.source == source);
    let (mut cuts, mut titles, mut visuals, mut transitions, look) = saved
        .map_or_else(Default::default, |d| {
            (d.cuts, d.titles, d.visuals, d.transitions, d.look)
        });
    for spec in claude::load_transitions(project, source).transitions {
        let key = format!("{:.2}-{:?}", spec.start, spec.kind);
        if !transitions.iter().any(|t| t.key.as_deref() == Some(&key)) {
            transitions.push(Transition {
                id: format!("transition-{key}"),
                origin: "claude".into(),
                key: Some(key),
                status: "pending".into(),
                spec,
            });
        }
    }
    for spec in claude::load_visuals(project, source).visuals {
        let key = format!("{:.2}-{}", spec.start, spec.title);
        if !visuals.iter().any(|v| v.key.as_deref() == Some(&key)) {
            visuals.push(Visual {
                id: format!("visual-{key}"),
                origin: "claude".into(),
                key: Some(key),
                status: "pending".into(),
                zoom: false,
                reveal: false,
                image: None,
                spec,
            });
        }
    }
    let conversation = claude::conversation(project, source);
    let mut proposed = Vec::new();
    if let Some(analysis) = claude::load(project)? {
        if analysis.source == source {
            proposed.extend(analysis.proposal.cuts);
        }
    }
    proposed.extend(conversation.turns.iter().flat_map(|t| t.cuts.clone()));
    for cut in proposed.into_iter().map(claude_cut) {
        if !cuts.iter().any(|c| c.key == cut.key) {
            cuts.push(cut);
        }
    }
    for title in conversation.turns.iter().flat_map(|t| &t.titles) {
        let key = format!("{:.2}-{}", title.start, title.text);
        if !titles.iter().any(|t| t.key.as_deref() == Some(&key)) {
            titles.push(Title {
                id: format!("claude-{key}"),
                start: title.start,
                duration: title.duration,
                text: title.text.clone(),
                origin: "claude".into(),
                key: Some(key),
                status: "pending".into(),
            });
        }
    }
    cuts.sort_by(|a, b| a.start.total_cmp(&b.start));
    titles.sort_by(|a, b| a.start.total_cmp(&b.start));
    visuals.sort_by(|a, b| a.spec.start.total_cmp(&b.spec.start));
    transitions.sort_by(|a, b| a.spec.start.total_cmp(&b.spec.start));
    Ok(Montage {
        cuts,
        titles,
        visuals,
        transitions,
        look,
    })
}

/// Le montage en cours, tel qu'il est décrit à Claude.
pub(super) fn describe(project: &Path, source: &str) -> Result<String, AppError> {
    let Montage { cuts, titles, .. } = draft(project, source)?;
    let state = |status: &str| match status {
        "accepted" => "acceptée",
        "rejected" => "refusée",
        _ => "sans décision",
    };
    let mut text = String::new();
    for c in cuts {
        text += &format!("coupe {:.1}-{:.1} ({})\n", c.start, c.end, state(&c.status));
    }
    for t in titles {
        text += &format!(
            "titre à {:.1} pendant {:.1} : {} ({})\n",
            t.start,
            t.duration,
            t.text,
            state(&t.status)
        );
    }
    Ok(text)
}

/// Transitions déjà présentes, pour ne pas les proposer deux fois.
pub(super) fn describe_transitions(project: &Path, source: &str) -> Result<String, AppError> {
    Ok(draft(project, source)?
        .transitions
        .iter()
        .map(|t| format!("transition à {:.1} ({:?})\n", t.spec.start, t.spec.kind))
        .collect())
}

/// Raccords créés par les coupes non refusées, en secondes de la source.
pub(super) fn junctions(project: &Path, source: &str) -> Result<Vec<f64>, AppError> {
    Ok(draft(project, source)?
        .cuts
        .iter()
        .filter(|c| c.status != "rejected")
        .flat_map(|c| [c.start, c.end])
        .collect())
}

/// Visuels déjà présents, pour ne pas les proposer deux fois.
pub(super) fn describe_visuals(project: &Path, source: &str) -> String {
    draft(project, source).map_or_else(
        |_| String::new(),
        |montage| {
            montage
                .visuals
                .iter()
                .map(|v| format!("à {:.1} : {}\n", v.spec.start, v.spec.title))
                .collect()
        },
    )
}

fn write_json(file: &Path, value: &impl Serialize) -> Result<(), AppError> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let partial = file.with_extension("part");
    std::fs::write(
        &partial,
        serde_json::to_vec_pretty(value).map_err(std::io::Error::from)?,
    )?;
    std::fs::rename(partial, file)?;
    Ok(())
}

fn duration(video: &Path) -> Result<f64, AppError> {
    media::duration_ms(video)
        .map(|ms| ms as f64 / 1000.0)
        .ok_or_else(|| AppError::Capture("vidéo illisible".into()))
}

#[tauri::command(async)]
pub fn get_edit(state: State<'_, AppState>, id: String) -> Result<EditView, AppError> {
    let context = context(&state, &id)?;
    let Montage {
        cuts,
        titles,
        visuals,
        transitions,
        look,
    } = draft(&context.project, &context.source)?;
    let turns = claude::conversation(&context.project, &context.source)
        .turns
        .into_iter()
        .map(|t| TurnView {
            instruction: t.instruction,
            reply: t.reply,
            cuts: t.cuts.len(),
            titles: t.titles.len(),
            rejected: t.rejected,
        })
        .collect();
    let exports = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        exports(&db, &context.project)
    };
    Ok(EditView {
        duration: duration(&context.video)?,
        cuts,
        titles,
        visuals,
        turns,
        visual_reply: claude::load_visuals(&context.project, &context.source).reply,
        look,
        transitions,
        transition_reply: claude::load_transitions(&context.project, &context.source).reply,
        exports,
    })
}

#[tauri::command(async)]
pub fn save_edit(state: State<'_, AppState>, id: String, montage: Montage) -> Result<(), AppError> {
    let context = context(&state, &id)?;
    let _db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    write_json(
        &context.project.join("edits/draft.json"),
        &Draft {
            source: context.source,
            cuts: montage.cuts,
            titles: montage.titles,
            visuals: montage.visuals,
            transitions: montage.transitions,
            look: montage.look,
        },
    )
}

#[derive(Serialize)]
pub struct TimelineView {
    peaks: Vec<f32>,
    filmstrip: PathBuf,
}

#[tauri::command(async)]
pub fn get_timeline(state: State<'_, AppState>, id: String) -> Result<TimelineView, AppError> {
    let context = context(&state, &id)?;
    let duration = duration(&context.video)?;
    Ok(TimelineView {
        peaks: timeline::peaks(&context.video, duration)?,
        filmstrip: timeline::filmstrip(&context.video, duration, &context.project.join("edits"))?,
    })
}

#[derive(Deserialize, Clone, Copy)]
pub struct Settings {
    quality: edit::Quality,
    subtitles: SubtitleMode,
}

/// Validation de l'utilisateur : seules les coupes acceptées sont appliquées.
#[tauri::command(async)]
pub fn render_edit(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    montage: Montage,
    images: HashMap<String, Vec<u8>>,
    settings: Settings,
) -> Result<(), AppError> {
    let Montage {
        cuts,
        titles,
        visuals,
        transitions,
        look,
    } = montage;
    let Settings {
        quality,
        subtitles: subtitle_mode,
    } = settings;
    let context = context(&state, &id)?;
    let accepted: Vec<&Cut> = cuts.iter().filter(|c| c.status == "accepted").collect();
    let length = duration(&context.video)?;
    let shown: Vec<&Title> = titles.iter().filter(|t| t.status == "accepted").collect();
    let kept = kept_for(length, &cuts)?;
    let cues = match subtitle_mode {
        SubtitleMode::None => Vec::new(),
        _ => cues_for(&context, &kept)?,
    };
    // Images incrustées : une par sous-titre, ou une par mot mis en évidence.
    let drawn = match subtitle_mode {
        SubtitleMode::Burned => cues.clone(),
        SubtitleMode::Animated => animated_cues(&context, &kept)?,
        _ => Vec::new(),
    };
    if !drawn.is_empty() {
        let folder = strips(&context.project);
        if (0..=drawn.len()).any(|i| !folder.join(format!("{i}.png")).is_file()) {
            return Err(AppError::Invalid("images de sous-titres manquantes".into()));
        }
    }
    // Chaque titre accepté doit arriver avec son image PNG, de taille raisonnable.
    let mut pictures = Vec::new();
    for title in &shown {
        let png = images
            .get(&title.id)
            .filter(|png| is_png(png))
            .ok_or_else(|| AppError::Invalid("image de titre manquante".into()))?;
        // Un titre entièrement coupé n'est pas affiché.
        if let Some((start, end)) = edit::output_range(&kept, title.start, title.duration) {
            pictures.push((png.clone(), start, end));
        }
    }
    let inserted: Vec<&Visual> = visuals.iter().filter(|v| v.status == "accepted").collect();
    let mut drawings = Vec::new();
    for visual in &inserted {
        let png = images
            .get(&visual.id)
            .filter(|png| is_png(png))
            .ok_or_else(|| AppError::Invalid("image de visuel manquante".into()))?;
        if let Some((start, end)) =
            edit::output_range(&kept, visual.spec.start, visual.spec.duration)
        {
            // Étapes intermédiaires, puis l'image complète.
            let mut steps = Vec::new();
            if visual.reveal && visual.image.is_none() {
                for k in 1..visual.spec.items.len() {
                    let step = images
                        .get(&format!("{}#{k}", visual.id))
                        .filter(|png| is_png(png))
                        .ok_or_else(|| AppError::Invalid("étape de visuel manquante".into()))?;
                    steps.push(step.clone());
                }
            }
            steps.push(png.clone());
            let zoom = visual.zoom && steps.len() == 1;
            let times = edit::reveal_steps(start, end, steps.len());
            for (png, (start, end, fade_in, fade_out)) in steps.into_iter().zip(times) {
                drawings.push((
                    png,
                    start,
                    end,
                    visual.spec.position,
                    zoom,
                    fade_in,
                    fade_out,
                ));
            }
        }
    }
    let applied: Vec<&Transition> = transitions
        .iter()
        .filter(|t| t.status == "accepted")
        .collect();
    let placed: Vec<_> = applied.iter().map(|t| t.placed(&kept)).collect();
    // Refus immédiat d'un montage impossible, avant d'enregistrer quoi que ce soit.
    media::transitions::plan(&placed, kept.iter().map(|(a, b)| b - a).sum())?;
    {
        let mut busy = state.busy.lock().map_err(|_| AppError::StateUnavailable)?;
        if busy.is_some() {
            return Err(AppError::Capture("un autre traitement est en cours".into()));
        }
        *busy = Some(id.clone());
    }
    // Liste de montage (EDL) validée : elle permet de reproduire le résultat.
    let edl = json!({
        "version": 1,
        "source": context.source,
        "export": { "quality": quality, "subtitles": subtitle_mode },
        "look": look,
        "operations": accepted.iter().map(|c| json!({
            "type": "cut", "start": c.start, "end": c.end,
            "reason": c.reason, "confidence": c.confidence,
        })).chain(shown.iter().map(|t| json!({
            "type": "add_title", "start": t.start, "duration": t.duration, "text": t.text,
        }))).chain(inserted.iter().map(|v| json!({
            "type": "add_visual", "start": v.spec.start, "duration": v.spec.duration,
            "title": v.spec.title, "kind": v.spec.kind, "position": v.spec.position, "zoom": v.zoom,
            "reveal": v.reveal,
        }))).chain(applied.iter().map(|t| json!({
            "type": "add_transition", "start": t.spec.start, "kind": t.spec.kind,
            "duration": t.spec.duration, "audio": t.spec.audio,
        }))).collect::<Vec<_>>(),
    });
    let prepared = (|| -> Result<(PathBuf, edit::Options), AppError> {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        let decision: String = db.query_row(
            "INSERT INTO edit_decisions (id, course_id, decision_version, content_json, approved_at)
             VALUES (lower(hex(randomblob(16))), ?1,
                     (SELECT COALESCE(MAX(decision_version), 0) + 1 FROM edit_decisions WHERE course_id = ?1),
                     ?2, datetime('now'))
             RETURNING decision_version || ''",
            [&id, &edl.to_string()],
            |row| row.get(0),
        )?;
        let folder = context.project.join("exports");
        let target = (decision.parse::<u32>().unwrap_or(1)..)
            .map(|n| folder.join(format!("montage-{n}.mp4")))
            .find(|path| !path.exists())
            .ok_or(AppError::StateUnavailable)?;
        write_json(&target.with_extension("edl.json"), &edl)?;
        let mut overlays = Vec::new();
        for (i, (png, start, end)) in pictures.into_iter().enumerate() {
            let file = target.with_extension(format!("titre-{i}.png"));
            std::fs::write(&file, png)?;
            overlays.push(edit::Overlay {
                image: file,
                start,
                end,
            });
        }
        let mut inserts = Vec::new();
        let drawings = drawings.into_iter().enumerate();
        for (i, (png, start, end, position, zoom, fade_in, fade_out)) in drawings {
            let file = target.with_extension(format!("visuel-{i}.png"));
            std::fs::write(&file, png)?;
            inserts.push(edit::Insert {
                fade_in,
                fade_out,
                image: file,
                start,
                end,
                centre: position.centre(),
                zoom,
            });
        }
        let srt = target.with_extension("srt");
        if subtitle_mode != SubtitleMode::None {
            std::fs::write(&srt, subtitles::srt(&cues))?;
        }
        let subtitles = match subtitle_mode {
            SubtitleMode::Track => edit::Subtitles::Track(srt),
            SubtitleMode::Burned | SubtitleMode::Animated => {
                let list = strips(&context.project).join("list.txt");
                std::fs::write(&list, subtitles::concat_list(&drawn))?;
                edit::Subtitles::Burned(list)
            }
            _ => edit::Subtitles::None,
        };
        Ok((
            target,
            edit::Options {
                overlays,
                inserts,
                transitions: placed,
                subtitles,
                quality,
                look,
                strong: claude::load_zooms(&context.project, &context.source),
            },
        ))
    })();
    let (target, options) = match prepared {
        Ok(ready) => ready,
        Err(error) => {
            if let Ok(mut busy) = state.busy.lock() {
                *busy = None;
            }
            return Err(error);
        }
    };

    std::thread::spawn(move || {
        let emit = |mut event: Value| {
            event["courseId"] = json!(id);
            let _ = app.emit("render", event);
        };
        emit(json!({ "type": "progress", "progress": 0.0 }));
        let result = edit::render(&context.video, &kept, &options, &target, |progress| {
            emit(json!({ "type": "progress", "progress": progress }))
        });
        let state = app.state::<AppState>();
        if let Ok(mut busy) = state.busy.lock() {
            *busy = None;
        }
        match result {
            Ok(()) => {
                if let Ok(db) = state.db.lock() {
                    let _ = db.execute(
                        "INSERT INTO exports (id, course_id, file_path, format, resolution, status)
                         VALUES (lower(hex(randomblob(16))), ?1, ?2, 'mp4', ?3, 'completed')",
                        [&id, &*target.to_string_lossy(), quality.label()],
                    );
                }
                emit(json!({ "type": "done" }));
            }
            Err(error) => emit(json!({ "type": "error", "message": error.to_string() })),
        }
    });
    Ok(())
}

/// Extrait court et léger autour d'une transition, tel que FFmpeg la rendra (sans textes ni visuels).
#[tauri::command(async)]
pub fn preview_transition(
    state: State<'_, AppState>,
    id: String,
    cuts: Vec<Cut>,
    transition: Transition,
    look: Look,
) -> Result<PathBuf, AppError> {
    let context = context(&state, &id)?;
    let kept = kept_for(duration(&context.video)?, &cuts)?;
    let mut placed = transition.placed(&kept);
    let from = (placed.at - placed.duration - 1.0).max(0.0);
    let part = edit::window(&kept, from, placed.at + placed.duration + 1.0);
    placed.at -= from;
    {
        let mut busy = state.busy.lock().map_err(|_| AppError::StateUnavailable)?;
        if busy.is_some() {
            return Err(AppError::Capture("un autre traitement est en cours".into()));
        }
        *busy = Some(id);
    }
    let rendered = (|| {
        let folder = context.project.join("edits/previews");
        // Seuls nos propres aperçus sont dans ce dossier : ils sont remplacés.
        if folder.is_dir() {
            std::fs::remove_dir_all(&folder)?;
        }
        std::fs::create_dir_all(&folder)?;
        // Un nom nouveau à chaque fois : le lecteur ne ressert pas l'ancien aperçu.
        let stamp = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_millis());
        let target = folder.join(format!("apercu-{stamp}.mp4"));
        let options = edit::Options {
            inserts: Vec::new(),
            transitions: vec![placed],
            overlays: Vec::new(),
            subtitles: edit::Subtitles::None,
            quality: edit::Quality::Half,
            look,
            strong: claude::load_zooms(&context.project, &context.source),
        };
        edit::render(&context.video, &part, &options, &target, |_| {})?;
        Ok(target)
    })();
    if let Ok(mut busy) = state.busy.lock() {
        *busy = None;
    }
    rendered
}
