//! airos-tui: configures Ubiquiti airMAX antennas from the terminal, as each device's own web does.
//! The Rust port is under way: this version finds them (`--discover`, `--active-scan`), and its
//! screens come with E03.
//!
//! This module is what is around them: the order in which the program starts, and what a panic
//! leaves. Each of these imports only from those after it, and none from this one
//! (`tests/modules.rs` checks that no crate of the workspace has a circle):
//!
//! - `app`, the interface (E03): what the main thread runs, which nothing opens yet.
//! - `discover` searches; `cli` reads the command line (C14).
//! - `ends`, what ends the interface from outside: a signal, a terminal that goes away (AD-56).
//! - `ui`, what the interface is drawn with.
//! - `interrupt`, what Ctrl+C does in a search; `log`, the debug log of a run; `output`, the two
//!   outputs; and `version`, what the program says that it is to a web.

#![forbid(unsafe_code)]
#![deny(clippy::too_many_lines)]

pub mod app;
pub mod cli;
pub mod discover;
mod ends;
pub mod interrupt;
mod log;
mod output;
pub mod ui;
mod version;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use airos_tui_core_i18n::port::catalog::{Arg, detect_language, install, set_language, tr};
use airos_tui_io::clock::{Stop, SystemClock};
use airos_tui_io::data::DataDir;
use airos_tui_io::discovery;
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use airos_tui_io::panic;

use cli::{Command, Options, Parsed, Problem};
use output::{say, write};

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
    let ask = |seconds: f64, target: &str, found: &Found, stop: &Stop| {
        discovery::discover(seconds, target, found, stop, &SystemClock)
    };
    search(&options, dir, ask)
}

/// The search with its debug log, if it was asked for, in `dir`, and where that is at its end, a
/// panic's too; the exit code. `ask` is `discover::run`'s.
pub fn search<A>(options: &Options, dir: &DataDir, ask: A) -> u8
where
    A: FnOnce(f64, &str, &Found, &Stop) -> Result<(), Error> + Send + 'static,
{
    if options.debug && !log::start(dir) {
        return 1;
    }
    let status = guarded(dir, || discover::run(options, ask));
    log::close();
    status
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

/// The exit code of writing only that on standard output.
fn printed(text: &str) -> u8 {
    u8::from(write(text).is_err())
}
