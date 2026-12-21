//! A text as the screen draws it (AD-54): made drawable, cut with `…` and wrapped, in ratatui's
//! columns. Every text is drawn by `put`, through `glyphs::shown`.
//!
//! A text of the antenna may hold what ratatui would drop with no trace (`Buffer::set_stringn` skips
//! a grapheme with a control character): NUL goes away, as the Python's `_clean` does; a tab becomes
//! a space; any other control character becomes `?` (E03-REQ-77 to E03-REQ-77.2). A paragraph ends
//! its lines at a line feed, and a row draws it as `?` (E03-REQ-77.3, E03-REQ-77.4).

use std::borrow::Cow;

use ratatui::buffer::{Buffer, CellWidth as _};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;

use super::glyphs;
use super::theme::Look;

/// `text` as a row draws it.
pub fn clean(text: &str) -> Cow<'_, str> {
    if !text.contains(char::is_control) {
        return Cow::Borrowed(text);
    }
    let drawable = |c: char| match c {
        '\0' => None,
        '\t' => Some(' '),
        c if c.is_control() => Some('?'),
        c => Some(c),
    };
    Cow::Owned(text.chars().filter_map(drawable).collect())
}

/// The lines of `text` as a paragraph has them, each as a row draws it: a line feed ends one, and
/// `\r\n` is one line end; a `\r` that no line feed follows is drawn, as `?`.
pub fn lines(text: &str) -> Vec<String> {
    let ends = text.matches('\n').count();
    let line = |(i, line): (usize, &str)| {
        let line = if i < ends {
            line.strip_suffix('\r').unwrap_or(line)
        } else {
            line
        };
        clean(line).into_owned()
    };
    text.split('\n').enumerate().map(line).collect()
}

/// The graphemes of a drawable text, each with its columns.
fn graphemes(text: &str) -> Vec<(&str, usize)> {
    let span = Span::raw(text);
    let mut out = Vec::new();
    let mut at = 0;
    for grapheme in span.styled_graphemes(Style::new()) {
        let end = at + grapheme.symbol.len();
        if let Some(symbol) = text.get(at..end) {
            out.push((symbol, usize::from(grapheme.symbol.cell_width())));
        }
        at = end;
    }
    out
}

/// The columns of `text`, as a row draws it.
pub fn width(text: &str) -> usize {
    graphemes(&clean(text))
        .iter()
        .map(|(_, columns)| columns)
        .sum()
}

/// `text`, as a row draws it, in `columns` at most: cut with `…` in its last column when it is wider
/// (E03-REQ-78.5).
pub fn cut(text: &str, columns: usize) -> String {
    let text = clean(text);
    if width(&text) <= columns {
        return text.into_owned();
    }
    if columns == 0 {
        return String::new();
    }
    let (mut used, mut end) = (0, 0);
    for (grapheme, wide) in graphemes(&text) {
        if used + wide > columns - 1 {
            break;
        }
        used += wide;
        end += grapheme.len();
    }
    format!("{}{}", text.get(..end).unwrap_or_default(), glyphs::CUT)
}

/// `text` as a paragraph of `columns`: its own lines, each wrapped between words, and only a word
/// wider than a line split (E03-REQ-78.6). The spaces where a line breaks go; those that start a
/// line of the text stay.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut out = Vec::new();
    for line in lines(text) {
        wrap_line(&line, columns, &mut out);
    }
    out
}

fn wrap_line(line: &str, columns: usize, out: &mut Vec<String>) {
    let (mut row, mut used) = (String::new(), 0);
    let mut spaces = 0;
    let mut first = true;
    for word in line.split(' ') {
        if word.is_empty() {
            spaces += 1;
            continue;
        }
        let gap = if first { spaces } else { spaces + 1 };
        let wide = width(word);
        if used + gap + wide <= columns {
            row.push_str(&" ".repeat(gap));
            row.push_str(word);
            used += gap + wide;
        } else {
            if used > 0 {
                out.push(std::mem::take(&mut row));
            }
            let mut rest = word;
            while width(rest) > columns {
                let (head, tail) = split_at(rest, columns);
                out.push(head.to_owned());
                rest = tail;
            }
            row = rest.to_owned();
            used = width(rest);
        }
        (spaces, first) = (0, false);
    }
    if used > 0 || first || !row.is_empty() {
        out.push(row);
    }
}

/// The first `columns` of a word, at least one grapheme, and the rest.
fn split_at(word: &str, columns: usize) -> (&str, &str) {
    let (mut used, mut end) = (0, 0);
    for (grapheme, wide) in graphemes(word) {
        if end > 0 && used + wide > columns {
            break;
        }
        used += wide;
        end += grapheme.len();
    }
    (
        word.get(..end).unwrap_or(word),
        word.get(end..).unwrap_or_default(),
    )
}

/// Draws `text` as a row at (`x`, `y`), in `columns` at most, cut with `…` and through the
/// fallback; the columns that it took.
pub fn put(
    buf: &mut Buffer,
    at: (u16, u16),
    text: &str,
    columns: u16,
    style: Style,
    look: &Look,
) -> u16 {
    let (x, y) = at;
    let right = x.saturating_add(columns).min(buf.area.right());
    let text = cut(text, usize::from(right.saturating_sub(x)));
    let text = glyphs::shown(&text, look.fallback);
    let mut column = x;
    for (grapheme, wide) in graphemes(&text) {
        let wide = u16::try_from(wide).unwrap_or(u16::MAX);
        if wide == 0 {
            continue;
        }
        if column.saturating_add(wide) > right {
            break;
        }
        for (i, at) in (column..column + wide).enumerate() {
            if let Some(cell) = buf.cell_mut((at, y)) {
                cell.reset();
                cell.set_symbol(if i == 0 { grapheme } else { " " });
                cell.set_style(style);
            }
        }
        column += wide;
    }
    column - x
}

/// Paints `area` with `style` and nothing written: what `{colors.surface}`, a focused row or a field
/// is before its text.
pub fn paint(buf: &mut Buffer, area: Rect, style: Style) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.reset();
                cell.set_style(style);
            }
        }
    }
}
