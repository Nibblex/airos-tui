//! Who gives the interface its sections (`app`'s `Owner`): the list before connecting, or `DEVICE`'s
//! connection first; and, in a session, the ones of this version that the antenna has (E03-REQ-120,
//! 120.1, 121 to 121.10). Moving in the panel makes them anew: what is to stay is here.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{Connect, Connected, Snapshot};
use airos_tui_flows::look::has_airview;
use airos_tui_io::clock::Clock;

use super::airview::{self, AirView};
use super::alignment::{self, Alignment};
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
    Alignment,
    AirView,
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

    /// Whether it has airOS 8.
    fn is_v8(&self) -> bool {
        self.of.as_ref().is_some_and(|of| of.flavor == Flavor::V8)
    }

    /// The sections that its antenna has, in their groups, by their names. airOS 6 has the stations, the
    /// graphs and airView in its web alone, as the help of Status says; and only some boards of airOS 8
    /// have airView.
    fn groups(&mut self) -> Vec<Vec<String>> {
        let of = self.of.as_ref();
        let has_airview = of.is_some_and(|of| of.airview == Some(true));
        let mut first = vec![Which::Status];
        if self.is_v8() {
            first.extend([Which::Stations, Which::Graphs, Which::Alignment]);
            first.extend(has_airview.then_some(Which::AirView));
        } else if of.is_some() {
            first.push(Which::Alignment);
        }
        let groups = [first, vec![Which::Program]];
        let is_ap = self.is_ap();
        let name = |which: &Which| match which {
            Which::Status => tr("Status", &[]),
            Which::Stations => stations::name(is_ap),
            Which::Graphs => tr("Graphs", &[]),
            Which::Alignment => alignment::name(),
            Which::AirView => airview::NAME.to_owned(),
            Which::Program => tr("Program", &[]),
        };
        self.sections = groups.concat();
        (groups.iter())
            .map(|group| group.iter().map(name).collect())
            .collect()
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

    fn panel(&mut self, of: Option<&Connected>) -> Vec<Vec<String>> {
        self.of = of.cloned();
        self.groups()
    }

    /// The login of some antennas gives no board: the first `Snapshot` has it, and airView's row comes
    /// then (E03-REQ-121.10).
    fn panel_of(&mut self, snapshot: &Snapshot) -> Option<Vec<Vec<String>>> {
        let is_v8 = self.is_v8();
        let of = self
            .of
            .as_mut()
            .filter(|of| is_v8 && of.airview.is_none())?;
        if !has_airview(&snapshot.board) {
            return None;
        }
        of.airview = Some(true);
        Some(self.groups())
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
            Some(Which::Alignment) => Box::new(Alignment::new(self.is_v8(), clock)),
            Some(Which::AirView) => Box::new(AirView::new(clock)),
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
