//! The report of a panic, or of a slip of the program that is an error (AD-18, AD-53):
//! `last-error.txt`, in the Data folder, only for its user.

use std::io::Write as _;
use std::panic::PanicHookInfo;
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::ZonedDateTime;

use crate::data::DataDir;
use crate::error::Error;

/// The report's name in the Data folder.
pub const ERROR_FILE: &str = "last-error.txt";

/// One report at a time: each one is whole, and the last one stays. It holds whether that one could be
/// written.
static TURN: Mutex<bool> = Mutex::new(false);

/// From now on, a panic of any thread writes its report in `dir`, anew, and nothing anywhere else
/// (AD-44): who runs the thread says what happened. If it cannot be written, the panic goes on, and
/// `written` says it.
pub fn install(dir: DataDir) {
    std::panic::set_hook(Box::new(move |info| {
        write(&dir, &told(info));
    }));
}

/// Writes in `dir`, as a panic's report, an error that is a slip of the program (`Error::Bug`), and
/// gives whether it could (`_error_report`).
pub fn report_bug(dir: &DataDir, bug: &Error) -> bool {
    write(dir, &format!("had an unexpected error:\n{bug}"))
}

/// Whether the last report, a panic's or a bug's, could be written. False before the first one.
pub fn written() -> bool {
    *turn()
}

fn turn() -> MutexGuard<'static, bool> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a panic was, and its message.
fn told(info: &PanicHookInfo<'_>) -> String {
    let place = info.location().map(ToString::to_string);
    let place = place.unwrap_or_else(|| "an unknown place".to_owned());
    let message = info.payload_as_str().unwrap_or("(it has no text)");
    format!("panicked at {place}:\n{message}")
}

/// Writes the report: when it was and in which thread, and then `what`. It gives whether it could.
fn write(dir: &DataDir, what: &str) -> bool {
    let when = ZonedDateTime::now()
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string();
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    let text = format!("{when}: thread '{thread}' {what}\n");
    // (once its text is made: if that panics, the report of it takes the turn in this same thread)
    let mut turn = turn();
    let file = dir.private_file(ERROR_FILE);
    let wrote = file.and_then(|mut file| file.write_all(text.as_bytes()));
    *turn = wrote.is_ok();
    *turn
}
