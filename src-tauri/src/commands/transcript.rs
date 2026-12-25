use std::path::PathBuf;

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{errors::AppError, library, media::transcribe, AppState};

fn models_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Capture(error.to_string()))?
        .join("models");
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Dossier de travail du cours, après vérification que le cours existe.
fn project(state: &AppState, id: &str) -> Result<PathBuf, AppError> {
    let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    library::title(&db, id)?;
    Ok(state.data_dir.join("Projects").join(id))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptView {
    transcript: Option<transcribe::Transcript>,
    models: Vec<String>,
    models_dir: String,
}

#[tauri::command(async)]
pub fn get_transcript(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<TranscriptView, AppError> {
    let folder = models_dir(&app)?;
    Ok(TranscriptView {
        transcript: transcribe::load(&project(&state, &id)?)?,
        models: transcribe::models(&folder),
        models_dir: folder.display().to_string(),
    })
}

#[tauri::command(async)]
pub fn correct_transcript(
    state: State<'_, AppState>,
    id: String,
    index: usize,
    text: String,
) -> Result<(), AppError> {
    // Le verrou de la base sérialise aussi les écritures du fichier.
    let folder = project(&state, &id)?;
    let _db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    transcribe::correct(&folder, index, &text)
}

fn set_job(state: &AppState, job: &str, status: &str, error: Option<&str>) {
    if let Ok(db) = state.db.lock() {
        let _ = db.execute(
            "UPDATE post_production_jobs SET status = ?2, error_code = ?3,
             completed_at = datetime('now') WHERE id = ?1",
            rusqlite::params![job, status, error],
        );
    }
}

#[tauri::command(async)]
pub fn transcribe_course(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    model: String,
) -> Result<(), AppError> {
    let folder = models_dir(&app)?;
    // Seul un nom présent dans le dossier des modèles est accepté.
    if !transcribe::models(&folder).contains(&model) {
        return Err(AppError::Invalid("modèle de transcription inconnu".into()));
    }
    let model = folder.join(model);
    let project = project(&state, &id)?;
    let video = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        library::video(&db, &state.data_dir, &id)?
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
             VALUES (lower(hex(randomblob(16))), ?1, 'transcribing', 'whisper.cpp', datetime('now'))
             RETURNING id",
            [&id],
            |row| row.get(0),
        )?
    };

    std::thread::spawn(move || {
        let emit = |mut event: Value| {
            event["courseId"] = json!(id);
            let _ = app.emit("transcribe", event);
        };
        emit(json!({ "type": "progress", "progress": 0.0 }));
        let result = transcribe::transcribe(&video, &model, &project, |progress| {
            emit(json!({ "type": "progress", "progress": progress }))
        });
        let state = app.state::<AppState>();
        if let Ok(mut busy) = state.busy.lock() {
            *busy = None;
        }
        match result {
            Ok(()) => {
                set_job(&state, &job, "completed", None);
                emit(json!({ "type": "done" }));
            }
            Err(error) => {
                set_job(&state, &job, "failed", Some(&error.to_string()));
                emit(json!({ "type": "error", "message": error.to_string() }));
            }
        }
    });
    Ok(())
}
