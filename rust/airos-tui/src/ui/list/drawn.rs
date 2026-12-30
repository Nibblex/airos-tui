//! How a list is drawn: its lines, those in sight, and its help line.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::{GAP, LEAD, List, Shown};
use crate::ui::heading::{self, Heading};
use crate::ui::help;
use crate::ui::scroll::{self, Window};
use crate::ui::still::Still;
use crate::ui::text::{paint, put};
use crate::ui::theme::{Look, Part};
use crate::ui::widget::{Draw, columns};

impl List {
    /// The list with its help line under it, which takes the lines it needs (E03-REQ-78.9, 78.10).
    pub fn draw_with_help(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let least = 2 + u16::from(!self.columns.is_empty());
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
        let line = Line {
            at: (at.x + LEAD, at.y),
            widths: if self.is_alone(row) { &whole } else { widths },
            part,
        };
        match &row.parts {
            Some(parts) => line.cells(buf, &[parts.fitted(whole[0])], look),
            None => line.cells(buf, &row.cells, look),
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

/// How a row is drawn: where, in how many columns, and with which style.
struct Line<'a> {
    at: (u16, u16),
    widths: &'a [usize],
    part: Part,
}

impl Line<'_> {
    /// Draws its cells, each cut with `…` in its column but the gap (E03-REQ-78.7).
    fn cells(&self, buf: &mut Buffer, cells: &[String], look: &Look) {
        let style = look.style(self.part);
        let mut x = self.at.0;
        for (j, (cell, room)) in cells.iter().zip(self.widths).enumerate() {
            let text = if j + 1 == self.widths.len() {
                *room
            } else {
                room.saturating_sub(GAP)
            };
            put(buf, (x, self.at.1), cell, columns(text), style, look);
            x = x.saturating_add(columns(*room));
        }
    }
}

impl Draw for List {
    /// Its heading row, if it has columns, and the rows that fit, its focused row in sight; with the
    /// scroll mark and `↓ {count} more lines` when they do not all fit (E03-REQ-78.12).
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        let heading = u16::from(!self.columns.is_empty());
        if area.height <= heading || area.width <= LEAD {
            return None;
        }
        let (lines, scrolls) = self.lines(area);
        let text = self.text_columns(area.width, scrolls);
        let widths = self.widths(text);
        let x = area.x + LEAD;
        if heading == 1 {
            let line = Line {
                at: (x, area.y),
                widths: &widths,
                part: Part::Muted,
            };
            line.cells(buf, &self.columns, look);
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
