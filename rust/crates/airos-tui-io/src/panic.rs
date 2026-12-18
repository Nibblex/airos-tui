//! The report of a panic (AD-18): `last-error.txt`, in the Data folder, only for its user.

use std::io::{self, Write as _};
use std::panic::PanicHookInfo;
use std::sync::{Mutex, PoisonError};

use jiff::ZonedDateTime;

use crate::data::DataDir;

/// The report's name in the Data folder.
pub const ERROR_FILE: &str = "last-error.txt";

/// From now on, a panic of any thread writes its report in `dir`, anew, and nothing anywhere else
/// (AD-44): who runs the thread says what happened. If it cannot be written, the panic goes on.
pub fn install(dir: DataDir) {
    // (one at a time: each report is whole, and the last one stays)
    let turn = Mutex::new(());
    std::panic::set_hook(Box::new(move |info| {
        let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = report(&dir, info);
    }));
}

/// When, in which thread and where it was, and then the panic's message.
fn report(dir: &DataDir, info: &PanicHookInfo<'_>) -> io::Result<()> {
    let when = ZonedDateTime::now()
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string();
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    let place = info.location().map(ToString::to_string);
    let place = place.unwrap_or_else(|| "an unknown place".to_owned());
    let message = info.payload_as_str().unwrap_or("(it has no text)");
    let text = format!("{when}: thread '{thread}' panicked at {place}:\n{message}\n");
    dir.private_file(ERROR_FILE)?.write_all(text.as_bytes())
}
