//! What there is with no session (EXPERIENCE.md, Connect; E03-REQ-99 to 107.2, 108 to 108.5, 118, 119,
//! 137.3 to 137.6): the list of the recent devices, of what the searches found and of the other ways to
//! connect, with the box of an address, the ones that say where to search, the one that forgets the
//! devices, and "Program" or a found device's data in its place. It asks nothing until the user chooses
//! an antenna or a search, and while a search runs it does nothing else. `rows` has what each row does,
//! and `places`, how a search starts and what its end leaves.

mod places;
mod rows;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::{Command, Connect};
use airos_tui_flows::prompt::{self, Field, Held, Kind, Notice};
use airos_tui_io::clock::Clock;
use airos_tui_io::error::strerror;
use airos_tui_io::recent::{RECENT_FILE, Recent, forget_devices, recent_devices};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::found::Searches;
use super::help;
use super::known::{Known, Way};
use super::program::Program;
use super::searching::{Searching, active_form, place_box};
use crate::app::section::{Act, Came, Gives, Section, Sees};
use crate::ui::form::Form;
use crate::ui::list::{Body, List};
use crate::ui::notice::Confirmation;
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, ESC, Hint, plain};
use rows::{Does, row};

/// The address that is offered with nothing else to offer: airOS's own is `192.168.1.20`.
const USUAL: &str = "192.168.1.20";

/// What is over the list, or in its place.
enum Over {
    Nothing,
    Address(Box<Form>),
    /// Where to search: the box of a place, or the form of the active search.
    Place(Box<Form>),
    /// A search, with what asked where, if something did: it is there again if its place is refused.
    Searching(Box<Searching>, Option<Box<Form>>),
    /// The data of a found device, by its place among them, and whether it can be connected to.
    Found(Confirmation, bool, usize),
    Forgetting(Confirmation),
    Program(Program),
}

pub struct Start {
    known: Rc<RefCell<Known>>,
    searches: Rc<RefCell<Searches>>,
    clock: Arc<dyn Clock>,
    devices: Vec<Recent>,
    rows: Vec<Does>,
    list: List,
    over: Over,
    /// What the end of a search has to say, until the interface takes it.
    came: Option<Came>,
    sees: Option<Sees>,
}

impl Start {
    /// The list, the focus on the row where the last connection started.
    pub fn new(
        known: Rc<RefCell<Known>>,
        searches: Rc<RefCell<Searches>>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let mut new = Self {
            known,
            searches,
            clock,
            devices: Vec::new(),
            rows: Vec::new(),
            list: List::default(),
            over: Over::Nothing,
            came: None,
            sees: None,
        };
        new.comes_back();
        new
    }

    /// The list again, the focus on the row that was chosen, wherever it is, or on the first one
    /// (E03-REQ-99.8, 99.14, 101.18).
    fn comes_back(&mut self) {
        self.over = Over::Nothing;
        let way = self.known.borrow().way.clone();
        self.lists(|does| way.as_ref().is_some_and(|way| does.is(way)));
    }

    /// The list, with what there is now, also in `recent.json` (E03-REQ-99.7), the focus on the first row
    /// that `chosen` says, or on the first one.
    fn lists(&mut self, chosen: impl Fn(&Does) -> bool) {
        self.devices = recent_devices(&self.known.borrow().data);
        let (known, searches) = (self.known.borrow(), self.searches.borrow());
        let now = self.clock.monotonic();
        let recent = self.devices.iter().cloned().map(Does::Connects);
        let (found, group) = match &self.over {
            Over::Searching(searching, _) => {
                let title = searching.title().into();
                (0, Some((title, Body::Still(searching.progress(now)))))
            }
            _ => {
                // (what the units cannot tell of a device leaves the list without its group)
                let body = searches.body().unwrap_or_default();
                let group = searches.title(now).zip(body);
                let found = searches.devices().len();
                (if group.is_some() { found } else { 0 }, group)
            }
        };
        let after = (searches.is_after()).then_some([Does::SearchesAt, Does::SearchesActively]);
        let forgets = (!self.devices.is_empty()).then_some(Does::Forgets);
        let others = [Does::Another, Does::Searches].into_iter();
        let others = others.chain(after.into_iter().flatten()).chain(forgets);
        let others: Vec<Does> = others.chain([Does::Program]).collect();
        let rows = |of: &[Does]| of.iter().map(|does| row(does, &known, &searches)).collect();
        let recent: Vec<Does> = recent.collect();
        let mut groups = vec![(tr("Recent devices", &[]).into(), Body::Rows(rows(&recent)))];
        groups.extend(group);
        groups.push((tr("Other ways", &[]).into(), Body::Rows(rows(&others))));
        self.list = List::of_groups(groups);
        // (in lower case, as the keys row writes each key)
        self.list.back = tr("Exit", &[]).to_lowercase();
        self.list.focused = !matches!(self.over, Over::Searching(..));
        self.rows = recent;
        self.rows.extend((0..found).map(Does::Shows));
        self.rows.extend(others);
        self.list
            .set_focus(self.rows.iter().position(chosen).unwrap_or(0));
    }

    /// The list, the focus on the row that has it.
    fn lists_again(&mut self) {
        let focused = self.rows.get(self.list.focus()).cloned();
        self.lists(|does| Some(does) == focused.as_ref());
    }

    /// The place of what the searches found, or of the one that goes on, among the groups of the list.
    fn group(&self) -> usize {
        usize::from(!self.devices.is_empty())
    }

    /// Connects to `target`, whose user is `theirs`, if it is known.
    fn connects(&mut self, target: &str, theirs: Option<&str>, way: Way) -> Act {
        let mut known = self.known.borrow_mut();
        known.way = Some(way);
        Act::Runs(Command::Connect(known.connect(target, theirs)))
    }

    fn chosen(&mut self, row: usize) -> Act {
        match self.rows.get(row).cloned() {
            Some(Does::Connects(Recent { target, user })) => {
                return self.connects(&target, Some(&user), Way::Recent(target.clone()));
            }
            Some(Does::Shows(at)) => return self.shows(at),
            Some(Does::Another) => {
                self.known.borrow_mut().way = Some(Way::Another);
                self.over = Over::Address(Box::new(self.address()));
            }
            Some(Does::Searches) => {
                let place = self.searches.borrow().last().to_owned();
                return self.searches(place, None, None);
            }
            Some(does @ (Does::SearchesAt | Does::SearchesActively)) => {
                let searches = self.searches.borrow();
                let network = searches.network();
                let form = if does == Does::SearchesAt {
                    place_box(searches.last(), &network)
                } else {
                    active_form(searches.active(), searches.ports(), &network)
                };
                self.over = Over::Place(Box::new(form));
            }
            Some(Does::Forgets) => self.over = Over::Forgetting(self.forgetting()),
            Some(Does::Program) => {
                self.known.borrow_mut().way = Some(Way::Program);
                let mut program = Program::alone();
                if let Some(sees) = self.sees {
                    program.sees(sees);
                }
                self.over = Over::Program(program);
            }
            None => return Act::Ignored,
        }
        Act::Going
    }

    /// The box of an address: it starts with the last one tried, else the newest device's
    /// (E03-REQ-99.10, 99.11).
    fn address(&self) -> Form {
        let known = self.known.borrow();
        let newest = self.devices.first().map(|device| device.target.as_str());
        let start = known.tried().or(newest).unwrap_or(USUAL);
        Form::new(Arc::new(prompt::Form {
            title: tr("Connect", &[]),
            text: tr(
                concat!(
                    "IP or name of the device (http://IP:port or https://IP work too).\n",
                    "Leave it empty to search for antennas on your network, with no user or ",
                    "password:"
                ),
                &[],
            ),
            fields: vec![Field::new("", Kind::Text(start.to_owned()))],
            accept: tr("Connect", &[]),
            back: tr("Back", &[]),
            focus: 0,
            enter_accepts: true,
        }))
    }

    /// Whether to forget the devices, the focus on keeping them (E03-REQ-108, 108.1).
    fn forgetting(&self) -> Confirmation {
        let path = self.known.borrow().data.path().join(RECENT_FILE);
        let path = path.display().to_string();
        let count = Arg::Num(self.devices.len().to_string());
        let text = tr(
            "Forget the {count} recent device(s)? ({path} is removed.)",
            &[("count", count), ("path", Arg::Str(&path))],
        );
        let buttons = vec![tr("Forget them", &[]), tr("Keep them", &[])];
        Confirmation::new(tr("Connect", &[]), text, buttons, 1)
    }

    /// A key of the box of an address.
    fn typed(&mut self, answer: Answer<Vec<Held>>) -> Act {
        let held = match answer {
            Answer::Ignored => return Act::Ignored,
            Answer::Going => return Act::Going,
            Answer::Cancelled => None,
            Answer::Given(held) => held.into_iter().next(),
        };
        self.over = Over::Nothing;
        let Some(held) = held else {
            self.lists_again();
            return Act::Going;
        };
        let address = py_strip(held.text()).to_owned();
        if address.is_empty() {
            // (E03-REQ-101.3)
            let place = self.searches.borrow().first().to_owned();
            return self.searches(place, None, None);
        }
        self.connects(&address, None, Way::Another)
    }

    /// The devices forgotten, and the focus on "Another address…"; or why they are not (E03-REQ-108.2,
    /// 108.4, 108.5).
    fn forgets(&mut self) -> Act {
        self.over = Over::Nothing;
        let forgotten = forget_devices(&self.known.borrow().data);
        if let Err(error) = forgotten {
            return Act::Tells(Notice {
                title: tr("Error", &[]),
                text: strerror(&error),
            });
        }
        self.known.borrow_mut().way = Some(Way::Another);
        self.comes_back();
        Act::Going
    }
}

impl Draw for Start {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        match &self.over {
            Over::Program(program) => program.draw(area, buf, look),
            Over::Found(page, ..) => page.draw(area, buf, look),
            Over::Place(form) if !form.is_box() => form.draw(area, buf, look),
            _ => self.list.draw_with_help(area, buf, look),
        }
    }
}

impl Section for Start {
    fn enter(&mut self) -> Option<Command> {
        None
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        match &mut self.over {
            Over::Nothing => match self.list.key(event) {
                Answer::Ignored => Act::Ignored,
                Answer::Going => Act::Going,
                Answer::Given(row) => self.chosen(row),
                // (← does nothing here: E03-REQ-118.1)
                Answer::Cancelled if plain(event) == Some(KeyCode::Left) => Act::Ignored,
                Answer::Cancelled => Act::Leaves,
            },
            Over::Address(form) => {
                let answer = form.key(event);
                self.typed(answer)
            }
            Over::Place(form) => {
                let answer = form.key(event);
                self.placed(answer)
            }
            Over::Searching(..) if plain(event) == Some(KeyCode::Esc) => {
                self.stops();
                Act::Going
            }
            Over::Searching(..) => Act::Ignored,
            Over::Found(page, connects, at) => match (page.key(event), *connects, *at) {
                (Answer::Ignored, ..) => Act::Ignored,
                (Answer::Going, ..) => Act::Going,
                (Answer::Given(0), true, at) => self.connects_to(at),
                (Answer::Given(_) | Answer::Cancelled, ..) => {
                    self.over = Over::Nothing;
                    self.lists_again();
                    Act::Going
                }
            },
            Over::Forgetting(asks) => match asks.key(event) {
                Answer::Ignored => Act::Ignored,
                Answer::Going => Act::Going,
                Answer::Given(0) => self.forgets(),
                Answer::Given(_) | Answer::Cancelled => {
                    self.over = Over::Nothing;
                    Act::Going
                }
            },
            Over::Program(program) => match program.key(event) {
                Act::Back => {
                    self.comes_back();
                    Act::Going
                }
                act => act,
            },
        }
    }

    fn takes(&mut self, _gives: Gives) {}

    fn hints(&self) -> Vec<Hint> {
        match &self.over {
            Over::Nothing => self.list.hints(),
            Over::Address(form) | Over::Place(form) => form.hints(),
            Over::Searching(..) => vec![Hint::new(ESC, tr("stop", &[]))],
            Over::Found(page, ..) => page.hints(),
            Over::Forgetting(asks) => asks.hints(),
            Over::Program(program) => program.hints(),
        }
    }

    fn help(&self) -> String {
        if let Over::Program(program) = &self.over {
            return program.help();
        }
        let mut texts = vec![tr(
            "The address and the user are remembered, never the password.",
            &[],
        )];
        if !self.devices.is_empty() {
            // (the Python's introduction of its list: E03-REQ-141.3)
            let lately = tr(
                concat!(
                    "Devices you connected to lately (their address and user; never a ",
                    "password):"
                ),
                &[],
            );
            texts.insert(0, lately);
        }
        match &self.over {
            Over::Searching(..) => help(&texts, self.hints(), false),
            Over::Found(..) => help(&[], self.hints(), false),
            _ => {
                let found = self.searches.borrow().help();
                texts.extend(found.unwrap_or_default());
                help(&texts, self.list.hints(), false)
            }
        }
    }

    fn typing(&self) -> bool {
        matches!(&self.over, Over::Address(form) | Over::Place(form) if form.typing())
    }

    fn tick(&mut self, now: f64) -> bool {
        let group = self.group();
        let Over::Searching(searching, _) = &mut self.over else {
            let title = self.searches.borrow().title(now);
            return title.is_some_and(|title| self.list.set_title(group, title));
        };
        let Some(ended) = searching.hears() else {
            return self.list.set_still(group, searching.progress(now));
        };
        let over = std::mem::replace(&mut self.over, Over::Nothing);
        if let Over::Searching(searching, form) = over {
            self.ends(&searching, form, ended);
        }
        true
    }

    fn came(&mut self) -> Option<Came> {
        self.came.take()
    }

    fn sees(&mut self, sees: Sees) -> bool {
        self.sees = Some(sees);
        match &mut self.over {
            Over::Program(program) => program.sees(sees),
            _ => false,
        }
    }

    fn boxed(&self) -> Option<&dyn Draw> {
        match &self.over {
            Over::Address(form) => Some(&**form),
            Over::Place(form) => form.is_box().then_some(&**form as &dyn Draw),
            Over::Forgetting(asks) => Some(asks),
            Over::Nothing | Over::Program(_) | Over::Searching(..) | Over::Found(..) => None,
        }
    }
}

/// `DEVICE` of the command line (E03-REQ-100): nothing to see, and its connection as it is entered.
pub struct Direct(pub Option<Connect>);

impl Draw for Direct {
    fn draw(&self, _area: Rect, _buf: &mut Buffer, _look: &Look) -> Option<Position> {
        None
    }
}

impl Section for Direct {
    fn enter(&mut self) -> Option<Command> {
        self.0.take().map(Command::Connect)
    }

    fn key(&mut self, _event: &KeyEvent) -> Act {
        Act::Ignored
    }

    fn takes(&mut self, _gives: Gives) {}

    fn hints(&self) -> Vec<Hint> {
        Vec::new()
    }

    fn help(&self) -> String {
        help(&[], Vec::new(), false)
    }
}
