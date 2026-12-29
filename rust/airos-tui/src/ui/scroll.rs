//! The scroll mark (DESIGN.md, Components; E03-REQ-78.12): `█` for what is in sight and `░` for the
//! rest, down a column, and `↓` with what is left, or `↑` with what is before. Hidden when everything
//! fits.

use std::cell::Cell;
use std::ops::Range;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{paint, put};
use super::theme::{Look, Part};
use super::widget::columns;

/// What is in sight of `total` lines: `shown` of them from `offset`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub offset: usize,
    pub shown: usize,
    pub total: usize,
}

impl Window {
    /// The window of `shown` lines with `focus` in sight, as near to `offset` as it can be; a focus
    /// or an offset past the lines, left from a narrower window, is taken as the last one.
    pub fn around(offset: usize, focus: usize, shown: usize, total: usize) -> Self {
        let shown = shown.min(total);
        let focus = focus.min(total.saturating_sub(1));
        let mut offset = offset.min(total.saturating_sub(shown));
        if focus < offset {
            offset = focus;
        } else if shown > 0 && focus >= offset + shown {
            offset = focus + 1 - shown;
        }
        Self {
            offset,
            shown,
            total,
        }
    }

    /// Whether something is out of sight.
    pub fn scrolls(&self) -> bool {
        self.shown < self.total
    }

    /// The lines below what is in sight.
    pub fn below(&self) -> usize {
        self.total.saturating_sub(self.offset + self.shown)
    }
}

/// `↓ {count} more lines`.
pub fn more(count: usize) -> String {
    let count = count.to_string();
    tr("↓ {count} more lines", &[("count", Arg::Str(&count))])
}

/// `↑ {count} lines before`.
pub fn before(count: usize) -> String {
    let count = count.to_string();
    tr("↑ {count} lines before", &[("count", Arg::Str(&count))])
}

/// Draws the mark of `window` down `column`, if something is out of sight.
pub fn mark(column: Rect, buf: &mut Buffer, window: Window, look: &Look) {
    if !window.scrolls() || column.height == 0 || window.total == 0 {
        return;
    }
    let rows = usize::from(column.height);
    let size = (rows * window.shown / window.total).clamp(1, rows);
    // (off the top as soon as something is above, and at the bottom only at the end)
    let start = if window.below() == 0 {
        rows - size
    } else if window.offset > 0 {
        (rows * window.offset / window.total)
            .max(1)
            .min(rows - size)
    } else {
        0
    };
    for row in 0..rows {
        let (glyph, part) = if (start..start + size).contains(&row) {
            (glyphs::FULL, Part::Muted)
        } else {
            (glyphs::EMPTY, Part::Rule)
        };
        let y = column.y + u16::try_from(row).unwrap_or(u16::MAX);
        put(buf, (column.x, y), glyph, 1, look.style(part), look);
    }
}

/// Draws `↓ {count} more lines` in the row at `at`, when something is below.
pub fn left(at: Rect, buf: &mut Buffer, window: Window, look: &Look) {
    if window.below() > 0 {
        note(at, buf, &more(window.below()), look);
    }
}

/// Draws `↑ {count} lines before` in the row at `at`, when something is above.
pub fn above(at: Rect, buf: &mut Buffer, window: Window, look: &Look) {
    if window.offset > 0 {
        note(at, buf, &before(window.offset), look);
    }
}

fn note(at: Rect, buf: &mut Buffer, text: &str, look: &Look) {
    let style = look.style(Part::Muted);
    put(buf, (at.x, at.y), text, at.width, style, look);
}

/// Lines that may not fit in their place: they scroll with the focus among them, and up from there, to
/// read what is above it.
#[derive(Clone, Debug, Default)]
pub struct Tall {
    window: Cell<Window>,
    /// The first line in sight, while it was scrolled up: else the focus says it.
    raised: Option<usize>,
}

impl Tall {
    /// Scrolls `lines` up, if something is above.
    pub fn up(&mut self, lines: usize) {
        self.raised = Some(self.window.get().offset.saturating_sub(lines));
    }

    /// The lines in sight, as last drawn.
    pub fn shown(&self) -> usize {
        self.window.get().shown
    }

    /// Back to where the focus is.
    pub fn follow(&mut self) {
        self.raised = None;
    }

    /// Draws `total` lines in `area`, those of `focus` in sight, its first one before the others. `all`
    /// draws them all, one a row, in the place that it gets, and says where the cursor is: none here if
    /// that is out of sight. When they do not all fit, the scroll mark is in the last column, and
    /// what is left in the last row, from the column `x` of `area`.
    pub fn draw(
        &self,
        area: Rect,
        x: u16,
        buf: &mut Buffer,
        look: &Look,
        (total, focus): (usize, Range<usize>),
        all: impl FnOnce(Rect, &mut Buffer) -> Option<Position>,
    ) -> Option<Position> {
        let mut whole = Buffer::empty(Rect::new(0, 0, area.width, columns(total)));
        let place = whole.area;
        paint(&mut whole, place, look.style(Part::Plain));
        let cursor = all(place, &mut whole);
        let mut rows = usize::from(area.height);
        if total > rows && rows > 1 {
            rows -= 1; // (that of what is left)
        }
        let last = focus.end.saturating_sub(1);
        let window = Window::around(self.window.get().offset, last, rows, total);
        let window = Window::around(window.offset, focus.start, rows, total);
        let window = match self.raised {
            Some(offset) => Window {
                offset: offset.min(window.offset),
                ..window
            },
            None => window,
        };
        self.window.set(window);
        let top = columns(window.offset);
        for y in 0..columns(window.shown) {
            for x in 0..area.width {
                if let Some(cell) = whole.cell((x, top + y))
                    && let Some(to) = buf.cell_mut((area.x + x, area.y + y))
                {
                    *to = cell.clone();
                }
            }
        }
        if window.scrolls() {
            let column = Rect::new(area.right().saturating_sub(1), area.y, 1, area.height);
            mark(column, buf, window, look);
        }
        if rows < usize::from(area.height) {
            let room = area.width.saturating_sub(x + 2);
            let at = Rect::new(area.x + x, area.bottom() - 1, room, 1);
            left(at, buf, window, look);
        }
        let cursor = cursor.filter(|at| (top..top + columns(window.shown)).contains(&at.y))?;
        Some(Position::new(area.x + cursor.x, area.y + cursor.y - top))
    }
}
