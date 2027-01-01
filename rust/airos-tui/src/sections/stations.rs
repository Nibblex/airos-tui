//! "Stations", or "Access point" on a station (EXPERIENCE.md, Stations; E03-REQ-123 to 123.21, 137.9 to
//! 137.11): the stations of the antenna, read as it is entered and again when the user asks, and the
//! data of each one. It is not live: its list says how old it is, and stays until another reading gives
//! one, also beside the panel. With none yet, its place has the sentence that goes over the list.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::{self, Command};
use airos_tui_flows::live::{Data, Listed};
use airos_tui_flows::look::{count, is_ap};
use airos_tui_io::clock::Clock;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::help;
use super::live::age;
use super::status::groups::shown;
use crate::app::section::{Act, Gives, Section};
use crate::ui::glyphs;
use crate::ui::list::columns::Column;
use crate::ui::list::{List, Row};
use crate::ui::page::Page;
use crate::ui::sheet::Sheet;
use crate::ui::text::{Narrow, Parts};
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, ESC, Hint, enter, plain, up_down};

/// The columns that a name keeps while its row has its IP (E03-REQ-140.3).
const NAME: usize = 16;

/// The row with the focus, by what it is: another reading may have it in another place.
#[derive(Clone, Debug, PartialEq, Eq)]
enum On {
    /// A station, by its MAC.
    Station(String),
    /// "Read them again".
    Again,
}

/// What the last reading gave.
pub struct Read {
    stations: Vec<Listed>,
    is_ap: bool,
    /// When its second status was asked.
    when: f64,
    on: On,
}

/// That of a session, for each section that is made in it.
pub type Last = Rc<RefCell<Option<Read>>>;

/// Its name in the panel and in its headings, as the status read on connecting said (E03-REQ-121.2).
pub fn name(is_ap: bool) -> String {
    if is_ap {
        tr("Stations", &[])
    } else {
        tr("Access point", &[])
    }
}

/// What is said of that many stations: `stations_menu`'s text.
fn sentence(count: usize, is_ap: bool) -> String {
    let number = count.to_string();
    match (count, is_ap) {
        (0, true) => tr("No station is connected.", &[]),
        (0, false) => tr("Not connected to an access point.", &[]),
        (_, true) => tr(
            "{count} station(s) connected. Choose one to see its data.",
            &[("count", Arg::Str(&number))],
        ),
        (_, false) => tr("The access point this station is connected to.", &[]),
    }
}

pub struct Stations {
    last: Last,
    /// Whether its name is that of an access point's.
    is_ap: bool,
    clock: Arc<dyn Clock>,
    /// Whether the focus is in it.
    open: bool,
    /// What the last status of the session says, while there is no list: how many stations, and whether
    /// it is an access point.
    before: (usize, bool),
    list: List,
    /// The station whose data are in the list's place.
    station: Option<Sheet>,
    /// Whether what it shows changed since the last turn.
    changed: bool,
}

impl Stations {
    pub fn new(last: Last, is_ap: bool, clock: Arc<dyn Clock>) -> Self {
        let mut new = Self {
            last,
            is_ap,
            clock,
            open: false,
            before: (0, is_ap),
            list: List::default(),
            station: None,
            changed: true,
        };
        new.lists();
        new.ages(new.clock.monotonic());
        new
    }

    /// The list of the last reading, if there is one, with the focus where that says.
    fn lists(&mut self) {
        let last = self.last.borrow();
        let Some(read) = last.as_ref() else {
            return;
        };
        let again = Row::new([tr("Read them again", &[])]);
        let mut rows: Vec<Row> = read.stations.iter().map(row).collect();
        rows.push(again.enter(tr("read", &[])).apart());
        let over = sentence(read.stations.len(), read.is_ap);
        self.list = List::new(rows)
            .with_columns(titles())
            .under(self.title(0.0), over);
        let at = match &read.on {
            On::Station(mac) => {
                (read.stations.iter()).position(|listed| listed.station.mac == *mac)
            }
            On::Again => Some(read.stations.len()),
        };
        self.list.set_focus(at.unwrap_or(0));
        self.list.focused = self.open;
        self.changed = true;
    }

    /// The heading of the list, that many seconds old. The age is never cut.
    fn title(&self, seconds: f64) -> Parts {
        let age = format!(" {} {}", glyphs::DOT, age(seconds));
        Parts::new([(name(self.is_ap), Narrow::IsCut), (age, Narrow::Stays)])
    }

    /// Says how old the list is, in the heading in sight: whether it changed.
    fn ages(&mut self, now: f64) -> bool {
        let when = self.last.borrow().as_ref().map(|read| read.when);
        let Some(when) = when else {
            return false;
        };
        let title = self.title(now - when);
        let of_list = self.list.set_over(title);
        let Some(sheet) = &mut self.station else {
            return of_list;
        };
        let age = Some(age(now - when));
        std::mem::replace(&mut sheet.said.age, age.clone()) != age
    }

    /// Keeps which row has the focus, for the next list and for the next time (E03-REQ-123.11).
    fn keeps_focus(&mut self) {
        if let Some(read) = self.last.borrow_mut().as_mut() {
            let station = read.stations.get(self.list.focus());
            read.on = station.map_or(On::Again, |of| On::Station(of.station.mac.clone()));
        }
    }

    /// The data of the station at that row, in the list's place (E03-REQ-123.16, 123.17); else the
    /// command of "Read them again".
    fn chooses(&mut self, row: usize) -> Act {
        let last = self.last.borrow();
        let Some(listed) = last.as_ref().and_then(|read| read.stations.get(row)) else {
            return Act::Runs(Command::Enter(channel::Section::Stations));
        };
        let its_name = [&listed.station.name, &listed.station.mac];
        let its_name = its_name.into_iter().find(|name| !name.is_empty());
        let mut groups: Vec<_> = listed.groups.iter().map(shown).collect();
        if let Some(device) = groups.first_mut() {
            let its_name = its_name.map_or("", String::as_str);
            device.title = format!("{} {} {its_name}", name(self.is_ap), glyphs::DOT);
        }
        self.station = Some(Sheet::new(groups));
        drop(last);
        self.ages(self.clock.monotonic());
        Act::Going
    }

    /// The sentence over the list, or of the last status while there is none.
    fn says(&self) -> String {
        let (count, is_ap) = match &*self.last.borrow() {
            Some(read) => (read.stations.len(), read.is_ap),
            None => self.before,
        };
        sentence(count, is_ap)
    }
}

/// The columns of its list (E03-REQ-123.8, 123.20, 140.3, 140.4).
fn titles() -> [Column; 5] {
    [
        Column::new(tr("Name", &[])).is_cut(NAME),
        Column::new("MAC"),
        Column::new(tr("Signal", &[])),
        Column::new(tr("Capacity ↓", &[])).at_the_end(),
        Column::new("IP").goes(),
    ]
}

/// A row of `stations_menu`, without its spaces nor the `↓` that its column says (E03-REQ-123.7).
fn row(listed: &Listed) -> Row {
    let of = &listed.station;
    let or = |text: &str, other: &str| if text.is_empty() { other } else { text }.to_owned();
    let signal = of
        .signal
        .map_or("?".to_owned(), |signal| signal.to_string());
    Row::new([
        or(&of.name, &of.mac),
        of.mac.clone(),
        format!("{signal} dBm"),
        of.downlink.clone(),
        or(&of.ip, "-"),
    ])
}

impl Draw for Stations {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if let Some(station) = &self.station {
            station.draw(area, buf, look)
        } else if self.last.borrow().is_some() {
            self.list.draw_with_help(area, buf, look)
        } else {
            Page::new(name(self.is_ap), self.says()).draw(area, buf, look)
        }
    }
}

impl Section for Stations {
    fn enter(&mut self) -> Option<Command> {
        self.open = true;
        self.list.focused = true;
        Some(Command::Enter(channel::Section::Stations))
    }

    /// With no list there is nothing to choose from (E03-REQ-123.5).
    fn is_over(&self) -> bool {
        self.last.borrow().is_none()
    }

    fn leaves(&mut self) {
        self.open = false;
        self.list.focused = false;
        self.station = None;
        self.changed = true;
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        if let Some(station) = &mut self.station {
            match station.key(event) {
                Answer::Ignored => return Act::Ignored,
                Answer::Going | Answer::Given(()) => {}
                // (to the list, with the focus still on it: E03-REQ-123.19)
                Answer::Cancelled => {
                    self.station = None;
                    self.ages(self.clock.monotonic());
                }
            }
            return Act::Going;
        }
        if self.last.borrow().is_none() {
            // (its first reading is about to be over it)
            return match plain(event) {
                Some(KeyCode::Esc | KeyCode::Left) => Act::Back,
                _ => Act::Ignored,
            };
        }
        match self.list.key(event) {
            Answer::Ignored => Act::Ignored,
            Answer::Going => {
                self.keeps_focus();
                Act::Going
            }
            Answer::Cancelled => Act::Back,
            Answer::Given(row) => self.chooses(row),
        }
    }

    fn takes(&mut self, gives: Gives) {
        match gives {
            Gives::Snapshot(of) => {
                // (of one that it cannot count, no station)
                let number = count(&of.status).unwrap_or(0);
                self.before = (number, is_ap(&of.status).unwrap_or(self.is_ap));
                self.changed = true;
            }
            Gives::Data(Data::Stations {
                stations,
                is_ap,
                when,
            }) => {
                // (with none from before, the first row: E03-REQ-123.12)
                let first = stations.first();
                let first = first.map_or(On::Again, |of| On::Station(of.station.mac.clone()));
                let on = self.last.borrow().as_ref().map(|read| read.on.clone());
                *self.last.borrow_mut() = Some(Read {
                    stations,
                    is_ap,
                    when,
                    on: on.unwrap_or(first),
                });
                self.lists();
                self.keeps_focus();
            }
            _ => {}
        }
    }

    fn hints(&self) -> Vec<Hint> {
        match &self.station {
            Some(station) => station.hints(),
            None if self.last.borrow().is_none() => vec![Hint::new(ESC, tr("back", &[]))],
            None => self.list.hints(),
        }
    }

    fn help(&self) -> String {
        let keys = if self.station.is_some() {
            vec![Hint::new(up_down(), tr("scroll", &[]))]
        } else {
            vec![
                Hint::new(up_down(), tr("choose", &[])),
                Hint::new(&enter(), tr("open", &[])),
            ]
        };
        let back = Hint::new(ESC, tr("back", &[]));
        help(
            &[self.says()],
            keys.into_iter().chain([back]).collect(),
            true,
        )
    }

    fn tick(&mut self, now: f64) -> bool {
        let changed = std::mem::take(&mut self.changed);
        self.ages(now) || changed
    }
}
