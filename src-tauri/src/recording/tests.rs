use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::database;

fn config() -> CaptureConfig {
    CaptureConfig {
        source_kind: "display".into(),
        source_id: 1,
        camera_id: Some("cam".into()),
        mic_id: Some("mic".into()),
        height: 1080,
        corner: "bottom-right".into(),
        webcam_size: 0.25,
    }
}

/// Lance un faux assistant (script) et renvoie le statut final de la session.
fn run(name: &str, script: &str) -> (String, i64, Vec<String>) {
    run_within(name, script, Duration::from_secs(10))
}

fn run_within(name: &str, script: &str, limit: Duration) -> (String, i64, Vec<String>) {
    let base = std::env::temp_dir().join(format!("pcs-rec-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let helper = base.join("helper.sh");
    std::fs::write(&helper, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();

    let db = database::open(&base.join("db.sqlite")).unwrap();
    db.execute("INSERT INTO courses (id, title) VALUES ('c', 'Cours')", [])
        .unwrap();
    let session = new_session(&db, &base, "c", &config()).unwrap();
    std::fs::write(session.folder.join("screen-001.mov"), b"x").unwrap();
    let id = session.id.clone();
    let db: Db = Arc::new(Mutex::new(db));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    let emit: Emit = Arc::new(move |event: &Value| {
        sink.lock()
            .unwrap()
            .push(event["type"].as_str().unwrap().to_string())
    });
    Capture::spawn(&helper, &config(), Some(session), db.clone(), emit)
        .unwrap()
        .stop_within(limit);

    let db = db.lock().unwrap();
    let status = db
        .query_row(
            "SELECT status FROM recording_sessions WHERE id = ?1",
            [&id],
            |row| row.get(0),
        )
        .unwrap();
    let assets = db
        .query_row("SELECT count(*) FROM media_assets", [], |row| row.get(0))
        .unwrap();
    std::fs::remove_dir_all(base).unwrap();
    let events = seen.lock().unwrap().clone();
    (status, assets, events)
}

#[test]
fn completed_capture_is_recorded() {
    // Le faux assistant attend « stop » avant de conclure, comme le vrai.
    let (status, assets, events) = run(
        "ok",
        r#"echo '{"type":"state","state":"recording"}'
read line
[ "$line" = stop ] || exit 1
echo '{"type":"segment","number":1,"duration":2.5}'
echo '{"type":"done","duration":2.5}'"#,
    );
    assert_eq!((status.as_str(), assets), ("completed", 1));
    assert_eq!(events, ["state", "segment", "done"]);
}

#[test]
fn crashed_helper_leaves_an_interrupted_session() {
    let (status, _, events) = run("crash", r#"read line; exit 9"#);
    assert_eq!(status, "interrupted");
    assert_eq!(events, ["error"]);
}

#[test]
fn a_stuck_helper_is_killed() {
    // `exec` : le script devient `sleep`, qui ignore la demande d'arrêt.
    let (status, _, _) = run_within("stuck", "exec sleep 60", Duration::from_millis(300));
    assert_eq!(status, "interrupted");
}

#[test]
fn reported_errors_mark_the_session_failed() {
    let (status, _, _) = run(
        "error",
        r#"read line; echo '{"type":"error","message":"caméra"}'"#,
    );
    assert_eq!(status, "failed");
}

#[test]
fn rejects_bad_settings_and_recovers_after_a_crash() {
    let mut bad = config();
    bad.source_kind = "--exec".into();
    assert!(bad.check().is_err());
    let mut mic_only = config();
    mic_only.camera_id = None;
    assert!(mic_only.check().is_err());

    let base = std::env::temp_dir().join(format!("pcs-rec-recover-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let db = database::open(&base.join("db.sqlite")).unwrap();
    db.execute("INSERT INTO courses (id, title) VALUES ('c', 'Cours')", [])
        .unwrap();
    new_session(&db, &base, "c", &config()).unwrap();
    assert_eq!(recover(&db).unwrap(), 1);
    assert_eq!(recover(&db).unwrap(), 0);
    std::fs::remove_dir_all(base).unwrap();
}
