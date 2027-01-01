//! "Graphs" (EXPERIENCE.md, Graphs; E03-REQ-124 to 125.5, 137.8, 137.12, 138.7): the capacity, the
//! throughput and the latency of this device and of the other end, live, each a sparkline of its last
//! points. It starts with none each time that it is entered, and with several stations it asks first which
//! one is the other end. Beside the panel it is its sentence.

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::{self, Command, End, Snapshot};
use airos_tui_flows::live::{Data, Ends};
use airos_tui_flows::look::{Charted, Charts, GRAPH_POINTS, Link, LinkGraphs, charts, link};
use airos_tui_io::clock::Clock;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::{Position, Rect};

use super::help;
use super::live::{Live, State};
use super::status::groups::{signal, titled};
use crate::app::section::{Act, Gives, Section};
use crate::ui::page::Page;
use crate::ui::sheet::{Group, Row, Sheet, Value};
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, ESC, Hint, up_down};

/// Its sentence.
fn sentence() -> String {
    tr("Graphs: capacity, throughput and latency, live", &[])
}

/// What its points and its scale are.
fn note() -> String {
    let seconds = GRAPH_POINTS.to_string();
    tr(
        concat!(
            "The last {seconds} s, as its web: a point per read, from the third one; capacity and ",
            "throughput share the scale of each direction."
        ),
        &[("seconds", Arg::Str(&seconds))],
    )
}

/// The groups of both ends, and the note under them.
fn groups(of: Charts) -> Vec<Group> {
    let group = |heading: &str, lines: Vec<Charted>| Group {
        title: titled(heading),
        rows: lines.into_iter().map(row).collect(),
    };
    let mut out = vec![group(&tr("── This device ──", &[]), of.local)];
    if let Some((name, lines)) = of.other {
        let name = [("name", Arg::Str(&name))];
        out.push(group(&tr("── The other end: {name} ──", &name), lines));
    }
    out.push(Group {
        title: String::new(),
        rows: vec![Row::alone(Value::Says(note()))],
    });
    out
}

fn row(line: Charted) -> Row {
    Row {
        label: line.label,
        value: Value::Spark(line.sparks, line.value),
    }
}

/// What it shows before its first status for the graphs: this device alone, with no points
/// (E03-REQ-124.12).
fn blank() -> Vec<Group> {
    let none = charts(&LinkGraphs::default(), &Ends::default());
    groups(none.unwrap_or_default())
}

pub struct Graphs {
    clock: Arc<dyn Clock>,
    /// Whether the focus is in it.
    open: bool,
    live: Live,
    state: State,
    sheet: Sheet,
    /// Its last status for the graphs: when it was asked, and its link, if it has one that can be read.
    last: Option<(f64, Option<Link>)>,
    of: Option<Snapshot>,
    /// Whether its command ended with nothing to show: the user did not say which station.
    over: bool,
    /// Whether its rows changed since the last turn.
    changed: bool,
}

impl Graphs {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            open: false,
            live: Live::default(),
            state: State::Old,
            sheet: Sheet::new(blank()),
            last: None,
            of: None,
            over: false,
            changed: true,
        }
    }

    /// A reading: with its graphs, but for the first one. (The session's thread drew them before it gave
    /// it.)
    fn shows(&mut self, data: &Data, when: f64) {
        let Data::Graphs { status, of, graphs } = data else {
            return;
        };
        self.live.answers(self.clock.monotonic());
        let Some(Ok(drawn)) = graphs.as_ref().map(|graphs| charts(graphs, of)) else {
            return;
        };
        self.sheet.set_groups(groups(drawn));
        // (Status' own rows are nothing to it: E03-REQ-137.12)
        let flavor = self.of.as_ref().map(|of| of.flavor);
        let link = flavor.and_then(|flavor| link(status, flavor).ok());
        self.last = Some((when, link));
        self.changed = true;
    }
}

impl Draw for Graphs {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if self.open {
            self.sheet.draw(area, buf, look)
        } else {
            Page::new(tr("Graphs", &[]), sentence()).draw(area, buf, look)
        }
    }
}

impl Section for Graphs {
    fn enter(&mut self) -> Option<Command> {
        self.live.enters(self.clock.monotonic());
        // (no points: E03-REQ-124.13)
        self.sheet = Sheet::new(blank());
        (self.open, self.last, self.over) = (true, None, false);
        Some(Command::Enter(channel::Section::Graphs))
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
        // (its readings end by themselves only so, but for an error, which is told, and for a refused
        // password, which ended them before: E03-REQ-125.4, 139)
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
        help(&[sentence(), note()], keys, true)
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
