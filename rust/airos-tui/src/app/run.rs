//! The interface's loop (AD-50, E03-REQ-84 to 84.6): in each turn it waits for a key, 50 ms at most,
//! takes every event that came from the session's thread, and draws if something changed. Nothing here
//! waits for the antenna.
//!
//! A panic of a key, of an event or of a drawing leaves the interface with what it held, under the
//! notice that says it; a second one, with no drawing between both, ends the program (AD-53,
//! E03-REQ-91.4 to 92.1).

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use ratatui::crossterm::event::Event;

use super::state::{App, Over, is_ctrl_c};

/// The most that a turn waits for a key.
pub const WAIT: Duration = Duration::from_millis(50);

/// Where the interface is drawn and its keys come from.
pub trait Window {
    /// The next key, or another size, within `longest`.
    fn wait(&mut self, longest: Duration) -> io::Result<Option<Event>>;

    /// Draws the window whole.
    fn draw(&mut self, draws: &mut dyn FnMut(&mut ratatui::Frame<'_>)) -> io::Result<()>;
}

impl App {
    /// Its turns, until it ends.
    pub fn run(&mut self, window: &mut dyn Window) -> io::Result<Over> {
        loop {
            if let Some(over) = self.turn(window)? {
                return Ok(over);
            }
        }
    }

    /// A key, then every event, then a drawing. A key pressed in the same wait as a question goes to
    /// what was in sight.
    pub fn turn(&mut self, window: &mut dyn Window) -> io::Result<Option<Over>> {
        self.draws(window)?; // (the first time, or what changed between two turns)
        if self.over.is_some() {
            return Ok(self.over);
        }
        if let Some(event) = window.wait(WAIT)? {
            self.guards(|app| app.hears(&event));
        }
        while self.over.is_none()
            && let Some(got) = self.link.came()
        {
            self.guards(|app| app.takes(got));
        }
        self.guards(Self::settles);
        self.draws(window)?;
        Ok(self.over)
    }

    fn hears(&mut self, event: &Event) {
        match event {
            Event::Key(key) => self.key(key),
            Event::Resize(..) => self.changed = true,
            _ => {}
        }
    }

    /// Does `work`, or says that it panicked.
    fn guards(&mut self, work: impl FnOnce(&mut Self)) {
        if catch_unwind(AssertUnwindSafe(|| work(self))).is_err() {
            self.slipped();
        }
    }

    /// Draws while something changed.
    fn draws(&mut self, window: &mut dyn Window) -> io::Result<()> {
        while self.changed && self.over.is_none() {
            self.changed = false;
            let drawn = catch_unwind(AssertUnwindSafe(|| {
                window.draw(&mut |screen| self.draw(screen))
            }));
            let Ok(drawn) = drawn else {
                self.slipped(); // (it draws again at once, with no key between)
                continue;
            };
            drawn?;
            self.panicked = false;
            if self.has_opened() {
                self.drops(window)?;
            }
        }
        Ok(())
    }

    /// The keys pressed before a box that opened by itself was in sight are not for it: they go, but
    /// for Ctrl+C and another size (E03-REQ-84.4, 84.6).
    fn drops(&mut self, window: &mut dyn Window) -> io::Result<()> {
        let kept = |event: &Event| match event {
            Event::Key(key) => is_ctrl_c(key),
            _ => true,
        };
        while self.over.is_none()
            && let Some(event) = window.wait(Duration::ZERO)?
        {
            if kept(&event) {
                self.guards(|app| app.hears(&event));
            }
        }
        Ok(())
    }
}
