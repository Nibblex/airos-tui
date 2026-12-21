//! A meter (DESIGN.md, Components; E03-REQ-78.19), drawn by hand: ratatui's `Gauge` always draws
//! its own `█`. `█` for its share in the color of its value, and `░` for the rest of its width in
//! `{colors.line}`.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::put;
use super::theme::{Look, Part, Token};
use super::widget::Draw;

/// `done` of `of`, in the color of `value`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meter {
    pub done: u64,
    pub of: u64,
    pub value: Token,
}

impl Meter {
    /// `done` of `of`, in `{colors.ok}` (`{components.meter}`).
    pub fn new(done: u64, of: u64) -> Self {
        Self {
            done,
            of,
            value: Token::Ok,
        }
    }

    /// The columns of `width` that its share fills, rounded as Python's `round` (the Python's
    /// `_bar`), from none to all.
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    #[allow(clippy::cast_sign_loss)]
    pub fn filled(&self, width: u16) -> u16 {
        if self.of == 0 {
            return 0;
        }
        let share = self.done.min(self.of) as f64 / self.of as f64;
        (share * f64::from(width))
            .round_ties_even()
            .clamp(0.0, f64::from(width)) as u16
    }
}

impl Draw for Meter {
    /// Along the first row of `area`.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if area.is_empty() {
            return None;
        }
        let full = self.filled(area.width);
        let value = look.style(Part::Meter(self.value));
        let bar = glyphs::FULL.repeat(usize::from(full));
        put(buf, (area.x, area.y), &bar, full, value, look);
        let rest = glyphs::EMPTY.repeat(usize::from(area.width - full));
        let track = look.style(Part::Track);
        put(
            buf,
            (area.x + full, area.y),
            &rest,
            area.width - full,
            track,
            look,
        );
        None
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        (room.width, 1)
    }
}
