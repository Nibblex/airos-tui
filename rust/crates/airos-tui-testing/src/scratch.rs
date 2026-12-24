//! A folder for a test's files.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use crate::python::told;

/// An empty folder under the system's temporary one, deleted when dropped. Not under the target's: a
/// target folder inside `rust/` with another name than `target` would put it where the tests that
/// read the sources of `rust/` look.
pub struct Scratch(pub PathBuf);

impl Scratch {
    /// `name` is the test's: each has a folder of its own.
    pub fn new(name: &str) -> Result<Self, String> {
        let folder = format!("airos-tui-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(folder);
        // (what a process of the same number left)
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(told(path.display()))?;
        Ok(Self(path))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Writes a file there, with its folders.
    pub fn write(&self, file: &str, text: &str) -> Result<(), String> {
        let path = self.path(file);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(told(folder.display()))?;
        }
        fs::write(&path, text).map_err(told(path.display()))
    }
}

impl Drop for Scratch {
    /// Also one that its test closed to everybody.
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, Permissions::from_mode(0o700));
        let _ = fs::remove_dir_all(&self.0);
    }
}
