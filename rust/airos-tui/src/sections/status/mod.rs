//! Status (EXPERIENCE.md, Status; E03-REQ-58.3, 116.2, 120.2, 120.3, 122 to 122.19, 137 to 139.4): the
//! link, the device and its other end, read each second while it is open. Beside the panel it shows the
//! last ones, muted, with their age. The rows are `groups`'.

pub mod groups;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::value::Fields;
use airos_tui_flows::channel::{self, Command, Snapshot};
use airos_tui_flows::live::Data;
use airos_tui_flows::look::{Sight, look};
use airos_tui_io::clock::Clock;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::{Position, Rect};

use super::help;
use super::live::{Live, State};
use crate::app::section::{Act, Gives, Section};
use crate::ui::sheet::Sheet;
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, ESC, Hint, up_down};

/// The last status that could be shown.
pub struct Seen {
    sight: Sight,
    /// When it was asked.
    when: f64,
}

/// That of a session, for each Status that is made in it.
pub type Last = Rc<RefCell<Option<Seen>>>;

pub struct Status {
    last: Last,
    /// The airOS of the antenna, if it is known.
    flavor: Option<Flavor>,
    /// What the units take of the session, once it is there.
    of: Option<Snapshot>,
    clock: Arc<dyn Clock>,
    live: Live,
    state: State,
    sheet: Sheet,
    /// Whether its rows changed since the last turn.
    changed: bool,
}

impl Status {
    pub fn new(last: Last, flavor: Option<Flavor>, clock: Arc<dyn Clock>) -> Self {
        let mut new = Self {
            last,
            flavor,
            of: None,
            clock,
            live: Live::default(),
            state: State::Old,
            sheet: Sheet::default(),
            changed: true,
        };
        new.shows();
        new
    }

    /// A status, if it can be shown and it is no older than the last one: whether it is newer. (The
    /// session's thread looks at each reading before it gives it. That of the `Snapshot` may be one that
    /// nobody could show.)
    fn sees_status(&mut self, status: &Fields, when: f64) -> bool {
        let before = self.last.borrow().as_ref().map(|seen| seen.when);
        if before.is_some_and(|before| when < before) {
            return false;
        }
        let Some(Ok(sight)) = self.of.as_ref().map(|of| look(status, of)) else {
            return false;
        };
        *self.last.borrow_mut() = Some(Seen { sight, when });
        self.shows();
        before.is_none_or(|before| when > before)
    }

    /// The rows of the last status, or `…` with none.
    fn shows(&mut self) {
        let last = self.last.borrow();
        let groups = last
            .as_ref()
            .map_or_else(groups::unknown, |seen| groups::groups(&seen.sight));
        self.sheet.set_groups(groups);
        self.changed = true;
    }

    /// What is said of its data at `now`: whether it changed.
    fn says(&mut self, now: f64) -> bool {
        let asked = self.last.borrow().as_ref().map(|seen| seen.when);
        let (state, changed) = self.live.says(&mut self.sheet.said, now, asked);
        changed | (std::mem::replace(&mut self.state, state.clone()) != state)
    }
}

impl Draw for Status {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        self.sheet.draw(area, buf, look)
    }
}

impl Section for Status {
    fn enter(&mut self) -> Option<Command> {
        self.live.enters(self.clock.monotonic());
        Some(Command::Enter(channel::Section::Status))
    }

    fn leaves(&mut self) {
        self.live.leaves();
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        match self.sheet.key(event) {
            Answer::Ignored => Act::Ignored,
            Answer::Going | Answer::Given(()) => Act::Going,
            Answer::Cancelled => Act::Back,
        }
    }

    fn takes(&mut self, gives: Gives) {
        let now = self.clock.monotonic();
        self.live.takes(&gives, now);
        match gives {
            Gives::Snapshot(of) => {
                let (status, when) = (Arc::clone(&of.status), of.when);
                self.of = Some(of);
                self.sees_status(&status, when);
            }
            Gives::Reading(reading) => {
                // (the first one is the session's, which nobody asked for now)
                if let Data::Status(status) = &reading.data
                    && self.sees_status(status, reading.when)
                {
                    self.live.answers(now);
                }
            }
            _ => {}
        }
    }

    fn hints(&self) -> Vec<Hint> {
        self.sheet.hints()
    }

    fn help(&self) -> String {
        let keys = vec![
            Hint::new(up_down(), tr("scroll", &[])),
            Hint::new(ESC, tr("back", &[])),
        ];
        let mut texts = vec![tr("Device and link status", &[])];
        if self.flavor == Some(Flavor::V6) {
            // (where its web has what the panel does not: E03-REQ-121.3, 121.7)
            texts.push(tr(
                "On airOS 6 the stations are in the device's web (its main page).",
                &[],
            ));
            texts.push(tr(
                concat!(
                    "The graphs are those of the airOS 8 web's main page; airOS 6 shows others, ",
                    "in its web."
                ),
                &[],
            ));
            texts.push(tr(
                concat!(
                    "On airOS 6, airView is a Java application of its web (Tools menu); this ",
                    "program does not show it."
                ),
                &[],
            ));
        }
        help(&texts, keys, true)
    }

    fn tick(&mut self, now: f64) -> bool {
        let changed = std::mem::take(&mut self.changed);
        self.says(now) || changed
    }

    fn signal(&self) -> Option<String> {
        let last = self.last.borrow();
        let seen = last.as_ref().filter(|_| self.state == State::Fresh)?;
        groups::signal(&seen.sight.link)
    }
}
