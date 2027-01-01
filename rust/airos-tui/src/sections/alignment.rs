//! "Alignment" (EXPERIENCE.md, Alignment; E03-REQ-126 to 127.3, 137.13): the signal of each side of the
//! link, live, with its meter and how far it is below the best one since the section was entered. With
//! several stations it asks first which one to align with. Beside the panel it is its sentence.

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::{self, Command, End, Snapshot};
use airos_tui_flows::live::Data;
use airos_tui_flows::look::{Aimed, Alignment as Aims, Link, alignment, link};
use airos_tui_io::clock::Clock;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::{Position, Rect};

use super::help;
use super::live::{Live, State};
use super::status::groups::{UNKNOWN, signal};
use crate::app::section::{Act, Gives, Section};
use crate::ui::figure::Figure;
use crate::ui::glyphs;
use crate::ui::page::Page;
use crate::ui::sheet::{Group, Row, Sheet, Value};
use crate::ui::theme::{Look, Token};
use crate::ui::widget::{Answer, Draw, ESC, Hint, up_down};

/// The dB below its best from which a side is no longer good (the maintainer, 2026-12-20).
const FAR: i64 = 3;

pub fn name() -> String {
    tr("Alignment", &[])
}

/// Its sentence.
fn sentence() -> String {
    tr("Align the antenna: the signal of the link, live", &[])
}

/// What its colors say.
fn colors() -> String {
    tr(
        concat!(
            "Green: 2 dB or less below the best signal since this section opened. Yellow: 3 dB ",
            "or more below it."
        ),
        &[],
    )
}

/// The groups of an alignment: its sides, the warnings of both, and the noise with the CINR.
fn groups(of: Aims) -> Vec<Group> {
    let (title, sides, warnings, last) = match of {
        Aims::NoLink(text) => return vec![group(link_of(""), vec![Value::Says(text)])],
        Aims::Link {
            title,
            sides,
            warnings,
            last,
        } => (title, sides, warnings, last),
    };
    let figures = sides.into_iter().map(figure).collect();
    let warns = |text| Value::Warns(format!("{} {text}", glyphs::WRONG));
    let rest = [
        warnings.into_iter().map(warns).collect(),
        Some(last)
            .filter(|last| !last.is_empty())
            .map(Value::Says)
            .into_iter()
            .collect(),
    ];
    let mut out = vec![group(link_of(&title), vec![Value::Figures(figures)])];
    let rest = rest
        .into_iter()
        .filter(|rows: &Vec<Value>| !rows.is_empty());
    out.extend(rest.map(|rows| group(String::new(), rows)));
    out
}

fn group(title: String, rows: Vec<Value>) -> Group {
    Group {
        title,
        rows: rows.into_iter().map(Row::alone).collect(),
    }
}

/// The heading: the link's, or "Link" for one with no name.
fn link_of(title: &str) -> String {
    if title.is_empty() {
        tr("Link", &[])
    } else {
        title.to_owned()
    }
}

fn figure(side: Aimed) -> Figure {
    let color = match side.below {
        None => Token::Ink,
        Some(below) if below < FAR => Token::Ok,
        Some(_) => Token::Warn,
    };
    let below = side.below.map(|below| {
        let below = Arg::Num(below.to_string());
        tr("{n} dB below the best", &[("n", below)])
    });
    let parts: Vec<String> = [Some(side.best), below].into_iter().flatten().collect();
    Figure {
        name: side.name,
        value: side.figure,
        full: Some(side.side.percent),
        color,
        first: Some(parts.join(&format!(" {} ", glyphs::DOT))),
        then: side.chains,
    }
}

/// What it shows before its first reading: `…` for each side, of which airOS 6 has one (E03-REQ-137.13).
fn blank(both: bool) -> Vec<Group> {
    let mut names = vec![tr("Local signal", &[])];
    names.extend(both.then(|| tr("Remote signal", &[])));
    let unknown = |name| Figure {
        name,
        value: UNKNOWN.to_owned(),
        full: None,
        color: Token::Ink,
        first: None,
        then: None,
    };
    let figures = names.into_iter().map(unknown).collect();
    vec![group(link_of(""), vec![Value::Figures(figures)])]
}

pub struct Alignment {
    /// Whether its antenna gives the signal of the other end.
    both: bool,
    clock: Arc<dyn Clock>,
    /// Whether the focus is in it.
    open: bool,
    live: Live,
    state: State,
    sheet: Sheet,
    /// Its last reading: when it was asked, and the link of its status, if it has one that can be read.
    last: Option<(f64, Option<Link>)>,
    of: Option<Snapshot>,
    /// Whether its command ended with nothing to show: the user did not say which station.
    over: bool,
    /// Whether its rows changed since the last turn.
    changed: bool,
}

impl Alignment {
    pub fn new(both: bool, clock: Arc<dyn Clock>) -> Self {
        Self {
            both,
            clock,
            open: false,
            live: Live::default(),
            state: State::Old,
            sheet: Sheet::new(blank(both)),
            last: None,
            of: None,
            over: false,
            changed: true,
        }
    }

    /// A status: with its signals, but for the first one of airOS 8. (The session's thread took them
    /// apart before it gave them.)
    fn shows(&mut self, data: &Data, when: f64) {
        let Data::Alignment { status, aligned } = data else {
            return;
        };
        self.live.answers(self.clock.monotonic());
        let Some(Ok(aims)) = aligned.as_ref().map(alignment) else {
            return;
        };
        self.sheet.set_groups(groups(aims));
        // (Status' own rows are nothing to it: E03-REQ-137.18)
        let flavor = self.of.as_ref().map(|of| of.flavor);
        let link = flavor.and_then(|flavor| link(status, flavor).ok());
        self.last = Some((when, link));
        self.changed = true;
    }
}

impl Draw for Alignment {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if self.open {
            self.sheet.draw(area, buf, look)
        } else {
            Page::new(name(), sentence()).draw(area, buf, look)
        }
    }
}

impl Section for Alignment {
    fn enter(&mut self) -> Option<Command> {
        self.live.enters(self.clock.monotonic());
        // (no signals nor bests of before: E03-REQ-126.14)
        self.sheet = Sheet::new(blank(self.both));
        (self.open, self.last, self.over) = (true, None, false);
        Some(Command::Enter(channel::Section::Alignment))
    }

    fn hides_panel(&self) -> bool {
        true
    }

    fn is_over(&self) -> bool {
        self.over
    }

    fn leaves(&mut self) {
        self.live.leaves();
        self.open = false;
        self.changed = true;
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        match self.sheet.key(event) {
            Answer::Ignored => Act::Ignored,
            Answer::Going | Answer::Given(()) => Act::Going,
            Answer::Cancelled => Act::Back,
        }
    }

    fn takes(&mut self, gives: Gives) {
        // (as Graphs' readings, they end by themselves only so)
        self.over = matches!(gives, Gives::Ended(End::Stay)) && !self.live.is_over();
        self.live.takes(&gives, self.clock.monotonic());
        match gives {
            Gives::Snapshot(of) => self.of = Some(of),
            Gives::Reading(reading) => self.shows(&reading.data, reading.when),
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
        help(&[sentence(), colors()], keys, true)
    }

    fn tick(&mut self, now: f64) -> bool {
        let asked = self.last.as_ref().map(|(when, _)| *when);
        let (state, changed) = self.live.says(&mut self.sheet.said, now, asked);
        let another = std::mem::replace(&mut self.state, state.clone()) != state;
        std::mem::take(&mut self.changed) | changed | another
    }

    fn signal(&self) -> Option<String> {
        let (_, link) = (self.last.as_ref()).filter(|_| self.state == State::Fresh)?;
        signal(link.as_ref()?)
    }
}
