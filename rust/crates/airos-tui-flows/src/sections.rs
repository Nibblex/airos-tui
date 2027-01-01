//! The live sections (AD-52): Status, Graphs, Alignment and airView. Each is a step of `live`'s loop,
//! with the requests of the Python's screen and at its rate, until it is left or the antenna refuses
//! its login.
//!
//! What a section reads or asks before its own is part of its loop, as its first step: which station is
//! the other end in Graphs, which one to align with in Alignment, and whether airView runs.

use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_airview::port::session::{
    AIRVIEW_VIEWS, AirviewSession, airview_off_text, airview_running,
};
use airos_tui_device_graphs::port::graphs::LinkGraphs;
use airos_tui_device_status::port::value::{Fields, part, text};
use airos_tui_device_tools::port::align::{align_link, align_text};
use airos_tui_io::error::Error;
use serde_json::Value;

use crate::asking::Asking;
use crate::live::{AirView, Aligned, Data, Ends, Other, Step, Then, is_final};
use crate::look::{alignment, candidates, charts, is_ap, look, others, view};
use crate::prompt::{Choice, Prompt as _};
use crate::session::{Reads, Session, slip};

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
                    let Some(of) = whose(&status, reads)? else {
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

    /// `align_antenna`: the signals of a link. On airOS 8, its first status says which stations there
    /// are, as in Graphs, and does not count for the best signals; the next one is asked at once. It ends
    /// with an Esc in its question.
    pub fn read_alignment(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        let (flavor, chooses) = match self.device.flavor {
            Some(Flavor::V8) => ("v8", true),
            _ => ("v6", false),
        };
        self.reading(asking, |reads| {
            let mut with = (!chooses).then_some(With::TheFirst);
            let mut best = Fields::new();
            asking.repeat(&mut || {
                let (when, got) = reads.status();
                let step = |got, then| Ok(Some(Step { when, got, then }));
                let Some(with) = &with else {
                    let status = match got {
                        Ok(status) => status,
                        Err(error) => return step(Err(error), Then::FromStart(EVERY)),
                    };
                    with = station(&status, reads)?;
                    if with.is_none() {
                        return Ok(None);
                    }
                    let aligned = None;
                    let got = Data::Alignment { status, aligned };
                    return step(Ok(got), Then::FromStart(0.0));
                };
                let status = match got {
                    Ok(status) => status,
                    Err(error) => return step(Err(error), Then::FromEnd(EVERY)),
                };
                let link = reads.made(align_link(&status, flavor, with.mac()))?;
                let link = link.and_then(|link| link.as_object().cloned());
                // (for the bests, which it keeps)
                reads.made(align_text(link.as_ref(), &mut best))?;
                let best = best.clone();
                let aligned = Aligned { link, best };
                // (as the interface draws it)
                reads.made(alignment(&aligned))?;
                let aligned = Some(aligned);
                step(
                    Ok(Data::Alignment { status, aligned }),
                    Then::FromEnd(EVERY),
                )
            })
        })?;
        Ok(())
    }

    /// `airview_tool`: its four views, which share one reading. Its first status says whether it runs:
    /// if it does not, it gives why, and it is over. While nobody answers that one, it is asked for again
    /// each second. (The Python goes back to its menu: `docs/design.md`.)
    pub fn read_airview(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        self.reading(asking, |reads| {
            let mut airing: Option<Airing> = None;
            asking.repeat(&mut || {
                if let Some(airing) = &mut airing {
                    return airing.step(reads).map(Some);
                }
                let (when, got) = reads.status();
                let step = |got, then| Ok(Some(Step { when, got, then }));
                let status = match got {
                    Ok(status) => status,
                    Err(error) => return step(Err(error), Then::FromStart(EVERY)),
                };
                if !reads.made(airview_running(&status))? {
                    let why = reads.made(airview_off_text(&status))?;
                    return step(Ok(Data::AirView(AirView::Off(why))), Then::Over);
                }
                airing = Some(Airing {
                    session: AirviewSession::new(Fields::clone(&status)),
                    has_status: false,
                });
                let runs = Data::AirView(AirView::Runs(status));
                step(Ok(runs), Then::FromStart(0.0))
            })
        })?;
        Ok(())
    }
}

/// Whose graphs a status asks for: with several stations, the user says which one is the other end. None
/// if they do not.
fn whose(status: &Fields, reads: &mut Reads<'_>) -> Result<Option<Ends>, Error> {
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

/// The station that Alignment aligns with.
enum With {
    /// The one with that MAC.
    Mac(String),
    /// The first one of each status.
    TheFirst,
}

impl With {
    /// As `align_link` takes it.
    fn mac(&self) -> Option<&str> {
        match self {
            Self::Mac(mac) => Some(mac),
            Self::TheFirst => None,
        }
    }
}

/// Which one a status asks for: of several, the one that the user chooses; and an access point's only
/// one: if it goes and another one comes, that is not its signal. None if the user does not choose.
fn station(status: &Fields, reads: &mut Reads<'_>) -> Result<Option<With>, Error> {
    let mut all = reads.made(candidates(status))?;
    let at = if all.len() > 1 {
        let chosen = reads.asking.choose(Choice {
            title: tr("Antenna alignment", &[]),
            text: tr("The link to align:", &[]),
            rows: all.iter().map(|one| one.row.clone()).collect(),
            focus: 0,
            filtered: false,
        });
        let Some(at) = chosen else {
            return Ok(None);
        };
        at
    } else if reads.made(is_ap(status))? {
        0
    } else {
        all.len()
    };
    let chosen = (at < all.len()).then(|| With::Mac(all.swap_remove(at).mac));
    Ok(Some(chosen.unwrap_or(With::TheFirst)))
}

/// The columns and the rows that the views of airView are tried for: what a unit refuses of a spectrum,
/// it refuses at any size.
const TRIED: (usize, usize) = (80, 24);

/// airView, once it runs.
struct Airing {
    session: AirviewSession,
    /// Whether it has just read the status of this step, whose spectrum comes next.
    has_status: bool,
}

impl Airing {
    /// `AirviewSession.step`, a request each time, so that each answer is known as it comes: the status,
    /// when it is due, and at once the spectrum, with no other look at the clock.
    fn step(&mut self, reads: &mut Reads<'_>) -> Result<Step, Error> {
        let now = reads.asking.clock().monotonic();
        if !std::mem::take(&mut self.has_status) && self.session.wants_status(now) {
            return Ok(self.status(reads));
        }
        self.spectrum(reads)
    }

    fn status(&mut self, reads: &mut Reads<'_>) -> Step {
        let (when, got) = reads.status();
        let got = match got {
            Err(error) if is_final(&error) => return ends(when, error),
            got => got, // (with none, the last one that it had)
        };
        let status = got.as_deref().ok().cloned();
        self.session.give_status(when, status);
        self.has_status = true;
        Step {
            when,
            got: Ok(Data::AirView(AirView::Status(got))),
            then: Then::FromStart(0.0),
        }
    }

    fn spectrum(&mut self, reads: &mut Reads<'_>) -> Result<Step, Error> {
        let session = &mut self.session;
        let (when, got) = reads.ask(|device| device.airview_data());
        let took = reads.asking.clock().monotonic() - when;
        let got = match got {
            Err(error) if is_final(&error) => return Ok(ends(when, error)),
            got => got.map(Value::Object),
        };
        let read = got.as_ref().map_err(ToString::to_string);
        session.give_read(read).map_err(|text| slip(&text))?;
        let blocked = session.blocked.is_some();
        let failed = session.error.as_ref().filter(|_| !blocked);
        let got = match (got, failed) {
            // (nobody is there: the message of before, if there was one, is old too)
            (Err(error @ Error::Io { .. }), _) => Err(error),
            // (that of the request, or of a spectrum of another shape)
            (got, Some(text)) => Err(got.err().unwrap_or_else(|| Error::AirOS(text.clone()))),
            (_, None) => {
                // (as the interface draws it)
                let ((columns, rows), now) = (TRIED, reads.asking.clock().now());
                for name in AIRVIEW_VIEWS {
                    view(session, name, columns, rows, now).map_err(|text| slip(&text))?;
                }
                Ok(Data::AirView(AirView::Views(Box::new(session.clone()))))
            }
        };
        if !blocked {
            // (each drawing of the waveform shows the next frame, and the Python draws once a step)
            session.model.instant_frame();
        }
        // (from when its read ended, as its web: what was worked out since then is not in that wait)
        let then = Then::FromStart(took + session.interval);
        Ok(Step { when, got, then })
    }
}

/// The step that an error ends the readings with.
fn ends(when: f64, error: Error) -> Step {
    let (got, then) = (Err(error), Then::Over);
    Step { when, got, then }
}
