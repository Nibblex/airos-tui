//! A list (EXPERIENCE.md, Component Patterns, Texts that do not fit; DESIGN.md, Row of a list): one
//! row per option, each on one line, its mark, its label and its value, or its cells under a heading
//! row; and the rows in groups, each under its heading, with an empty row between two. A group may have a
//! text, or what is under way, in the place of its rows (`still`). A heading and a text may stay over all
//! of it as it scrolls. ↑↓ moves, Enter gives the row, Esc and ← go back; it keeps its row.

pub mod columns;
mod drawn;

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;

use self::columns::{Column, GAP};
use super::glyphs;
use super::scroll::Window;
use super::still::{self, Still};
use super::text::{Parts, width, wrap};
use super::widget::{Answer, ESC, Hint, enter, plain, up_down};

/// `{spacing.label}`: the least columns of the labels, with the gap after them.
pub const LABEL: usize = 22;
/// The columns before a row's text: a space, its mark and a space.
const LEAD: u16 = 3;

/// A row: its mark (one column: `+`, `→`…), its cells (a label and a value, or one for each column; one
/// alone takes the whole row, among columns too), its help, and what Enter does on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub mark: String,
    pub cells: Vec<String>,
    pub help: String,
    /// On the keys row, if it is not the list's: empty where it does nothing.
    pub enter: Option<String>,
    /// Whether an empty row parts it from the row before it.
    pub apart: bool,
    /// Its one cell in parts, if it loses some of them before it is cut.
    parts: Option<Parts>,
}

impl Row {
    pub fn new<S: Into<String>>(cells: impl IntoIterator<Item = S>) -> Self {
        Self {
            cells: cells.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// One text, in parts (E03-REQ-140.1).
    pub fn of_parts(parts: Parts) -> Self {
        Self {
            parts: Some(parts.clone()),
            ..Self::new([parts.whole()])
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

    #[must_use]
    pub fn enter(self, enter: impl Into<String>) -> Self {
        Self {
            enter: Some(enter.into()),
            ..self
        }
    }

    #[must_use]
    pub fn apart(self) -> Self {
        Self {
            apart: true,
            ..self
        }
    }
}

/// What a group has under its heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Rows(Vec<Row>),
    Still(Still),
}

/// A group, as the list holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Group {
    title: Parts,
    /// The first row from it on.
    first: usize,
    /// What it has in the place of rows.
    still: Option<Still>,
}

/// A line of a list's drawing, but for its heading row.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shown {
    /// A group's heading, by its place in `List::groups`.
    Heading(usize),
    /// Between two groups, or before a row that is apart.
    Empty,
    Row(usize),
    Still(still::Line),
}

/// A list, and the row that has its focus.
#[derive(Clone, Debug, Default)]
pub struct List {
    rows: Vec<Row>,
    /// Its groups, if it has some.
    groups: Vec<Group>,
    /// What the heading row has, if it has columns.
    columns: Vec<Column>,
    /// The heading and the text that stay over the rows, if there are some.
    over: Option<(Parts, String)>,
    focus: usize,
    /// Whether the focus is in it: else its row is not marked, and has no help line.
    pub focused: bool,
    /// What Enter does, on the keys row.
    pub enter: String,
    /// And what Esc does.
    pub back: String,
    /// What is in sight, as last drawn.
    window: Cell<Window>,
}

impl List {
    pub fn new(rows: Vec<Row>) -> Self {
        Self {
            rows,
            focused: true,
            enter: tr("open", &[]),
            back: tr("back", &[]),
            ..Self::default()
        }
    }

    /// Its rows in groups, each under its title. One with no row is not there.
    pub fn grouped(groups: impl IntoIterator<Item = (String, Vec<Row>)>) -> Self {
        let groups = groups.into_iter();
        Self::of_groups(groups.map(|(title, rows)| (title.into(), Body::Rows(rows))))
    }

    /// The same, where a group may have something else than rows.
    pub fn of_groups(groups: impl IntoIterator<Item = (Parts, Body)>) -> Self {
        let (mut rows, mut shown) = (Vec::new(), Vec::new());
        for (title, body) in groups {
            let first = rows.len();
            let still = match body {
                Body::Rows(group) if group.is_empty() => continue,
                Body::Rows(group) => {
                    rows.extend(group);
                    None
                }
                Body::Still(still) => Some(still),
            };
            shown.push(Group {
                title,
                first,
                still,
            });
        }
        Self {
            groups: shown,
            ..Self::new(rows)
        }
    }

    /// Another title for the group at that place, which keeps the focus and what is in sight: whether it
    /// is another one.
    pub fn set_title(&mut self, group: usize, title: Parts) -> bool {
        let group = self.groups.get_mut(group);
        group.is_some_and(|group| std::mem::replace(&mut group.title, title.clone()) != title)
    }

    /// The same, for what is in the place of the rows of a group that has none.
    pub fn set_still(&mut self, group: usize, still: Still) -> bool {
        let group = self.groups.get_mut(group);
        let its = group.and_then(|group| group.still.as_mut());
        its.is_some_and(|its| std::mem::replace(its, still.clone()) != still)
    }

    /// With a heading row, in `{colors.muted}` (E03-REQ-78.11).
    #[must_use]
    pub fn with_columns<C: Into<Column>>(self, columns: impl IntoIterator<Item = C>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            ..self
        }
    }

    /// Under a heading and a text, which stay in sight.
    #[must_use]
    pub fn under(self, title: Parts, text: impl Into<String>) -> Self {
        Self {
            over: Some((title, text.into())),
            ..self
        }
    }

    /// Another heading in its place: whether it is another one.
    pub fn set_over(&mut self, title: Parts) -> bool {
        let over = self.over.as_mut();
        over.is_some_and(|(its, _)| std::mem::replace(its, title.clone()) != title)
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
        if let Some(row) = self.rows.get(self.focus) {
            let does = row.enter.as_ref().unwrap_or(&self.enter);
            if !does.is_empty() {
                out.push(Hint::new(&enter(), does.clone()));
            }
        }
        out.push(Hint::new(ESC, self.back.clone()));
        out
    }

    /// The lines that its rows take in `text` columns, with their groups', each text whole or as short
    /// as it is.
    fn laid(&self, text: usize, is_whole: bool) -> Vec<Shown> {
        let mut out = Vec::new();
        let ungrouped = self.rows.iter().enumerate();
        for (i, row) in ungrouped.filter(|_| self.groups.is_empty()) {
            if row.apart && i > 0 {
                out.push(Shown::Empty);
            }
            out.push(Shown::Row(i));
        }
        for (at, group) in self.groups.iter().enumerate() {
            if at > 0 {
                out.push(Shown::Empty);
            }
            out.push(Shown::Heading(at));
            if let Some(still) = &group.still {
                out.extend(still.lines(text, is_whole).into_iter().map(Shown::Still));
                continue;
            }
            let next = self.groups.get(at + 1).map(|group| group.first);
            out.extend((group.first..next.unwrap_or(self.rows.len())).map(Shown::Row));
        }
        out
    }

    /// The lines of its rows in `area`, and whether they scroll there: then its last row says what is left.
    /// A text is short if its group and the ones after it do not fit there whole (E03-REQ-137.5).
    fn lines(&self, area: Rect) -> (Vec<Shown>, bool) {
        let rows = usize::from(area.height).saturating_sub(self.before(area.width));
        let laid = |scrolls, is_whole| self.laid(self.text_columns(area.width, scrolls), is_whole);
        let whole = laid(false, true);
        if whole.len() <= rows {
            return (whole, false);
        }
        let whole = laid(true, true);
        let shortens = |group: &Group| group.still.as_ref().is_some_and(Still::shortens);
        let is_its = |line: &Shown| match line {
            Shown::Heading(at) => self.groups.get(*at).is_some_and(shortens),
            _ => false,
        };
        let from = whole.iter().position(is_its);
        if from.is_none_or(|from| whole.len() - from < rows) {
            return (whole, true);
        }
        let short = laid(false, false);
        if short.len() <= rows {
            return (short, false);
        }
        (laid(true, false), true)
    }

    /// Whether it has a heading row in sight: not with no row that has its columns.
    fn is_headed(&self) -> bool {
        let has_them = |row: &Row| !self.is_alone(row);
        !self.columns.is_empty() && (self.rows.is_empty() || self.rows.iter().any(has_them))
    }

    /// The lines of the text over it, in a list `width` columns wide.
    fn text_over(&self, width: u16) -> Vec<String> {
        let text = self.over.as_ref().map(|(_, text)| text);
        text.map_or_else(Vec::new, |text| {
            wrap(text, usize::from(width.saturating_sub(2)))
        })
    }

    /// The rows before its first one, which do not scroll: the heading and the text over it, with an
    /// empty row, and the heading row.
    fn before(&self, width: u16) -> usize {
        let over = self.over.as_ref().map(|_| self.text_over(width).len() + 2);
        over.unwrap_or(0) + usize::from(self.is_headed())
    }

    /// The columns of each cell in a row of `text` columns, its gap included: with a heading row,
    /// what each column needs, the last one taking what is left (`columns` has what is lost where they
    /// do not fit); else the labels' column, from `{spacing.label}` to half of the row, and the value the
    /// rest (E03-REQ-78.8).
    pub fn widths(&self, text: usize) -> Vec<usize> {
        let count = self.count();
        if count <= 1 {
            return vec![text];
        }
        if !self.columns.is_empty() {
            let needs: Vec<usize> = (0..count).map(|i| self.needed(i)).collect();
            return columns::widths(&self.columns, &needs, text);
        }
        let mut out = Vec::new();
        let mut left = text;
        for i in 0..count - 1 {
            let wanted = self.needed(i).max(LABEL).min(text / 2);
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

    /// Whether a row is one cell alone, which takes the whole row, where others have more.
    fn is_alone(&self, row: &Row) -> bool {
        row.cells.len() == 1 && self.count() > 1
    }

    /// The columns that cell `i` of every row and of the heading row needs, with the gap after it.
    fn needed(&self, i: usize) -> usize {
        let rows = self.rows.iter().filter(|row| !self.is_alone(row));
        let rows = rows.filter_map(|row| row.cells.get(i));
        let heading = self.columns.get(i).map(|column| &column.title);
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
        let alone = self.rows.iter().filter(|row| self.is_alone(row));
        let alone = alone.filter_map(|row| row.cells.first());
        let alone = alone.map(|cell| width(cell)).max().unwrap_or(0);
        let rows = self.laid(text, true).len() + usize::from(self.is_headed());
        (usize::from(LEAD) + text.max(alone), rows)
    }

    /// Whether row `i` is cut in a row of `text` columns, or lost a cell.
    fn is_cut(&self, i: usize, text: usize) -> bool {
        let Some(row) = self.rows.get(i) else {
            return false;
        };
        let widths = if self.is_alone(row) {
            vec![text]
        } else {
            self.widths(text)
        };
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
        let Some(row) = self.rows.get(self.focus).filter(|_| self.focused) else {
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

    /// The columns of a row's text in a list `area` wide, with the scroll mark or without.
    fn text_columns(&self, area: u16, scrolls: bool) -> usize {
        usize::from(area.saturating_sub(LEAD + if scrolls { 2 } else { 0 }))
    }
}
