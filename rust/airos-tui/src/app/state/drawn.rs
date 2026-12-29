//! The interface's drawing: the window with what it holds.

use super::{App, Top};
use crate::ui::asked::Asked;
use crate::ui::bar::Bar;
use crate::ui::frame::View;
use crate::ui::notice::Confirmation;
use crate::ui::widget::Hint;

impl App {
    /// Draws the window whole.
    pub fn draw(&self, screen: &mut ratatui::Frame<'_>) {
        let help = self.section.help();
        let question = self.question.as_ref();
        let content = question.and_then(Asked::content);
        let bar = Bar {
            signal: (self.bar.signal.clone()).or_else(|| self.section.signal()),
            ..self.bar.clone()
        };
        let view = View {
            bar: &bar,
            panel: &self.panel,
            content: content.unwrap_or(&*self.section),
            boxed: self.boxed(),
            hints: Box::new(|| self.hints()),
            typing: self.typing(),
            help: &help,
        };
        self.frame.render(screen, &view);
    }

    /// The keys that do something now, in what has the focus.
    fn hints(&self) -> Vec<Hint> {
        let shown = match self.top() {
            _ if self.in_panel() => Some(self.panel.hints()),
            Top::Notice => self.notices.front().map(|told| told.notice.hints()),
            Top::Parting => self.parting.as_ref().map(Confirmation::hints),
            Top::Question => self.question.as_ref().map(Asked::hints),
            Top::Waiting => None,
            Top::Progress => self.progress.as_ref().map(|shown| shown.progress.hints()),
            Top::Nothing => Some(self.section.hints()),
        };
        shown.unwrap_or_default()
    }
}
