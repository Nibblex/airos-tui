//! How a list is drawn: its lines, those in sight, and its help line.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::columns::{Column, GAP};
use super::{LEAD, List, Shown};
use crate::ui::heading::{self, Heading};
use crate::ui::help;
use crate::ui::scroll::{self, Window};
use crate::ui::still::Still;
use crate::ui::text::{paint, put, width};
use crate::ui::theme::{Look, Part};
use crate::ui::widget::{Draw, columns};

impl List {
    /// The list with its help line under it, which takes the lines it needs (E03-REQ-78.9, 78.10).
    pub fn draw_with_help(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let least = columns(2 + self.before(area.width));
        let mut text = self.text_columns(area.width, false);
        let (mut above, mut below) = help::split(area, &self.help_text(text), least);
        if self.lines(above).1 {
            text = self.text_columns(area.width, true);
            (above, below) = help::split(area, &self.help_text(text), least);
        }
        let cursor = self.draw(above, buf, look);
        help::draw(below, buf, &self.help_text(text), look);
        cursor
    }

    /// Draws row `i` in the first row of `at`, its cells in `widths`; where the cursor is, if it has the
    /// focus.
    fn draw_row(
        &self,
        i: usize,
        at: Rect,
        buf: &mut Buffer,
        look: &Look,
        widths: &[usize],
    ) -> Option<Position> {
        let row = self.rows.get(i)?;
        let focused = self.focused && i == self.focus;
        let part = if focused { Part::Focused } else { Part::Plain };
        paint(buf, at, look.style(part));
        put(buf, (at.x + 1, at.y), &row.mark, 1, look.style(part), look);
        let whole = [usize::from(at.width.saturating_sub(LEAD))];
        let is_alone = self.is_alone(row);
        let line = Line {
            at: (at.x + LEAD, at.y),
            widths: if is_alone { &whole } else { widths },
            columns: if is_alone { &[] } else { &self.columns },
            part,
        };
        match &row.parts {
            Some(parts) => line.cells(buf, [parts.fitted(whole[0]).as_str()], look),
            None => line.cells(buf, row.cells.iter().map(String::as_str), look),
        }
        focused.then(|| Position::new(at.x + LEAD, at.y))
    }

    /// The lines to have in sight, the first and the last one: what is under way, if something is; else
    /// the focused row, with its group's heading if it is its first.
    fn followed(&self, lines: &[Shown]) -> (usize, usize) {
        let going = (self.groups.iter()).position(|group| {
            let still = group.still.as_ref();
            still.is_some_and(|still| matches!(still, Still::Progress { .. }))
        });
        if let Some(group) = going {
            let is_its = |line: &Shown| *line == Shown::Heading(group);
            let first = lines.iter().position(is_its).unwrap_or(0);
            let its = lines.iter().skip(first + 1);
            let its = its.take_while(|line| matches!(line, Shown::Still(_)));
            return (first, first + its.count());
        }
        let is_focused = |line: &Shown| *line == Shown::Row(self.focus);
        let at = lines.iter().position(is_focused).unwrap_or(0);
        let headed = at > 0 && matches!(lines.get(at - 1), Some(Shown::Heading(_)));
        (at - usize::from(headed), at)
    }

    /// Draws what stays over the rows, in the first ones of `area`: the heading and the text, with an
    /// empty row after them. What is left of it.
    fn draw_over(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Rect {
        let Some((title, _)) = &self.over else {
            return area;
        };
        Heading::new(title.fitted(heading::room(area.width))).draw(area, buf, look);
        let lines = self.text_over(area.width);
        let room = area.width.saturating_sub(2);
        for (line, y) in lines.iter().zip(area.y + 1..area.bottom()) {
            put(
                buf,
                (area.x + 1, y),
                line,
                room,
                look.style(Part::Plain),
                look,
            );
        }
        let taken = columns(lines.len() + 2).min(area.height);
        Rect {
            y: area.y + taken,
            height: area.height - taken,
            ..area
        }
    }

    /// The lines in sight in `rows`.
    fn window(&self, lines: &[Shown], rows: usize) -> Window {
        let (first, last) = self.followed(lines);
        let window = Window::around(self.window.get().offset, last, rows, lines.len());
        if last - first < rows {
            Window::around(window.offset, first, rows, lines.len())
        } else {
            window
        }
    }
}

/// How a row is drawn: where, in how many columns, under which ones, and with which style.
struct Line<'a> {
    at: (u16, u16),
    widths: &'a [usize],
    columns: &'a [Column],
    part: Part,
}

impl Line<'_> {
    /// Draws its cells, each cut with `…` in its column but the gap (E03-REQ-78.7), at the end of it if
    /// they end together (E03-REQ-123.20). One whose column went is not there.
    fn cells<'a>(&self, buf: &mut Buffer, cells: impl IntoIterator<Item = &'a str>, look: &Look) {
        let style = look.style(self.part);
        let mut x = self.at.0;
        for (j, (cell, room)) in cells.into_iter().zip(self.widths).enumerate() {
            let text = if j + 1 == self.widths.len() {
                *room
            } else {
                room.saturating_sub(GAP)
            };
            let ends = self.columns.get(j).is_some_and(|column| column.ends);
            let before = if ends {
                text.saturating_sub(width(cell))
            } else {
                0
            };
            let at = x.saturating_add(columns(before));
            put(
                buf,
                (at, self.at.1),
                cell,
                columns(text - before),
                style,
                look,
            );
            x = x.saturating_add(columns(*room));
        }
    }
}

impl Draw for List {
    /// What stays over it, its heading row, if it has columns, and the rows that fit, its focused row in
    /// sight; with the scroll mark and `↓ {count} more lines` when they do not all fit (E03-REQ-78.12).
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        if usize::from(area.height) <= self.before(area.width) || area.width <= LEAD {
            return None;
        }
        let heading = u16::from(self.is_headed());
        let (lines, scrolls) = self.lines(area);
        let area = self.draw_over(area, buf, look);
        let text = self.text_columns(area.width, scrolls);
        let widths = self.widths(text);
        let x = area.x + LEAD;
        if heading == 1 {
            let line = Line {
                at: (x, area.y),
                widths: &widths,
                columns: &self.columns,
                part: Part::Muted,
            };
            let titles = self.columns.iter().map(|column| column.title.as_str());
            line.cells(buf, titles, look);
        }
        let rows = usize::from(area.height - heading) - usize::from(scrolls);
        let window = self.window(&lines, rows);
        self.window.set(window);
        let top = area.y + heading;
        let row_width = area.width - if scrolls { 2 } else { 0 };
        let mut cursor = None;
        let shown = lines.iter().skip(window.offset).take(window.shown);
        for (line, y) in shown.zip(top..) {
            let at = Rect::new(area.x, y, row_width, 1);
            match line {
                Shown::Row(i) => cursor = cursor.or(self.draw_row(*i, at, buf, look, &widths)),
                Shown::Heading(group) => {
                    if let Some(group) = self.groups.get(*group) {
                        let title = group.title.fitted(heading::room(row_width));
                        Heading::new(title).draw(at, buf, look);
                    }
                }
                Shown::Still(line) => {
                    let place = Rect::new(x, y, columns(text), 1);
                    line.draw(place, buf, look);
                }
                Shown::Empty => {}
            }
        }
        if scrolls {
            let bottom = area.bottom() - 1;
            scroll::left(Rect::new(x, bottom, columns(text), 1), buf, window, look);
            let column = Rect::new(area.right() - 1, top, 1, area.height - heading);
            scroll::mark(column, buf, window, look);
        }
        cursor
    }
}
