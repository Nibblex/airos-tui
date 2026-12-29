//! "Program" (EXPERIENCE.md, Program; E03-REQ-119 to 119.4): the colors, the panel, the help and the
//! version, for who does not know `c`, Tab and `?`. Beside the panel it is its sentence; from the list
//! before connecting it has no row of the panel, as there is none.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::Command;
use airos_tui_io::settings::Colors;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::help;
use crate::app::section::{Act, Gives, Section, Sees};
use crate::ui::list::{List, Row};
use crate::ui::page::Page;
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, Hint};
use crate::version::VERSION;

/// What a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    Colors,
    Panel,
    Help,
    Version,
}

/// Its sentence.
pub fn sentence() -> String {
    tr("The colors, the panel, the help and the version.", &[])
}

pub struct Program {
    list: List,
    rows: Vec<Does>,
    sees: Sees,
    /// Whether the focus is in it.
    open: bool,
}

impl Program {
    /// In a session, beside the panel.
    pub fn new() -> Self {
        let rows = vec![Does::Colors, Does::Panel, Does::Help, Does::Version];
        Self::with(rows, false)
    }

    /// From the list before connecting, and open at once.
    pub fn alone() -> Self {
        Self::with(vec![Does::Colors, Does::Help, Does::Version], true)
    }

    fn with(rows: Vec<Does>, open: bool) -> Self {
        let mut new = Self {
            list: List::default(),
            rows,
            sees: Sees {
                colors: Colors::Dark,
                panel: true,
            },
            open,
        };
        new.says();
        new
    }

    /// Whether it has a row of the panel, so there is one.
    fn has_panel(&self) -> bool {
        self.rows.contains(&Does::Panel)
    }

    /// Its rows, with the values that are in use, the focus where it was (E03-REQ-119.2).
    fn says(&mut self) {
        // (in lower case, as the keys row writes each key)
        let changes = |row: String| Row::new([row]).enter(tr("Change it", &[]).to_lowercase());
        let row = |does: &Does| match does {
            Does::Colors if self.sees.colors == Colors::Light => changes(tr("Colors: light", &[])),
            Does::Colors => changes(tr("Colors: dark", &[])),
            Does::Panel if self.sees.panel => changes(tr("Panel: shown", &[])),
            Does::Panel => changes(tr("Panel: hidden", &[])),
            Does::Help => Row::new([tr("Help", &[])]),
            Does::Version => {
                let version = [("version", Arg::Str(VERSION))];
                Row::new([tr("Version: airos-tui {version}", &version)]).enter("")
            }
        };
        let rows = self.rows.iter().map(row).collect();
        let focus = self.list.focus();
        self.list = List::grouped([(tr("Program", &[]), rows)]);
        self.list.set_focus(focus);
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}

impl Draw for Program {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if self.open {
            self.list.draw(area, buf, look)
        } else {
            Page::new(tr("Program", &[]), sentence()).draw(area, buf, look)
        }
    }
}

impl Section for Program {
    fn enter(&mut self) -> Option<Command> {
        self.open = true;
        None
    }

    fn leaves(&mut self) {
        self.open = false;
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        let row = match self.list.key(event) {
            Answer::Ignored => return Act::Ignored,
            Answer::Going => return Act::Going,
            Answer::Cancelled => return Act::Back,
            Answer::Given(row) => row,
        };
        match self.rows.get(row) {
            Some(Does::Colors) => Act::Presses(KeyCode::Char('c')),
            Some(Does::Panel) => Act::Presses(KeyCode::Tab),
            Some(Does::Help) => Act::Presses(KeyCode::Char('?')),
            // (nothing: E03-REQ-119.3)
            Some(Does::Version) | None => Act::Ignored,
        }
    }

    fn takes(&mut self, _gives: Gives) {}

    fn hints(&self) -> Vec<Hint> {
        self.list.hints()
    }

    fn help(&self) -> String {
        help(
            &[sentence()],
            List::new(vec![Row::default(); 2]).hints(),
            self.has_panel(),
        )
    }

    fn sees(&mut self, sees: Sees) -> bool {
        let changed = std::mem::replace(&mut self.sees, sees) != sees;
        if changed {
            self.says();
        }
        changed
    }
}
