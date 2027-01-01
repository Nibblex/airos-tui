//! What comes from the session's thread, and a panic of the interface: what each one does to what
//! it holds.

use airos_tui_flows::channel::{Connected, End, Question, What};
use airos_tui_flows::notices::{failed, panicked};
use airos_tui_flows::prompt;
use airos_tui_io::error::{Error, Refusal};

use super::{After, App, Counted, Over, Told, no_antenna};
use crate::app::link::{Got, Kind, Standing};
use crate::app::section::Gives;
use crate::ui::asked::Asked;
use crate::ui::bar::Bar;
use crate::ui::notice::notice;
use crate::ui::panel::Panel;
use crate::ui::progress::Progress;

impl App {
    pub(in crate::app) fn takes(&mut self, got: Got) {
        match got {
            Got::What(what) => self.shows(what),
            Got::Ended(kind, standing, end) => self.ended(kind, standing, end),
            Got::Over => self.no_session(),
            Got::Gone => {
                self.says(panicked(&self.data));
                self.no_session();
            }
        }
    }

    fn shows(&mut self, what: What) {
        match what {
            What::Refused => return self.owner.refused(),
            // (what the interface holds of the session)
            What::Snapshot(snapshot) => {
                self.snapshot = Some(snapshot.clone());
                if let Some(groups) = self.owner.panel_of(&snapshot) {
                    self.panel.set_groups(groups); // (E03-REQ-121.10)
                    self.changed = true;
                }
                // (what it changes of a section, its `tick` says)
                return self.section.takes(Gives::Snapshot(snapshot));
            }
            What::Connected(connected) => {
                self.bar = bar(&connected);
                self.antenna = Some(connected);
                self.arrives();
            }
            What::Question(question) => self.asks(question),
            What::Progress(progress, _) => self.goes(progress),
            What::Reading(reading) => self.gives(Gives::Reading(reading)),
            What::Failure(failure) => {
                let refused = matches!(&failure.error, Error::Auth { which, .. }
                    if *which == Refusal::Refused);
                let said = (failure.ends && refused).then(|| failed(&failure.error, &self.data));
                self.gives(Gives::Failure(failure));
                if let Some(said) = said {
                    self.says(said); // (E03-REQ-93.3)
                }
            }
            What::Over => self.gives(Gives::Over),
            What::Data(data) => self.gives(Gives::Data(data)),
            What::Ended(_) => {} // (`Got::Ended`)
        }
        self.changed = true;
    }

    /// What a command read goes to its section, which no progress covers any more (E03-REQ-49.19).
    fn gives(&mut self, gives: Gives) {
        self.progress = None;
        self.section.takes(gives);
    }

    /// Opens a question, with the focus (E03-REQ-49.24).
    fn asks(&mut self, question: Question) {
        self.keeps_form(); // (this one may come in the turn of the last one's answer)
        let form = matches!(question, Question::Fill(..)).then(|| self.form.take());
        self.question = Some(Asked::new(question, form.flatten()));
        self.asked_seen = false;
        self.frame.close_help();
        self.frame.to_content();
        self.section.takes(Gives::Asked);
    }

    /// Closes the question. The next round of its form has what was typed in it (E03-REQ-49.13).
    pub(super) fn keeps_form(&mut self) {
        let form = self.question.take().and_then(Asked::into_form);
        self.form = form.or_else(|| self.form.take());
    }

    /// Shows what is under way. One that comes with the same text goes on counting its seconds.
    fn goes(&mut self, progress: prompt::Progress) {
        let last = self.progress.take();
        if last.is_none() {
            self.frame.close_help();
        }
        let seen = last.as_ref().is_some_and(|last| last.seen);
        let last = last.filter(|last| last.progress.doing == progress.doing);
        let since = last.map_or_else(|| self.clock.monotonic(), |last| last.since);
        let progress = Progress {
            doing: progress.doing,
            done: progress.done,
            seconds: 0,
            stoppable: progress.stoppable,
        };
        let mut shown = Counted {
            progress,
            since,
            seen,
        };
        shown.tick(self.clock.monotonic());
        self.progress = Some(shown);
    }

    /// Shows a notice over everything else.
    pub(super) fn says(&mut self, said: prompt::Notice) {
        self.notices.push_back(Told {
            notice: notice(said.title, said.text),
            slip: false,
            seen: false,
        });
        self.frame.close_help();
        self.changed = true;
    }

    /// It panicked: the first time it says so, once while that notice is open, and the second one
    /// it ends (E03-REQ-91.4, 92).
    pub(in crate::app) fn slipped(&mut self) {
        if self.panicked {
            self.over = Some(Over::Panicked);
            return;
        }
        self.panicked = true;
        self.changed = true;
        if self.notices.iter().any(|told| told.slip) {
            return;
        }
        self.says(panicked(&self.data));
        self.notices.rotate_right(1); // (over the others)
        if let Some(told) = self.notices.front_mut() {
            told.slip = true;
        }
    }

    fn ended(&mut self, kind: Kind, standing: Standing, end: End) {
        let left = standing == Standing::Left;
        if !left {
            self.closes();
            self.changed = true;
        }
        // (of one that was left, only what is the program's: E03-REQ-88.3)
        match &end {
            End::Panicked => self.says(panicked(&self.data)),
            End::Failed(error) if !left || matches!(error, Error::Bug { .. }) => {
                self.says(failed(error, &self.data));
            }
            _ => {}
        }
        match (kind, end) {
            (Kind::Connect, End::Stay) => {
                self.connected = true;
                if self.panel.sections().is_empty() {
                    self.arrives(); // (where its `Connected` was lost in a panic)
                }
                if let Some(to) = &self.antenna {
                    self.owner.connected(to);
                }
                if standing == Standing::Live {
                    self.enters(); // (E03-REQ-116)
                } else {
                    self.disconnects(); // (E03-REQ-90.4)
                }
            }
            // (from one that was stopped, the session goes on: as E03-REQ-90.4)
            (Kind::Other, End::Switch(address)) if standing == Standing::Live => {
                let to = self.owner.connect_to(&address);
                self.then(After::Connect(to));
            }
            (Kind::Other, end) if !left => {
                self.section.takes(Gives::Ended(end));
                if self.section.is_over() {
                    self.goes_out(); // (under its notice, if it has one)
                }
            }
            _ => {}
        }
    }

    /// The login is done: the panel, and its first section, which is entered once there is a session
    /// (E03-REQ-116.1).
    fn arrives(&mut self) {
        self.panel = Panel::new(self.owner.panel(self.antenna.as_ref()));
        self.frame.hide_panel(false);
        self.frame.to_content();
        let first = self.owner.section(self.panel.focus());
        self.stands(first);
    }

    /// No session: the owner's start, and what waited for it.
    pub(super) fn no_session(&mut self) {
        self.closes();
        self.parting = None;
        self.connected = false;
        self.antenna = None;
        self.snapshot = None;
        self.panel = Panel::default();
        self.bar = no_antenna();
        self.frame.hide_panel(true);
        let start = self.owner.start();
        self.stands(start);
        self.enters();
        self.goes_on();
    }
}

/// What the bar shows of an antenna.
fn bar(of: &Connected) -> Bar {
    let firmware = if of.firmware.is_empty() {
        String::new()
    } else {
        format!("airOS {}", of.firmware)
    };
    Bar {
        device: of.name.clone(),
        model: of.model.clone(),
        firmware,
        address: of.address.clone(),
        signal: None,
    }
}
