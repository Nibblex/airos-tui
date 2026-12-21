//! A value box (EXPERIENCE.md, Component Patterns; picture 4): a field or a list in a box over the
//! content. The field's gives its text, an empty one too, or cancelled; Enter in it accepts, as in a
//! box with one field. The list's gives the row chosen, or cancelled. A password box is one with a
//! password field.

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::boxes;
use super::buttons::Buttons;
use super::field::Field;
use super::glyphs;
use super::list::List;
use super::text::{put, width};
use super::theme::{Kind, Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, enter, plain};

/// The least columns inside a value box.
const INSIDE: u16 = 44;

/// A field in a box, with its "Accept".
#[derive(Clone, Debug)]
pub struct TextBox {
    title: String,
    field: Field,
    buttons: Buttons,
    on_buttons: bool,
}

impl TextBox {
    pub fn new(title: impl Into<String>, field: Field) -> Self {
        Self {
            title: title.into(),
            field,
            buttons: Buttons::new(vec![tr("Accept", &[])], 0),
            on_buttons: false,
        }
    }

    pub fn field(&self) -> &Field {
        &self.field
    }

    /// Whether the focus is in the field, where `c` and `?` are letters.
    pub fn typing(&self) -> bool {
        !self.on_buttons
    }

    pub fn key(&mut self, event: &KeyEvent) -> Answer<String> {
        if !self.on_buttons {
            if self.field.key(event) == Answer::Going {
                return Answer::Going;
            }
            return match plain(event) {
                Some(KeyCode::Enter) => self.accept(),
                Some(KeyCode::Down) => {
                    self.on_buttons = true;
                    Answer::Going
                }
                Some(KeyCode::Esc) => Answer::Cancelled,
                _ => Answer::Ignored,
            };
        }
        match (plain(event), self.buttons.key(event)) {
            (Some(KeyCode::Up), _) => {
                self.on_buttons = false;
                Answer::Going
            }
            (Some(KeyCode::Esc), _) => Answer::Cancelled,
            (_, Answer::Given(_)) => self.accept(),
            (_, Answer::Going) => Answer::Going,
            _ => Answer::Ignored,
        }
    }

    /// Its text, if its field has no error; else the focus back in it.
    fn accept(&mut self) -> Answer<String> {
        if self.field.check() {
            Answer::Given(self.field.value().to_owned())
        } else {
            self.on_buttons = false;
            Answer::Going
        }
    }

    pub fn hints(&self) -> Vec<Hint> {
        let back = Hint::new(ESC, tr("leave it as it was", &[]));
        if self.on_buttons {
            let mut out = self.buttons.hints(tr("accept", &[]));
            out.push(Hint::new(glyphs::UP, tr("field", &[])));
            out.push(back);
            return out;
        }
        vec![
            Hint::new("", tr("type to change it", &[])),
            Hint::new(glyphs::DOWN, tr("buttons", &[])),
            Hint::new(&enter(), tr("accept", &[])),
            back,
        ]
    }

    /// Whether its error goes under the field, which it always does in a box: one more row.
    fn rows(&self) -> u16 {
        3 + u16::from(self.field.error().is_some())
    }
}

impl Draw for TextBox {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let inside = boxes::draw(area, buf, &self.title, Kind::Plain, look);
        if inside.height == 0 {
            return None;
        }
        let value = Rect {
            height: 1,
            ..inside
        };
        let mut cursor = self.field.draw_value(value, buf, !self.on_buttons, look);
        let mut y = inside.y + 2;
        if let Some(error) = self.field.error() {
            let text = format!("{} {error}", glyphs::WRONG);
            put(
                buf,
                (inside.x, inside.y + 1),
                &text,
                inside.width,
                look.style(Part::Wrong),
                look,
            );
            y += 1;
        }
        if y < inside.bottom() {
            let row = Rect::new(inside.x, y, inside.width, 1);
            cursor = cursor.or(self.buttons.draw(row, buf, self.on_buttons, look));
        }
        cursor
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        let wanted = INSIDE
            .max(columns(self.buttons.width()))
            .max(columns(width(&self.title) + 4));
        let room = room.width.saturating_sub(2 * boxes::EDGE);
        boxes::outer((wanted.min(room), self.rows()))
    }
}

/// A list in a box.
#[derive(Clone, Debug)]
pub struct ChoiceBox {
    title: String,
    list: List,
}

impl ChoiceBox {
    pub fn new(title: impl Into<String>, list: List) -> Self {
        Self {
            title: title.into(),
            list,
        }
    }

    pub fn list(&self) -> &List {
        &self.list
    }

    /// The list's keys: Enter gives its row.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        self.list.key(event)
    }

    pub fn hints(&self) -> Vec<Hint> {
        self.list.hints()
    }
}

impl Draw for ChoiceBox {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let inside = boxes::draw(area, buf, &self.title, Kind::Plain, look);
        // (its rows from border to border: the box's empty columns are their space before the
        // mark, and the room of their scroll mark)
        let rows = Rect {
            x: inside.x.saturating_sub(boxes::EDGE - 1),
            width: inside.width + 2 * (boxes::EDGE - 1),
            ..inside
        };
        self.list.draw(rows, buf, look)
    }

    /// As wide as its list's columns need, labels from `{spacing.label}` to half of the row, and as
    /// tall as its rows and heading row, where the room allows.
    fn size(&self, room: Rect) -> (u16, u16) {
        let (across, rows) = self.list.whole_size();
        // (the list takes the box's empty columns, as it is drawn)
        let across = across.saturating_sub(usize::from(2 * (boxes::EDGE - 1)));
        let wanted = columns(across)
            .max(INSIDE)
            .max(columns(width(&self.title) + 4));
        let inside = (
            room.width.saturating_sub(2 * boxes::EDGE),
            room.height.saturating_sub(2 * boxes::EDGE),
        );
        boxes::outer((wanted.min(inside.0), columns(rows).min(inside.1)))
    }
}
