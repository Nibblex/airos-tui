//! The session's thread (AD-50): it owns the `Session`, and runs the interface's commands, one at a time
//! and in the order in which they were sent, each with the flow that this crate has for it. Only it, and
//! the helper thread of its command, send requests to the antenna (E03-REQ-85).

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use airos_tui_io::clock::Clock;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;

use crate::asking::Asking;
use crate::channel::{Command, End, Event, Order, Section, Tool, What};
use crate::session::Session;

/// The interface's ends of a session's thread. `events` has no more once the thread is over, and the
/// thread is over once `orders` is gone.
pub struct Running {
    pub orders: Sender<Order>,
    pub events: Receiver<Event>,
}

/// Starts one, for the `Session` that a `Connect` makes, on the flows. `data` is where `recent.json`
/// is.
pub fn start(data: DataDir, clock: Arc<dyn Clock>) -> io::Result<Running> {
    let runs = move |command, session: &mut Option<Session>, asking: &Asking<'_>| {
        flow(command, session, &data, asking)
    };
    start_with(clock, runs)
}

/// One that runs its commands with `runs`, which a test gives.
pub fn start_with(
    clock: Arc<dyn Clock>,
    runs: impl FnMut(Command, &mut Option<Session>, &Asking<'_>) -> End + Send + 'static,
) -> io::Result<Running> {
    let (orders, ordered) = channel();
    let (sends, events) = channel();
    let thread = thread::Builder::new().name("session".to_owned());
    thread.spawn(move || run(&ordered, &sends, &clock, runs))?;
    Ok(Running { orders, events })
}

/// Runs each command, and gives its one `Ended` as its last event. It is over after a `Disconnect`, and
/// after a `Connect` that has no session; the session goes with it.
fn run(
    orders: &Receiver<Order>,
    sends: &Sender<Event>,
    clock: &Arc<dyn Clock>,
    mut runs: impl FnMut(Command, &mut Option<Session>, &Asking<'_>) -> End,
) {
    let events = |event| sends.send(event).is_ok();
    let mut session = None;
    for Order {
        number,
        stop,
        command,
    } in orders
    {
        let connects = matches!(command, Command::Connect(_));
        let disconnects = matches!(command, Command::Disconnect);
        let ended = if stop.is_set() && !disconnects {
            // (left before it started: it sends nothing)
            if connects {
                End::NotConnected
            } else {
                End::Stay
            }
        } else {
            let asking = Asking::new(number, stop, Arc::clone(clock), &events);
            // (a flow changes the session as it ends: one that panics leaves it as it was)
            let ran = catch_unwind(AssertUnwindSafe(|| runs(command, &mut session, &asking)));
            ran.unwrap_or(End::Panicked)
        };
        let over = disconnects || (connects && ended != End::Stay);
        events(Event {
            command: number,
            what: What::Ended(ended),
        });
        if over {
            return;
        }
    }
}

/// Runs a command on the session, and gives how it ended.
fn flow(
    command: Command,
    session: &mut Option<Session>,
    data: &DataDir,
    asking: &Asking<'_>,
) -> End {
    if let Command::Connect(to) = &command {
        return match Session::connect(to, asking) {
            Ok(Some(connected)) => {
                *session = Some(connected);
                End::Stay
            }
            Ok(None) => End::NotConnected,
            Err(error) => End::Failed(error),
        };
    }
    let Some(session) = session else {
        return End::NotConnected;
    };
    let ended = match command {
        Command::Connect(_) => return End::NotConnected, // (above)
        Command::Enter(section) => enter(section, session, asking),
        Command::Run(tool) => use_tool(tool, session, asking),
        Command::SwitchTo(address) => return session.switch_to(&address, asking),
        Command::Disconnect => {
            session.remember(data);
            return End::NotConnected;
        }
    };
    ended.err().map_or(End::Stay, End::Failed)
}

fn enter(section: Section, session: &mut Session, asking: &Asking<'_>) -> Result<(), Error> {
    match section {
        Section::Status => session.read_status(asking),
        Section::Stations => session.read_stations(asking),
        Section::Graphs => session.read_graphs(asking),
        Section::Alignment => session.read_alignment(None, asking),
        Section::AirView => {
            let status = Arc::clone(&session.status);
            session.read_airview(&status, asking)
        }
    }
}

fn use_tool(tool: Tool, session: &mut Session, asking: &Asking<'_>) -> Result<(), Error> {
    match tool {
        Tool::SiteSurvey => session.survey(asking),
        Tool::DeviceDiscovery => session.discover(asking),
        Tool::Ping => session.ping(asking),
        Tool::Traceroute => session.traceroute(asking),
        Tool::SpeedTest => session.speed_test(asking),
    }
}
