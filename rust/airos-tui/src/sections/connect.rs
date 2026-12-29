//! What there is with no session (EXPERIENCE.md, Connect; E03-REQ-99 to 99.14, 108 to 108.5, 118, 119):
//! the list of the recent devices and of the other ways to connect, with the box of an address, the one
//! that forgets the devices, and "Program" in its place. It asks an antenna nothing until the user
//! chooses one.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::channel::{Command, Connect};
use airos_tui_flows::prompt::{self, Field, Held, Kind, Notice};
use airos_tui_io::error::strerror;
use airos_tui_io::recent::{RECENT_FILE, Recent, forget_devices, recent_devices};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::help;
use super::known::{Known, Way};
use super::program::{Program, sentence};
use crate::app::section::{Act, Gives, Section, Sees};
use crate::ui::form::Form;
use crate::ui::list::{List, Row};
use crate::ui::notice::Confirmation;
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, Hint, plain};

/// The address that is offered with nothing else to offer: airOS's own is `192.168.1.20`.
const USUAL: &str = "192.168.1.20";

/// What a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Does {
    Connects(Recent),
    Another,
    Forgets,
    Program,
}

impl Does {
    /// Whether it is where `way` started.
    fn is(&self, way: &Way) -> bool {
        match (self, way) {
            (Self::Connects(device), Way::Recent(address)) => device.target == *address,
            (Self::Another, Way::Another) | (Self::Program, Way::Program) => true,
            _ => false,
        }
    }
}

/// What is over the list, or in its place.
enum Over {
    Nothing,
    Address(Box<Form>),
    Forgetting(Confirmation),
    Program(Program),
}

pub struct Start {
    known: Rc<RefCell<Known>>,
    devices: Vec<Recent>,
    rows: Vec<Does>,
    list: List,
    over: Over,
    sees: Option<Sees>,
}

impl Start {
    /// The list, the focus on the row where the last connection started.
    pub fn new(known: Rc<RefCell<Known>>) -> Self {
        let mut new = Self {
            known,
            devices: Vec::new(),
            rows: Vec::new(),
            list: List::default(),
            over: Over::Nothing,
            sees: None,
        };
        new.comes_back();
        new
    }

    /// The list again, with what `recent.json` says now, the focus on the row that was chosen, wherever
    /// it is, or on the first one (E03-REQ-99.7, 99.8, 99.14).
    fn comes_back(&mut self) {
        self.over = Over::Nothing;
        let known = self.known.borrow();
        self.devices = recent_devices(&known.data);
        let recent = self.devices.iter().cloned().map(Does::Connects);
        let forgets = (!self.devices.is_empty()).then_some(Does::Forgets);
        let others = [Does::Another].into_iter().chain(forgets);
        self.rows = recent.chain(others).chain([Does::Program]).collect();
        let row = |does: &Does| match does {
            Does::Connects(device) => device_row(device, &known),
            Does::Another => Row::new([tr("Another address…", &[])]),
            Does::Forgets => Row::new([tr("Forget these devices", &[])]),
            Does::Program => Row::new([tr("Program: colors and help", &[])]).help(sentence()),
        };
        let mut recent: Vec<Row> = self.rows.iter().map(row).collect();
        let others = recent.split_off(self.devices.len());
        self.list = List::grouped([
            (tr("Recent devices", &[]), recent),
            (tr("Other ways", &[]), others),
        ]);
        // (in lower case, as the keys row writes each key)
        self.list.back = tr("Exit", &[]).to_lowercase();
        let way = known.way.as_ref();
        let chosen = way.and_then(|way| self.rows.iter().position(|does| does.is(way)));
        self.list.set_focus(chosen.unwrap_or(0));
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
            Some(Does::Another) => {
                self.known.borrow_mut().way = Some(Way::Another);
                self.over = Over::Address(Box::new(self.address()));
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
        let text = held.as_ref().map_or("", Held::text);
        let address = py_strip(text).to_owned();
        if address.is_empty() {
            // (a search, from story 12 on: E03-REQ-99.12)
            self.comes_back();
            return Act::Going;
        }
        self.over = Over::Nothing;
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

/// A recent device: its address and its user, and what Enter does with them (E03-REQ-99.4 to 99.6).
fn device_row(device: &Recent, known: &Known) -> Row {
    let remembered = tr(
        "The address and the user are remembered, never the password.",
        &[],
    );
    let user = known.user_for(Some(&device.user));
    let help = match user.filter(|_| !known.has_password()) {
        Some(user) => {
            let values = [
                ("user", Arg::Str(&user)),
                ("address", Arg::Str(&device.target)),
            ];
            let asks = tr(
                "Enter asks for the password of {user} at {address}.",
                &values,
            );
            format!("{asks}\n{remembered}")
        }
        None => remembered,
    };
    Row::new([&device.target, &device.user])
        .help(help)
        .enter(tr("Connect", &[]).to_lowercase())
}

impl Draw for Start {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        match &self.over {
            Over::Program(program) => program.draw(area, buf, look),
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
            Over::Address(form) => form.hints(),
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
        help(&texts, self.list.hints(), false)
    }

    fn typing(&self) -> bool {
        matches!(&self.over, Over::Address(form) if form.typing())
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
            Over::Forgetting(asks) => Some(asks),
            Over::Nothing | Over::Program(_) => None,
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
