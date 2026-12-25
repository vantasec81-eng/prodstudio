use std::path::Path;

use rusqlite::Connection;

use crate::errors::AppError;

/// Une entrée par version de schéma, appliquées dans l'ordre. Ne jamais modifier une entrée publiée.
const MIGRATIONS: &[&str] = &[include_str!("migrations/001_initial.sql")];

pub fn open(path: &Path) -> Result<Connection, AppError> {
    migrate(Connection::open(path)?)
}

fn migrate(mut db: Connection) -> Result<Connection, AppError> {
    db.pragma_update(None, "foreign_keys", true)?;
    let current = schema_version(&db)? as usize;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let transaction = db.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", index as u32 + 1)?;
        transaction.commit()?;
    }
    Ok(db)
}

pub fn schema_version(db: &Connection) -> Result<u32, AppError> {
    Ok(db.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_and_keeps_data() {
        let db = migrate(Connection::open_in_memory().unwrap()).unwrap();
        db.execute("INSERT INTO courses (id, title) VALUES ('a', 'Linux')", [])
            .unwrap();
        let db = migrate(db).unwrap();
        assert_eq!(schema_version(&db).unwrap(), 1);
        let title: String = db
            .query_row("SELECT title FROM courses", [], |row| row.get(0))
            .unwrap();
        assert_eq!(title, "Linux");
    }

    #[test]
    fn rejects_orphan_rows() {
        let db = migrate(Connection::open_in_memory().unwrap()).unwrap();
        let orphan = db.execute(
            "INSERT INTO exports (id, course_id, file_path, format, resolution, status)
             VALUES ('e', 'absent', '/x.mp4', 'mp4', '1080p', 'done')",
            [],
        );
        assert!(orphan.is_err());
    }
}
