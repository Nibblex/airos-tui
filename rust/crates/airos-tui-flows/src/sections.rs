//! The live sections (AD-52): Status, Graphs, Alignment and airView. Each is a step of `live`'s loop,
//! with the requests of the Python's screen and at its rate, until it is left or the antenna refuses
//! its login.
//!
//! What a section asks or says before its loop, such as the station to align with, is its caller's.

use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_device_airview::port::session::AirviewSession;
use airos_tui_device_graphs::port::graphs::LinkGraphs;
use airos_tui_device_status::port::value::Fields;
use airos_tui_device_tools::port::align::{align_link, align_text};
use airos_tui_io::error::{Error, of_unit};
use serde_json::Value;

use crate::asking::Asking;
use crate::live::{Data, Step, Then, is_final};
use crate::look::look;
use crate::session::{Reads, Session};

/// The seconds between two reads of the status: from the start of one, or from its end in Alignment.
const EVERY: f64 = 1.0;

impl Session {
    /// Status. It starts with the last status that the session has, whichever section read it, and
    /// reads it again 1 s after that one was asked. (The Python reads it once: `docs/design.md`.) One
    /// that it cannot show ends it, and the next time it starts with a request.
    pub fn read_status(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        let of = self.snapshot();
        let mut asks_first = self.asks_first;
        let ended = self.reading(asking, |reads| {
            let had = (of.when, Ok(Arc::clone(&of.status)));
            let mut first = (!asks_first).then_some(had);
            asking.repeat(&mut || {
                let (when, got) = first.take().unwrap_or_else(|| reads.status());
                if let Ok(status) = &got {
                    // (as the interface draws it)
                    asks_first = true;
                    reads.made(look(status, &of))?;
                    asks_first = false;
                }
                Ok(Some(Step {
                    when,
                    got: got.map(Data::Status),
                    then: Then::FromStart(EVERY),
                }))
            })
        });
        self.asks_first = asks_first;
        ended.map(|_| ())
    }

    /// `graphs_screen`: the graphs of airOS 8's main page, of this device and of each station.
    pub fn read_graphs(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        self.reading(asking, |reads| {
            let mut graphs = Arc::<LinkGraphs>::default();
            asking.repeat(&mut || {
                let (when, got) = reads.status();
                if let Ok(status) = &got {
                    // (a copy, while the interface still has the last one)
                    reads.made(Arc::make_mut(&mut graphs).feed(status))?;
                }
                let with_graphs = |status| Data::Graphs {
                    status,
                    graphs: Arc::clone(&graphs),
                };
                Ok(Some(Step {
                    when,
                    got: got.map(with_graphs),
                    then: Then::FromStart(EVERY),
                }))
            })
        })?;
        Ok(())
    }

    /// `align_antenna`: the signals of the link with the station `mac`, or with the first one if none
    /// is given.
    pub fn read_alignment(&mut self, mac: Option<&str>, asking: &Asking<'_>) -> Result<(), Error> {
        let flavor = match self.device.flavor {
            Some(Flavor::V8) => "v8",
            _ => "v6",
        };
        self.reading(asking, |reads| {
            let mut best = Fields::new();
            asking.repeat(&mut || {
                let (when, got) = reads.status();
                let mut aligned = |status: Arc<Fields>| {
                    let link = reads.made(align_link(&status, flavor, mac))?;
                    let link = link.as_ref().and_then(Value::as_object);
                    // (for the bests alone, which it keeps: the interface draws)
                    reads.made(align_text(link, &mut best))?;
                    Ok::<_, Error>(Data::Alignment {
                        status,
                        link: link.cloned().map(Arc::new),
                        best: best.clone(),
                    })
                };
                let got = match got {
                    Ok(status) => Ok(aligned(status)?),
                    Err(error) => Err(error),
                };
                Ok(Some(Step {
                    when,
                    got,
                    then: Then::FromEnd(EVERY),
                }))
            })
        })?;
        Ok(())
    }

    /// `airview_tool`: its four views, which share one reading. `status` is the one that said that it
    /// runs.
    pub fn read_airview(&mut self, status: &Fields, asking: &Asking<'_>) -> Result<(), Error> {
        self.reading(asking, |reads| {
            let mut session = AirviewSession::new(status.clone());
            asking.repeat(&mut || airview_step(&mut session, reads))
        })?;
        Ok(())
    }
}

/// `AirviewSession.step`: the status, when it is due, and then the spectrum.
fn airview_step(
    session: &mut AirviewSession,
    reads: &mut Reads<'_>,
) -> Result<Option<Step>, Error> {
    let ends = |when, error| {
        let (got, then) = (Err(error), Then::Over);
        Ok(Some(Step { when, got, then }))
    };
    let mut beside = None;
    if session.wants_status(reads.asking.clock().monotonic()) {
        let (when, got) = reads.status();
        let status = match got {
            Err(error) if is_final(&error) => return ends(when, error),
            got => got.ok(), // (with none, the last one that it had)
        };
        session.give_status(when, status.as_deref().cloned());
        beside = status.map(|status| (status, when));
        if reads.asking.stopped() {
            return Ok(None); // (the Python still asks for the spectrum: `docs/design.md`)
        }
    }
    let (when, got) = reads.ask(|device| device.airview_data());
    let got = match got {
        Err(error) if is_final(&error) => return ends(when, error),
        got => got.map(Value::Object),
    };
    let read = got.as_ref().map_err(ToString::to_string);
    of_unit(session.give_read(read))?;
    let blocked = session.blocked.is_some();
    let failed = session.error.as_ref().filter(|_| !blocked);
    let got = match failed {
        // (that of the request, or of a spectrum of another shape)
        Some(text) => Err(got.err().unwrap_or_else(|| Error::AirOS(text.clone()))),
        None => Ok(Data::AirView {
            session: Box::new(session.clone()),
            status: beside,
        }),
    };
    if !blocked {
        // (each drawing of the waveform shows the next frame, and the Python draws once a step)
        session.model.instant_frame();
    }
    let then = Then::FromEnd(session.interval);
    Ok(Some(Step { when, got, then }))
}
