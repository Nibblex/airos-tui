//! A field (DESIGN.md, Components; EXPERIENCE.md, Forms): its label outside, its value inside, in
//! `{components.field}`, and the terminal's cursor where the next letter goes. A password field shows
//! `•` for each character written, and no value before (E03-REQ-78.18). It is checked while it is
//! written: its error goes beside it, or under it, by the form (E03-REQ-78.16).

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{clean, paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Answer, columns, plain, written};

/// A field's check: from its text to its error, or none (C17).
pub type Check = fn(&str) -> Option<String>;

/// A field and what is written in it.
#[derive(Clone, Debug)]
pub struct Field {
    pub label: String,
    text: String,
    /// Where the next letter goes, in characters.
    cursor: usize,
    password: bool,
    check: Option<Check>,
    error: Option<String>,
}

impl Field {
    /// A text field that starts with `start`, the cursor after it. A NUL in it, which a row does not
    /// draw, goes, so that the cursor drawn stays where the next letter goes.
    pub fn text(label: impl Into<String>, start: impl Into<String>) -> Self {
        let text: String = start.into().replace('\0', "");
        Self {
            label: label.into(),
            cursor: text.chars().count(),
            text,
            password: false,
            check: None,
            error: None,
        }
    }

    /// A password field: empty, as it shows no value before.
    pub fn password(label: impl Into<String>) -> Self {
        Self {
            password: true,
            ..Self::text(label, "")
        }
    }

    /// With `check`, run at each change and when the form is accepted.
    #[must_use]
    pub fn with_check(self, check: Check) -> Self {
        Self {
            check: Some(check),
            ..self
        }
    }

    pub fn value(&self) -> &str {
        &self.text
    }

    pub fn is_password(&self) -> bool {
        self.password
    }

    /// Its error, from its check or from the check of the form.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn set_error(&mut self, error: Option<String>) {
        self.error = error;
    }

    /// Runs its check: whether it has no error.
    pub fn check(&mut self) -> bool {
        self.error = self.check.and_then(|check| check(&self.text));
        self.error.is_none()
    }

    /// A letter written where the cursor is, Backspace and Delete; ←→, Home and End move the
    /// cursor. Any other key is the form's.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<()> {
        let count = self.text.chars().count();
        let byte = |text: &str, i: usize| text.char_indices().nth(i).map_or(text.len(), |c| c.0);
        if let Some(letter) = written(event) {
            self.text.insert(byte(&self.text, self.cursor), letter);
            self.cursor += 1;
            self.check();
            return Answer::Going;
        }
        let changed = match plain(event) {
            Some(KeyCode::Backspace) if self.cursor > 0 => {
                self.cursor -= 1;
                self.text.remove(byte(&self.text, self.cursor));
                true
            }
            Some(KeyCode::Delete) if self.cursor < count => {
                self.text.remove(byte(&self.text, self.cursor));
                true
            }
            Some(KeyCode::Backspace | KeyCode::Delete) => false,
            Some(KeyCode::Left) => {
                self.cursor = self.cursor.saturating_sub(1);
                false
            }
            Some(KeyCode::Right) => {
                self.cursor = (self.cursor + 1).min(count);
                false
            }
            Some(KeyCode::Home) => {
                self.cursor = 0;
                false
            }
            Some(KeyCode::End) => {
                self.cursor = count;
                false
            }
            _ => return Answer::Ignored,
        };
        if changed {
            self.check();
        }
        Answer::Going
    }

    /// What it shows of its text: a password's `•`s.
    fn shown(&self) -> String {
        if self.password {
            glyphs::BULLET.repeat(self.text.chars().count())
        } else {
            clean(&self.text).into_owned()
        }
    }

    /// Draws its value in the first row of `area`, with a column on each side; the cursor where the
    /// next letter goes, when it has the focus. A text wider than it shows, with the focus, what is
    /// around the cursor; without, its start, cut with `…`.
    pub fn draw_value(
        &self,
        area: Rect,
        buf: &mut Buffer,
        focused: bool,
        look: &Look,
    ) -> Option<Position> {
        if area.width < 3 || area.height == 0 {
            return None;
        }
        let style = look.style(if focused {
            Part::Focused
        } else {
            Part::Resting
        });
        paint(buf, Rect { height: 1, ..area }, style);
        let room = usize::from(area.width - 2);
        let shown = self.shown();
        let before: String = shown.chars().take(self.cursor).collect();
        let mut skipped = 0;
        if focused {
            while width(&before.chars().skip(skipped).collect::<String>()) >= room {
                skipped += 1;
            }
        }
        let visible: String = shown.chars().skip(skipped).collect();
        let text = if focused {
            take(&visible, room)
        } else {
            visible
        };
        put(buf, (area.x + 1, area.y), &text, columns(room), style, look);
        let at = width(&before.chars().skip(skipped).collect::<String>());
        focused.then(|| Position::new(area.x + 1 + columns(at), area.y))
    }
}

/// What of `text` fits in `room` columns, with no `…`: a focused field scrolls instead.
fn take(text: &str, room: usize) -> String {
    let mut out = String::new();
    for c in text.chars() {
        out.push(c);
        if width(&out) > room {
            out.pop();
            break;
        }
    }
    out
}
