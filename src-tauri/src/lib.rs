mod claude;
mod commands;
mod database;
mod errors;
mod filesystem;
mod library;
mod media;
mod recording;

use std::sync::{Arc, Mutex};

use tauri::Manager;

pub struct AppState {
    pub db: recording::Db,
    /// Aperçu ou enregistrement en cours.
    pub capture: Mutex<Option<recording::Capture>>,
    /// Dernière liste des périphériques.
    pub devices: Mutex<Option<serde_json::Value>>,
    /// Un seul traitement lourd à la fois : composition ou transcription.
    pub busy: Mutex<Option<String>>,
    /// Processus Claude en cours, pour l'annulation.
    pub claude_pid: Mutex<Option<u32>>,
    pub data_dir: std::path::PathBuf,
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Les vidéos vont dans ~/Movies ; la base reste dans le dossier applicatif.
            let data_dir = filesystem::prepare_library(&app.path().video_dir()?)?;
            let app_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_dir)?;
            let db = database::open(&app_dir.join("studio.sqlite"))?;
            recording::recover(&db)?;
            db.execute(
                "UPDATE post_production_jobs SET status = 'failed', error_code = 'interrompu'
                 WHERE status IN ('transcribing', 'analyzing')",
                [],
            )?;
            // Une composition coupée par la fermeture est à relancer.
            db.execute(
                "UPDATE courses SET status = 'draft' WHERE status = 'composing'",
                [],
            )?;
            app.manage(AppState {
                db: Arc::new(Mutex::new(db)),
                capture: Mutex::new(None),
                devices: Mutex::new(None),
                busy: Mutex::new(None),
                claude_pid: Mutex::new(None),
                data_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::status::get_app_status,
            commands::courses::list_library,
            commands::courses::create_course,
            commands::courses::update_course,
            commands::courses::delete_course,
            commands::courses::open_course_folder,
            commands::courses::restore_course,
            commands::compose::compose_course,
            commands::compose::import_video,
            commands::transcript::get_transcript,
            commands::transcript::correct_transcript,
            commands::transcript::transcribe_course,
            commands::analysis::claude_status,
            commands::analysis::get_analysis,
            commands::analysis::analyze_course,
            commands::analysis::cancel_analysis,
            commands::assistant::ask_assistant,
            commands::assistant::auto_edit,
            commands::assistant::propose_visuals,
            commands::assistant::propose_transitions,
            commands::edit::get_edit,
            commands::edit::get_timeline,
            commands::edit::subtitle_cues,
            commands::edit::stage_subtitle,
            commands::edit::reveal_export,
            commands::edit::copy_export,
            commands::edit::save_edit,
            commands::edit::render_edit,
            commands::edit::preview_transition,
            commands::recording::list_devices,
            commands::recording::start_preview,
            commands::recording::start_recording,
            commands::recording::pause_recording,
            commands::recording::resume_recording,
            commands::recording::stop_capture
        ])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer l'application");
}
