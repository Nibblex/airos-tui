//! A confirmation and a notice (EXPERIENCE.md, Component Patterns, Texts that do not fit; picture 6):
//! a box with a text and its buttons, two or three verbs or "Got it" alone. The focus starts on the
//! button given. A text taller than its place scrolls, with its mark and what is left: Enter goes a
//! page down until its end was seen, and only then presses (E03-REQ-78.14, E03-REQ-78.15). Esc is
//! cancelled; the time limit of a confirmation is its caller's.

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::boxes;
use super::buttons::Buttons;
use super::glyphs;
use super::scroll::{self, Window};
use super::text::{put, width, wrap};
use super::theme::{Kind, Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, enter, plain, up_down};

/// The most columns inside the box, so that a line is read at once.
const INSIDE: u16 = 60;

/// A text with buttons, in a box.
#[derive(Clone, Debug)]
pub struct Confirmation {
    title: String,
    text: String,
    kind: Kind,
    buttons: Buttons,
    /// The first line in sight.
    offset: usize,
    /// What was in sight when it was last drawn.
    window: Cell<Window>,
    /// Whether its end has been in sight.
    seen: Cell<bool>,
    /// Whether it is a notice, which any end gives as seen.
    notice: bool,
}

/// A notice: a text with "Got it" alone, which gives that it was seen, its button or Esc.
pub fn notice(title: impl Into<String>, text: impl Into<String>) -> Confirmation {
    Confirmation {
        notice: true,
        ..Confirmation::new(title, text, vec![tr("Got it", &[])], 0)
    }
}

impl Confirmation {
    /// `buttons`, verbs, the focus on the one at `focus`.
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        buttons: Vec<String>,
        focus: usize,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            kind: Kind::Plain,
            buttons: Buttons::new(buttons, focus),
            offset: 0,
            window: Cell::default(),
            seen: Cell::new(false),
            notice: false,
        }
    }

    /// With a border that says a warning or an error.
    #[must_use]
    pub fn kind(self, kind: Kind) -> Self {
        Self { kind, ..self }
    }

    pub fn buttons(&self) -> &Buttons {
        &self.buttons
    }

    /// Whether its end has been in sight.
    pub fn seen(&self) -> bool {
        self.seen.get()
    }

    /// ↑↓, PgUp and PgDn scroll; ←→ goes from button to button; Enter goes a page down until the end
    /// was seen, then gives the button pressed; Esc is cancelled, or seen in a notice.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        let window = self.window.get();
        let page = window.shown.max(1);
        let last = window.total.saturating_sub(window.shown);
        // (from what was in sight: an offset of a narrower box can be past it)
        let offset = self.offset.min(last);
        self.offset = match plain(event) {
            Some(KeyCode::Up) => offset.saturating_sub(1),
            Some(KeyCode::Down) => (offset + 1).min(last),
            Some(KeyCode::PageUp) => offset.saturating_sub(page),
            Some(KeyCode::PageDown) => (offset + page).min(last),
            Some(KeyCode::Enter) if !self.seen.get() => (offset + page).min(last),
            Some(KeyCode::Esc) if self.notice => return Answer::Given(0),
            Some(KeyCode::Esc) => return Answer::Cancelled,
            _ => return self.buttons.key(event),
        };
        Answer::Going
    }

    pub fn hints(&self) -> Vec<Hint> {
        let mut out = Vec::new();
        if self.window.get().scrolls() {
            out.push(Hint::new(up_down(), tr("read", &[])));
        }
        if self.seen.get() {
            let does = if self.buttons.labels().len() > 1 {
                tr("choose", &[])
            } else {
                tr("close", &[])
            };
            out.extend(self.buttons.hints(does));
        } else {
            out.push(Hint::new(&enter(), tr("page down", &[])));
            if self.buttons.labels().len() > 1 {
                out.push(Hint::new(glyphs::LEFT_RIGHT, tr("button", &[])));
            }
        }
        let back = if self.notice {
            tr("close", &[])
        } else {
            tr("cancel", &[])
        };
        out.push(Hint::new(ESC, back));
        out
    }

    /// Its text's lines in `inside` columns, and whether they scroll there, with `rows` for the
    /// text, the empty row and the buttons.
    fn lines(&self, inside: u16, rows: u16) -> (Vec<String>, bool) {
        let lines = wrap(&self.text, usize::from(inside));
        if lines.len() + 2 <= usize::from(rows) {
            return (lines, false);
        }
        (
            wrap(&self.text, usize::from(inside.saturating_sub(2))),
            true,
        )
    }

    /// The columns and rows that it holds inside, in a `room` of those.
    fn inside(&self, room: (u16, u16)) -> (u16, u16) {
        let longest = wrap(&self.text, usize::from(INSIDE))
            .iter()
            .map(|l| width(l))
            .max();
        let wanted = columns(longest.unwrap_or(0))
            .max(columns(self.buttons.width()))
            .max(columns(width(&self.title) + 4))
            .min(INSIDE);
        let across = wanted.min(room.0);
        let (lines, scrolls) = self.lines(across, room.1);
        let rows = if scrolls {
            room.1
        } else {
            columns(lines.len() + 2)
        };
        (across, rows.min(room.1))
    }
}

impl Draw for Confirmation {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let inside = boxes::draw(area, buf, &self.title, self.kind, look);
        if inside.height < 2 || inside.width == 0 {
            return None;
        }
        let (lines, scrolls) = self.lines(inside.width, inside.height);
        // (the text, and `↓` with what is left when it scrolls; an empty row; the buttons)
        let rows = usize::from(inside.height - 2).saturating_sub(usize::from(scrolls));
        let window = Window::around(self.offset, self.offset, rows, lines.len());
        self.window.set(window);
        if window.below() == 0 {
            self.seen.set(true);
        }
        let text = inside.width.saturating_sub(if scrolls { 2 } else { 0 });
        let style = look.style(Part::Plain);
        for (line, y) in lines
            .iter()
            .skip(window.offset)
            .take(window.shown)
            .zip(inside.y..)
        {
            put(buf, (inside.x, y), line, text, style, look);
        }
        if scrolls {
            let at = inside.y + columns(window.shown);
            scroll::left(Rect::new(inside.x, at, text, 1), buf, window, look);
            let column = Rect::new(inside.right() - 1, inside.y, 1, columns(rows));
            scroll::mark(column, buf, window, look);
        }
        let row = Rect::new(inside.x, inside.bottom() - 1, inside.width, 1);
        self.buttons.draw(row, buf, true, look)
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        let room = (
            room.width.saturating_sub(2 * boxes::EDGE),
            room.height.saturating_sub(2 * boxes::EDGE),
        );
        boxes::outer(self.inside(room))
    }
}
