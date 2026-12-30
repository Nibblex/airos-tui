//! Who gives the interface its sections (`app`'s `Owner`): the list before connecting, or `DEVICE`'s
//! connection first; and, in a session, the ones of this version that the antenna has (E03-REQ-120,
//! 120.1, 121 to 121.2). Moving in the panel makes them anew: what is to stay is here.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{Connect, Connected};
use airos_tui_io::clock::Clock;

use super::connect::{Direct, Start};
use super::found::Searches;
use super::graphs::Graphs;
use super::known::Known;
use super::program::Program;
use super::stations::{self, Stations};
use super::status::{self, Status};
use crate::app::section::{Owner, Section};

/// A section of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    Status,
    Stations,
    Graphs,
    Program,
}

pub struct Antennas {
    known: Rc<RefCell<Known>>,
    /// What the searches found, for each list (E03-REQ-101.17).
    searches: Rc<RefCell<Searches>>,
    /// `DEVICE`, until it is connected to.
    device: Option<String>,
    clock: Arc<dyn Clock>,
    /// The antenna of this session, if its `Connected` came, and its sections, in the panel's order.
    of: Option<Connected>,
    sections: Vec<Which>,
    /// The last status that could be shown, of this session, and its last list of stations.
    last: status::Last,
    stations: stations::Last,
}

impl Antennas {
    pub fn new(
        known: Known,
        searches: Searches,
        device: Option<String>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            known: Rc::new(RefCell::new(known)),
            searches: Rc::new(RefCell::new(searches)),
            device,
            clock,
            of: None,
            sections: Vec::new(),
            last: status::Last::default(),
            stations: stations::Last::default(),
        }
    }
}

impl Antennas {
    /// Whether the antenna of this session is an access point.
    fn is_ap(&self) -> bool {
        self.of.as_ref().is_some_and(|of| of.is_ap)
    }
}

impl Owner for Antennas {
    fn start(&mut self) -> Box<dyn Section> {
        self.last = status::Last::default();
        self.stations = stations::Last::default();
        match self.device.take() {
            Some(device) => {
                let to = self.known.borrow_mut().connect(&device, None);
                Box::new(Direct(Some(to)))
            }
            None => {
                let (known, searches) = (Rc::clone(&self.known), Rc::clone(&self.searches));
                Box::new(Start::new(known, searches, Arc::clone(&self.clock)))
            }
        }
    }

    /// airOS 6 has the stations and the graphs in its web alone, as the help of Status says.
    fn panel(&mut self, of: Option<&Connected>) -> Vec<Vec<String>> {
        self.of = of.cloned();
        let mut first = vec![Which::Status];
        if of.is_some_and(|of| of.flavor == Flavor::V8) {
            first.extend([Which::Stations, Which::Graphs]);
        }
        let groups = [first, vec![Which::Program]];
        let is_ap = self.is_ap();
        let name = |which: &Which| match which {
            Which::Status => tr("Status", &[]),
            Which::Stations => stations::name(is_ap),
            Which::Graphs => tr("Graphs", &[]),
            Which::Program => tr("Program", &[]),
        };
        self.sections = groups.concat();
        (groups.iter())
            .map(|group| group.iter().map(name).collect())
            .collect()
    }

    fn section(&mut self, at: usize) -> Box<dyn Section> {
        let clock = Arc::clone(&self.clock);
        match self.sections.get(at) {
            Some(Which::Status) => {
                let flavor = self.of.as_ref().map(|of| of.flavor);
                Box::new(Status::new(Rc::clone(&self.last), flavor, clock))
            }
            Some(Which::Stations) => {
                let last = Rc::clone(&self.stations);
                Box::new(Stations::new(last, self.is_ap(), clock))
            }
            Some(Which::Graphs) => Box::new(Graphs::new(clock)),
            Some(Which::Program) | None => Box::new(Program::new()),
        }
    }

    fn connect_to(&mut self, address: &str) -> Connect {
        let mut known = self.known.borrow_mut();
        let user = known.last_user();
        known.connect(address, user.as_deref())
    }

    fn connected(&mut self, to: &Connected) {
        self.known.borrow_mut().connected(&to.user);
    }

    fn refused(&mut self) {
        self.known.borrow_mut().refused();
    }
}
