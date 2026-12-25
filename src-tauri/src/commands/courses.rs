use std::path::Path;
use std::sync::MutexGuard;

use rusqlite::Connection;
use tauri::State;

use crate::{errors::AppError, library, AppState};

fn lock<'a>(state: &'a State<'_, AppState>) -> Result<MutexGuard<'a, Connection>, AppError> {
    state.db.lock().map_err(|_| AppError::StateUnavailable)
}

/// Corbeille du Mac via NSFileManager : récupérable, et sans autorisation de piloter le Finder.
fn move_to_trash(path: &Path) -> Result<(), AppError> {
    use trash::macos::{DeleteMethod, TrashContextExtMacos};
    let mut context = trash::TrashContext::default();
    context.set_delete_method(DeleteMethod::NsFileManager);
    context
        .delete(path)
        .map_err(|error| AppError::Trash(error.to_string()))
}

// `async` : ces commandes lisent le disque et lancent FFmpeg, hors du fil de l'interface.
#[tauri::command(async)]
pub fn list_library(state: State<'_, AppState>) -> Result<library::Library, AppError> {
    library::list(&*lock(&state)?, &state.data_dir)
}

#[tauri::command(async)]
pub fn create_course(
    state: State<'_, AppState>,
    title: String,
    description: String,
) -> Result<String, AppError> {
    library::create(&*lock(&state)?, &state.data_dir, &title, &description)
}

#[tauri::command(async)]
pub fn update_course(
    state: State<'_, AppState>,
    id: String,
    title: String,
    description: String,
) -> Result<(), AppError> {
    library::update(&*lock(&state)?, &state.data_dir, &id, &title, &description)
}

#[tauri::command(async)]
pub fn delete_course(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let recording = state
        .capture
        .lock()
        .map_err(|_| AppError::StateUnavailable)?
        .as_ref()
        .filter(|capture| !capture.is_finished())
        .and_then(|capture| capture.session.as_ref().map(|s| s.course_id.clone()));
    if recording.as_deref() == Some(id.as_str()) {
        return Err(AppError::Capture(
            "ce cours est en cours d'enregistrement".into(),
        ));
    }
    let busy = state
        .busy
        .lock()
        .map_err(|_| AppError::StateUnavailable)?
        .clone();
    if busy.as_deref() == Some(id.as_str()) {
        return Err(AppError::Capture(
            "un traitement est en cours sur ce cours".into(),
        ));
    }
    library::delete(&mut *lock(&state)?, &state.data_dir, &id, move_to_trash)
}

#[tauri::command(async)]
pub fn open_course_folder(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let folder = library::folder(&*lock(&state)?, &state.data_dir, &id)?;
    std::process::Command::new("/usr/bin/open")
        .arg(folder)
        .status()?;
    Ok(())
}

#[tauri::command(async)]
pub fn restore_course(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    library::restore(&*lock(&state)?, &state.data_dir, &id)
}
