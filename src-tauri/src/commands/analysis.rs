use std::path::PathBuf;

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{claude, errors::AppError, library, media, media::transcribe, AppState};

#[tauri::command(async)]
pub fn claude_status() -> claude::Status {
    claude::status(claude::find().as_deref())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    status: String,
    /// Message d'erreur, ou instant de réinitialisation pour une limite.
    detail: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisView {
    analysis: Option<claude::Analysis>,
    last_job: Option<Job>,
}

fn project(state: &AppState, id: &str) -> Result<PathBuf, AppError> {
    let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    library::title(&db, id)?;
    Ok(state.data_dir.join("Projects").join(id))
}

#[tauri::command(async)]
pub fn get_analysis(state: State<'_, AppState>, id: String) -> Result<AnalysisView, AppError> {
    let analysis = claude::load(&project(&state, &id)?)?;
    let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    let last_job = db
        .query_row(
            "SELECT status, error_code FROM post_production_jobs
             WHERE course_id = ?1 AND provider = 'claude-code' ORDER BY rowid DESC LIMIT 1",
            [&id],
            |row| {
                Ok(Job {
                    status: row.get(0)?,
                    detail: row.get(1)?,
                })
            },
        )
        .ok();
    Ok(AnalysisView { analysis, last_job })
}

fn finish(state: &AppState, job: &str, status: &str, detail: Option<String>) {
    if let Ok(db) = state.db.lock() {
        let _ = db.execute(
            "UPDATE post_production_jobs SET status = ?2, error_code = ?3,
             completed_at = datetime('now') WHERE id = ?1",
            rusqlite::params![job, status, detail],
        );
    }
}

pub(super) struct Request {
    binary: PathBuf,
    pub project: PathBuf,
    video: PathBuf,
    title: String,
    description: String,
}

impl Request {
    pub fn video(&self) -> &std::path::Path {
        &self.video
    }
}

/// Interruption sans erreur : statut du traitement et détail.
pub(super) type Halt = (&'static str, Option<String>);

/// Contenu du cours à envoyer, durée de la vidéo et nom du MP4 transcrit.
pub(super) fn content(request: &Request) -> Result<(String, f64, String), AppError> {
    let transcript = transcribe::load(&request.project)?
        .ok_or_else(|| AppError::Invalid("transcrivez d'abord la vidéo".into()))?;
    let duration = media::duration_ms(&request.video)
        .ok_or_else(|| AppError::Capture("vidéo illisible".into()))? as f64
        / 1000.0;
    let source = request
        .video
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    if transcript.source != source {
        return Err(AppError::Invalid(
            "la vidéo a changé : transcrivez-la à nouveau".into(),
        ));
    }
    let text = claude::course_content(
        &request.title,
        &request.description,
        duration,
        &transcript.segments,
        &claude::silences(&request.video),
    );
    Ok((text, duration, source))
}

/// Envoie un texte à Claude et garde dans `trace` la copie exacte de ce qui part.
pub(super) fn ask(
    app: &AppHandle,
    request: &Request,
    prompt: &str,
    schema: &str,
    trace: &str,
) -> Result<Result<Value, Halt>, AppError> {
    let state = app.state::<AppState>();
    let workdir = request.project.join("claude");
    std::fs::create_dir_all(&workdir)?;
    std::fs::write(workdir.join(trace), prompt)?;
    let outcome = claude::ask(&request.binary, &workdir, prompt, schema, |pid| {
        if let Ok(mut current) = state.claude_pid.lock() {
            *current = Some(pid);
        }
    });
    if let Ok(mut current) = state.claude_pid.lock() {
        *current = None;
    }
    Ok(match outcome? {
        claude::Outcome::Done(value) => Ok(value),
        claude::Outcome::Limit(resets_at) => {
            Err(("paused_limit", resets_at.map(|t| t.to_string())))
        }
        claude::Outcome::Cancelled => Err(("cancelled", None)),
    })
}

/// Vérifie l'abonnement, réserve le traitement lourd et exécute `work` en arrière-plan.
pub(super) fn start_job(
    app: AppHandle,
    state: &AppState,
    id: String,
    provider: &'static str,
    event_name: &'static str,
    work: impl FnOnce(&AppHandle, &Request) -> Result<Option<Halt>, AppError> + Send + 'static,
) -> Result<(), AppError> {
    let binary =
        claude::find().ok_or_else(|| AppError::Capture("Claude Code n'est pas installé".into()))?;
    if !claude::status(Some(&binary)).subscription {
        return Err(AppError::Capture(
            "Connectez Claude Code à votre abonnement (commande : claude auth login)".into(),
        ));
    }
    let project = project(state, &id)?;
    let (video, title, description) = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        let description = db.query_row(
            "SELECT description FROM courses WHERE id = ?1",
            [&id],
            |row| row.get(0),
        )?;
        (
            library::video(&db, &state.data_dir, &id)?,
            library::title(&db, &id)?,
            description,
        )
    };
    {
        let mut busy = state.busy.lock().map_err(|_| AppError::StateUnavailable)?;
        if busy.is_some() {
            return Err(AppError::Capture("un autre traitement est en cours".into()));
        }
        *busy = Some(id.clone());
    }
    let job: String = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        db.query_row(
            "INSERT INTO post_production_jobs (id, course_id, status, provider, started_at)
             VALUES (lower(hex(randomblob(16))), ?1, 'analyzing', ?2, datetime('now'))
             RETURNING id",
            [&id, provider],
            |row| row.get(0),
        )?
    };
    let request = Request {
        binary,
        project,
        video,
        title,
        description,
    };

    std::thread::spawn(move || {
        let emit = |mut event: Value| {
            event["courseId"] = json!(id);
            let _ = app.emit(event_name, event);
        };
        emit(json!({ "type": "progress", "progress": 0.0 }));
        let result = work(&app, &request);
        let state = app.state::<AppState>();
        if let Ok(mut busy) = state.busy.lock() {
            *busy = None;
        }
        match result {
            Ok(None) => {
                finish(&state, &job, "completed", None);
                emit(json!({ "type": "done" }));
            }
            Ok(Some((status, detail))) => {
                finish(&state, &job, status, detail);
                let message = if status == "paused_limit" {
                    "Limite de votre abonnement Claude atteinte. Relancez plus tard."
                } else {
                    "Demande annulée."
                };
                emit(json!({ "type": "error", "message": message }));
            }
            Err(error) => {
                finish(&state, &job, "failed", Some(error.to_string()));
                emit(json!({ "type": "error", "message": error.to_string() }));
            }
        }
    });
    Ok(())
}

#[tauri::command(async)]
pub fn analyze_course(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    start_job(app, &state, id, "claude-code", "analyze", |app, request| {
        let transcript = transcribe::load(&request.project)?
            .ok_or_else(|| AppError::Invalid("transcrivez d'abord la vidéo".into()))?;
        let duration = media::duration_ms(&request.video)
            .ok_or_else(|| AppError::Capture("vidéo illisible".into()))?
            as f64
            / 1000.0;
        let prompt = claude::prompt(
            &request.title,
            &request.description,
            duration,
            &transcript.segments,
            &claude::silences(&request.video),
        );
        let value = match ask(app, request, &prompt, claude::SCHEMA, "request.txt")? {
            Ok(value) => value,
            Err(halt) => return Ok(Some(halt)),
        };
        let (proposal, rejected) = claude::Proposal::parse(value, duration)?;
        claude::store(
            &request.project,
            &claude::Analysis {
                version: 1,
                source: transcript.source,
                rejected,
                proposal,
            },
        )?;
        Ok(None)
    })
}

#[tauri::command]
pub fn cancel_analysis(state: State<'_, AppState>) -> Result<(), AppError> {
    let current = state
        .claude_pid
        .lock()
        .map_err(|_| AppError::StateUnavailable)?;
    if let Some(pid) = *current {
        // SAFETY: signal envoyé au processus Claude que nous avons lancé et pas encore attendu.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    }
    Ok(())
}
