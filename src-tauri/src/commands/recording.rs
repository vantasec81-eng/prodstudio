use std::path::PathBuf;
use std::sync::{Arc, MutexGuard};

use serde_json::Value;
use tauri::{AppHandle, Emitter, State};

use crate::{
    errors::AppError,
    filesystem, library,
    recording::{self, Capture, CaptureConfig, Emit, Session},
    AppState,
};

/// En dessous, on refuse de démarrer pour éviter un enregistrement tronqué.
const MIN_FREE_BYTES: u64 = 2_000_000_000;

/// L'assistant est installé à côté de l'exécutable (binaire associé Tauri).
fn helper() -> Result<PathBuf, AppError> {
    let exe = std::env::current_exe()?;
    Ok(exe.with_file_name("capture-helper"))
}

fn slot<'a>(state: &'a State<'_, AppState>) -> Result<MutexGuard<'a, Option<Capture>>, AppError> {
    let mut slot = state
        .capture
        .lock()
        .map_err(|_| AppError::StateUnavailable)?;
    // Un assistant déjà terminé (erreur) libère la place.
    if slot.as_ref().is_some_and(Capture::is_finished) {
        if let Some(finished) = slot.take() {
            finished.stop();
        }
    }
    Ok(slot)
}

fn emitter(app: AppHandle) -> Emit {
    Arc::new(move |event: &Value| {
        let _ = app.emit("capture", event);
    })
}

fn run_list() -> Result<Value, AppError> {
    let output = std::process::Command::new(helper()?)
        .args(["list", "--exclude-pid", &std::process::id().to_string()])
        .output()?;
    let value: Value = serde_json::from_slice(&output.stdout).map_err(std::io::Error::from)?;
    match value["type"].as_str() {
        Some("devices") => Ok(value),
        _ => Err(AppError::Capture(
            value["message"]
                .as_str()
                .unwrap_or("liste indisponible")
                .into(),
        )),
    }
}

/// Interroger ScreenCaptureKit pendant une capture la coupe, et deux interrogations simultanées
/// peuvent rester sans réponse : on passe une par une, et la dernière liste est resservie tant
/// qu'une capture tourne. Le verrou `devices` est pris avant `capture`, jamais l'inverse.
#[tauri::command(async)]
pub fn list_devices(state: State<'_, AppState>) -> Result<Value, AppError> {
    let mut cache = state
        .devices
        .lock()
        .map_err(|_| AppError::StateUnavailable)?;
    if slot(&state)?.is_some() {
        return cache
            .clone()
            .ok_or_else(|| AppError::Capture("une capture est en cours".into()));
    }
    let devices = run_list().or_else(|_| run_list())?;
    *cache = Some(devices.clone());
    Ok(devices)
}

#[tauri::command(async)]
pub fn start_preview(
    app: AppHandle,
    state: State<'_, AppState>,
    config: CaptureConfig,
) -> Result<(), AppError> {
    let _devices = state
        .devices
        .lock()
        .map_err(|_| AppError::StateUnavailable)?;
    let mut slot = slot(&state)?;
    if slot
        .as_ref()
        .is_some_and(|capture| capture.session.is_some())
    {
        return Err(AppError::Capture("un enregistrement est en cours".into()));
    }
    if let Some(previous) = slot.take() {
        previous.stop();
    }
    *slot = Some(Capture::spawn(
        &helper()?,
        &config,
        None,
        state.db.clone(),
        emitter(app),
    )?);
    Ok(())
}

#[tauri::command(async)]
pub fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    config: CaptureConfig,
    title: String,
) -> Result<String, AppError> {
    config.check()?;
    let _devices = state
        .devices
        .lock()
        .map_err(|_| AppError::StateUnavailable)?;
    let mut slot = slot(&state)?;
    if slot
        .as_ref()
        .is_some_and(|capture| capture.session.is_some())
    {
        return Err(AppError::Capture(
            "un enregistrement est déjà en cours".into(),
        ));
    }
    if let Some(preview) = slot.take() {
        preview.stop();
    }
    if filesystem::free_bytes(&state.data_dir)? < MIN_FREE_BYTES {
        return Err(AppError::Capture(
            "espace disque insuffisant (moins de 2 Go)".into(),
        ));
    }
    let session: Session = {
        let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
        let course_id = library::create(&db, &state.data_dir, &title, "")?;
        let folder = library::folder(&db, &state.data_dir, &course_id)?;
        recording::new_session(&db, &folder, &course_id, &config)?
    };
    let course_id = session.course_id.clone();
    *slot = Some(Capture::spawn(
        &helper()?,
        &config,
        Some(session),
        state.db.clone(),
        emitter(app),
    )?);
    Ok(course_id)
}

fn send(state: &State<'_, AppState>, command: &str) -> Result<(), AppError> {
    match slot(state)?.as_mut() {
        Some(capture) if capture.session.is_some() => capture.send(command),
        _ => Err(AppError::Capture("aucun enregistrement en cours".into())),
    }
}

#[tauri::command(async)]
pub fn pause_recording(state: State<'_, AppState>) -> Result<(), AppError> {
    send(&state, "pause")
}

#[tauri::command(async)]
pub fn resume_recording(state: State<'_, AppState>) -> Result<(), AppError> {
    send(&state, "resume")
}

/// Arrête l'enregistrement ou l'aperçu.
#[tauri::command(async)]
pub fn stop_capture(state: State<'_, AppState>) -> Result<(), AppError> {
    if let Some(capture) = slot(&state)?.take() {
        capture.stop();
    }
    Ok(())
}
