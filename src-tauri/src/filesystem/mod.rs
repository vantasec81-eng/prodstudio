use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::errors::AppError;

/// Crée l'arborescence locale (docs/STRUCTURE.md §5) sans toucher à l'existant.
pub fn prepare_library(videos: &Path) -> Result<PathBuf, AppError> {
    let root = videos.join("PersonalCourseStudio");
    for folder in ["Recordings", "Projects", "Thumbnails"] {
        std::fs::create_dir_all(root.join(folder))?;
    }
    Ok(root)
}

/// Octets disponibles pour l'utilisateur sur le volume qui contient `path`.
pub fn free_bytes(path: &Path) -> Result<u64, AppError> {
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(std::io::Error::from)?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: chemin terminé par un zéro ; `stats` n'est lu que si statvfs a réussi.
    let stats = unsafe {
        if libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        stats.assume_init()
    };
    #[allow(clippy::unnecessary_cast)] // la largeur de ces champs varie selon le système
    Ok(stats.f_bavail as u64 * stats.f_frsize as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_free_space_and_missing_paths() {
        assert!(free_bytes(&std::env::temp_dir()).unwrap() > 0);
        assert!(free_bytes(Path::new("/chemin/absent")).is_err());
    }

    #[test]
    fn creates_folders_and_keeps_existing_files() {
        let base = std::env::temp_dir().join(format!("pcs-test-{}", std::process::id()));
        let root = prepare_library(&base).unwrap();
        let file = root.join("Recordings/original.mp4");
        std::fs::write(&file, b"source").unwrap();
        prepare_library(&base).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"source");
        assert!(root.join("Projects").is_dir() && root.join("Thumbnails").is_dir());
        std::fs::remove_dir_all(base).unwrap();
    }
}
