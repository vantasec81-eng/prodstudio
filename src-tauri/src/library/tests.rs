use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;

use super::*;
use crate::{database, filesystem, media};

struct Sandbox {
    base: PathBuf,
    root: PathBuf,
    db: Connection,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("pcs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = filesystem::prepare_library(&base).unwrap();
        let db = database::open(&base.join("test.sqlite")).unwrap();
        Sandbox { base, root, db }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

/// Remplace la Corbeille pendant les tests.
fn remove(path: &Path) -> Result<(), AppError> {
    Ok(std::fs::remove_dir_all(path)?)
}

#[test]
fn creates_and_renames_a_course() {
    let s = Sandbox::new("create");
    let id = create(&s.db, &s.root, "  Linux  ", "Bases").unwrap();
    update(&s.db, &s.root, &id, "Linux avancé", "").unwrap();
    let library = list(&s.db, &s.root).unwrap();
    assert_eq!(library.courses[0].title, "Linux avancé");
    assert_eq!(library.courses[0].status, "draft");
    let json = std::fs::read_to_string(recording_dir(&s.root, &id).join("metadata.json")).unwrap();
    assert!(json.contains("Linux avancé"));
}

#[test]
fn rejects_empty_names_and_path_tricks() {
    let mut s = Sandbox::new("invalid");
    assert!(create(&s.db, &s.root, "   ", "").is_err());
    for id in ["..", "../Projects", "a/b", ""] {
        assert!(restore(&s.db, &s.root, id).is_err(), "{id}");
        assert!(delete(&mut s.db, &s.root, id, remove).is_err(), "{id}");
    }
    assert!(s.root.join("Projects").is_dir());
}

#[test]
fn reads_duration_size_and_thumbnail_from_the_video() {
    let Some(ffmpeg) = media::find_tool("ffmpeg") else {
        eprintln!("FFmpeg absent : test ignoré");
        return;
    };
    let s = Sandbox::new("video");
    let id = create(&s.db, &s.root, "Vidéo", "").unwrap();
    let video = recording_dir(&s.root, &id).join("final/cours.mp4");
    let status = Command::new(ffmpeg)
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=2:size=320x240:rate=10",
        ])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&video)
        .status()
        .unwrap();
    assert!(status.success());
    for _ in 0..2 {
        let course = list(&s.db, &s.root).unwrap().courses.remove(0);
        assert_eq!(course.status, "ready");
        assert_eq!(course.duration_ms, Some(2000));
        assert!(course.size_bytes >= video.metadata().unwrap().len());
        assert!(course.thumbnail_path.unwrap().is_file());
    }
}

#[test]
fn finds_and_restores_orphans_and_flags_missing_folders() {
    let s = Sandbox::new("orphans");
    let id = create(&s.db, &s.root, "Perdu", "desc").unwrap();
    s.db.execute("DELETE FROM courses", []).unwrap();
    assert_eq!(list(&s.db, &s.root).unwrap().orphans[0].id, id);
    restore(&s.db, &s.root, &id).unwrap();
    let library = list(&s.db, &s.root).unwrap();
    assert!(library.orphans.is_empty());
    assert_eq!(library.courses[0].title, "Perdu");
    std::fs::remove_dir_all(recording_dir(&s.root, &id)).unwrap();
    assert_eq!(list(&s.db, &s.root).unwrap().courses[0].status, "missing");
}

#[test]
fn deletes_only_after_the_trash_succeeds() {
    let mut s = Sandbox::new("delete");
    let keep = create(&s.db, &s.root, "À garder", "").unwrap();
    let id = create(&s.db, &s.root, "À supprimer", "").unwrap();
    let refused = delete(&mut s.db, &s.root, &id, |_| Err(AppError::StateUnavailable));
    assert!(refused.is_err());
    assert_eq!(list(&s.db, &s.root).unwrap().courses.len(), 2);
    delete(&mut s.db, &s.root, &id, remove).unwrap();
    let library = list(&s.db, &s.root).unwrap();
    assert_eq!(library.courses.len(), 1);
    assert_eq!(library.courses[0].id, keep);
    assert!(!recording_dir(&s.root, &id).exists() && recording_dir(&s.root, &keep).is_dir());
}
