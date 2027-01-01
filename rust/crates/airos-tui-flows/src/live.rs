//! What a reading that repeats gives (C18): the live sections, the web's tools, and a decision that
//! reads while it is open. Each has the `Clock`'s time when it was asked, as `Clock::monotonic` gives
//! it: `now` can go back.
//!
//! `repeat` is the one loop of the live sections and of the tools that ask again (AD-52). It knows
//! nothing of what it reads: a section gives it a step, which says what it read and when the next one
//! starts.

use std::sync::Arc;

use airos_tui_core_config::port::py;
use airos_tui_device_airview::port::session::AirviewSession;
use airos_tui_device_graphs::port::graphs::LinkGraphs;
use airos_tui_device_stations::port::stations::Station;
use airos_tui_device_status::port::rows::Group;
use airos_tui_device_status::port::value::Fields;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::error::{Error, Refusal};
use serde_json::Value;

/// What was read. Each section adds its own.
#[derive(Clone)]
pub enum Data {
    /// `status.cgi`'s.
    Status(Arc<Fields>),
    /// The stations, from two status a second apart.
    Stations {
        stations: Vec<Listed>,
        /// Whether the second one says that it is an access point.
        is_ap: bool,
        /// When the second one was asked.
        when: f64,
    },
    /// The status, and the graphs with every one since the section was entered, but for its first one,
    /// which says whose they are and has none.
    Graphs {
        status: Arc<Fields>,
        of: Arc<Ends>,
        graphs: Option<Arc<LinkGraphs>>,
    },
    /// The status, and the signals of the link that is aligned, but for airOS 8's first status, which
    /// says which stations there are and has none.
    Alignment {
        status: Arc<Fields>,
        aligned: Option<Aligned>,
    },
    AirView(AirView),
    /// The access points of the site survey (`survey_aps`), the strongest first.
    AccessPoints(Vec<Fields>),
    /// What the antenna's Device Discovery found, by their addresses.
    Devices(Vec<Device>),
    /// Every reply so far, as `ping_text` takes them.
    Ping(Vec<Arc<Fields>>),
    /// Every hop so far, as `trace_text` takes them.
    Traceroute(Vec<Arc<Fields>>),
    SpeedTest(Figures),
}

/// A station of `station_rows`, with the groups of its `station_text`, in the language in use.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub station: Station,
    pub groups: Vec<Group>,
}

/// Whose graphs are shown, as the first status said it: this device's and, with a station, the other
/// end's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ends {
    pub other: Option<Other>,
    /// Whether this device's capacity is the average one, as on an access point in PtMP.
    pub average: bool,
}

/// A station with a MAC, which can be the other end.
#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    /// Its MAC, as the status has it.
    pub mac: Value,
    /// Its name, or empty.
    pub name: String,
}

impl Other {
    /// Its name, or its MAC.
    pub fn title(&self) -> String {
        if self.name.is_empty() {
            py::py_str(&self.mac)
        } else {
            self.name.clone()
        }
    }
}

/// The link of a status with the station that is aligned.
#[derive(Clone, Debug, PartialEq)]
pub struct Aligned {
    /// What `align_link` gives of it; none with no link.
    pub link: Option<Fields>,
    /// The best signal of each side since the section was entered, as `align_text` keeps it.
    pub best: Fields,
}

/// What an answer says of airView.
#[derive(Clone)]
pub enum AirView {
    /// Its first status: it runs, and its reads come.
    Runs(Arc<Fields>),
    /// Its first status: it does not run, and why, in the language in use. Nothing more is read.
    Off(String),
    /// A status before a spectrum, or why there is none: its session goes on with the last one.
    Status(Result<Arc<Fields>, Error>),
    /// A spectrum: its four views, or its message over them. A copy, as `airview_text` changes what it
    /// draws.
    Views(Box<AirviewSession>),
}

/// A device that the antenna found.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub fields: Fields,
    /// Whether it is this session's antenna, which answers too.
    pub this: bool,
}

/// The speed test's figures, as `speedtest_text` takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct Figures {
    pub values: Fields,
    /// A key of `SPEEDTEST_DIRECTIONS`.
    pub direction: String,
    /// The shortest ping so far, in ms.
    pub ping: Option<f64>,
    /// Since the antenna took the start, up to the time asked for.
    pub elapsed_ms: f64,
}

pub struct Reading {
    pub data: Data,
    pub when: f64,
}

/// A read that failed.
pub struct Failure {
    pub error: Error,
    pub when: f64,
    /// Whether it ends the readings.
    pub ends: bool,
}

/// What the loop gives.
pub(crate) enum Gives {
    Reading(Reading),
    Failure(Failure),
    /// The readings are done.
    Over,
}

/// One read of the loop, or those that go together.
pub(crate) struct Step {
    /// When it was asked.
    pub when: f64,
    pub got: Result<Data, Error>,
    pub then: Then,
}

/// What comes after a step.
pub(crate) enum Then {
    /// Another one, those seconds after this one was asked, or at once if that is late.
    FromStart(f64),
    /// Another one, those seconds after this one ended.
    FromEnd(f64),
    /// Nothing: it is done, or its error ends it.
    Over,
}

/// How the loop ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    Over,
    Stopped,
    /// After a `Failure` that says so.
    Failed,
}

/// Whether the antenna refused a login, and not a request after a good one.
pub(crate) fn is_refused(error: &Error) -> bool {
    let refused = Refusal::Refused;
    matches!(error, Error::Auth { which, .. } if *which == refused)
}

/// Whether an error ends the loop, whatever the step says: the antenna refused the login, after the
/// question of the password (AD-49), or it is a slip of the program.
pub(crate) fn is_final(error: &Error) -> bool {
    is_refused(error) || matches!(error, Error::Bug { .. })
}

/// Reads until a step is over or fails for good, or `stop` is set: then the read under way still gives
/// what it gets. A step gives none if what it asked the user was not answered.
///
/// A refused login is a `Failure` that ends it (`is_final`). A slip is no `Failure`: it is this
/// function's error, as are those of a step itself, which come from no request.
pub(crate) fn repeat(
    clock: &dyn Clock,
    stop: &Stop,
    gives: &mut dyn FnMut(Gives),
    step: &mut dyn FnMut() -> Result<Option<Step>, Error>,
) -> Result<Ending, Error> {
    while !stop.is_set() {
        let Some(Step { when, got, then }) = step()? else {
            break;
        };
        match got {
            Ok(data) => gives(Gives::Reading(Reading { data, when })),
            Err(slip @ Error::Bug { .. }) => return Err(slip),
            Err(error) => {
                let ends = matches!(then, Then::Over) || is_refused(&error);
                gives(Gives::Failure(Failure { error, when, ends }));
                if ends {
                    return Ok(Ending::Failed);
                }
            }
        }
        let wait = match then {
            Then::FromStart(seconds) => when + seconds - clock.monotonic(),
            Then::FromEnd(seconds) => seconds,
            Then::Over => {
                gives(Gives::Over);
                return Ok(Ending::Over);
            }
        };
        clock.sleep(wait, stop);
    }
    Ok(Ending::Stopped)
}
