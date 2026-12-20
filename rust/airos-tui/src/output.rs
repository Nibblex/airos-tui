//! The program's two outputs, and how it tells an error.

use std::io::{self, Write as _};

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_io::error::Error;

/// Writes on standard output, where only a list, the help or the version goes.
pub fn write(text: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())?;
    out.flush()
}

/// Writes a line on standard error, or nothing if it is closed: there is nowhere else to say it.
pub fn say(text: &str) {
    let _ = writeln!(io::stderr(), "{text}");
}

/// Says what ended the work, and gives its exit code.
pub fn failed(error: &Error) -> u8 {
    let error = error.to_string();
    say(&tr("Error: {error}", &[("error", Arg::Str(&error))]));
    1
}
