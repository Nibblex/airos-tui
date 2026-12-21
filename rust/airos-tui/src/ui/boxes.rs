//! A box (DESIGN.md, Elevation, Shapes and Components): over the content, which stays in sight
//! around it; square corners, its title in its top border, its border in `{colors.accent}`, or in
//! `{colors.warn}` or `{colors.bad}`, and one empty column, and one empty row, inside.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::glyphs;
use super::text::{paint, put, width};
use super::theme::{Kind, Look, Part};
use super::widget::columns;

/// What the border and the empty column and row inside take, on each side.
pub const EDGE: u16 = 2;

/// The box's size for what it holds: `inside` columns and rows.
pub fn outer(inside: (u16, u16)) -> (u16, u16) {
    (
        inside.0.saturating_add(2 * EDGE),
        inside.1.saturating_add(2 * EDGE),
    )
}

/// Where a box of `size` goes over `room`: in its middle, and no larger than it.
pub fn place(room: Rect, size: (u16, u16)) -> Rect {
    let (width, height) = (size.0.min(room.width), size.1.min(room.height));
    Rect {
        x: room.x + (room.width - width) / 2,
        y: room.y + (room.height - height) / 2,
        width,
        height,
    }
}

/// Draws a box's border over `area`, with `title`, and paints its inside; what it holds goes in the
/// area that it gives.
pub fn draw(area: Rect, buf: &mut Buffer, title: &str, kind: Kind, look: &Look) -> Rect {
    let area = area.intersection(buf.area);
    if area.width < 2 || area.height < 2 {
        return Rect::default();
    }
    paint(buf, area, look.style(Part::Plain));
    let border = look.style(Part::Border(kind));
    let inner = area.width - 2;
    let line = glyphs::HORIZONTAL.repeat(usize::from(inner));
    for (y, left, right) in [
        (area.y, glyphs::TOP_LEFT, glyphs::TOP_RIGHT),
        (area.bottom() - 1, glyphs::BOTTOM_LEFT, glyphs::BOTTOM_RIGHT),
    ] {
        put(buf, (area.x, y), left, 1, border, look);
        put(buf, (area.x + 1, y), &line, inner, border, look);
        put(buf, (area.right() - 1, y), right, 1, border, look);
    }
    for y in area.y + 1..area.bottom() - 1 {
        put(buf, (area.x, y), glyphs::VERTICAL, 1, border, look);
        put(
            buf,
            (area.right() - 1, y),
            glyphs::VERTICAL,
            1,
            border,
            look,
        );
    }
    let room = inner.saturating_sub(4);
    if !title.is_empty() && room > 0 {
        let shown = columns(width(title)).min(room);
        paint(
            buf,
            Rect::new(area.x + 2, area.y, shown + 2, 1),
            look.style(Part::Plain),
        );
        put(buf, (area.x + 3, area.y), title, room, border, look);
    }
    Rect {
        x: area.x + EDGE,
        y: area.y + EDGE,
        width: area.width.saturating_sub(2 * EDGE),
        height: area.height.saturating_sub(2 * EDGE),
    }
}
