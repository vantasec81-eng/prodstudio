//! Cours : base SQLite et dossiers locaux. Les chemins sont toujours construits ici à partir d'un
//! identifiant vérifié ; le frontend n'en fournit jamais.
mod scan;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::errors::AppError;

pub use scan::{list, Library};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metadata {
    id: String,
    title: String,
    description: String,
    created_at: String,
}

/// Seuls les identifiants simples sont acceptés : aucun séparateur ni « .. ».
fn check_id(id: &str) -> Result<(), AppError> {
    let valid = !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if valid {
        Ok(())
    } else {
        Err(AppError::Invalid("identifiant de cours incorrect".into()))
    }
}

fn check_title(title: &str) -> Result<&str, AppError> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 120 {
        Err(AppError::Invalid(
            "le nom doit contenir de 1 à 120 caractères".into(),
        ))
    } else {
        Ok(title)
    }
}

fn recording_dir(root: &Path, id: &str) -> PathBuf {
    root.join("Recordings").join(id)
}

/// Un lien symbolique n'est pas considéré comme un dossier de cours.
fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_dir())
}

fn metadata(db: &Connection, id: &str) -> Result<Metadata, AppError> {
    check_id(id)?;
    db.query_row(
        "SELECT id, title, description, created_at FROM courses WHERE id = ?1",
        [id],
        |row| {
            Ok(Metadata {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or(AppError::NotFound)
}

/// Copie lisible des métadonnées, utilisée pour restaurer un dossier orphelin.
fn write_metadata(db: &Connection, root: &Path, id: &str) -> Result<(), AppError> {
    let folder = recording_dir(root, id);
    if is_real_dir(&folder) {
        let json = serde_json::to_vec_pretty(&metadata(db, id)?).map_err(std::io::Error::from)?;
        std::fs::write(folder.join("metadata.json"), json)?;
    }
    Ok(())
}

pub fn create(
    db: &Connection,
    root: &Path,
    title: &str,
    description: &str,
) -> Result<String, AppError> {
    let title = check_title(title)?;
    let id: String = db.query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))?;
    let folder = recording_dir(root, &id);
    for name in ["source", "final"] {
        std::fs::create_dir_all(folder.join(name))?;
    }
    db.execute(
        "INSERT INTO courses (id, title, description) VALUES (?1, ?2, ?3)",
        [&id, title, description.trim()],
    )?;
    write_metadata(db, root, &id)?;
    Ok(id)
}

pub fn update(
    db: &Connection,
    root: &Path,
    id: &str,
    title: &str,
    description: &str,
) -> Result<(), AppError> {
    check_id(id)?;
    let changed = db.execute(
        "UPDATE courses SET title = ?2, description = ?3, updated_at = datetime('now') WHERE id = ?1",
        [id, check_title(title)?, description.trim()],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    write_metadata(db, root, id)
}

/// `discard` met un dossier à la Corbeille. S'il échoue, la base reste intacte.
pub fn delete(
    db: &mut Connection,
    root: &Path,
    id: &str,
    discard: impl Fn(&Path) -> Result<(), AppError>,
) -> Result<(), AppError> {
    metadata(db, id)?;
    for folder in [recording_dir(root, id), root.join("Projects").join(id)] {
        if is_real_dir(&folder) {
            discard(&folder)?;
        }
    }
    // La miniature est dérivée de la vidéo : inutile de la conserver.
    let _ = std::fs::remove_file(root.join("Thumbnails").join(format!("{id}.jpg")));
    let transaction = db.transaction()?;
    for table in [
        "edit_decisions",
        "exports",
        "post_production_jobs",
        "media_assets",
        "recording_sessions",
    ] {
        transaction.execute(&format!("DELETE FROM {table} WHERE course_id = ?1"), [id])?;
    }
    transaction.execute("DELETE FROM courses WHERE id = ?1", [id])?;
    transaction.commit()?;
    Ok(())
}

pub fn title(db: &Connection, id: &str) -> Result<String, AppError> {
    Ok(metadata(db, id)?.title)
}

/// MP4 final du cours.
pub fn video(db: &Connection, root: &Path, id: &str) -> Result<PathBuf, AppError> {
    scan::final_video(&folder(db, root, id)?)
        .ok_or_else(|| AppError::Invalid("ce cours n'a pas encore de vidéo".into()))
}

/// Dossier à ouvrir dans le Finder.
pub fn folder(db: &Connection, root: &Path, id: &str) -> Result<PathBuf, AppError> {
    metadata(db, id)?;
    let folder = recording_dir(root, id);
    if is_real_dir(&folder) {
        Ok(folder)
    } else {
        Err(AppError::NotFound)
    }
}

/// Réinscrit un dossier présent sur le disque mais absent de la base.
pub fn restore(db: &Connection, root: &Path, id: &str) -> Result<(), AppError> {
    check_id(id)?;
    let folder = recording_dir(root, id);
    if !is_real_dir(&folder) {
        return Err(AppError::NotFound);
    }
    let saved: Option<Metadata> = std::fs::read(folder.join("metadata.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let title = saved
        .as_ref()
        .and_then(|m| check_title(&m.title).ok())
        .unwrap_or("Cours restauré");
    let description = saved.as_ref().map_or("", |m| m.description.as_str());
    db.execute(
        "INSERT INTO courses (id, title, description, created_at)
         VALUES (?1, ?2, ?3, COALESCE(datetime(?4), datetime('now')))",
        rusqlite::params![
            id,
            title,
            description,
            saved.as_ref().map(|m| &m.created_at)
        ],
    )?;
    write_metadata(db, root, id)
}
