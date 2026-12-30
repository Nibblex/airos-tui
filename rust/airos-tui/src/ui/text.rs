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
/// line of the text stay, and what follows the first line of a `·` starts where its text does
/// (E03-REQ-137.7).
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut out = Vec::new();
    for line in lines(text) {
        wrap_line(&line, columns, &mut out);
    }
    out
}

/// The columns before the text of a line that starts with `·`, or none in any other, and where they
/// would leave it no room.
fn hanging(line: &str, columns: usize) -> usize {
    let text = line.trim_start_matches(' ');
    let bullet = text.strip_prefix(glyphs::DOT);
    let before = line.len() - text.len() + 2;
    if bullet.is_some_and(|text| text.starts_with(' ')) && 2 * before <= columns {
        before
    } else {
        0
    }
}

fn wrap_line(line: &str, columns: usize, out: &mut Vec<String>) {
    let hanging = hanging(line, columns);
    let (before, room) = (" ".repeat(hanging), columns - hanging);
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
            while width(rest) > room {
                let (head, tail) = split_at(rest, room);
                out.push(format!("{before}{head}"));
                rest = tail;
            }
            row = format!("{before}{rest}");
            used = hanging + width(rest);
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

/// What becomes of a part of a text where the text does not fit whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Narrow {
    Stays,
    /// It goes, the last one of these first.
    Goes,
    /// Once none is left to go, it is cut with `…`.
    IsCut,
}

/// A text of one row in parts, which loses the least of them where it does not fit whole
/// (E03-REQ-101.13, 140.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts(Vec<(String, Narrow)>);

impl Parts {
    pub fn new<S: Into<String>>(parts: impl IntoIterator<Item = (S, Narrow)>) -> Self {
        let parts = parts.into_iter();
        Self(parts.map(|(text, part)| (text.into(), part)).collect())
    }

    pub fn whole(&self) -> String {
        self.0.iter().map(|(text, _)| text.as_str()).collect()
    }

    /// What of it goes in that many columns. (Where not even that fits, the row that has it cuts it.)
    pub fn fitted(&self, columns: usize) -> String {
        let mut left: Vec<&(String, Narrow)> = self.0.iter().collect();
        let wide = |parts: &[&(String, Narrow)]| -> usize {
            parts.iter().map(|(text, _)| width(text)).sum()
        };
        while wide(&left) > columns
            && let Some(last) = left.iter().rposition(|(_, part)| *part == Narrow::Goes)
        {
            left.remove(last);
        }
        let over = wide(&left).saturating_sub(columns);
        let text = |(text, part): &&(String, Narrow)| match part {
            Narrow::IsCut if over > 0 => cut(text, width(text).saturating_sub(over).max(1)),
            _ => text.clone(),
        };
        left.iter().map(text).collect()
    }
}

impl From<String> for Parts {
    /// One that is cut as any other row.
    fn from(text: String) -> Self {
        Self(vec![(text, Narrow::Stays)])
    }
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
