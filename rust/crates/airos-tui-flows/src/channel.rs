//! What crosses between the interface's thread and the session's (AD-50, C19): the commands, each with
//! its number and its `Stop`; the events, each with its command's number; and where the answer to a
//! question goes.
//!
//! What can hold a password has no `Debug` (INV-4): a command, a question and its answer. Nor has what
//! holds a configuration, which has the antenna's keys.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_device_status::port::value::Fields;
use airos_tui_io::airos::Scheme;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;

use crate::live::{Data, Failure, Reading};
use crate::prompt::{Choice, Decision, Form, Held, Notice, Problem, Progress};

/// What the interface asks the session's thread for. One runs at a time.
pub enum Command {
    Connect(Connect),
    /// Opens a section: its readings, or what it reads once.
    Enter(Section),
    /// Runs a flow, which asks what it needs.
    Run(Tool),
    /// Leaves the antenna for the one at that address, which a search found, if this computer reaches
    /// its web.
    SwitchTo(String),
    /// Leaves the antenna.
    Disconnect,
}

/// What connecting takes (C16), but for who answers and the clock.
#[derive(Clone)]
pub struct Connect {
    /// The antenna's address, as it was typed.
    pub target: String,
    /// The user and the password, those that are known. An empty user is none.
    pub user: Option<String>,
    pub password: Option<String>,
    /// The user that the form starts with when none is given.
    pub suggested: String,
    /// The protocol, if it was asked for: `--http` or `--https`.
    pub scheme: Option<Scheme>,
    /// The program's name and version (C8).
    pub user_agent: String,
    /// Where `recent.json` and `last-error.txt` are.
    pub data: DataDir,
}

/// The sections that read the antenna. Each comes with its flow, as each of `Tool` does: a `match` that
/// forgets it does not compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Status,
    /// The stations, or the access point: its list is read once.
    Stations,
    Graphs,
    Alignment,
    AirView,
}

/// The flows of Tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    SiteSurvey,
    DeviceDiscovery,
    Ping,
    Traceroute,
    SpeedTest,
}

/// A command as the session's thread gets it.
pub struct Order {
    pub number: u64,
    pub stop: Stop,
    pub command: Command,
}

/// A command as the interface keeps it. Dropped, it stops the command: so do leaving it, and an
/// interface that ends, whatever the session's thread is doing then.
pub struct Given {
    pub number: u64,
    stop: Stop,
}

impl Order {
    /// The command `number`, for the session's thread and for the interface.
    pub fn new(number: u64, command: Command) -> (Self, Given) {
        let stop = Stop::new();
        let given = Given {
            number,
            stop: stop.clone(),
        };
        let order = Self {
            number,
            stop,
            command,
        };
        (order, given)
    }
}

impl Given {
    /// Leaves the command: what it has under way ends, and nothing else starts.
    pub fn stop(&self) {
        self.stop.set();
    }
}

impl Drop for Given {
    fn drop(&mut self) {
        self.stop.set();
    }
}

/// What the session's thread says, with the number of its command.
pub struct Event {
    pub command: u64,
    pub what: What,
}

pub enum What {
    /// The antenna refused the password that `Connect` came with.
    Refused,
    Connected(Connected),
    Snapshot(Snapshot),
    Reading(Reading),
    Failure(Failure),
    /// The readings are done.
    Over,
    /// What a command that is not live read.
    Data(Data),
    Question(Question),
    /// What is under way, with what stops it, if the user can.
    Progress(Progress, Option<Stop>),
    Ended(End),
}

/// What the interface knows of an antenna once its login is done: what the bar shows, its user, and what
/// says which sections it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connected {
    /// Its name, or its host.
    pub name: String,
    /// Its model, or empty.
    pub model: String,
    /// Its firmware, as its status says it, or empty.
    pub firmware: String,
    /// Its web's address: `http://192.168.1.20`.
    pub address: String,
    /// Who logged in.
    pub user: String,
    /// Its airOS, as its login found it.
    pub flavor: Flavor,
    /// Whether its status says that it is an access point.
    pub is_ap: bool,
    /// Whether its board has airView. None if the login gave no board: the first `Snapshot` has it.
    pub airview: Option<bool>,
}

/// What the interface knows of a session.
#[derive(Clone)]
pub struct Snapshot {
    pub status: Arc<Fields>,
    /// When its status was asked, as `Clock::monotonic` gives it.
    pub when: f64,
    pub config: Arc<Config>,
    /// Its board, or empty if it did not give it.
    pub board: Arc<Fields>,
    /// Its airOS, as its login found it.
    pub flavor: Flavor,
    /// airOS 8: its firmware's whole version, as its login said it, or empty.
    pub full_version: String,
}

/// What a flow asks, with where its answer goes.
pub enum Question {
    /// The row chosen.
    Choose(Choice, Reply<usize>),
    /// The form, with the problems of the values that it was last given: none the first time. Each
    /// round of a form has the same `Arc`, by which the interface knows it: it keeps what was typed in
    /// it, which no round brings back.
    Fill(Arc<Form>, Vec<Problem>, Reply<Filled>),
    /// The button pressed. Its time limit is the flow's to keep.
    Decide(Decision, Reply<usize>),
    /// It was seen.
    Tell(Notice, Reply<()>),
}

/// The answer to a form.
pub enum Filled {
    Values(Vec<Held>),
    /// The last values, to which only warnings were answered.
    Anyway,
}

/// How a command ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The session goes on.
    Stay,
    /// Connecting and disconnecting alone: back to the list, with nothing left to say.
    NotConnected,
    /// Another address to connect to (the Python's `SwitchDevice`).
    Switch(String),
    Failed(Error),
    /// The command panicked: `last-error.txt` has why.
    Panicked,
}

/// Where the answer to a question goes, once. One that is dropped with no answer, while the flow still
/// waits, is an interface that went: it stops the command.
pub struct Reply<T> {
    place: Weak<Mutex<Option<Answer<T>>>>,
    given: Stop,
    command: Stop,
    clock: Arc<dyn Clock>,
}

/// An answer, or none for an Esc, with the time when it was given, as `Clock::monotonic` gives it.
pub(crate) type Answer<T> = (f64, Option<T>);

/// The flow's end of a `Reply`.
pub(crate) struct Awaited<T> {
    place: Arc<Mutex<Option<Answer<T>>>>,
    /// Set by the answer, by a cancel, and by the command's `Stop`: what the flow sleeps on.
    pub(crate) given: Stop,
}

/// Both ends of a question of the command that `command` stops.
pub(crate) fn reply<T>(command: &Stop, clock: &Arc<dyn Clock>) -> (Reply<T>, Awaited<T>) {
    let place = Arc::new(Mutex::new(None));
    let given = command.child();
    let reply = Reply {
        place: Arc::downgrade(&place),
        given: given.clone(),
        command: command.clone(),
        clock: Arc::clone(clock),
    };
    (reply, Awaited { place, given })
}

impl<T> Reply<T> {
    pub fn give(self, answer: T) {
        self.set(Some(answer));
    }

    /// Whether the flow still waits for it: not once its time is over, nor if it panicked.
    pub fn waits(&self) -> bool {
        self.place.strong_count() > 0
    }

    /// The user's Esc.
    pub fn cancel(self) {
        self.set(None);
    }

    fn set(&self, answer: Option<T>) {
        if let Some(place) = self.place.upgrade() {
            let mut place = place.lock().unwrap_or_else(PoisonError::into_inner);
            // (its time is taken with the lock: whoever finds none here knows that any will be later)
            *place = Some((self.clock.monotonic(), answer));
        }
        self.given.set();
    }
}

impl<T> Drop for Reply<T> {
    fn drop(&mut self) {
        if !self.given.is_set() && self.waits() {
            self.command.set();
        }
    }
}

impl<T> Awaited<T> {
    /// What was answered, if it was.
    pub(crate) fn take(&self) -> Option<Answer<T>> {
        let mut place = self.place.lock().unwrap_or_else(PoisonError::into_inner);
        place.take()
    }
}
