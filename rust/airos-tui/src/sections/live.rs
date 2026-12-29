//! The state of a live section (E03-REQ-58.3, 137 to 139.4), with no drawing: whether its data are the
//! antenna's of now, and what is said over them if they are not. It counts on the owner's clock from the
//! last answer of any kind, or from when the section was entered.

use airos_tui_flows::live::Failure;
use airos_tui_io::error::{Error, Refusal};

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

/// What the last read that failed was.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Trouble {
    NoAnswer,
    Said(String),
}

#[derive(Clone, Debug, Default)]
pub struct Live {
    /// Whether the focus is in it.
    open: bool,
    /// Whether its readings ended.
    ended: bool,
    denied: bool,
    /// Whether the password is asked over it.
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

    /// The antenna gave a reading.
    pub fn answers(&mut self, now: f64) {
        self.answered = Some(now);
        self.trouble = None;
    }

    /// A read failed.
    pub fn fails(&mut self, failure: &Failure, now: f64) {
        let refused =
            matches!(&failure.error, Error::Auth { which, .. } if *which == Refusal::Refused);
        self.denied |= failure.ends && refused;
        self.ended |= failure.ends;
        self.trouble = Some(if matches!(failure.error, Error::Io { .. }) {
            Trouble::NoAnswer
        } else {
            self.answered = Some(now);
            Trouble::Said(failure.error.to_string())
        });
    }

    /// Its readings are over.
    pub fn ends(&mut self) {
        self.ended = true;
    }

    /// The password is asked over it.
    pub fn asks(&mut self) {
        self.asking = true;
    }

    /// That was answered: the seconds with the box open do not count (E03-REQ-139.4).
    pub fn goes_on(&mut self, now: f64) {
        self.asking = false;
        self.since = now;
        self.answered = None;
        self.trouble = None;
    }

    /// `asked` is when the data that it shows were asked for.
    pub fn state(&self, now: f64, asked: Option<f64>) -> State {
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
