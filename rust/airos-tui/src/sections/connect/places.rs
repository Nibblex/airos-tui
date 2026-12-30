//! The searches of the list before connecting: how each one starts, and what its end leaves in the list
//! and says (EXPERIENCE.md, Searching, A found device; E03-REQ-101 to 107.2).

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::notices::{failed, panicked};
use airos_tui_flows::prompt::{Held, Level, Notice, Problem};
use airos_tui_io::error::Error;

use super::rows::Does;
use super::{Over, Start};
use crate::app::section::{Act, Came};
use crate::searches::{NO_IPV4, old_tls_note};
use crate::sections::found;
use crate::sections::known::Way;
use crate::sections::searching::{self, Ended, Look, Searching, at_once, typed_place, typed_ports};
use crate::ui::form::Form;
use crate::ui::widget::Answer;

impl Start {
    /// A key of the box of a place, or of the form of the active search.
    pub(super) fn placed(&mut self, answer: Answer<Vec<Held>>) -> Act {
        let held = match answer {
            Answer::Ignored => return Act::Ignored,
            Answer::Going => return Act::Going,
            Answer::Cancelled => Vec::new(),
            Answer::Given(held) => held,
        };
        let form = match std::mem::replace(&mut self.over, Over::Nothing) {
            Over::Place(form) => Some(form),
            _ => None,
        };
        let Some(place) = held.first() else {
            self.lists_again();
            return Act::Going;
        };
        // (its form has checked them)
        let ports = held.get(1).map(|ports| typed_ports(ports.text()));
        let ports = ports.and_then(Result::ok);
        self.searches(typed_place(place.text()), ports, form)
    }

    /// Searches at `place`, actively where it has `ports`; `form` is what asked for it
    /// (E03-REQ-101 to 105.4).
    pub(super) fn searches(
        &mut self,
        place: String,
        ports: Option<Vec<u16>>,
        form: Option<Box<Form>>,
    ) -> Act {
        let searches = self.searches.borrow();
        let (network, last) = (searches.network(), searches.last().to_owned());
        drop(searches);
        let look = Look {
            place,
            active: ports,
            last,
            user_agent: self.known.borrow().user_agent().to_owned(),
        };
        let at_once = at_once(&look, &*network);
        let (searching, starts) = Searching::new(look, network, Arc::clone(&self.clock));
        if let Some(ended) = at_once {
            self.ends(&searching, form, ended);
            return Act::Going;
        }
        self.over = Over::Searching(Box::new(searching), form);
        self.lists_again();
        Act::Searches(starts)
    }

    /// Esc in a search: it stops, and what it found is here (E03-REQ-102, 102.1).
    pub(super) fn stops(&mut self) {
        let over = std::mem::replace(&mut self.over, Over::Nothing);
        if let Over::Searching(mut searching, form) = over {
            let ended = searching.stops();
            self.ends(&searching, form, ended);
        }
    }

    /// A search is over: what it leaves in the list, and what is told of it.
    pub(super) fn ends(&mut self, searching: &Searching, form: Option<Box<Form>>, ended: Ended) {
        let (look, mut told) = (&searching.look, Vec::new());
        let title = searching::title(look);
        let is_whole = matches!(ended, Ended::Over { .. });
        let alone = match ended {
            Ended::Over { alone } => alone,
            Ended::Stopped => false,
            Ended::Refused(text) => return self.refused(look, form, Notice { title, text }),
            Ended::Alone if look.active.is_none() => true,
            Ended::Alone => {
                let text = tr(NO_IPV4, &[]);
                self.over = Over::Nothing;
                self.lists_again();
                self.came = Some(Came(vec![Notice { title, text }]));
                return;
            }
            Ended::Failed(error) => {
                told.push(failed(&error, &self.known.borrow().data));
                false
            }
            Ended::Panicked => {
                told.push(panicked(&self.known.borrow().data));
                false
            }
        };
        let (devices, old_tls) = searching.left();
        // (what it found before it ended stays; if that is nothing, the list is as it was: 102.3)
        let counts = is_whole || alone || found::has_antennas(&devices);
        if counts {
            let mut searches = self.searches.borrow_mut();
            let now = self.clock.monotonic();
            let kept = match &look.active {
                None => searches.finds(&look.place, devices.clone(), alone, now),
                Some(ports) => searches.adds((&look.place, ports), &devices, alone, now),
            };
            if let Err(error) = kept {
                told.push(failed(&Error::from_unit(&error), &self.known.borrow().data));
            }
        }
        let shown = self.searches.borrow();
        let antennas = shown.devices().iter().chain(&devices);
        let notes = searching.notes.iter().cloned();
        let notes: Vec<String> = notes.chain(old_tls_note(old_tls, antennas)).collect();
        if !notes.is_empty() {
            let text = notes.join("\n\n");
            told.push(Notice { title, text });
        }
        let first = if shown.devices().is_empty() {
            Does::Searches
        } else {
            Does::Shows(0)
        };
        drop(shown);
        self.over = Over::Nothing;
        if counts {
            self.lists(|does| *does == first); // (E03-REQ-101.9)
        } else {
            self.lists_again();
        }
        self.came = Some(Came(told));
    }

    /// A place that is refused: beside its field, or in a notice (E03-REQ-104.6, 104.7, 104.17, 104.19).
    fn refused(&mut self, look: &Look, form: Option<Box<Form>>, says: Notice) {
        let mut told = Vec::new();
        let mut is_first = false;
        self.over = match form {
            Some(mut form) => {
                form.set_problems(&[Problem {
                    level: Level::Error,
                    text: says.text,
                    fields: vec![0],
                }]);
                Over::Place(form)
            }
            None => {
                told.push(says);
                is_first = self.searches.borrow_mut().refuses(&look.place);
                Over::Nothing
            }
        };
        if is_first {
            self.lists(|does| *does == Does::Searches);
        } else {
            self.lists_again();
        }
        self.came = Some(Came(told));
    }

    /// The data of a found device (E03-REQ-106).
    pub(super) fn shows(&mut self, at: usize) -> Act {
        let page = self.searches.borrow().devices().get(at).map(found::page);
        match page {
            Some(Ok((page, connects))) => self.over = Over::Found(page, connects, at),
            Some(Err(error)) => {
                let error = failed(&Error::from_unit(&error), &self.known.borrow().data);
                return Act::Tells(error);
            }
            None => return Act::Ignored,
        }
        Act::Going
    }

    /// Connects to a found device, as to an address that is typed (E03-REQ-106.4, 106.5).
    pub(super) fn connects_to(&mut self, at: usize) -> Act {
        let address = self.searches.borrow().devices().get(at).map(found::address);
        self.over = Over::Nothing;
        match address {
            Some(address) => self.connects(&address, None, Way::Found(at)),
            None => Act::Going,
        }
    }
}
