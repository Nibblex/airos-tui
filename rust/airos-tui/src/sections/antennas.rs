//! Who gives the interface its sections (`app`'s `Owner`): the list before connecting, or `DEVICE`'s
//! connection first; and, in a session, the ones of this version that the antenna has (E03-REQ-120,
//! 120.1). Moving in the panel makes them anew: what is to stay is here.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{Connect, Connected};
use airos_tui_io::clock::Clock;

use super::connect::{Direct, Start};
use super::found::Searches;
use super::known::Known;
use super::program::Program;
use super::status::{Last, Status};
use crate::app::section::{Owner, Section};

pub struct Antennas {
    known: Rc<RefCell<Known>>,
    /// What the searches found, for each list (E03-REQ-101.17).
    searches: Rc<RefCell<Searches>>,
    /// `DEVICE`, until it is connected to.
    device: Option<String>,
    clock: Arc<dyn Clock>,
    /// The last status that could be shown, of this session.
    last: Last,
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
            last: Last::default(),
        }
    }
}

impl Owner for Antennas {
    fn start(&mut self) -> Box<dyn Section> {
        self.last = Last::default();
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

    fn panel(&self) -> Vec<Vec<String>> {
        vec![vec![tr("Status", &[])], vec![tr("Program", &[])]]
    }

    fn section(&mut self, at: usize) -> Box<dyn Section> {
        match at {
            0 => Box::new(Status::new(Rc::clone(&self.last), Arc::clone(&self.clock))),
            _ => Box::new(Program::new()),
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
