//! Pilote l'assistant de capture et garde la base à jour. Aucune commande libre : les arguments
//! sont construits ici à partir de valeurs vérifiées.
#[cfg(test)]
mod tests;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::errors::AppError;

pub type Db = Arc<Mutex<Connection>>;
pub type Emit = Arc<dyn Fn(&Value) + Send + Sync>;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CaptureConfig {
    /// "display" ou "window"
    pub source_kind: String,
    pub source_id: u32,
    /// Identifiant du périphérique, ou `None` pour s'en passer.
    pub camera_id: Option<String>,
    pub mic_id: Option<String>,
    pub height: u32,
    pub corner: String,
    pub webcam_size: f32,
}

impl CaptureConfig {
    pub fn check(&self) -> Result<(), AppError> {
        let corners = ["top-left", "top-right", "bottom-left", "bottom-right"];
        if !["display", "window"].contains(&self.source_kind.as_str())
            || ![720, 1080].contains(&self.height)
            || !corners.contains(&self.corner.as_str())
            || !(0.1..=0.4).contains(&self.webcam_size)
        {
            return Err(AppError::Invalid("réglages de capture incorrects".into()));
        }
        if self.camera_id.is_none() && self.mic_id.is_some() {
            return Err(AppError::Invalid(
                "le microphone seul, sans caméra, n'est pas pris en charge".into(),
            ));
        }
        Ok(())
    }

    pub fn arguments(&self) -> Vec<String> {
        let none = || "none".to_string();
        vec![
            format!("--{}", self.source_kind),
            self.source_id.to_string(),
            "--camera".into(),
            self.camera_id.clone().unwrap_or_else(none),
            "--mic".into(),
            self.mic_id.clone().unwrap_or_else(none),
            "--height".into(),
            self.height.to_string(),
            "--exclude-pid".into(),
            std::process::id().to_string(),
        ]
    }
}

/// Un enregistrement en base, associé à un processus de capture.
#[derive(Clone)]
pub struct Session {
    pub id: String,
    pub course_id: String,
    pub folder: PathBuf,
}

pub struct Capture {
    child: Child,
    stdin: ChildStdin,
    reader: JoinHandle<()>,
    pub session: Option<Session>,
}

impl Capture {
    /// Lance l'assistant. Sans `session`, il ne fait que l'aperçu et n'écrit rien.
    pub fn spawn(
        helper: &Path,
        config: &CaptureConfig,
        session: Option<Session>,
        db: Db,
        emit: Emit,
    ) -> Result<Self, AppError> {
        config.check()?;
        let mut command = Command::new(helper);
        match &session {
            Some(session) => command.arg("record").arg(&session.folder),
            None => command.arg("preview"),
        };
        let mut child = command
            .args(config.arguments())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().ok_or(AppError::StateUnavailable)?;
        let stdout = child.stdout.take().ok_or(AppError::StateUnavailable)?;
        let watched = session.clone();
        let reader = std::thread::spawn(move || follow(stdout, watched, db, emit));
        Ok(Capture {
            child,
            stdin,
            reader,
            session,
        })
    }

    pub fn send(&mut self, command: &str) -> Result<(), AppError> {
        writeln!(self.stdin, "{command}")?;
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.reader.is_finished()
    }

    /// Arrêt propre : attend que les fichiers soient clôturés et la base mise à jour.
    pub fn stop(self) {
        self.stop_within(Duration::from_secs(30))
    }

    /// Un assistant qui ne répond plus est tué : la session passe alors en « interrompue ».
    fn stop_within(mut self, limit: Duration) {
        let _ = self.send("stop");
        drop(self.stdin);
        let deadline = Instant::now() + limit;
        while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = self.reader.join();
    }
}

/// Transmet les événements au frontend et reporte l'état de la session en base.
fn follow(stdout: std::process::ChildStdout, session: Option<Session>, db: Db, emit: Emit) {
    let mut ended = false;
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        let Ok(event) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        ended |= matches!(event["type"].as_str(), Some("done" | "error"));
        if let (Some(session), Ok(db)) = (&session, db.lock()) {
            if let Err(error) = record_event(&db, session, &event) {
                emit(&json!({ "type": "warning", "message": error.to_string() }));
            }
        }
        emit(&event);
    }
    // L'assistant a disparu sans prévenir : la session est à récupérer.
    if !ended {
        if let (Some(session), Ok(db)) = (&session, db.lock()) {
            let _ = set_status(&db, &session.id, "interrupted");
        }
        emit(
            &json!({ "type": "error", "message": "La capture s'est arrêtée de façon inattendue." }),
        );
    }
}

fn set_status(db: &Connection, session_id: &str, status: &str) -> Result<(), AppError> {
    db.execute(
        "UPDATE recording_sessions SET status = ?2,
         ended_at = CASE WHEN ?2 IN ('completed', 'interrupted', 'failed') THEN datetime('now') END
         WHERE id = ?1",
        [session_id, status],
    )?;
    Ok(())
}

fn record_event(db: &Connection, session: &Session, event: &Value) -> Result<(), AppError> {
    match event["type"].as_str() {
        Some("state") => {
            if let Some(state @ ("recording" | "paused")) = event["state"].as_str() {
                set_status(db, &session.id, state)?;
            }
        }
        Some("segment") => {
            let number = event["number"].as_u64().unwrap_or_default();
            for kind in ["screen", "camera"] {
                let file = session.folder.join(format!("{kind}-{number:03}.mov"));
                let Ok(meta) = file.metadata() else { continue };
                db.execute(
                    "INSERT OR REPLACE INTO media_assets
                     (id, course_id, session_id, asset_type, file_path, size_bytes, duration_ms)
                     VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![
                        session.course_id,
                        session.id,
                        kind,
                        file.to_string_lossy(),
                        meta.len() as i64,
                        (event["duration"].as_f64().unwrap_or_default() * 1000.0) as i64,
                    ],
                )?;
            }
        }
        Some("done") => {
            db.execute(
                "UPDATE recording_sessions SET duration_ms = ?2 WHERE id = ?1",
                rusqlite::params![
                    session.id,
                    (event["duration"].as_f64().unwrap_or_default() * 1000.0) as i64
                ],
            )?;
            set_status(db, &session.id, "completed")?;
        }
        Some("error") => set_status(db, &session.id, "failed")?,
        _ => {}
    }
    Ok(())
}

/// Crée la session : son dossier, ses réglages et sa ligne en base.
pub fn new_session(
    db: &Connection,
    course_folder: &Path,
    course_id: &str,
    config: &CaptureConfig,
) -> Result<Session, AppError> {
    let id: String = db.query_row("SELECT lower(hex(randomblob(8)))", [], |row| row.get(0))?;
    let folder = course_folder.join("source").join(&id);
    std::fs::create_dir_all(&folder)?;
    let settings = json!({
        "corner": config.corner,
        "webcamSize": config.webcam_size,
        "height": config.height,
    });
    std::fs::write(folder.join("session.json"), settings.to_string())?;
    db.execute(
        "INSERT INTO recording_sessions
         (id, course_id, started_at, status, resolution, fps, webcam_position)
         VALUES (?1, ?2, datetime('now'), 'recording', ?3, 30, ?4)",
        rusqlite::params![id, course_id, format!("{}p", config.height), config.corner],
    )?;
    Ok(Session {
        id,
        course_id: course_id.into(),
        folder,
    })
}

/// Au démarrage : une session restée active signifie que l'application a été coupée.
pub fn recover(db: &Connection) -> Result<usize, AppError> {
    Ok(db.execute(
        "UPDATE recording_sessions SET status = 'interrupted', ended_at = datetime('now')
         WHERE status IN ('recording', 'paused')",
        [],
    )?)
}
