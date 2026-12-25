use serde::{ser::SerializeStruct, Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("base de données : {0}")]
    Database(#[from] rusqlite::Error),
    #[error("fichiers : {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    Capture(String),
    #[error("cours introuvable")]
    NotFound,
    #[error("Corbeille : {0}")]
    Trash(String),
    #[error("état de l'application indisponible")]
    StateUnavailable,
}

impl AppError {
    fn code(&self) -> &'static str {
        match self {
            Self::Database(_) => "database",
            Self::Io(_) => "io",
            Self::Invalid(_) => "invalid",
            Self::Capture(_) => "capture",
            Self::NotFound => "not_found",
            Self::Trash(_) => "trash",
            Self::StateUnavailable => "state",
        }
    }
}

/// Le frontend reçoit toujours `{ code, message }`.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut error = serializer.serialize_struct("AppError", 2)?;
        error.serialize_field("code", self.code())?;
        error.serialize_field("message", &self.to_string())?;
        error.end()
    }
}
