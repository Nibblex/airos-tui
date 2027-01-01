//! airos-tui: configures Ubiquiti airMAX antennas from the terminal, as each device's own web does.
//! The Rust port is under way: this version finds them (`--discover`, `--active-scan`), and its screens
//! connect to them, show their status, their stations, the graphs of their link, its alignment and their
//! airView, and change nothing in them.
//!
//! This module is what is around them: the order in which the program starts, and what a panic
//! leaves. Each of these imports only from those after it, and none from this one
//! (`tests/modules.rs` checks that no crate of the workspace has a circle):
//!
//! - `sections`, what stands in the interface: the list before connecting; Status, the stations, Graphs,
//!   Alignment and airView, all of them live but the stations; and Program.
//! - `app`, the interface (E03): what the main thread runs.
//! - `discover` searches with no screen; `cli` reads the command line (C14).
//! - `searches`, what those searches and the ones of the list say and ask in the same way.
//! - `ends`, what ends the interface from outside: a signal, a terminal that goes away (AD-56).
//! - `ui`, what the interface is drawn with.
//! - `interrupt`, what Ctrl+C does in a search with no screen; `log`, the debug log of a run; `output`,
//!   the two outputs; and `version`, what the program says that it is to a web.

#![forbid(unsafe_code)]
#![deny(clippy::too_many_lines)]

pub mod app;
pub mod cli;
pub mod discover;
mod ends;
pub mod interrupt;
mod log;
mod output;
mod searches;
pub mod sections;
pub mod ui;
mod version;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, detect_language, install, set_language, tr};
use airos_tui_flows::runner;
use airos_tui_io::clock::{Clock, Stop, SystemClock};
use airos_tui_io::data::DataDir;
use airos_tui_io::discovery;
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use airos_tui_io::panic;
use airos_tui_io::resolver::resolve;

use app::state::App;
use cli::{Command, Options, Parsed, Problem};
use output::{say, write};
use sections::antennas::Antennas;
use sections::found::Searches;
use sections::known::Known;
use sections::searching::Computer;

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
        return screens(options, dir);
    }
    let ask = |seconds: f64, target: &str, found: &Found, stop: &Stop| {
        discovery::discover(seconds, target, found, stop, &SystemClock, resolve)
    };
    search(&options, dir, ask)
}

/// The interface (E03-REQ-96, 97), with `AIROS_PASSWORD`: an empty one is a password too, and one that is
/// not UTF-8 is none, which the form asks for; the exit code.
fn screens(options: Options, dir: &DataDir) -> u8 {
    let password = std::env::var("AIROS_PASSWORD").ok();
    let agent = version::USER_AGENT;
    let known = Known::new(options.user, options.scheme, password, agent, dir.clone());
    let target = options.target.as_deref();
    let searches = Searches::new(target, options.ports, Arc::new(Computer));
    app::open::open(dir, options.debug, |look| {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let owner = Antennas::new(known, searches, options.device, Arc::clone(&clock));
        let (data, clocked) = (dir.clone(), Arc::clone(&clock));
        let starts = move || runner::start(data.clone(), Arc::clone(&clocked));
        App::new(Box::new(owner), Box::new(starts), clock, look, dir.clone())
    })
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
