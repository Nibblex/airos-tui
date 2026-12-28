//! A list in a box (EXPERIENCE.md, Component Patterns; picture 4): a question of one of some rows, or
//! the values of a field. It gives the row chosen, or cancelled. A box with a field is a form with one
//! (`form`).

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::boxes;
use super::list::{List, Row};
use super::scroll::Tall;
use super::text::{put, width, wrap};
use super::theme::{Kind, Look, Part};
use super::widget::{Answer, Draw, Hint, columns, plain};

/// The least columns inside a value box, and the most that a text takes in it.
pub(super) const INSIDE: u16 = 44;
pub(super) const MOST: u16 = 60;

/// A list in a box, under the text that asks for it, if it has one. When both are taller than their
/// place, they scroll together with the focus, and up from the first row.
#[derive(Clone, Debug)]
pub struct ChoiceBox {
    title: String,
    text: String,
    list: List,
    tall: Tall,
}

impl ChoiceBox {
    pub fn new(title: impl Into<String>, list: List) -> Self {
        Self {
            title: title.into(),
            text: String::new(),
            list,
            tall: Tall::default(),
        }
    }

    /// Those rows, the focus on the one at `focus`.
    pub fn of(title: &str, rows: Vec<String>, focus: usize) -> Self {
        let mut list = List::new(rows.into_iter().map(|row| Row::new([row])).collect());
        list.set_focus(focus);
        list.enter = tr("accept", &[]);
        Self::new(title, list)
    }

    #[must_use]
    pub fn with_text(self, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..self
        }
    }

    pub fn list(&self) -> &List {
        &self.list
    }

    /// The list's keys: Enter gives its row. ↑ in its first row scrolls up to what is above.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        if plain(event) == Some(KeyCode::Up) && self.list.focus() == 0 {
            self.tall.up(1);
            return Answer::Going;
        }
        let answer = self.list.key(event);
        if answer != Answer::Ignored {
            self.tall.follow();
        }
        answer
    }

    pub fn hints(&self) -> Vec<Hint> {
        self.list.hints()
    }

    /// The lines above its list, in `inside` columns: its title, if the border does not hold it whole,
    /// and its text, each with an empty row after it.
    fn above(&self, inside: u16) -> Vec<(String, Part)> {
        let titled = width(&self.title) <= usize::from(inside.saturating_sub(2));
        let title = if titled { "" } else { &self.title };
        let mut lines = Vec::new();
        for (text, part) in [(title, Part::Heading), (self.text.as_str(), Part::Plain)] {
            if !text.is_empty() {
                let wrapped = wrap(text, usize::from(inside)).into_iter();
                lines.extend(wrapped.map(|line| (line, part)));
                lines.push((String::new(), Part::Plain));
            }
        }
        lines
    }
}

impl Draw for ChoiceBox {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let inside = boxes::draw(area, buf, &self.title, Kind::Plain, look);
        if inside.is_empty() {
            return None;
        }
        // (its rows from border to border: the box's empty columns are their space before the
        // mark, and the room of their scroll mark)
        let edge = boxes::EDGE - 1;
        let rows = Rect {
            x: inside.x.saturating_sub(edge),
            width: inside.width + 2 * edge,
            ..inside
        };
        let above = self.above(inside.width);
        if above.is_empty() {
            return self.list.draw(rows, buf, look);
        }
        let (_, list) = self.list.whole_size();
        let first = above.len() + list - self.list.rows().len() + self.list.focus();
        let total = above.len() + list;
        // (as a list that scrolls by itself: an empty column, and the mark's)
        let mark = if total > usize::from(rows.height) {
            2
        } else {
            0
        };
        let all = |place: Rect, buf: &mut Buffer| {
            for ((line, part), y) in above.iter().zip(place.y..) {
                let at = (place.x + edge, y);
                put(buf, at, line, inside.width, look.style(*part), look);
            }
            let under = Rect {
                y: place.y + columns(above.len()),
                width: place.width.saturating_sub(mark),
                height: columns(list),
                ..place
            };
            self.list.draw(under, buf, look)
        };
        let lines = (total, first..first + 1);
        let cursor = self.tall.draw(rows, edge, buf, look, lines, all);
        self.list.set_page(self.tall.shown());
        cursor
    }

    /// As wide as its list's columns need, labels from `{spacing.label}` to half of the row, and as
    /// tall as its text, its rows and its heading row, where the room allows.
    fn size(&self, room: Rect) -> (u16, u16) {
        let (across, rows) = self.list.whole_size();
        // (the list takes the box's empty columns, as it is drawn)
        let across = across.saturating_sub(usize::from(2 * (boxes::EDGE - 1)));
        let text = wrap(&self.text, usize::from(MOST));
        let text = text.iter().map(|line| width(line)).max().unwrap_or(0);
        let titled = (width(&self.title) + 4).min(usize::from(MOST));
        let wanted = columns(across.max(text).max(titled)).max(INSIDE);
        let inside = (
            room.width.saturating_sub(2 * boxes::EDGE),
            room.height.saturating_sub(2 * boxes::EDGE),
        );
        let across = wanted.min(inside.0);
        let rows = self.above(across).len() + rows;
        boxes::outer((across, columns(rows).min(inside.1)))
    }
}
