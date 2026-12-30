//! A heading (DESIGN.md, Components): `─ Title ───` to the content's width, its title in
//! `{colors.accent}` and its rule in `{colors.line}`; and a rule alone, as the help's.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Draw, columns};

/// A group's heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub title: String,
}

impl Heading {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

/// The columns of a title in a heading `width` columns wide: with `─ ` before it, and ` ─` at least
/// after it.
pub fn room(width: u16) -> usize {
    usize::from(width.saturating_sub(4))
}

impl Draw for Heading {
    /// In the first row of `area`.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if area.is_empty() {
            return None;
        }
        let row = Rect { height: 1, ..area };
        rule(row, buf, look);
        let room = columns(room(area.width));
        if room == 0 {
            return None;
        }
        let title = columns(width(&self.title)).min(room);
        let at = area.x + 2;
        paint(
            buf,
            Rect::new(at - 1, area.y, title + 2, 1),
            look.style(Part::Plain),
        );
        put(
            buf,
            (at, area.y),
            &self.title,
            room,
            look.style(Part::Heading),
            look,
        );
        None
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        (room.width, 1)
    }
}

/// A rule of `{colors.line}` along the first row of `area`.
pub fn rule(area: Rect, buf: &mut Buffer, look: &Look) {
    let line = glyphs::HORIZONTAL.repeat(usize::from(area.width));
    put(
        buf,
        (area.x, area.y),
        &line,
        area.width,
        look.style(Part::Rule),
        look,
    );
}
