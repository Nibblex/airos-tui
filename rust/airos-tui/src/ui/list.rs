//! A list (EXPERIENCE.md, Component Patterns, Texts that do not fit; DESIGN.md, Row of a list): one
//! row per option, each on one line, its mark, its label and its value, or its cells under a heading
//! row. ↑↓ moves, Enter gives the row, Esc and ← go back; it keeps its row.

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::help;
use super::scroll::{self, Window};
use super::text::{paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, enter, plain, up_down};

/// `{spacing.label}`: the least columns of the labels, with the gap after them.
pub const LABEL: usize = 22;
/// The columns before a row's text: a space, its mark and a space.
const LEAD: u16 = 3;
/// Between two cells.
const GAP: usize = 2;

/// A row: its mark (one column: `+`, `→`…), its cells (a label and a value, or one for each column)
/// and its help.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub mark: String,
    pub cells: Vec<String>,
    pub help: String,
}

impl Row {
    pub fn new<S: Into<String>>(cells: impl IntoIterator<Item = S>) -> Self {
        Self {
            cells: cells.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn help(self, help: impl Into<String>) -> Self {
        Self {
            help: help.into(),
            ..self
        }
    }

    #[must_use]
    pub fn mark(self, mark: impl Into<String>) -> Self {
        Self {
            mark: mark.into(),
            ..self
        }
    }
}

/// A list, and the row that has its focus.
#[derive(Clone, Debug, Default)]
pub struct List {
    rows: Vec<Row>,
    /// The heading row's titles, if it has columns.
    columns: Vec<String>,
    focus: usize,
    /// Whether the focus is in it: else its row is not marked.
    pub focused: bool,
    /// What Enter does, on the keys row.
    pub enter: String,
    /// What is in sight, as last drawn.
    window: Cell<Window>,
}

impl List {
    pub fn new(rows: Vec<Row>) -> Self {
        Self {
            rows,
            focused: true,
            enter: tr("open", &[]),
            ..Self::default()
        }
    }

    /// With a heading row, in `{colors.muted}` (E03-REQ-78.11).
    #[must_use]
    pub fn with_columns<S: Into<String>>(self, titles: impl IntoIterator<Item = S>) -> Self {
        Self {
            columns: titles.into_iter().map(Into::into).collect(),
            ..self
        }
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn focus(&self) -> usize {
        self.focus
    }

    pub fn set_focus(&mut self, row: usize) {
        self.focus = row.min(self.rows.len().saturating_sub(1));
    }

    /// Drawn whole in a place that scrolls, it has every row in its window: `rows` are those in
    /// sight, which PgUp and PgDn move.
    pub(super) fn set_page(&self, rows: usize) {
        self.window.set(Window {
            shown: rows,
            ..self.window.get()
        });
    }

    /// ↑↓, PgUp, PgDn, Home and End move; Enter gives the row; Esc and ← go back.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        let last = self.rows.len().saturating_sub(1);
        let page = self.window.get().shown.max(1);
        let to = match plain(event) {
            Some(KeyCode::Up) => self.focus.saturating_sub(1),
            Some(KeyCode::Down) => (self.focus + 1).min(last),
            Some(KeyCode::PageUp) => self.focus.saturating_sub(page),
            Some(KeyCode::PageDown) => (self.focus + page).min(last),
            Some(KeyCode::Home) => 0,
            Some(KeyCode::End) => last,
            Some(KeyCode::Enter) if !self.rows.is_empty() => return Answer::Given(self.focus),
            Some(KeyCode::Esc | KeyCode::Left) => return Answer::Cancelled,
            _ => return Answer::Ignored,
        };
        self.focus = to;
        Answer::Going
    }

    /// The keys that do something now.
    pub fn hints(&self) -> Vec<Hint> {
        let mut out = Vec::new();
        if self.rows.len() > 1 {
            out.push(Hint::new(up_down(), tr("choose", &[])));
        }
        if !self.rows.is_empty() {
            out.push(Hint::new(&enter(), self.enter.clone()));
        }
        out.push(Hint::new(ESC, tr("back", &[])));
        out
    }

    /// The columns of each cell in a row of `text` columns, its gap included: with a heading row,
    /// what each column needs, the last one taking what is left; else the labels' column, from
    /// `{spacing.label}` to half of the row, and the value the rest (E03-REQ-78.8).
    pub fn widths(&self, text: usize) -> Vec<usize> {
        let count = self.count();
        if count <= 1 {
            return vec![text];
        }
        let mut out = Vec::new();
        let mut left = text;
        for i in 0..count - 1 {
            let wanted = if self.columns.is_empty() {
                self.needed(i).max(LABEL).min(text / 2)
            } else {
                self.needed(i)
            };
            out.push(wanted.min(left));
            left -= wanted.min(left);
        }
        out.push(left);
        out
    }

    /// The cells of its widest row, or of its heading row.
    fn count(&self) -> usize {
        let cells = self.rows.iter().map(|row| row.cells.len());
        cells.chain([self.columns.len()]).max().unwrap_or(0)
    }

    /// The columns that cell `i` of every row and of the heading row needs, with the gap after it.
    fn needed(&self, i: usize) -> usize {
        let rows = self.rows.iter().filter_map(|row| row.cells.get(i));
        let heading = self.columns.get(i).into_iter();
        rows.chain(heading)
            .map(|cell| width(cell))
            .max()
            .unwrap_or(0)
            + GAP
    }

    /// The columns and rows of a place where it shows every row whole and in sight, as a box that
    /// holds it wants: a row's lead and text, as `widths` gives them, and its rows with the heading
    /// row.
    pub(crate) fn whole_size(&self) -> (usize, usize) {
        let count = self.count();
        let last = self.needed(count.saturating_sub(1)) - GAP;
        let before = (0..count.saturating_sub(1)).map(|i| self.needed(i));
        let text = if self.columns.is_empty() {
            // (each label's column from `{spacing.label}`, and at most half of the row)
            let labels: usize = before.clone().map(|needed| needed.max(LABEL)).sum();
            (labels + last).max(2 * before.max().unwrap_or(0))
        } else {
            before.sum::<usize>() + last
        };
        let heading = usize::from(!self.columns.is_empty());
        (usize::from(LEAD) + text, self.rows.len() + heading)
    }

    /// Whether row `i` is cut in a row of `text` columns.
    fn is_cut(&self, i: usize, text: usize) -> bool {
        let Some(row) = self.rows.get(i) else {
            return false;
        };
        let widths = self.widths(text);
        let last = widths.len().saturating_sub(1);
        let cut = |(j, cell): (usize, &String)| {
            let room = widths.get(j).copied().unwrap_or(0);
            width(cell)
                > if j == last {
                    room
                } else {
                    room.saturating_sub(GAP)
                }
        };
        row.cells.iter().enumerate().any(cut)
    }

    /// Row `i` whole: its label and its value, or its cells.
    pub fn whole(&self, i: usize) -> String {
        let Some(row) = self.rows.get(i) else {
            return String::new();
        };
        match row.cells.as_slice() {
            [label, value] if self.columns.is_empty() => format!("{label}: {value}"),
            cells => cells.join(&format!(" {} ", glyphs::DOT)),
        }
    }

    /// The help line of the focused row in a list `area` wide: the row whole first when it is cut,
    /// then its help.
    pub fn help_text(&self, text: usize) -> String {
        let Some(row) = self.rows.get(self.focus) else {
            return String::new();
        };
        if !self.is_cut(self.focus, text) {
            return row.help.clone();
        }
        let whole = self.whole(self.focus);
        if row.help.is_empty() {
            whole
        } else {
            format!("{whole}\n{}", row.help)
        }
    }

    /// The list with its help line under it, which takes the lines it needs (E03-REQ-78.9, 78.10).
    pub fn draw_with_help(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let least = 2 + u16::from(!self.columns.is_empty());
        let mut text = self.text_columns(area.width, false);
        let (mut above, mut below) = help::split(area, &self.help_text(text), least);
        if self.scrolls(above) {
            text = self.text_columns(area.width, true);
            (above, below) = help::split(area, &self.help_text(text), least);
        }
        let cursor = self.draw(above, buf, look);
        help::draw(below, buf, &self.help_text(text), look);
        cursor
    }

    /// The columns of a row's text in a list `area` wide, with the scroll mark or without.
    fn text_columns(&self, area: u16, scrolls: bool) -> usize {
        usize::from(area.saturating_sub(LEAD + if scrolls { 2 } else { 0 }))
    }

    /// Whether its rows go past `area`.
    fn scrolls(&self, area: Rect) -> bool {
        let rows = usize::from(area.height).saturating_sub(usize::from(!self.columns.is_empty()));
        self.rows.len() > rows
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
        let scrolls = self.scrolls(area);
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
        let window = Window::around(self.window.get().offset, self.focus, rows, self.rows.len());
        self.window.set(window);
        let top = area.y + heading;
        let row_width = area.width - if scrolls { 2 } else { 0 };
        let mut cursor = None;
        for (i, y) in (window.offset..window.offset + window.shown).zip(top..) {
            let row = &self.rows[i];
            let focused = self.focused && i == self.focus;
            let part = if focused { Part::Focused } else { Part::Plain };
            paint(buf, Rect::new(area.x, y, row_width, 1), look.style(part));
            put(buf, (area.x + 1, y), &row.mark, 1, look.style(part), look);
            Line {
                at: (x, y),
                widths: &widths,
                part,
            }
            .cells(buf, &row.cells, look);
            if focused {
                cursor = Some(Position::new(x, y));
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
