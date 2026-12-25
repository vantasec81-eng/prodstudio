use std::path::PathBuf;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{errors::AppError, library, media::compose, AppState};

fn set_status(state: &AppState, id: &str, status: &str) {
    if let Ok(db) = state.db.lock() {
        let _ = db.execute(
            "UPDATE courses SET status = ?2, updated_at = datetime('now') WHERE id = ?1",
            [id, status],
        );
    }
}

/// Lance la composition en arrière-plan ; l'avancement arrive par l'événement `compose`.
/// Une seule à la fois pour ménager un Mac de 8 Go.
#[tauri::command(async)]
pub fn compose_course(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let folder = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        library::folder(&db, &state.data_dir, &id)?
    };
    {
        let mut busy = state.busy.lock().map_err(|_| AppError::StateUnavailable)?;
        if busy.is_some() {
            return Err(AppError::Capture("un autre traitement est en cours".into()));
        }
        *busy = Some(id.clone());
    }
    set_status(&state, &id, "composing");

    std::thread::spawn(move || {
        let emit = |mut event: Value| {
            event["courseId"] = json!(id);
            let _ = app.emit("compose", event);
        };
        emit(json!({ "type": "progress", "progress": 0.0 }));
        let result = compose::compose(&folder, |progress| {
            emit(json!({ "type": "progress", "progress": progress }))
        });
        let state = app.state::<AppState>();
        if let Ok(mut busy) = state.busy.lock() {
            *busy = None;
        }
        match result {
            Ok(video) => {
                set_status(&state, &id, "ready");
                if let Ok(db) = state.db.lock() {
                    let _ = db.execute(
                        "INSERT INTO exports (id, course_id, file_path, format, resolution, status)
                         SELECT lower(hex(randomblob(16))), ?1, ?2, 'mp4',
                                COALESCE((SELECT resolution FROM recording_sessions
                                          WHERE course_id = ?1 ORDER BY rowid DESC), '1080p'),
                                'completed'",
                        [&id, &video.to_string_lossy().into_owned()],
                    );
                }
                emit(json!({ "type": "done" }));
            }
            Err(error) => {
                set_status(&state, &id, "failed");
                emit(json!({ "type": "error", "message": error.to_string() }));
            }
        }
    });
    Ok(())
}

/// Fenêtre de choix de macOS : le chemin ne vient jamais de l'interface. `None` si annulée.
fn choose_video() -> Result<Option<PathBuf>, AppError> {
    let output = std::process::Command::new("/usr/bin/osascript")
        .args([
            "-e",
            r#"POSIX path of (choose file of type {"public.movie"} with prompt "Vidéo à importer")"#,
        ])
        .output()?;
    let path = String::from_utf8_lossy(&output.stdout);
    let path = path.trim_end_matches('\n');
    Ok((output.status.success() && !path.is_empty()).then(|| path.into()))
}

/// Crée un cours à partir d'une vidéo existante ; l'avancement arrive par l'événement `compose`.
#[tauri::command(async)]
pub fn import_video(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    let Some(source) = choose_video()? else {
        return Ok(());
    };
    let title: String = source
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .take(120)
        .collect();
    {
        let mut busy = state.busy.lock().map_err(|_| AppError::StateUnavailable)?;
        if busy.is_some() {
            return Err(AppError::Capture("un autre traitement est en cours".into()));
        }
        *busy = Some("import".into());
    }
    let created = (|| {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        let id = library::create(&db, &state.data_dir, &title, "")?;
        let folder = library::folder(&db, &state.data_dir, &id)?;
        Ok::<_, AppError>((id, folder))
    })();
    let (id, folder) = match created {
        Ok(course) => course,
        Err(error) => {
            if let Ok(mut busy) = state.busy.lock() {
                *busy = None;
            }
            return Err(error);
        }
    };
    set_status(&state, &id, "composing");

    std::thread::spawn(move || {
        let emit = |mut event: Value| {
            event["courseId"] = json!(id);
            let _ = app.emit("compose", event);
        };
        emit(json!({ "type": "progress", "progress": 0.0 }));
        let result = compose::import(&source, &folder.join("final/import.mp4"), |progress| {
            emit(json!({ "type": "progress", "progress": progress }))
        });
        let state = app.state::<AppState>();
        if let Ok(mut busy) = state.busy.lock() {
            *busy = None;
        }
        match result {
            Ok(()) => {
                set_status(&state, &id, "ready");
                emit(json!({ "type": "done" }));
            }
            Err(error) => {
                set_status(&state, &id, "failed");
                emit(json!({ "type": "error", "message": error.to_string() }));
            }
        }
    });
    Ok(())
}
