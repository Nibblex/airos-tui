//! The searches of the list before connecting (EXPERIENCE.md, Searching; E03-REQ-14, 101 to 105.4): what
//! they ask with, the box and the form that say where, and one that is under way, on a thread of its
//! own.
//!
//! Its thread checks the place, as a name may take long to resolve, and then asks. It is told to stop
//! and nobody waits for it: what it found until then is here at once, and what it still says, nobody
//! hears.

use std::net::Ipv4Addr;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_discovery::port::device::Device;
use airos_tui_device_discovery::port::plans::{BROADCAST, Interface, parse_ports, target_problem};
use airos_tui_flows::prompt::{self, Field, Kind};
use airos_tui_io::active::{self, OldTls, Search};
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::discovery;
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use airos_tui_io::interfaces::read_ipv4;
use airos_tui_io::resolver;

use crate::searches::{Plan, active_plan, named, no_address_for, place_of};
use crate::ui::form::Form;
use crate::ui::still::Still;

/// `DISCOVERY_SECONDS`: how long a search that is not the active one asks (E03-REQ-101.19).
const SECONDS: f64 = 3.0;

/// What a search asks with: this computer, but in a test, which changes some of it.
pub trait Network: Send + Sync {
    /// `_read_ipv4`.
    fn interfaces(&self) -> Option<Vec<Interface>> {
        read_ipv4()
    }

    /// The address of a name.
    fn resolve(&self, name: &str) -> Result<Ipv4Addr, String> {
        resolver::resolve(name)
    }

    /// Ubiquiti discovery at that place, for its seconds.
    fn discover(
        &self,
        place: &str,
        found: &Found,
        stop: &Stop,
        clock: &dyn Clock,
    ) -> Result<(), Error> {
        discovery::discover(SECONDS, place, found, stop, clock, |name| {
            self.resolve(name)
        })
    }

    /// The active search of those addresses.
    fn scan(
        &self,
        search: Search,
        addresses: Vec<String>,
        progress: &mut dyn FnMut(usize, usize, bool),
    ) -> Result<(), Error> {
        active::scan(search, addresses, progress)
    }
}

/// This computer.
pub struct Computer;

impl Network for Computer {}

/// A search: where, and what it asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub place: String,
    /// The web's ports, of the active one.
    pub active: Option<Vec<u16>>,
    /// Where the last search that was not active looked, or would have.
    pub last: String,
    pub user_agent: String,
}

/// How a search ended.
pub enum Ended {
    /// It asked everybody. Whether this computer has no IPv4 address, as it ends, for its place; or, if it
    /// is the active one, for the last place of a search that was not.
    Over {
        alone: bool,
    },
    /// The user stopped it.
    Stopped,
    /// Its place is not one, and why.
    Refused(String),
    /// This computer has no IPv4 address to ask there with: nobody was asked.
    Alone,
    Failed(Error),
    Panicked,
}

/// What a search says from its thread.
enum Says {
    /// It starts to ask, at that time.
    Asks(f64),
    /// The networks left out.
    Notes(Vec<String>),
    /// How many addresses of a round were asked, of how many, and whether it is the second one.
    Round(usize, usize, bool),
    Ended(Ended),
}

/// How far a search is.
enum Far {
    /// It asks nobody yet: it checks its place.
    Checks,
    Asks(f64),
    Round(usize, usize, bool),
}

/// A search under way. Once it is dropped, it asks nothing more.
pub struct Searching {
    pub look: Look,
    /// What it has found so far.
    found: Found,
    old_tls: OldTls,
    pub notes: Vec<String>,
    stop: Stop,
    says: Receiver<Says>,
    far: Far,
}

impl Searching {
    /// The search, and what starts its thread.
    pub fn new(
        look: Look,
        network: Arc<dyn Network>,
        clock: Arc<dyn Clock>,
    ) -> (Self, Box<dyn FnOnce()>) {
        let (says, heard) = channel();
        let (found, old_tls, stop) = (Found::new(), OldTls::new(), Stop::new());
        let job = Job {
            look: look.clone(),
            network,
            clock,
            found: found.clone(),
            old_tls: old_tls.clone(),
            stop: stop.clone(),
            says: says.clone(),
        };
        let starts = move || {
            let runs = move || {
                let ended = catch_unwind(AssertUnwindSafe(|| job.does()));
                let _ = job.says.send(Says::Ended(ended.unwrap_or(Ended::Panicked)));
            };
            let thread = thread::Builder::new().name("search".to_owned());
            if let Err(error) = thread.spawn(runs) {
                let _ = says.send(Says::Ended(Ended::Failed(Error::from_io(&error))));
            }
        };
        let new = Self {
            look,
            found,
            old_tls,
            notes: Vec::new(),
            stop,
            says: heard,
            far: Far::Checks,
        };
        (new, Box::new(starts))
    }

    /// Takes what it said; how it ended, if it did.
    pub fn hears(&mut self) -> Option<Ended> {
        loop {
            match self.says.try_recv() {
                Ok(Says::Asks(when)) => self.far = Far::Asks(when),
                Ok(Says::Notes(notes)) => self.notes = notes,
                Ok(Says::Round(done, of, again)) => self.far = Far::Round(done, of, again),
                Ok(Says::Ended(ended)) => return Some(ended),
                Err(TryRecvError::Empty) => return None,
                // (its thread never started)
                Err(TryRecvError::Disconnected) => return Some(Ended::Stopped),
            }
        }
    }

    /// Tells it to stop, and does not wait for it. How it ended, if it had, and was not refused.
    pub fn stops(&mut self) -> Ended {
        self.stop.set();
        match self.hears() {
            None | Some(Ended::Refused(_) | Ended::Alone) => Ended::Stopped,
            Some(ended) => ended,
        }
    }

    /// What it found so far, and the addresses whose TLS is too old. (First these: an address leaves them
    /// once its antenna is found.)
    pub fn left(&self) -> (Vec<Device>, Vec<String>) {
        let old_tls = self.old_tls.addresses();
        (self.found.by_address(), old_tls)
    }

    /// Its progress (E03-REQ-101.6, 104.13, 104.18).
    pub fn progress(&self, now: f64) -> Still {
        if self.look.active.is_none() {
            let since = match self.far {
                Far::Asks(when) => now - when,
                Far::Checks | Far::Round(..) => 0.0,
            };
            let left = (SECONDS - since).ceil().clamp(0.0, SECONDS);
            return Still::Progress {
                doing: tr(
                    "Looking for Ubiquiti antennas on {where} (about {seconds} s)…",
                    &[
                        ("where", Arg::Str(&named(&self.look.place))),
                        ("seconds", Arg::Str(&format!("{SECONDS:.0}"))),
                    ],
                ),
                done: None,
                left: Some(tr(
                    "{seconds} s left",
                    &[("seconds", Arg::Str(&format!("{left:.0}")))],
                )),
            };
        }
        let (doing, done) = match self.far {
            Far::Round(done, of, again) => {
                (asking(done, of, again), Some((count(done), count(of))))
            }
            Far::Checks | Far::Asks(_) => (tr("Asking each address for its web…", &[]), None),
        };
        Still::Progress {
            doing,
            done,
            left: None,
        }
    }

    /// The heading of that progress, and of what is told of the search.
    pub fn title(&self) -> String {
        title(&self.look)
    }
}

impl Drop for Searching {
    fn drop(&mut self) {
        self.stop.set();
    }
}

/// The Python's title of its screens and boxes.
pub fn title(look: &Look) -> String {
    if look.active.is_some() {
        tr("Active search", &[])
    } else {
        tr("Discovery", &[])
    }
}

fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// The text of a round of the active search.
fn asking(done: usize, of: usize, again: bool) -> String {
    let values = [
        ("done", Arg::Num(done.to_string())),
        ("total", Arg::Num(of.to_string())),
    ];
    if again {
        tr(
            "Asking again the {total} addresses that did not answer: {done} done…",
            &values,
        )
    } else {
        tr(
            "Asking {total} addresses for their web: {done} done…",
            &values,
        )
    }
}

/// What a search's thread has.
struct Job {
    look: Look,
    network: Arc<dyn Network>,
    clock: Arc<dyn Clock>,
    found: Found,
    old_tls: OldTls,
    stop: Stop,
    says: Sender<Says>,
}

impl Job {
    /// The search, whole; how it ended.
    fn does(&self) -> Ended {
        let resolve = |name: &str| self.network.resolve(name);
        let asks = match checked(&self.look, &*self.network, resolve) {
            Ok(_) if self.stop.is_set() => return Ended::Stopped,
            Ok(asks) => asks,
            Err(ended) => return ended,
        };
        let done = match &self.look.active {
            None => self.discovers(),
            Some(ports) => self.scans(ports.clone(), asks),
        };
        match done {
            Err(error) => Ended::Failed(error),
            Ok(()) if self.stop.is_set() => Ended::Stopped,
            Ok(()) => Ended::Over {
                alone: self.is_alone(),
            },
        }
    }

    /// Whether this computer has no address, now that a search ends, for its place; or, if it is the active
    /// one, for the last place of a search that was not. The Python looks at it again after each of them.
    fn is_alone(&self) -> bool {
        let look = &self.look;
        let place = look.active.as_ref().map_or(&look.place, |_| &look.last);
        let read = self.network.interfaces();
        no_address_for(place, read.as_deref(), |name| self.network.resolve(name))
    }

    fn discovers(&self) -> Result<(), Error> {
        let _ = self.says.send(Says::Asks(self.clock.monotonic()));
        let place = &self.look.place;
        self.network
            .discover(place, &self.found, &self.stop, &*self.clock)
    }

    /// The active search.
    fn scans(&self, ports: Vec<u16>, asks: Asks) -> Result<(), Error> {
        let _ = self.says.send(Says::Notes(asks.plan.notes));
        let search = Search {
            ports,
            ifaces: asks.ifaces,
            user_agent: self.look.user_agent.clone(),
            clock: Arc::clone(&self.clock),
            found: self.found.clone(),
            old_tls: self.old_tls.clone(),
            stop: self.stop.clone(),
        };
        let mut progress = |done, of, again| {
            let _ = self.says.send(Says::Round(done, of, again));
        };
        self.network
            .scan(search, asks.plan.addresses, &mut progress)
    }
}

/// What a search asks: the active one's addresses, and this computer's.
struct Asks {
    plan: Plan,
    ifaces: Vec<Interface>,
}

/// What a search asks at its place, or why it asks nothing.
fn checked(
    look: &Look,
    network: &dyn Network,
    resolve: impl Fn(&str) -> Result<Ipv4Addr, String>,
) -> Result<Asks, Ended> {
    let read = network.interfaces();
    let ifaces = read.clone().unwrap_or_default();
    let plan = if look.active.is_some() {
        active_plan(&look.place, &ifaces, &resolve).map_err(|error| match error {
            Error::AirOS(reason) => Ended::Refused(reason),
            error => Ended::Failed(error),
        })?
    } else {
        match target_problem(&look.place, &ifaces, &resolve) {
            Ok(None) => Plan::default(),
            Ok(Some(reason)) => return Err(Ended::Refused(reason)),
            Err(error) => return Err(Ended::Failed(Error::from_unit(&error))),
        }
    };
    if no_address_for(&look.place, read.as_deref(), &resolve) {
        return Err(Ended::Alone);
    }
    Ok(Asks { plan, ifaces })
}

/// An address by itself. A name is an error of a class that no unit takes for a refusal, as only its
/// resolver can tell, on the search's thread (E03-REQ-101.5).
fn written(place: &str) -> Result<Ipv4Addr, String> {
    place.parse().map_err(|_| "Name: not asked yet".to_owned())
}

/// How a search ends that asks nothing, where no name has to be resolved to know it.
pub fn at_once(look: &Look, network: &dyn Network) -> Option<Ended> {
    match checked(look, network, written) {
        Err(ended @ (Ended::Refused(_) | Ended::Alone)) => Some(ended),
        _ => None,
    }
}

/// Where to look, from what was typed: this computer's networks if it is nothing (E03-REQ-104.4, 104.5).
pub fn typed_place(text: &str) -> String {
    if py_strip(text).is_empty() {
        BROADCAST.to_owned()
    } else {
        place_of(text)
    }
}

/// A place in its field, which says why it is refused as soon as it is known.
fn place_field(label: String, start: &str, active: bool, network: &Arc<dyn Network>) -> Field {
    let network = Arc::clone(network);
    let start = if start == BROADCAST { "" } else { start };
    Field::new(label, Kind::Text(start.to_owned())).with_check(move |text| {
        let look = Look {
            place: typed_place(text),
            active: active.then(Vec::new),
            last: String::new(),
            user_agent: String::new(),
        };
        match at_once(&look, &*network) {
            Some(Ended::Refused(reason)) => Some(reason),
            _ => None,
        }
    })
}

/// The box of a search at an address, which starts with that place (E03-REQ-104.3, 104.4).
pub fn place_box(start: &str, network: &Arc<dyn Network>) -> Form {
    Form::new(Arc::new(prompt::Form {
        title: tr("Discovery", &[]),
        text: tr(
            concat!(
                "IP of the antenna (it gets there even with routers in between), a range such as ",
                "10.3.0.0/24 (asked address by address, up to a /22) or the broadcast of one of ",
                "your networks, for example 192.168.1.255, to search only there. Empty = all your ",
                "networks:"
            ),
            &[],
        ),
        fields: vec![place_field(String::new(), start, false, network)],
        accept: tr("Search", &[]),
        back: tr("Back", &[]),
        focus: 0,
        enter_accepts: true,
    }))
}

/// The form of the active search, which starts with that place and those ports (E03-REQ-104.9 to 104.12).
pub fn active_form(start: &str, ports: &[u16], network: &Arc<dyn Network>) -> Form {
    let place = place_field(tr("Where", &[]), start, true, network).with_help(tr(
        concat!(
            "Where to search, address by address: a range such as 10.3.0.0/24 (a /22 at most), an ",
            "IP, or empty = your networks. It asks each address for its web, without a user or a ",
            "password, and on your networks it also gets each device's MAC with ARP:"
        ),
        &[],
    ));
    let start: Vec<String> = ports.iter().map(u16::to_string).collect();
    let ports = Field::new(tr("Ports", &[]), Kind::Text(start.join(", ")))
        .with_help(tr(
            "Ports of the web to ask (443 and 80 are its usual ones):",
            &[],
        ))
        .with_check(|text| typed_ports(text).err());
    Form::new(Arc::new(prompt::Form {
        title: tr("Active search", &[]),
        text: String::new(),
        fields: vec![place, ports],
        accept: tr("Search", &[]),
        back: tr("Back", &[]),
        focus: 0,
        enter_accepts: false,
    }))
}

/// The ports that were typed, or why they are none.
pub fn typed_ports(text: &str) -> Result<Vec<u16>, String> {
    let ports = parse_ports(text).ok().and_then(|ports| {
        let ports = ports.into_iter().map(u16::try_from);
        ports.collect::<Result<Vec<u16>, _>>().ok()
    });
    ports.ok_or_else(|| {
        tr(
            r#""{ports}" are not ports: numbers from 1 to 65535, separated by commas."#,
            &[("ports", Arg::Str(py_strip(text)))],
        )
    })
}
