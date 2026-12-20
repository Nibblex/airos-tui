//! airos-tui: configures Ubiquiti airMAX antennas from the terminal, as each device's own web does.
//! The Rust port is under way: this version finds them (`--discover`, `--active-scan`), and its
//! screens come with E03.
//!
//! `cli` reads the command line (C14) and `discover` searches; this module is what is around them:
//! the order in which the program starts, its two outputs, the debug log and what a panic leaves.

#![forbid(unsafe_code)]

pub mod cli;
pub mod discover;

use std::io::{self, Write as _};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;
use std::sync::{Mutex, MutexGuard, PoisonError};

use airos_tui_core_i18n::port::catalog::{Arg, detect_language, install, set_language, tr};
use airos_tui_io::clock::Stop;
use airos_tui_io::data::DataDir;
use airos_tui_io::discovery::{self, Found};
use airos_tui_io::error::{Error, strerror};
use airos_tui_io::{debug, panic};

use cli::{Command, Options, Parsed, Problem};

/// Where the debug log is, from its start until that is told.
static LOG: Mutex<Option<String>> = Mutex::new(None);

/// `airos-tui`'s entry point.
pub fn main() -> ExitCode {
    let Parsed { language, command } = cli::parse(std::env::args_os().skip(1));
    // (before anything is read or installed: OKR-1)
    if command == Ok(Command::Version) {
        let version = concat!("airos-tui ", env!("CARGO_PKG_VERSION"), "\n");
        return ExitCode::from(printed(version));
    }
    let dir = DataDir::from_env();
    let language = language.as_deref();
    ExitCode::from(reported(&dir, || answer(language, command, &dir)))
}

/// What `work` gives, with a panic of any thread reported in `dir` from now on: all that `main` does
/// with a command line, so that a test can give it a panic (E02-REQ-74).
pub fn reported(dir: &DataDir, work: impl FnOnce() -> u8) -> u8 {
    panic::install(dir.clone());
    guarded(dir, work)
}

/// Does what the command line asks for, in its language; the exit code.
fn answer(language: Option<&str>, command: Result<Command, Problem>, dir: &DataDir) -> u8 {
    install(airos_tui_catalog::ES);
    set_language(detect_language(language));
    let options = match command {
        Ok(Command::Run(options)) => options,
        Ok(Command::Version | Command::Help) => return printed(&cli::help(dir)),
        Err(problem) => {
            say(&problem.text());
            return 2;
        }
    };
    if let Some(language) = &options.language {
        set_language(language);
    }
    if !options.discover && !options.active_scan {
        say(&tr(
            concat!(
                "This version only searches: use --discover. For the screens, airos-tui 2.x ",
                "(the Python version, on PyPI)."
            ),
            &[],
        ));
        return 2;
    }
    search(&options, dir, discovery::discover)
}

/// The search with its debug log, if it was asked for, in `dir`, and where that is at its end, a
/// panic's too; the exit code. `ask` is `discover::run`'s.
pub fn search<A>(options: &Options, dir: &DataDir, ask: A) -> u8
where
    A: FnOnce(f64, &str, &Found, &Stop) -> Result<(), Error> + Send + 'static,
{
    if options.debug {
        match debug::start(dir) {
            Ok(path) => *log() = Some(path.display().to_string()),
            Err(error) => {
                let path = dir.path().join(debug::DEBUG_FILE).display().to_string();
                let error = strerror(&error);
                let values = [("path", Arg::Str(&path)), ("error", Arg::Str(&error))];
                say(&tr("Could not save {path}: {error}", &values));
                return 1;
            }
        }
    }
    let status = guarded(dir, || discover::run(options, ask));
    close_log();
    status
}

fn log() -> MutexGuard<'static, Option<String>> {
    LOG.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Closes the debug log, if there is one, and tells where it is: once, whether the search ends or a
/// second Ctrl+C ends the program before.
fn close_log() {
    let mut log = log();
    if let Some(path) = log.take() {
        debug::stop();
        say(&tr(
            "What was sent to the device and what it answered: {path}",
            &[("path", Arg::Str(&path))],
        ));
    }
}

/// What `work` gives or, if it panics, 1 and where the report is, which the hook of `panic::install`
/// has written (AD-18, AD-44).
fn guarded(dir: &DataDir, work: impl FnOnce() -> u8) -> u8 {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|_| {
        let path = dir.path().join(panic::ERROR_FILE).display().to_string();
        say(&tr(
            "Something went wrong in this program. The details are in {path}.",
            &[("path", Arg::Str(&path))],
        ));
        1
    })
}

/// Writes on standard output, where only a list, the help or the version goes.
fn write(text: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())?;
    out.flush()
}

/// The exit code of writing only that.
fn printed(text: &str) -> u8 {
    u8::from(write(text).is_err())
}

/// Writes a line on standard error, or nothing if it is closed: there is nowhere else to say it.
fn say(text: &str) {
    let _ = writeln!(io::stderr(), "{text}");
}
