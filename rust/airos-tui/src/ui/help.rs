//! The help line (DESIGN.md, Layout and Components; EXPERIENCE.md, Texts that do not fit): under a
//! rule, the last `{spacing.help}` rows of the content, or more when its text needs them, which it
//! takes from what is above (E03-REQ-78.9).

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::heading::rule;
use super::text::{put, wrap};
use super::theme::{Look, Part};

/// `{spacing.help}`: the rows it takes at least, under its rule.
pub const ROWS: u16 = 2;

/// The lines of `text` in a help line `width` columns wide, from its second one.
pub fn lines(text: &str, width: u16) -> Vec<String> {
    wrap(text, usize::from(width.saturating_sub(2)))
}

/// `area` split into what is above the help line, which keeps `least` rows at least, and the help
/// line with its rule.
pub fn split(area: Rect, text: &str, least: u16) -> (Rect, Rect) {
    let needed = u16::try_from(lines(text, area.width).len()).unwrap_or(u16::MAX);
    let room = area.height.saturating_sub(least);
    let height = (needed.max(ROWS) + 1).min(room);
    let above = Rect {
        height: area.height - height,
        ..area
    };
    let help = Rect {
        y: area.y + above.height,
        height,
        ..area
    };
    (above, help)
}

/// Draws the rule in the first row of `area`, and `text` under it, each line from its second column.
pub fn draw(area: Rect, buf: &mut Buffer, text: &str, look: &Look) {
    if area.is_empty() {
        return;
    }
    rule(area, buf, look);
    let style = look.style(Part::Plain);
    let room = area.width.saturating_sub(2);
    for (line, y) in lines(text, area.width)
        .iter()
        .zip(area.y + 1..area.bottom())
    {
        put(buf, (area.x + 1, y), line, room, style, look);
    }
}
