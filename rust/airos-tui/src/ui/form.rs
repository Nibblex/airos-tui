//! A form (EXPERIENCE.md, Forms; DESIGN.md, Field and Button): every field of a thing at once, each
//! with its label outside and its error beside it, or under it when it does not fit
//! (E03-REQ-78.16); then its buttons. ↑↓ goes from field to field and, after the last, to the
//! buttons; Enter goes to the next field, and from the last to "Accept", which gives every value
//! only while no field has an error (E03-REQ-78.17). Esc leaves everything as it was. A form taller
//! than its place scrolls with the focus.

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::buttons::Buttons;
use super::field::Field;
use super::glyphs;
use super::list::LABEL;
use super::scroll::{self, Window};
use super::text::{paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, enter, plain, up_down};

/// The most columns of a field's value, so that its error may go beside it.
pub const FIELD: u16 = 32;

/// The check of all the fields together, on "Accept": each error with the field that it names
/// first, which shows it (C17).
pub type CheckAll = fn(&[String]) -> Vec<(usize, String)>;

/// Where the focus is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Field(usize),
    Buttons,
}

/// A form, and what is written in it.
#[derive(Clone, Debug)]
pub struct Form {
    fields: Vec<Field>,
    /// Its verb ("Accept", "Start") and the one that goes back ("Cancel", "Back").
    buttons: Buttons,
    spot: Spot,
    check_all: Option<CheckAll>,
    window: Cell<Window>,
}

impl Form {
    /// `fields`, the focus on the first, and the buttons `accept` and `back`.
    pub fn new(fields: Vec<Field>, accept: String, back: String) -> Self {
        let spot = if fields.is_empty() {
            Spot::Buttons
        } else {
            Spot::Field(0)
        };
        Self {
            fields,
            buttons: Buttons::new(vec![accept, back], 0),
            spot,
            check_all: None,
            window: Cell::default(),
        }
    }

    #[must_use]
    pub fn with_check(self, check_all: CheckAll) -> Self {
        Self {
            check_all: Some(check_all),
            ..self
        }
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Every value, in the fields' order.
    pub fn values(&self) -> Vec<String> {
        self.fields.iter().map(|f| f.value().to_owned()).collect()
    }

    /// Whether the focus is in a field, where `c` and `?` are letters.
    pub fn typing(&self) -> bool {
        matches!(self.spot, Spot::Field(_))
    }

    /// The field with the focus, if it is in one.
    pub fn focused_field(&self) -> Option<usize> {
        match self.spot {
            Spot::Field(i) => Some(i),
            Spot::Buttons => None,
        }
    }

    pub fn key(&mut self, event: &KeyEvent) -> Answer<Vec<String>> {
        let last = self.fields.len().checked_sub(1);
        match self.spot {
            Spot::Field(i) => {
                if self.fields[i].key(event) == Answer::Going {
                    return Answer::Going;
                }
                match plain(event) {
                    Some(KeyCode::Up) => self.spot = Spot::Field(i.saturating_sub(1)),
                    Some(KeyCode::Down | KeyCode::Enter) if Some(i) == last => {
                        self.spot = Spot::Buttons;
                        self.buttons.set_focus(0);
                    }
                    Some(KeyCode::Down | KeyCode::Enter) => self.spot = Spot::Field(i + 1),
                    Some(KeyCode::Esc) => return Answer::Cancelled,
                    _ => return Answer::Ignored,
                }
                Answer::Going
            }
            Spot::Buttons => match (plain(event), self.buttons.key(event)) {
                (Some(KeyCode::Up), _) => {
                    self.spot = last.map_or(Spot::Buttons, Spot::Field);
                    Answer::Going
                }
                (Some(KeyCode::Esc), _) | (_, Answer::Given(1..)) => Answer::Cancelled,
                (_, Answer::Given(_)) => self.accept(),
                (_, Answer::Going) => Answer::Going,
                _ => Answer::Ignored,
            },
        }
    }

    /// "Accept": each field checked, then all of them together; every value, or the focus on the
    /// first field with an error.
    fn accept(&mut self) -> Answer<Vec<String>> {
        let mut wrong = None;
        for (i, field) in self.fields.iter_mut().enumerate() {
            if !field.check() {
                wrong = wrong.or(Some(i));
            }
        }
        if wrong.is_none()
            && let Some(check_all) = self.check_all
        {
            for (i, error) in check_all(&self.values()) {
                if let Some(field) = self.fields.get_mut(i)
                    && field.error().is_none()
                {
                    field.set_error(Some(error));
                    wrong = Some(wrong.map_or(i, |first: usize| first.min(i)));
                }
            }
        }
        match wrong {
            Some(i) => {
                self.spot = Spot::Field(i);
                Answer::Going
            }
            None => Answer::Given(self.values()),
        }
    }

    /// The keys that do something now.
    pub fn hints(&self) -> Vec<Hint> {
        let back = Hint::new(ESC, tr("leave it as it was", &[]));
        match self.spot {
            Spot::Field(_) => vec![
                Hint::new(up_down(), tr("field", &[])),
                Hint::new("", tr("type to change it", &[])),
                Hint::new(&enter(), tr("next", &[])),
                back,
            ],
            Spot::Buttons => {
                let mut out = self.buttons.hints(tr("choose", &[]));
                if !self.fields.is_empty() {
                    out.push(Hint::new(glyphs::UP, tr("field", &[])));
                }
                out.push(back);
                out
            }
        }
    }

    /// The labels' column in a row of `text` columns: what the longest needs, from
    /// `{spacing.label}` to half of the row.
    fn labels(&self, text: usize) -> u16 {
        let longest = self
            .fields
            .iter()
            .map(|f| width(&f.label))
            .max()
            .unwrap_or(0);
        columns((longest + 2).max(LABEL).min(text / 2))
    }

    /// The columns of a field's value in a row of `text` columns.
    fn value_width(&self, text: u16) -> u16 {
        FIELD.min(text.saturating_sub(self.labels(usize::from(text))))
    }

    /// Where an error goes beside its field, from the row's start, in a row of `text` columns.
    fn beside(&self, text: u16) -> u16 {
        self.labels(usize::from(text)) + self.value_width(text) + 2
    }

    /// Whether the error of field `i` goes under it, in a row of `text` columns: when `! {error}`
    /// does not fit beside it.
    fn under(&self, i: usize, text: u16) -> bool {
        let Some(error) = self.fields.get(i).and_then(Field::error) else {
            return false;
        };
        columns(width(error) + 2) > text.saturating_sub(self.beside(text))
    }
}

impl Draw for Form {
    /// Each field and the row under it, which has its error or is empty; then the buttons.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        if area.height == 0 || area.width < 4 {
            return None;
        }
        let total = 2 * self.fields.len() + 1;
        let scrolls = total > usize::from(area.height);
        let text = area.width - 1 - if scrolls { 2 } else { 0 };
        let focus = match self.spot {
            Spot::Field(i) => 2 * i,
            Spot::Buttons => total - 1,
        };
        let rows = usize::from(area.height);
        let window = Window::around(self.window.get().offset, focus + 1, rows, total);
        let window = Window::around(window.offset, focus, rows, total);
        self.window.set(window);
        let mut cursor = None;
        let x = area.x + 1;
        let labels = self.labels(usize::from(text));
        for (line, y) in (window.offset..window.offset + window.shown).zip(area.y..) {
            let i = line / 2;
            if line + 1 == total {
                let focused = self.spot == Spot::Buttons;
                let at = self
                    .buttons
                    .draw(Rect::new(x, y, text, 1), buf, focused, look);
                cursor = cursor.or(at);
            } else if line % 2 == 0 {
                let field = &self.fields[i];
                let muted = look.style(Part::Muted);
                put(
                    buf,
                    (x, y),
                    &field.label,
                    labels.saturating_sub(2),
                    muted,
                    look,
                );
                let value = Rect::new(x + labels, y, self.value_width(text), 1);
                let focused = self.spot == Spot::Field(i);
                cursor = cursor.or(field.draw_value(value, buf, focused, look));
                if !self.under(i, text) {
                    let beside = self.beside(text);
                    let room = text.saturating_sub(beside);
                    wrong(buf, (x + beside, y), field.error(), room, look);
                }
            } else if self.under(i, text) {
                wrong(buf, (x, y), self.fields[i].error(), text, look);
            }
        }
        if scrolls {
            scroll::mark(
                Rect::new(area.right() - 1, area.y, 1, area.height),
                buf,
                window,
                look,
            );
        }
        cursor
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        let rows = columns(2 * self.fields.len() + 1);
        (room.width, rows.min(room.height))
    }
}

/// `! {error}`, in `{colors.bad}`.
fn wrong(buf: &mut Buffer, at: (u16, u16), error: Option<&str>, room: u16, look: &Look) {
    if let Some(error) = error {
        let text = format!("{} {error}", glyphs::WRONG);
        put(buf, at, &text, room, look.style(Part::Wrong), look);
    }
}
