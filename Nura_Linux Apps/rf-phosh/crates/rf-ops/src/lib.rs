pub mod bulk_rename;
pub mod compare;
pub mod copy_engine;
pub mod disk_usage;
pub mod undo;

use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OpsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),
    #[error("Operation cancelled")]
    Cancelled,
    #[error("Verification mismatch for {0}")]
    VerifyMismatch(String),
    #[error("Invalid operation: {0}")]
    Invalid(String),
}

pub type OpsResult<T> = Result<T, OpsError>;

/// Permanent deletion (Trash is intentionally omitted per rf-phosh specification).
pub fn delete_permanently(paths: &[std::path::PathBuf]) -> OpsResult<usize> {
    let mut removed = 0usize;
    for path in paths {
        let meta = fs::symlink_metadata(path)?;
        if meta.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
        removed += 1;
    }
    Ok(removed)
}

/// Flattens all files from immediate and nested subdirectories into `root` and removes empty dirs.
pub fn flatten_folder(root: &Path) -> OpsResult<Vec<(std::path::PathBuf, std::path::PathBuf)>> {
    let mut moved = Vec::new();
    let mut stack = Vec::new();
    for entry in fs::read_dir(root)? {
        let p = entry?.path();
        if p.is_dir() {
            stack.push(p);
        }
    }
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let p = entry?.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                let target = copy_engine::unique_destination(
                    &root.join(p.file_name().unwrap_or_default()),
                );
                fs::rename(&p, &target)?;
                moved.push((p, target));
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }
    Ok(moved)
}
