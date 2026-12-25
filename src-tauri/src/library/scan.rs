//! Synchronise la liste des cours avec ce qui se trouve réellement sur le disque.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use super::{is_real_dir, recording_dir};
use crate::{errors::AppError, media};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub id: String,
    pub title: String,
    pub description: String,
    pub created_at: String,
    pub status: String,
    pub size_bytes: u64,
    pub duration_ms: Option<i64>,
    pub video_path: Option<PathBuf>,
    /// Un enregistrement brut est présent.
    pub has_sources: bool,
    pub thumbnail_path: Option<PathBuf>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Orphan {
    pub id: String,
    pub size_bytes: u64,
}

#[derive(Serialize)]
pub struct Library {
    pub courses: Vec<Course>,
    pub orphans: Vec<Orphan>,
}

fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}

/// Taille réelle du dossier, sans suivre les liens symboliques.
fn size_of(folder: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => size_of(&entry.path()),
            Ok(meta) if meta.is_file() => meta.len(),
            _ => 0,
        })
        .sum()
}

/// Le MP4 le plus récent de `final/`.
pub(super) fn final_video(folder: &Path) -> Option<PathBuf> {
    std::fs::read_dir(folder.join("final"))
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("mp4"))
        })
        .max_by_key(|path| modified(path))
}

/// Durée mise en cache dans `media_assets` ; FFmpeg n'est relancé que si le fichier a changé.
fn cached_duration(db: &Connection, id: &str, video: &Path) -> Result<Option<i64>, AppError> {
    let path = video.to_string_lossy();
    let size = video.metadata()?.len() as i64;
    let known: Option<i64> = db
        .query_row(
            "SELECT duration_ms FROM media_assets WHERE file_path = ?1 AND size_bytes = ?2",
            rusqlite::params![path, size],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    if known.is_some() {
        return Ok(known);
    }
    let duration = media::duration_ms(video);
    db.execute(
        "INSERT INTO media_assets (id, course_id, asset_type, file_path, size_bytes, duration_ms)
         VALUES (lower(hex(randomblob(16))), ?1, 'final', ?2, ?3, ?4)
         ON CONFLICT(file_path) DO UPDATE SET size_bytes = ?3, duration_ms = ?4",
        rusqlite::params![id, path, size, duration],
    )?;
    Ok(duration)
}

fn thumbnail_for(root: &Path, id: &str, video: &Path) -> Option<PathBuf> {
    let target = root.join("Thumbnails").join(format!("{id}.jpg"));
    let fresh = target.is_file() && modified(&target) >= modified(video);
    (fresh || media::thumbnail(video, &target)).then_some(target)
}

pub fn list(db: &Connection, root: &Path) -> Result<Library, AppError> {
    let mut query = db.prepare(
        "SELECT id, title, description, created_at, status FROM courses
         ORDER BY created_at DESC, rowid DESC",
    )?;
    let mut courses = query
        .query_map([], |row| {
            Ok(Course {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
                status: row.get(4)?,
                size_bytes: 0,
                duration_ms: None,
                video_path: None,
                has_sources: false,
                thumbnail_path: None,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for course in &mut courses {
        let folder = recording_dir(root, &course.id);
        if !is_real_dir(&folder) {
            course.status = "missing".into();
            continue;
        }
        course.size_bytes = size_of(&folder);
        course.has_sources = media::compose::latest_session(&folder).is_some();
        if let Some(video) = final_video(&folder) {
            if course.status != "composing" {
                course.status = "ready".into();
            }
            course.duration_ms = cached_duration(db, &course.id, &video)?;
            course.thumbnail_path = thumbnail_for(root, &course.id, &video);
            course.video_path = Some(video);
        }
    }

    let orphans = std::fs::read_dir(root.join("Recordings"))?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok()?;
            let unknown = super::check_id(&id).is_ok() && !courses.iter().any(|c| c.id == id);
            unknown.then(|| Orphan {
                size_bytes: size_of(&entry.path()),
                id,
            })
        })
        .collect();

    Ok(Library { courses, orphans })
}
