//! The program's own screen (AD-53): raw mode and the alternate screen, entered here by hand, and
//! left by a guard's `Drop` at a normal end or at a panic that unwinds (E03-REQ-69); an end that
//! drops nothing, as `std::process::exit` or a signal, does not leave them. A panic that is caught
//! while the guard lives leaves the screen as it is (E03-REQ-69.1).
//!
//! The program never calls `ratatui::init`, `run` or `restore` (E03-REQ-68): `init` installs a panic
//! hook that leaves the screen at any panic, also one that is caught, and the only hook is
//! `airos-tui-io::panic`'s (E03-REQ-70). While the screen is on, nothing writes on standard output
//! but the terminal, nor on standard error (E03-REQ-71).

use std::io::{self, Stdout};

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

/// The terminal that the screen is drawn on.
pub type Backend = CrosstermBackend<Stdout>;

/// What leaves raw mode and the alternate screen when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        let _ = disable_raw_mode();
    }
}

/// The screen, while it is on.
pub struct Screen {
    terminal: Terminal<Backend>,
    // (dropped after the terminal, which may still write)
    _guard: Guard,
}

impl Screen {
    /// Enters raw mode and the alternate screen; at an error, the terminal is left as it was.
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let guard = Guard;
        execute!(io::stdout(), EnterAlternateScreen)?;
        let terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        Ok(Self {
            terminal,
            _guard: guard,
        })
    }

    pub fn terminal(&mut self) -> &mut Terminal<Backend> {
        &mut self.terminal
    }
}
