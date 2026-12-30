//! What the interface holds (AD-50, AD-51, C19): the window, the section that is open, the question,
//! the progress and the notices over it, and what waits for the last session to end. A key and an
//! event change it: `keys` has what each key does, and `came`, what each event; and `drawn` draws it.
//!
//! What is over what: a notice of a panic or of an error; then whether to disconnect; then the question
//! of a flow; then "Stopping…" or "Disconnecting…"; then the progress of the command; and then a box of
//! the section's own.

mod came;
mod drawn;
mod keys;

use std::collections::VecDeque;
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{Command, Connect, Connected, Snapshot};
use airos_tui_flows::notices::failed;
use airos_tui_io::clock::Clock;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::link::{Link, Starts, Waiting};
use super::section::{Came, Gives, Owner, Section, Sees};
use crate::ui::asked::Asked;
use crate::ui::bar::Bar;
use crate::ui::form::Form;
use crate::ui::frame::{Focus, Frame};
use crate::ui::notice::Confirmation;
use crate::ui::panel::Panel;
use crate::ui::progress::Progress;
use crate::ui::theme::Look;
use crate::ui::widget::{Draw, pressed};
use crate::version;

/// Ctrl+C, which in raw mode is a key.
pub(super) fn is_ctrl_c(event: &KeyEvent) -> bool {
    pressed(event).is_some_and(|(code, modifiers)| {
        matches!(code, KeyCode::Char('c' | 'C')) && modifiers.contains(KeyModifiers::CONTROL)
    })
}

/// How the interface ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// The user left it.
    Left,
    /// It panicked twice with no drawing between both.
    Panicked,
}

/// What is done once the last session ended: one thing, the last that was asked for.
enum After {
    Connect(Connect),
    Search(Box<dyn FnOnce()>),
    Leave,
}

/// A progress, with its seconds from when it came (E03-REQ-49.20).
struct Counted {
    progress: Progress,
    since: f64,
    /// Whether it has been in sight: the keys pressed before are not for it (E03-REQ-84.4).
    seen: bool,
}

impl Counted {
    /// Whether its seconds changed.
    fn tick(&mut self, now: f64) -> bool {
        let seconds = (now - self.since).max(0.0) as u64;
        std::mem::replace(&mut self.progress.seconds, seconds) != seconds
    }
}

/// A notice over everything else.
struct Told {
    notice: Confirmation,
    /// Whether it says that the interface panicked.
    slip: bool,
    /// As a progress'.
    seen: bool,
}

/// What has the keys, over the content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Top {
    Notice,
    Parting,
    Question,
    Waiting,
    Progress,
    Nothing,
}

/// The interface.
pub struct App {
    owner: Box<dyn Owner>,
    pub(super) link: Link,
    clock: Arc<dyn Clock>,
    data: DataDir,
    frame: Frame,
    bar: Bar,
    panel: Panel,
    section: Box<dyn Section>,
    /// Whether there is a session: its `Connect` ended with it.
    connected: bool,
    /// The antenna of that session, or of the one that is coming, from its login on.
    antenna: Option<Connected>,
    /// What it holds of the session.
    snapshot: Option<Snapshot>,
    /// Whether to disconnect, which Esc in the panel asks.
    parting: Option<Confirmation>,
    question: Option<Asked>,
    /// Whether that question has been in sight.
    asked_seen: bool,
    /// The last form of the command, which another round of it shows as it was typed.
    form: Option<Form>,
    progress: Option<Counted>,
    waiting: Option<(Waiting, Counted)>,
    notices: VecDeque<Told>,
    /// Whether something came to the section by itself, and was not in sight yet.
    came: bool,
    after: Option<After>,
    /// Whether there is something to draw.
    pub(super) changed: bool,
    /// Whether it panicked since the last drawing.
    pub(super) panicked: bool,
    pub(super) over: Option<Over>,
}

/// What the bar says with no antenna.
fn no_antenna() -> Bar {
    Bar {
        device: version::PROGRAM.to_owned(),
        signal: Some(tr("not connected", &[])),
        ..Bar::default()
    }
}

impl App {
    /// With no session, in `owner`'s start. `starts` starts a session's thread, and `data` is
    /// where the colors are kept and the reports go.
    pub fn new(
        mut owner: Box<dyn Owner>,
        starts: Starts,
        clock: Arc<dyn Clock>,
        look: Look,
        data: DataDir,
    ) -> Self {
        let mut frame = Frame::new(look, data.clone());
        frame.hide_panel(true);
        let mut new = Self {
            section: owner.start(),
            owner,
            link: Link::new(starts),
            clock,
            data,
            frame,
            bar: no_antenna(),
            panel: Panel::default(),
            connected: false,
            antenna: None,
            snapshot: None,
            parting: None,
            question: None,
            asked_seen: false,
            form: None,
            progress: None,
            waiting: None,
            notices: VecDeque::new(),
            came: false,
            after: None,
            changed: true,
            panicked: false,
            over: None,
        };
        new.enters();
        new
    }

    /// What it holds of the session.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// Whether there is a session.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Whether a session's thread is there: that of a session, or of a connection that goes on.
    pub fn is_busy(&self) -> bool {
        self.link.is_there()
    }

    fn top(&self) -> Top {
        if !self.notices.is_empty() {
            Top::Notice
        } else if self.parting.is_some() {
            Top::Parting
        } else if self.question.is_some() {
            Top::Question
        } else if self.waiting.is_some() {
            Top::Waiting
        } else if self.progress.is_some() {
            Top::Progress
        } else {
            Top::Nothing
        }
    }

    /// The box over the content: that of the top, but for a form of several fields.
    fn boxed(&self) -> Option<&dyn Draw> {
        match self.top() {
            Top::Notice => self.notices.front().map(|told| &told.notice as &dyn Draw),
            Top::Parting => self.parting.as_ref().map(|asks| asks as &dyn Draw),
            Top::Question => self.question.as_ref().and_then(Asked::boxed),
            Top::Waiting => {
                (self.waiting.as_ref()).map(|(_, box_of)| &box_of.progress as &dyn Draw)
            }
            Top::Progress => (self.progress.as_ref()).map(|box_of| &box_of.progress as &dyn Draw),
            Top::Nothing => self.section.boxed(),
        }
    }

    /// Whether the panel has the keys: also over a form in the content's place, which is no box.
    fn in_panel(&self) -> bool {
        self.frame.focus() == Focus::Panel && self.boxed().is_none()
    }

    fn typing(&self) -> bool {
        match self.top() {
            _ if self.in_panel() => false,
            Top::Question => self.question.as_ref().is_some_and(Asked::typing),
            Top::Nothing => self.section.typing(),
            _ => false,
        }
    }

    /// Whether a box that opened by itself is in sight for the first time, in the drawing just
    /// done: as it opened, or as the notice over it closed; or what came to the section by itself.
    pub(super) fn has_opened(&mut self) -> bool {
        let came = std::mem::take(&mut self.came);
        let seen = match self.top() {
            Top::Notice => self.notices.front_mut().map(|told| &mut told.seen),
            Top::Question => Some(&mut self.asked_seen),
            Top::Progress => self.progress.as_mut().map(|shown| &mut shown.seen),
            Top::Parting | Top::Waiting | Top::Nothing => None,
        };
        seen.is_some_and(|seen| !std::mem::replace(seen, true)) || came
    }

    // The section.

    /// `section` in the content's place, with what the interface holds of the session.
    fn stands(&mut self, section: Box<dyn Section>) {
        self.section = section;
        if let Some(snapshot) = &self.snapshot {
            self.section.takes(Gives::Snapshot(snapshot.clone()));
        }
        self.changed = true;
    }

    /// Goes into the section, which sends what it needs.
    fn enters(&mut self) {
        self.frame.to_content();
        if self.section.hides_panel() {
            self.frame.hide_panel(true);
        }
        self.changed = true;
        if let Some(command) = self.section.enter() {
            self.sends(command);
        }
    }

    /// The focus goes from the section to the panel: its command is left.
    fn goes_out(&mut self) {
        self.quits();
        self.section.leaves();
        self.frame.to_panel();
        self.changed = true;
    }

    // The commands.

    fn sends(&mut self, command: Command) {
        match command {
            Command::Connect(to) => self.then(After::Connect(to)),
            Command::Disconnect => self.disconnects(),
            command if self.connected => {
                self.quits();
                self.tells(command);
            }
            _ => {}
        }
    }

    /// Sends it to the session's thread, which a `Connect` starts.
    fn tells(&mut self, command: Command) {
        if let Err(error) = self.link.send(command) {
            let error = failed(&Error::from_io(&error), &self.data);
            self.says(error);
        }
    }

    /// The user stops the command that is live: what it gives until its end is still shown.
    fn stops(&mut self) {
        self.link.stop();
        self.changed = true;
    }

    /// The user leaves the commands that go on: nothing of theirs stays in sight.
    fn quits(&mut self) {
        self.link.leave();
        self.closes();
    }

    /// Closes the question and the progress. (A question that is dropped with no answer stops its
    /// command.)
    fn closes(&mut self) {
        self.question = None;
        self.form = None;
        self.progress = None;
    }

    /// Leaves the antenna: its commands, and then its session.
    fn disconnects(&mut self) {
        // (with a form in the content's place, the panel may have the focus and the section be open)
        let form = self.question.as_ref().and_then(Asked::content);
        let open = form.is_some() || self.frame.focus() == Focus::Content;
        self.parting = None;
        self.quits();
        if self.connected && self.link.waiting() != Some(Waiting::Disconnecting) {
            if open {
                self.section.leaves();
            }
            self.tells(Command::Disconnect);
        }
    }

    /// The user leaves the program, once the session ended (E03-REQ-90); the second time, at once
    /// (E03-REQ-90.3). The notices that there are go away; one that comes later is still told.
    fn leaves(&mut self) {
        if matches!(self.after, Some(After::Leave)) {
            self.over = Some(Over::Left);
            return;
        }
        self.notices.clear();
        self.frame.close_help();
        self.changed = true;
        self.then(After::Leave);
    }

    /// Does `after` once there is no session, which it ends. What waited before is not done, unless it
    /// is to leave.
    fn then(&mut self, after: After) {
        if !matches!(self.after, Some(After::Leave)) {
            self.after = Some(after);
        }
        self.disconnects();
        if !self.link.is_there() {
            self.goes_on();
        }
    }

    /// What waited for the last session, which is over. To leave waits for the notices too.
    fn goes_on(&mut self) {
        if matches!(self.after, Some(After::Leave)) && !self.notices.is_empty() {
            return;
        }
        match self.after.take() {
            None => {}
            Some(After::Connect(to)) => {
                self.tells(Command::Connect(to));
                if !self.link.is_there() {
                    self.no_session(); // (its thread did not start: the list, and why over it)
                }
            }
            Some(After::Search(search)) => search(),
            Some(After::Leave) => self.over = Some(Over::Left),
        }
    }

    // As each turn ends.

    /// Closes the question that its flow no longer waits for, also once it is answered
    /// (E03-REQ-49.18), and counts the seconds.
    pub(super) fn settles(&mut self) {
        if self.question.as_ref().is_some_and(|asked| !asked.waits()) {
            self.keeps_form();
            self.section.takes(Gives::Answered);
            self.changed = true;
        }
        let now = self.clock.monotonic();
        let waits = self.link.waiting();
        if waits != self.waiting.as_ref().map(|(waits, _)| *waits) {
            let shown = |waits| {
                let progress = match waits {
                    Waiting::Stopping => Progress::stopping(),
                    Waiting::Disconnecting => Progress::new(tr("Disconnecting…", &[])),
                };
                let counted = Counted {
                    progress,
                    since: now,
                    seen: true,
                };
                (waits, counted)
            };
            self.waiting = waits.map(shown);
            if self.waiting.is_some() {
                self.frame.close_help();
            }
            self.changed = true;
        }
        let top = self.top();
        if let Some(shown) = &mut self.progress {
            self.changed |= shown.tick(now) && top == Top::Progress;
        }
        if let Some((_, shown)) = &mut self.waiting {
            self.changed |= shown.tick(now) && top == Top::Waiting;
        }
        self.changed |= self.section.tick(now);
        if let Some(Came(notices)) = self.section.came() {
            (self.came, self.changed) = (true, true);
            for notice in notices {
                self.says(notice);
            }
        }
        self.changed |= self.section.sees(Sees {
            colors: self.frame.look().colors,
            panel: self.frame.panel_in_sight(),
        });
    }
}
