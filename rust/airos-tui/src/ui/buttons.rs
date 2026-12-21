//! A row of buttons (DESIGN.md, Components): `{components.button}`, two spaces on each side of its
//! verb, the focused one `{components.button-focused}`. ←→ moves, Enter presses.

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{put, width};
use super::theme::{Look, Part};
use super::widget::{Answer, Hint, columns, enter, plain};

/// The spaces on each side of a button's verb.
const PAD: usize = 2;
/// Between two buttons.
const GAP: usize = 2;

/// Buttons, and the one with the focus.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    labels: Vec<String>,
    focus: usize,
}

impl Buttons {
    /// `labels`, the focus on the one at `focus`.
    pub fn new(labels: Vec<String>, focus: usize) -> Self {
        let focus = focus.min(labels.len().saturating_sub(1));
        Self { labels, focus }
    }

    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    pub fn focus(&self) -> usize {
        self.focus
    }

    pub fn set_focus(&mut self, button: usize) {
        self.focus = button.min(self.labels.len().saturating_sub(1));
    }

    /// ←→ moves; Enter gives the button pressed.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        match plain(event) {
            Some(KeyCode::Left) => self.focus = self.focus.saturating_sub(1),
            Some(KeyCode::Right) => self.set_focus(self.focus + 1),
            Some(KeyCode::Enter) if !self.labels.is_empty() => return Answer::Given(self.focus),
            _ => return Answer::Ignored,
        }
        Answer::Going
    }

    /// The keys that do something on them, Enter doing `does`.
    pub fn hints(&self, does: String) -> Vec<Hint> {
        let mut out = Vec::new();
        if self.labels.len() > 1 {
            out.push(Hint::new(glyphs::LEFT_RIGHT, tr("button", &[])));
        }
        out.push(Hint::new(&enter(), does));
        out
    }

    /// Their columns, in a row.
    pub fn width(&self) -> usize {
        let each = self.labels.iter().map(|label| width(label) + 2 * PAD);
        each.sum::<usize>() + GAP * self.labels.len().saturating_sub(1)
    }

    /// Draws them along the first row of `area`; the cursor on the focused one's verb, when they
    /// have the focus.
    pub fn draw(
        &self,
        area: Rect,
        buf: &mut Buffer,
        focused: bool,
        look: &Look,
    ) -> Option<Position> {
        let mut x = area.x;
        let mut cursor = None;
        for (i, label) in self.labels.iter().enumerate() {
            let part = if focused && i == self.focus {
                Part::Focused
            } else {
                Part::Resting
            };
            let text = format!("{0}{label}{0}", " ".repeat(PAD));
            let room = area.right().saturating_sub(x);
            let used = put(buf, (x, area.y), &text, room, look.style(part), look);
            if focused && i == self.focus {
                cursor = Some(Position::new(x + columns(PAD).min(used), area.y));
            }
            x = x.saturating_add(used).saturating_add(columns(GAP));
            if x >= area.right() {
                break;
            }
        }
        cursor
    }
}
