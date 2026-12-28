//! The program's own screen (AD-53): raw mode and the alternate screen, entered here by hand, and
//! left by a guard's `Drop` at a normal end or at a panic that unwinds (E03-REQ-69). A panic that is
//! caught while the guard lives leaves the screen as it is (E03-REQ-69.1). An end that drops nothing, as
//! that of a signal, leaves it with `leave_for_good` (E03-REQ-94.1): from any thread, and nothing is
//! drawn after it.
//!
//! The program never calls `ratatui::init`, `run` or `restore` (E03-REQ-68): `init` installs a panic
//! hook that leaves the screen at any panic, also one that is caught, and the only hook is
//! `airos-tui-io::panic`'s (E03-REQ-70). While the screen is on, nothing writes on standard output
//! but the terminal, nor on standard error (E03-REQ-71).

use std::io::{self, Stdout};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

/// Set as something ends the program from another thread: nothing is drawn from then on.
static ENDING: AtomicBool = AtomicBool::new(false);

/// Whether the screen is on. Who enters it, draws on it or leaves it holds this meanwhile.
static ON: Mutex<bool> = Mutex::new(false);

/// The screen's turn.
fn turn() -> MutexGuard<'static, bool> {
    ON.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Leaves the alternate screen and raw mode, if it is on.
fn leave(on: &mut bool) {
    if std::mem::take(on) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        let _ = disable_raw_mode();
    }
}

/// Leaves the screen, if it is on, for an end of the program that drops nothing. It keeps the screen's
/// turn for ever: nobody enters it again, and another end waits there for the end of this one.
pub fn leave_for_good() {
    // (first: a loop that draws with no pause would keep the turn)
    ENDING.store(true, Ordering::SeqCst);
    let mut on = turn();
    leave(&mut on);
    std::mem::forget(on);
}

/// What leaves raw mode and the alternate screen when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        leave(&mut turn());
    }
}

/// The screen, while it is on.
pub struct Screen {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    // (dropped after the terminal, which may still write)
    _guard: Guard,
}

impl Screen {
    /// Enters raw mode and the alternate screen; at an error, the terminal is left as it was.
    pub fn enter() -> io::Result<Self> {
        let mut on = turn();
        enable_raw_mode()?;
        *on = true;
        // (in this same turn: an end that came between would leave the screen before it is entered)
        let entered = execute!(io::stdout(), EnterAlternateScreen);
        drop(on); // (first: the guard takes it as it is dropped)
        let guard = Guard;
        entered?;
        let terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        Ok(Self {
            terminal,
            _guard: guard,
        })
    }

    /// Draws the window whole; nothing, and at once, when the program is ending.
    pub fn draw(&mut self, draws: impl FnOnce(&mut ratatui::Frame<'_>)) -> io::Result<()> {
        if ENDING.load(Ordering::SeqCst) {
            return Ok(());
        }
        let _on = turn(); // (it is on while this is there, or its turn never comes)
        self.terminal.draw(draws)?;
        Ok(())
    }
}
