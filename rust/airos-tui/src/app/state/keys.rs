//! What each key does: the window's own keys first, and then those of what is over the rest.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{After, App, Top, is_ctrl_c};
use crate::app::section::Act;
use crate::ui::asked::Asked;
use crate::ui::frame::{Focus, Route, Situation};
use crate::ui::notice::Confirmation;
use crate::ui::widget::{Answer, plain, pressed};

impl App {
    pub(in crate::app) fn key(&mut self, event: &KeyEvent) {
        if is_ctrl_c(event) {
            return self.leaves();
        }
        // (a release does nothing, nor does Tab with no session, which has no panel)
        let tab = plain(event) == Some(KeyCode::Tab);
        if pressed(event).is_none() || (tab && !self.connected) {
            return;
        }
        let (help, before) = (self.section.help(), self.frame.focus());
        let now = Situation {
            boxed: self.boxed().is_some(),
            typing: self.typing(),
            help: &help,
        };
        match self.frame.key(event, now) {
            Route::Taken => self.moved(before),
            Route::Box => self.box_key(event),
            Route::Panel => self.panel_key(event),
            Route::Content if self.top() == Top::Question => self.question_key(event),
            Route::Content => self.section_key(event),
        }
    }

    /// The window took a key: one that took the focus from the section to the panel leaves it, and one that
    /// took it back enters it. (A form in the content's place is not the section: its command goes on.)
    fn moved(&mut self, before: Focus) {
        self.changed = true;
        let form = self.question.as_ref().and_then(Asked::content);
        if !self.connected || form.is_some() {
            return;
        }
        match (before, self.frame.focus()) {
            (Focus::Content, Focus::Panel) => self.goes_out(),
            (Focus::Panel, Focus::Content) => self.enters(),
            _ => {}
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
            Top::Parting => self.parting_key(event),
            Top::Question => self.question_key(event),
            Top::Progress => {
                let progress = self.progress.as_mut();
                let answer = progress.map(|shown| shown.progress.key(event));
                if answer == Some(Answer::Cancelled) {
                    self.stops();
                }
            }
            Top::Waiting => {}
            Top::Nothing => self.section_key(event),
        }
    }

    /// (While it connects, what is in sight is only what was there: its keys would connect again, or leave.)
    fn section_key(&mut self, event: &KeyEvent) {
        if self.link.is_there() && !self.connected {
            return;
        }
        let act = self.section.key(event);
        self.acts(act);
    }

    /// Whether to disconnect: any other answer leaves everything as it was (E03-REQ-117.2).
    fn parting_key(&mut self, event: &KeyEvent) {
        match self.parting.as_mut().map(|asks| asks.key(event)) {
            None | Some(Answer::Ignored) => return,
            Some(Answer::Going) => {}
            Some(Answer::Given(0)) => self.disconnects(),
            Some(Answer::Given(_) | Answer::Cancelled) => self.parting = None,
        }
        self.changed = true;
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
                let section = self.owner.section(self.panel.focus());
                self.stands(section);
            }
            Answer::Given(_) => {
                self.quits();
                self.enters();
            }
            Answer::Cancelled => {
                let name = [("name", Arg::Str(&self.bar.device))];
                let buttons = vec![tr("Disconnect", &[]), tr("Stay", &[])];
                self.parting = Some(Confirmation::new(
                    tr("Disconnect", &[]),
                    tr("Disconnect from {name}?", &name),
                    buttons,
                    1,
                ));
                self.changed = true;
            }
            Answer::Going | Answer::Ignored => {}
        }
    }

    /// Does what a section says.
    fn acts(&mut self, act: Act) {
        match act {
            Act::Ignored => return,
            Act::Going => {}
            Act::Back if self.connected => self.goes_out(),
            Act::Back => self.quits(),
            Act::Runs(command) => self.sends(command),
            Act::Stops => self.stops(),
            Act::Searches(search) => self.then(After::Search(search)),
            Act::Leaves => self.leaves(),
            Act::Presses(code) => {
                let (help, before) = (self.section.help(), self.frame.focus());
                let now = Situation {
                    help: &help,
                    ..Situation::default()
                };
                self.frame
                    .key(&KeyEvent::new(code, KeyModifiers::NONE), now);
                self.moved(before);
            }
            Act::Tells(notice) => self.says(notice),
        }
        self.changed = true;
    }
}
