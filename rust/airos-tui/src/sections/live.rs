//! The state of a live section (E03-REQ-58.3, 137 to 139.4), for Status, Graphs, Alignment and airView:
//! whether its data are the antenna's of now, and what is said over them if they are not. It counts on the
//! owner's clock from the last answer of any kind, or from when the section was entered.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::live::Failure;
use airos_tui_io::error::{Error, Refusal};

use crate::app::section::Gives;
use crate::ui::said::Said;

/// The seconds with no answer from which the data are old, and it is said.
const SILENT: f64 = 3.0;

/// What is said over the data, and whether they are old.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// The last answer's.
    Fresh,
    /// Old, with nothing to say of it.
    Old,
    /// Nobody answers, for those seconds.
    Silent(u64),
    /// The last answer was an error, with that text.
    Said(String),
    /// The antenna refused the password: nothing more is asked until it is entered again.
    Denied,
}

impl State {
    /// What is said over the data.
    fn said(&self) -> Option<String> {
        match self {
            Self::Fresh | Self::Old => None,
            Self::Silent(seconds) => {
                let seconds = seconds.to_string();
                Some(tr(
                    "No answer for {seconds} s. Still trying.",
                    &[("seconds", Arg::Str(&seconds))],
                ))
            }
            Self::Said(text) => Some(text.clone()),
            Self::Denied => Some(tr("Access denied", &[])),
        }
    }
}

/// "{seconds} s ago", or "{minutes} min ago" from a minute on (E03-REQ-120.3, 120.6).
pub fn age(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;
    if seconds < 60 {
        let seconds = seconds.to_string();
        return tr("{seconds} s ago", &[("seconds", Arg::Str(&seconds))]);
    }
    let minutes = (seconds / 60).to_string();
    tr("{minutes} min ago", &[("minutes", Arg::Str(&minutes))])
}

/// What the last read that failed was.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Trouble {
    NoAnswer,
    Said(String),
}

/// Whether that error is that nobody answered.
fn is_silence(error: &Error) -> bool {
    matches!(error, Error::Io { .. })
}

#[derive(Clone, Debug, Default)]
pub struct Live {
    /// Whether the focus is in it.
    open: bool,
    /// Whether its readings ended.
    ended: bool,
    denied: bool,
    /// Whether the password, or which station, is asked over it.
    asking: bool,
    /// When it was entered, or that box closed.
    since: f64,
    /// The last answer since then.
    answered: Option<f64>,
    trouble: Option<Trouble>,
}

impl Live {
    pub fn enters(&mut self, now: f64) {
        *self = Self {
            open: true,
            since: now,
            ..Self::default()
        };
    }

    pub fn leaves(&mut self) {
        *self = Self::default();
    }

    /// What its command gave, but for its readings, which the section looks at first: `answers`.
    pub fn takes(&mut self, gives: &Gives, now: f64) {
        match gives {
            Gives::Failure(failure) => self.fails(failure, now),
            Gives::Asked => self.asks(),
            Gives::Answered => self.goes_on(now),
            Gives::Over | Gives::Ended(_) => self.ends(),
            Gives::Snapshot(_) | Gives::Reading(_) | Gives::Data(_) => {}
        }
    }

    /// Whether its readings ended.
    pub fn is_over(&self) -> bool {
        self.ended
    }

    /// Says in `over` the state of its data, which were asked at `asked`: that state, and whether what is
    /// drawn changed.
    pub fn says(&self, over: &mut Said, now: f64, asked: Option<f64>) -> (State, bool) {
        let state = self.state(now, asked);
        let muted = state != State::Fresh && asked.is_some();
        let said = Said {
            text: state.said(),
            age: asked.filter(|_| muted).map(|asked| age(now - asked)),
            muted,
        };
        let changed = *over != said;
        *over = said;
        (state, changed)
    }

    /// The antenna gave a reading.
    pub fn answers(&mut self, now: f64) {
        self.answered = Some(now);
        self.trouble = None;
    }

    /// It answered what comes before the data, with that error or with none: it is there, but the last
    /// error of the data themselves is still said (E03-REQ-138.11).
    pub fn hears(&mut self, error: Option<&Error>, now: f64) {
        if error.is_some_and(is_silence) {
            return;
        }
        self.answered = Some(now);
        self.trouble = self.trouble.take().filter(|t| *t != Trouble::NoAnswer);
    }

    /// A read failed.
    fn fails(&mut self, failure: &Failure, now: f64) {
        let refused =
            matches!(&failure.error, Error::Auth { which, .. } if *which == Refusal::Refused);
        self.denied |= failure.ends && refused;
        self.ended |= failure.ends;
        self.trouble = Some(if is_silence(&failure.error) {
            Trouble::NoAnswer
        } else {
            self.answered = Some(now);
            Trouble::Said(failure.error.to_string())
        });
    }

    /// Its readings are over.
    fn ends(&mut self) {
        self.ended = true;
    }

    /// Something is asked over it: the password, or which station.
    fn asks(&mut self) {
        self.asking = true;
    }

    /// That was answered: the seconds with the box open do not count (E03-REQ-139.4).
    fn goes_on(&mut self, now: f64) {
        self.asking = false;
        self.since = now;
        self.answered = None;
        self.trouble = None;
    }

    /// `asked` is when the data that it shows were asked for.
    fn state(&self, now: f64, asked: Option<f64>) -> State {
        if !self.open {
            return State::Old;
        }
        if self.denied {
            return State::Denied;
        }
        if self.ended {
            return State::Old;
        }
        let silent = (now - self.answered.unwrap_or(self.since)).max(0.0);
        let old = silent >= SILENT;
        // (the data that it opened with)
        let before = |asked: f64| self.answered.is_none() && self.since - asked >= SILENT;
        if self.asking {
            // (nothing is asked meanwhile: E03-REQ-139.1)
            let old = old || asked.is_some_and(before);
            return if old { State::Old } else { State::Fresh };
        }
        match &self.trouble {
            Some(Trouble::Said(text)) if !old => State::Said(text.clone()),
            Some(Trouble::NoAnswer) => State::Silent((silent as u64).max(1)),
            _ if old => State::Silent(silent as u64),
            _ if asked.is_some_and(before) => State::Old,
            _ => State::Fresh,
        }
    }
}
