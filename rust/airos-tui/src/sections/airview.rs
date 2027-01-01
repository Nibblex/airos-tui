//! airView (EXPERIENCE.md, airView; E03-REQ-128 to 129.6, 137.14, 138.9): the spectrum that the antenna
//! hears, live, in the four views of its web, which are tabs over one reading: changing the view asks for
//! nothing. If airView does not run as it is entered, it says why. Beside the panel it is its sentence.

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::value::Fields;
use airos_tui_flows::channel::{self, Command, Snapshot};
use airos_tui_flows::live::{self, Data};
use airos_tui_flows::look::{AIRVIEW_VIEWS, AirviewSession, Link, link, view};
use airos_tui_io::clock::Clock;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::{Position, Rect};

use super::help;
use super::live::{Live, State};
use super::status::groups::signal;
use crate::app::section::{Act, Gives, Section};
use crate::ui::glyphs;
use crate::ui::page::Page;
use crate::ui::said::Said;
use crate::ui::tabs::Tabs;
use crate::ui::text::{paint, put, wrap};
use crate::ui::theme::{Look, Part};
use crate::ui::widget::{Answer, Draw, ESC, Hint};

/// What it is on every web, in every language.
pub const NAME: &str = "airView";

/// Before a message, and after it.
const LEAD: u16 = 1;

/// Its sentence.
fn sentence() -> String {
    tr("airView: the spectrum the device hears, live", &[])
}

/// The names of `AIRVIEW_VIEWS`, in their order.
fn names() -> Vec<String> {
    vec![
        tr("Waveform View", &[]),
        tr("Waterfall View", &[]),
        tr("Minute Peak", &[]),
        tr("Hour Average", &[]),
    ]
}

/// What each one is, as the Python's menu says it.
fn views() -> Vec<String> {
    let noise = |name: &str| format!("{}: {}", tr("Ambient Noise Level", &[]), tr(name, &[]));
    vec![
        tr(
            "Waveform View: how often each power is heard, per frequency",
            &[],
        ),
        tr(
            "Waterfall View: its last 24 reads, the newest at the bottom",
            &[],
        ),
        noise("Minute Peak"),
        noise("Hour Average"),
    ]
}

/// The last spectrum, for its views.
struct Seen {
    session: Box<AirviewSession>,
    /// When it was asked.
    when: f64,
    /// The computer's time as it came, from which the noise counts its minutes and its hours.
    at: f64,
}

pub struct AirView {
    clock: Arc<dyn Clock>,
    /// Whether the focus is in it.
    open: bool,
    live: Live,
    state: State,
    said: Said,
    tabs: Tabs,
    /// Why it does not run, as it was entered. It is no old data (E03-REQ-129.2).
    off: Option<String>,
    seen: Option<Seen>,
    /// The link of its last status, if that came and has one that can be read.
    link: Option<Link>,
    of: Option<Snapshot>,
    /// Whether what it shows changed since the last turn.
    changed: bool,
}

impl AirView {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            open: false,
            live: Live::default(),
            state: State::Old,
            said: Said::default(),
            tabs: Tabs::new(names()),
            off: None,
            seen: None,
            link: None,
            of: None,
            changed: true,
        }
    }

    /// The answer to one of its requests.
    fn shows(&mut self, data: Data, when: f64) {
        let Data::AirView(answer) = data else {
            return;
        };
        let now = self.clock.monotonic();
        match answer {
            live::AirView::Runs(_) => self.live.answers(now),
            live::AirView::Off(why) => {
                self.live.answers(now);
                self.off = Some(why);
            }
            live::AirView::Status(Ok(status)) => {
                self.live.hears(None, now);
                self.link = self.link(&status);
            }
            live::AirView::Status(Err(error)) => {
                self.live.hears(Some(&error), now);
                self.link = None; // (E03-REQ-137.16)
            }
            live::AirView::Views(session) => {
                self.live.answers(now);
                let at = self.clock.now();
                self.seen = Some(Seen { session, when, at });
            }
        }
        self.changed = true;
    }

    /// (Status' own rows are nothing to it, and nor is a link that cannot be read: E03-REQ-137.18)
    fn link(&self, status: &Fields) -> Option<Link> {
        let flavor = self.of.as_ref()?.flavor;
        link(status, flavor).ok()
    }

    /// The message that takes the place of the view, if there is one.
    fn message(&self) -> Option<String> {
        if let Some(why) = &self.off {
            return Some(why.clone());
        }
        match &self.seen {
            Some(seen) => (seen.session.blocked.as_ref()).map(|text| self.aged(text)),
            None => Some(tr("Waiting for its first data…", &[])),
        }
    }

    /// The first line of what is old, with its age (E03-REQ-138.9).
    fn aged(&self, text: &str) -> String {
        match &self.said.age {
            Some(age) => format!("{text} {} {age}", glyphs::DOT),
            None => text.to_owned(),
        }
    }

    /// The lines of the view in sight, for that place. What its title and its legend take of more on
    /// other lines, its chart gives up (E03-REQ-128.6).
    fn lines(&self, seen: &Seen, columns: usize, rows: usize) -> Vec<String> {
        let name = AIRVIEW_VIEWS[self.tabs.selected()];
        let made = |rows| view(&seen.session, name, columns, rows, seen.at);
        // (the session's thread drew them before it gave them)
        let Ok(mut of) = made(rows) else {
            return Vec::new();
        };
        if let Some(title) = of.head.first_mut() {
            *title = self.aged(title);
        }
        let head: Vec<String> = (of.head.iter())
            .flat_map(|line| wrap(line, columns))
            .collect();
        let more = head.len() - of.head.len();
        if more > 0
            && let Ok(shorter) = made(rows.saturating_sub(more))
        {
            of.chart = shorter.chart;
        }
        let chart = of.chart.iter().flat_map(|line| wrap(line, columns));
        head.iter().cloned().chain(chart).collect()
    }
}

impl Draw for AirView {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if !self.open {
            return Page::new(NAME, sentence()).draw(area, buf, look);
        }
        paint(buf, area, look.style(Part::Plain));
        let cursor = self.tabs.draw(area, buf, look);
        let tabs = area.height.min(1);
        let under = Rect {
            y: area.y + tabs,
            height: area.height - tabs,
            ..area
        };
        let place = self.said.draw(under, buf, look);
        let (x, lines) = match (self.message(), &self.seen) {
            (None, Some(seen)) => {
                let (columns, rows) = (usize::from(place.width), usize::from(place.height));
                (0, self.lines(seen, columns, rows))
            }
            (message, _) => {
                let room = place.width.saturating_sub(2 * LEAD);
                let message = message.unwrap_or_default();
                (LEAD, wrap(&message, usize::from(room)))
            }
        };
        let style = look.style(if self.said.muted {
            Part::Muted
        } else {
            Part::Plain
        });
        for (line, y) in lines.iter().zip(place.y..place.bottom()) {
            let room = place.width.saturating_sub(x);
            put(buf, (place.x + x, y), line, room, style, look);
        }
        cursor
    }
}

impl Section for AirView {
    /// In its first view, with nothing that was read before (E03-REQ-128.2, 128.3).
    fn enter(&mut self) -> Option<Command> {
        self.live.enters(self.clock.monotonic());
        self.tabs = Tabs::new(names());
        (self.off, self.seen, self.link) = (None, None, None);
        self.open = true;
        Some(Command::Enter(channel::Section::AirView))
    }

    fn hides_panel(&self) -> bool {
        true
    }

    fn leaves(&mut self) {
        self.live.leaves();
        self.open = false;
        self.changed = true;
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        match self.tabs.key(event) {
            Answer::Ignored => Act::Ignored,
            Answer::Going | Answer::Given(_) => Act::Going,
            Answer::Cancelled => Act::Back,
        }
    }

    fn takes(&mut self, gives: Gives) {
        self.live.takes(&gives, self.clock.monotonic());
        match gives {
            Gives::Snapshot(of) => self.of = Some(of),
            Gives::Reading(reading) => self.shows(reading.data, reading.when),
            _ => {}
        }
    }

    fn hints(&self) -> Vec<Hint> {
        self.tabs.hints()
    }

    fn help(&self) -> String {
        let keys = vec![
            Hint::new(glyphs::LEFT_RIGHT, tr("view", &[])),
            Hint::new(ESC, tr("back", &[])),
        ];
        help(&[sentence(), views().join("\n")], keys, true)
    }

    fn tick(&mut self, now: f64) -> bool {
        let asked = self.seen.as_ref().map(|seen| seen.when);
        let (state, changed) = self.live.says(&mut self.said, now, asked);
        let another = std::mem::replace(&mut self.state, state.clone()) != state;
        std::mem::take(&mut self.changed) | changed | another
    }

    fn signal(&self) -> Option<String> {
        self.seen.as_ref()?;
        let link = self.link.as_ref().filter(|_| self.state == State::Fresh)?;
        signal(link)
    }
}
