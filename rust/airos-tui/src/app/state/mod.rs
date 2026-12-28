//! What the interface holds (AD-50, AD-51, C19): the window, the section that is open, the question,
//! the progress and the notices over it, and what waits for the last session to end. A key and an
//! event change it, `came` has what each event does, and `drawn` draws it.
//!
//! What is over what: a notice of a panic or of an error; then the question; then "Stopping…" or
//! "Disconnecting…"; then the progress of the command.

mod came;
mod drawn;

use std::collections::VecDeque;
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{Command, Connect, Snapshot};
use airos_tui_flows::notices::failed;
use airos_tui_io::clock::Clock;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::link::{Link, Starts, Waiting};
use super::section::{Act, Owner, Section};
use crate::ui::asked::Asked;
use crate::ui::bar::Bar;
use crate::ui::form::Form;
use crate::ui::frame::{Focus, Frame, Route, Situation};
use crate::ui::notice::Confirmation;
use crate::ui::panel::Panel;
use crate::ui::progress::Progress;
use crate::ui::theme::Look;
use crate::ui::widget::{Answer, Draw, plain, pressed};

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
    /// What it holds of the session.
    snapshot: Option<Snapshot>,
    question: Option<Asked>,
    /// Whether that question has been in sight.
    asked_seen: bool,
    /// The last form of the command, which another round of it shows as it was typed.
    form: Option<Form>,
    progress: Option<Counted>,
    waiting: Option<(Waiting, Counted)>,
    notices: VecDeque<Told>,
    after: Option<After>,
    /// Whether there is something to draw.
    pub(super) changed: bool,
    /// Whether it panicked since the last drawing.
    pub(super) panicked: bool,
    pub(super) over: Option<Over>,
}

/// Ctrl+C, which in raw mode is a key.
pub(super) fn is_ctrl_c(event: &KeyEvent) -> bool {
    pressed(event).is_some_and(|(code, modifiers)| {
        matches!(code, KeyCode::Char('c' | 'C')) && modifiers.contains(KeyModifiers::CONTROL)
    })
}

impl App {
    /// With no session, `owner`'s start in sight. `starts` starts a session's thread, and `data` is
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
        Self {
            section: owner.start(),
            owner,
            link: Link::new(starts),
            clock,
            data,
            frame,
            bar: Bar::default(),
            panel: Panel::default(),
            connected: false,
            snapshot: None,
            question: None,
            asked_seen: false,
            form: None,
            progress: None,
            waiting: None,
            notices: VecDeque::new(),
            after: None,
            changed: true,
            panicked: false,
            over: None,
        }
    }

    /// What it holds of the session.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// Whether there is a session.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    fn top(&self) -> Top {
        if !self.notices.is_empty() {
            Top::Notice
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
            Top::Question => self.question.as_ref().and_then(Asked::boxed),
            Top::Waiting => {
                (self.waiting.as_ref()).map(|(_, box_of)| &box_of.progress as &dyn Draw)
            }
            Top::Progress => (self.progress.as_ref()).map(|box_of| &box_of.progress as &dyn Draw),
            Top::Nothing => None,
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
    /// done: as it opened, or as the notice over it closed.
    pub(super) fn has_opened(&mut self) -> bool {
        let seen = match self.top() {
            Top::Notice => self.notices.front_mut().map(|told| &mut told.seen),
            Top::Question => Some(&mut self.asked_seen),
            Top::Progress => self.progress.as_mut().map(|shown| &mut shown.seen),
            Top::Waiting | Top::Nothing => None,
        };
        seen.is_some_and(|seen| !std::mem::replace(seen, true))
    }

    // The keys.

    pub(super) fn key(&mut self, event: &KeyEvent) {
        if is_ctrl_c(event) {
            return self.leaves();
        }
        // (a release does nothing, nor does Tab with no session, which has no panel)
        let tab = plain(event) == Some(KeyCode::Tab);
        if pressed(event).is_none() || (tab && !self.connected) {
            return;
        }
        let help = self.section.help();
        let now = Situation {
            boxed: self.boxed().is_some(),
            typing: self.typing(),
            help: &help,
        };
        match self.frame.key(event, now) {
            Route::Taken => self.changed = true,
            Route::Box => self.box_key(event),
            Route::Panel => self.panel_key(event),
            Route::Content if self.top() == Top::Question => self.question_key(event),
            Route::Content => {
                let act = self.section.key(event);
                self.acts(act);
            }
        }
    }

    fn box_key(&mut self, event: &KeyEvent) {
        match self.top() {
            Top::Notice => {
                let answer = self.notices.front_mut().map(|told| told.notice.key(event));
                match answer {
                    Some(Answer::Ignored) | None => return,
                    Some(Answer::Going) => {}
                    Some(Answer::Given(_) | Answer::Cancelled) => {
                        self.notices.pop_front();
                        if !self.link.is_there() {
                            self.goes_on(); // (to leave, which waited for it)
                        }
                    }
                }
                self.changed = true;
            }
            Top::Question => self.question_key(event),
            Top::Progress => {
                let progress = self.progress.as_mut();
                let answer = progress.map(|shown| shown.progress.key(event));
                if answer == Some(Answer::Cancelled) {
                    self.stops();
                }
            }
            Top::Waiting | Top::Nothing => {}
        }
    }

    fn question_key(&mut self, event: &KeyEvent) {
        // (its answer closes it as the turn ends: `settles`)
        let taken = self.question.as_mut().map(|question| question.key(event));
        self.changed |= taken == Some(true);
    }

    fn panel_key(&mut self, event: &KeyEvent) {
        let before = self.panel.focus();
        match self.panel.key(event) {
            Answer::Going if self.panel.focus() != before => {
                self.quits();
                self.section = self.owner.section(self.panel.focus());
                self.changed = true;
            }
            Answer::Given(_) => {
                self.quits();
                self.frame.to_content();
                self.changed = true;
                if let Some(command) = self.section.enter() {
                    self.sends(command);
                }
            }
            // (Esc asks whether to disconnect: story 11)
            Answer::Going | Answer::Cancelled | Answer::Ignored => {}
        }
    }

    /// Does what a section says.
    fn acts(&mut self, act: Act) {
        match act {
            Act::Ignored => return,
            Act::Going => {}
            Act::Back => {
                self.quits();
                if self.connected {
                    self.frame.to_panel();
                }
            }
            Act::Runs(command) => self.sends(command),
            Act::Stops => self.stops(),
            Act::Searches(search) => self.then(After::Search(search)),
            Act::Leaves => self.leaves(),
        }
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
        self.quits();
        if self.connected && self.link.waiting() != Some(Waiting::Disconnecting) {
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
            Some(After::Connect(to)) => self.tells(Command::Connect(to)),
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
    }
}
