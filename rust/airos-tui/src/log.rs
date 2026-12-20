//! The debug log of a run (`--debug`): its start, and its end, which tells where it is.

use std::sync::{Mutex, MutexGuard, PoisonError};

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_io::data::DataDir;
use airos_tui_io::debug;
use airos_tui_io::error::strerror;

use crate::output::say;

/// Where the debug log is, from its start until that is told.
static LOG: Mutex<Option<String>> = Mutex::new(None);

fn log() -> MutexGuard<'static, Option<String>> {
    LOG.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Opens the debug log in `dir`. It gives whether it could, and says why not.
pub fn start(dir: &DataDir) -> bool {
    match debug::start(dir) {
        Ok(path) => {
            *log() = Some(path.display().to_string());
            true
        }
        Err(error) => {
            let path = dir.path().join(debug::DEBUG_FILE).display().to_string();
            let error = strerror(&error);
            let values = [("path", Arg::Str(&path)), ("error", Arg::Str(&error))];
            say(&tr("Could not save {path}: {error}", &values));
            false
        }
    }
}

/// Closes the debug log, if there is one, and tells where it is: once, whether the search ends or a
/// second Ctrl+C ends the program before.
pub fn close() {
    let mut log = log();
    if let Some(path) = log.take() {
        debug::stop();
        say(&tr(
            "What was sent to the device and what it answered: {path}",
            &[("path", Arg::Str(&path))],
        ));
    }
}
