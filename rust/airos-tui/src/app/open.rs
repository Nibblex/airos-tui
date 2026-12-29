//! The interface on this process' terminal, and how it ends (AD-53, AD-56, C14).

use std::io::{self, IsTerminal as _};
use std::thread;
use std::time::Duration;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::notices::panicked;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::settings::colors;
use ratatui::crossterm::event::{self, Event};

use super::run::Window;
use super::state::{App, Over};
use crate::ends;
use crate::log;
use crate::output::{failed, say};
use crate::ui::terminal::Screen;
use crate::ui::theme::Look;

/// How long an error of the terminal waits for what may end the program with a code of its own: its
/// SIGHUP, if it went away.
const LOST: Duration = Duration::from_secs(2);

struct Real(Screen);

impl Window for Real {
    fn wait(&mut self, longest: Duration) -> io::Result<Option<Event>> {
        if event::poll(longest)? {
            event::read().map(Some)
        } else {
            Ok(None)
        }
    }

    fn draw(&mut self, draws: &mut dyn FnMut(&mut ratatui::Frame<'_>)) -> io::Result<()> {
        self.0.draw(draws)
    }
}

/// Opens the interface that `app` gives for the look of this terminal, and runs it until it ends; the
/// exit code. With `debug`, the debug log is on meanwhile. A signal or a terminal that goes away ends the
/// program from here, with its code (`ends`).
pub fn open(dir: &DataDir, debug: bool, app: impl FnOnce(Look) -> App) -> u8 {
    let keys = ends::keys().ok().filter(|_| io::stdout().is_terminal());
    let Some(keys) = keys else {
        say(&tr("The screens need a terminal.", &[]));
        return 1;
    };
    if debug && !log::start(dir) {
        return 1;
    }
    let look = Look::detect(colors(dir));
    let over = ends::hear(keys)
        .and_then(|()| Screen::enter())
        .and_then(|screen| {
            // (only now: with `DEVICE`, it connects as it is made)
            let mut app = app(look);
            let over = app.run(&mut Real(screen));
            if over.is_err() {
                thread::sleep(LOST);
            }
            over
        });
    // (out of the screen, which went with its window)
    let status = match over {
        Ok(Over::Left) => 0,
        Ok(Over::Panicked) => {
            say(&panicked(dir).text);
            1
        }
        Err(error) => failed(&Error::from_io(&error)),
    };
    log::close();
    status
}
