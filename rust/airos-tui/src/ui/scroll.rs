//! The scroll mark (DESIGN.md, Components; E03-REQ-78.12): `█` for what is in sight and `░` for the
//! rest, down a column, and `↓` with what is left. Hidden when everything fits.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::glyphs;
use super::text::put;
use super::theme::{Look, Part};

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
        let text = more(window.below());
        put(
            buf,
            (at.x, at.y),
            &text,
            at.width,
            look.style(Part::Muted),
            look,
        );
    }
}
