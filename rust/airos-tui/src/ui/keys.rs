//! The keys row (DESIGN.md, Layout; EXPERIENCE.md, Interaction Primitives): the last row, in the
//! bar's colors, with only the keys that do something at that moment, each with what it does
//! (E03-REQ-78.22). Who draws it gives those keys: each widget gives its own, and the frame adds
//! Tab, `c` and `?` where they act, and fits them in the row's width.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::text::{cut, paint, put, width};
use super::theme::{Look, Part};
use super::widget::Hint;

/// Between two keys.
const GAP: &str = "   ";

/// The row's text.
pub fn line(hints: &[Hint]) -> String {
    // (a hint with no key, as "type to change it", is its text alone)
    let hint = |hint: &Hint| match hint.key.as_str() {
        "" => hint.does.clone(),
        key => format!("{key} {}", hint.does),
    };
    hints.iter().map(hint).collect::<Vec<_>>().join(GAP)
}

/// The row's text in `room` columns, by the maintainer's rule (picture 13): `own` keys, then those
/// that `leave`, then `last`. While it does not fit, those that `leave` go, from the last; then
/// `own` are cut with `…`, and `last` stays whole at the end.
pub fn fitted(own: &[Hint], leave: &[Hint], last: Option<&Hint>, room: usize) -> String {
    for kept in (0..=leave.len()).rev() {
        let hints: Vec<Hint> = own
            .iter()
            .chain(&leave[..kept])
            .chain(last)
            .cloned()
            .collect();
        let text = line(&hints);
        if width(&text) <= room {
            return text;
        }
    }
    let Some(last) = last else {
        return cut(&line(own), room);
    };
    let tail = format!("{GAP}{}", line(std::slice::from_ref(last)));
    let head = room.saturating_sub(width(&tail));
    if own.is_empty() || head == 0 {
        return cut(&line(std::slice::from_ref(last)), room);
    }
    format!("{}{tail}", cut(&line(own), head))
}

/// Draws the row in the first row of `area`, from its second column.
pub fn draw(area: Rect, buf: &mut Buffer, hints: &[Hint], look: &Look) {
    show(area, buf, &line(hints), look);
}

/// Draws `text` as the row, in the first row of `area`, from its second column.
pub fn show(area: Rect, buf: &mut Buffer, text: &str, look: &Look) {
    if area.is_empty() {
        return;
    }
    let style = look.style(Part::Bar);
    paint(buf, Rect { height: 1, ..area }, style);
    let room = area.width.saturating_sub(2);
    put(buf, (area.x + 1, area.y), text, room, style, look);
}
