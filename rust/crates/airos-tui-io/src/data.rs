//! The Data folder (INV-5): where the program keeps what it saves, only for its user (INV-4). Its
//! path is `core-config`'s `data_dir`; this module creates the folders and opens the files, with
//! the modes that the Python gives them.

use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use airos_tui_core_config::port::config;

/// The mode of the Data folder and of its backups.
const FOLDER: u32 = 0o700;
/// The mode of a private file.
const FILE: u32 = 0o600;

/// The Data folder's path. It creates nothing until something is to be written.
#[derive(Clone, Debug)]
pub struct DataDir(PathBuf);

impl DataDir {
    /// The user's own, `DATA_DIR`.
    pub fn from_env() -> Self {
        Self(config::data_dir())
    }

    /// The one at `path`, for the tests.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Creates the folder, only for its user whatever the umask, if it does not exist. Its parents
    /// get the default mode, as `os.makedirs` gives them, and a folder already there is left as it
    /// is.
    pub fn create(&self) -> io::Result<()> {
        // (a parent that is there and is no folder: the error is that of the folder in it)
        if let Some(parent) = self.0.parent()
            && !parent.exists()
        {
            fs::create_dir_all(parent)?;
        }
        match DirBuilder::new().mode(FOLDER).create(&self.0) {
            Ok(()) => only_for_its_user(&self.0),
            Err(_) if self.0.is_dir() => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// The backups' folder, `BACKUP_DIR`, created if it does not exist and set to 0700 each time,
    /// as `_write_backup` does. The Data folder that it needs is 0700 too when this creates it.
    pub fn backups(&self) -> io::Result<PathBuf> {
        self.create()?;
        let folder = self.0.join("backups");
        match DirBuilder::new().mode(FOLDER).create(&folder) {
            Err(error) if !folder.is_dir() => return Err(error),
            _ => only_for_its_user(&folder)?,
        }
        Ok(folder)
    }

    /// The private file `name`, empty and open to write, in a folder that it creates: 0600 from its
    /// start, and also when it was there with another mode (E02-REQ-28.1).
    pub fn private_file(&self, name: &str) -> io::Result<File> {
        self.create()?;
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true).mode(FILE);
        let file = options.open(self.0.join(name))?;
        file.set_permissions(Permissions::from_mode(FILE))?;
        Ok(file)
    }
}

fn only_for_its_user(folder: &Path) -> io::Result<()> {
    fs::set_permissions(folder, Permissions::from_mode(FOLDER))
}
