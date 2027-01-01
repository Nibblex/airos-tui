//! What a live screen says of data that may be old (EXPERIENCE.md, State Patterns; picture 9): the line over
//! them, in `{colors.bad}`, how old they are, and whether they are `{components.stale}`.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::glyphs;
use super::text::{put, wrap};
use super::theme::{Look, Part};
use super::widget::columns;

/// Before its text, and after it.
const LEAD: u16 = 1;
const AFTER: u16 = 2;
/// The rows that it takes where its text has one line, with the empty one under it.
pub const ROWS: u16 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    /// What is said over them.
    pub text: Option<String>,
    /// How old they are: for their first line.
    pub age: Option<String>,
    /// Whether they are old data.
    pub muted: bool,
}

impl Said {
    /// Draws its text, and an empty row, in the first rows of `area`; what is left of it.
    pub fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Rect {
        let Some(text) = &self.text else {
            return area;
        };
        let text = format!("{} {text}", glyphs::WRONG);
        let room = area.width.saturating_sub(LEAD + AFTER);
        let lines = wrap(&text, usize::from(room));
        let taken = columns(lines.len() + 1).min(area.height);
        let style = look.style(Part::Wrong);
        for (line, y) in lines.iter().zip(area.y..area.y + taken) {
            put(buf, (area.x + LEAD, y), line, room, style, look);
        }
        Rect {
            y: area.y + taken,
            height: area.height - taken,
            ..area
        }
    }
}
