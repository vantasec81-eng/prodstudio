use serde::Serialize;

use crate::{database, errors::AppError, filesystem, AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    version: &'static str,
    data_dir: String,
    schema_version: u32,
    free_bytes: u64,
}

#[tauri::command]
pub fn get_app_status(state: tauri::State<'_, AppState>) -> Result<AppStatus, AppError> {
    let db = state.db.lock().map_err(|_| AppError::StateUnavailable)?;
    Ok(AppStatus {
        version: env!("CARGO_PKG_VERSION"),
        data_dir: state.data_dir.display().to_string(),
        schema_version: database::schema_version(&db)?,
        free_bytes: filesystem::free_bytes(&state.data_dir)?,
    })
}
