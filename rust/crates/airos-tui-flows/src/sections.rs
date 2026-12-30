//! The live sections (AD-52): Status, Graphs, Alignment and airView. Each is a step of `live`'s loop,
//! with the requests of the Python's screen and at its rate, until it is left or the antenna refuses
//! its login.
//!
//! What Graphs asks first, which station is the other end, is part of its loop: its first step. What
//! another section asks or says before its own, such as the station to align with, is its caller's.

use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_airview::port::session::AirviewSession;
use airos_tui_device_graphs::port::graphs::LinkGraphs;
use airos_tui_device_status::port::value::{Fields, part, text};
use airos_tui_device_tools::port::align::{align_link, align_text};
use airos_tui_io::error::{Error, of_unit};
use serde_json::Value;

use crate::asking::Asking;
use crate::live::{Data, Ends, Other, Step, Then, is_final};
use crate::look::{charts, look, others};
use crate::prompt::{Choice, Prompt as _};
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

    /// `graphs_screen`: the graphs of airOS 8's main page, of this device and of the other end. Its
    /// first status says who that is, and does not count for them; the next one is asked at once. While
    /// nobody answers the first one, it is asked for again each second. (The Python goes back to its
    /// menu: `docs/design.md`.) It ends with an Esc in its question.
    pub fn read_graphs(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        self.reading(asking, |reads| {
            let mut drawn: Option<(Arc<Ends>, Arc<LinkGraphs>)> = None;
            asking.repeat(&mut || {
                let (when, got) = reads.status();
                let step = |got, then| Ok(Some(Step { when, got, then }));
                let status = match got {
                    Ok(status) => status,
                    Err(error) => return step(Err(error), Then::FromStart(EVERY)),
                };
                let Some((of, graphs)) = &mut drawn else {
                    let Some(of) = ends(&status, reads)? else {
                        return Ok(None);
                    };
                    let of = Arc::new(of);
                    drawn = Some((Arc::clone(&of), Arc::default()));
                    let graphs = None;
                    let got = Data::Graphs { status, of, graphs };
                    return step(Ok(got), Then::FromStart(0.0));
                };
                // (a copy, while the interface still has the last one)
                reads.made(Arc::make_mut(graphs).feed(&status))?;
                // (as the interface draws them)
                reads.made(charts(graphs, of))?;
                let (of, graphs) = (Arc::clone(of), Some(Arc::clone(graphs)));
                let got = Data::Graphs { status, of, graphs };
                step(Ok(got), Then::FromStart(EVERY))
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

/// Whose graphs a status asks for: with several stations, the user says which one is the other end. None
/// if they do not.
fn ends(status: &Fields, reads: &mut Reads<'_>) -> Result<Option<Ends>, Error> {
    let mode = reads.made(part(status, "wireless").map(|wireless| text(wireless, "mode")))?;
    let mut all = reads.made(others(status))?;
    let at = if all.len() > 1 {
        let Some(at) = which(&all, reads.asking) else {
            return Ok(None);
        };
        at
    } else {
        0
    };
    Ok(Some(Ends {
        other: (at < all.len()).then(|| all.swap_remove(at)),
        average: mode == "ap-ptmp",
    }))
}

/// Asks which of those stations is the other end: every one, where the Python has the first 40
/// (`docs/design.md`).
fn which(all: &[Other], asking: &Asking<'_>) -> Option<usize> {
    let row = |other: &Other| {
        let name = Some(other.name.as_str()).filter(|name| !name.is_empty());
        format!("{}  {}", name.unwrap_or("?"), py::py_str(&other.mac))
    };
    asking.choose(Choice {
        title: tr("Graphs", &[]),
        text: tr("Which station, as the other end?", &[]),
        rows: all.iter().map(row).collect(),
        focus: 0,
        filtered: false,
    })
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
