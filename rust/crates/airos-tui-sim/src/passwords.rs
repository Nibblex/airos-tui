//! The password behind each hash the simulators make, shared by the simulators of one test process
//! (`--sim-passwords FILE`, C1). The Python's live in one process and one dict, `SIM_PASSWORDS`;
//! here each simulator is a process, with `sim-cfgfile`'s registry for its own hashes and the file
//! for everyone's, so that a backup of another simulated device, gone or not, logs in with that
//! device's password.
//!
//! The file holds a line for each hash made: the hash, a tab and the password, in UTF-8. A line is
//! one write at the end of the file, so the processes do not mix theirs; of two lines with one hash,
//! the last counts, as in the dict. It holds passwords: it has mode 0600, and whoever runs the tests
//! deletes it (INV-4).

use std::fs::{File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_sim_cfgfile::port;
use airos_tui_sim_cfgfile::port::passwords as own;

use crate::server::say;

/// The shared file, if the command line gave one: one per process, as the registry.
static SHARED: Mutex<Option<(PathBuf, File)>> = Mutex::new(None);

/// Shares the passwords through the file at `path`, which whoever runs the tests makes: were it
/// made here, a simulator that starts as they end would leave it again once deleted.
pub fn share(path: &Path) -> io::Result<()> {
    let file = OpenOptions::new().append(true).open(path)?;
    file.set_permissions(Permissions::from_mode(0o600))?;
    *SHARED.lock().unwrap_or_else(PoisonError::into_inner) = Some((path.to_owned(), file));
    Ok(())
}

/// `sim_hash(password)`: the hash, known from now on here and to whoever shares the file.
pub fn sim_hash(password: &str) -> Result<String, String> {
    let hash = port::sim_hash(password.to_owned())?;
    write(&hash, password)?;
    Ok(hash)
}

/// `SIM_PASSWORDS[hash] = password`, shared too.
pub fn remember(hash: &str, password: &str) -> Result<(), String> {
    own::remember(hash, password);
    write(hash, password)
}

/// `SIM_PASSWORDS.get(hash)`: the file's last, else this process's (a pair that did not fit in a
/// line); `None` for a hash that no simulator made. Where the file cannot be read, nobody knows the
/// password, not even this process's own, as the last one cannot be told: a line on standard error.
pub fn password_of(hash: &str) -> Option<String> {
    let shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((path, _)) = &*shared {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                say(&tr(
                    "Could not read {path}: {error}",
                    &[
                        ("path", Arg::Str(&path.to_string_lossy())),
                        ("error", Arg::Str(&e.to_string())),
                    ],
                ));
                return None;
            }
        };
        let mut pairs = text.split('\n').filter_map(|line| line.split_once('\t'));
        if let Some((_, password)) = pairs.rfind(|(h, _)| *h == hash) {
            return Some(password.to_owned());
        }
    }
    own::password_of(hash)
}

/// Appends a pair to the file, if there is one. One that does not fit in a line (a line break in
/// either, a tab in the hash) stays in this process.
fn write(hash: &str, password: &str) -> Result<(), String> {
    let mut shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((_, file)) = &mut *shared else {
        return Ok(());
    };
    if hash.contains(['\t', '\n']) || password.contains('\n') {
        return Ok(());
    }
    file.write_all(format!("{hash}\t{password}\n").as_bytes())
        .map_err(|e| format!("OSError: {e}"))
}
