//! Extract the runtime tar.xz into app-private storage.
//!
//! The pack's entries are rooted at `./` (bin/, lib/, release,
//! LICENSE), so the destination directory becomes JAVA_HOME.
//! Paths are checked to stay inside the destination: a runtime
//! archive must never write outside app storage.

use std::path::{Component, Path};

use crate::StatusFn;

/// Extract `archive` (tar.xz) into `destination`, replacing any
/// previous partial extraction.
pub fn extract_tar_xz(
    archive: &Path,
    destination: &Path,
    label: &str,
    status: StatusFn,
) -> Result<(), String> {
    status(format!("Extracting {label}..."));

    if destination.exists() {
        std::fs::remove_dir_all(destination)
            .map_err(|e| format!("clear {}: {e}", destination.display()))?;
    }
    std::fs::create_dir_all(destination)
        .map_err(|e| format!("create {}: {e}", destination.display()))?;

    let file =
        std::fs::File::open(archive).map_err(|e| format!("open {}: {e}", archive.display()))?;
    let decoder = xz2::read::XzDecoder::new(file);
    let mut tar = tar::Archive::new(decoder);

    let entries = tar
        .entries()
        .map_err(|e| format!("read archive entries: {e}"))?;
    let mut count: u64 = 0;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("archive entry error: {e}"))?;
        let path = entry
            .path()
            .map_err(|e| format!("archive path error: {e}"))?
            .into_owned();
        if !is_safe_relative_path(&path) {
            return Err(format!("unsafe path in archive: {}", path.display()));
        }
        entry
            .unpack_in(destination)
            .map_err(|e| format!("extract {}: {e}", path.display()))?;
        count += 1;
        if count.is_multiple_of(500) {
            status(format!("Extracting {label}... {count} files"));
        }
    }
    status(format!("Extracted {count} files"));
    Ok(())
}

/// Only plain relative paths (no `..`, no absolute, no root) may be
/// extracted. `.` components from the `./` archive root are fine.
fn is_safe_relative_path(path: &Path) -> bool {
    path.components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn safe_paths() {
        assert!(is_safe_relative_path(&PathBuf::from("./lib/rt.jar")));
        assert!(is_safe_relative_path(&PathBuf::from("bin/java")));
        assert!(!is_safe_relative_path(&PathBuf::from("../escape")));
        assert!(!is_safe_relative_path(&PathBuf::from("/abs/path")));
        assert!(!is_safe_relative_path(&PathBuf::from("a/../../b")));
    }
}
