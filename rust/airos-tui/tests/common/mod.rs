//! What the tests that read the sources of `rust/` share.

use std::fs;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, String>;

/// `rust/`, the folder above this package's.
pub fn rust_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `result`, its error led by `path`.
pub fn at<T, E: std::fmt::Display>(path: &Path, result: std::result::Result<T, E>) -> Result<T> {
    result.map_err(|e| format!("{}: {e}", path.display()))
}

/// The files under `root` that `wanted` takes, relative to it and sorted, but those in a `target/`
/// folder.
pub fn files(root: &Path, wanted: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let path = root.join(&folder);
        for entry in at(&path, fs::read_dir(&path))? {
            let entry = at(&path, entry)?;
            let relative = folder.join(entry.file_name());
            let kind = at(&entry.path(), entry.file_type())?;
            if kind.is_dir() && entry.file_name() != "target" {
                folders.push(relative);
            } else if kind.is_file() && wanted(&relative) {
                files.push(relative);
            }
        }
    }
    files.sort();
    Ok(files)
}
