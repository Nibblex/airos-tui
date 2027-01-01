//! A page of groups of rows (EXPERIENCE.md, Texts that do not fit; DESIGN.md, Components; pictures 2, 9
//! and E4): each group a heading and its rows, a label and a value, which change in place while it is
//! read. Where the content has 70 columns, two rows share a line if each fits its half; else a row has
//! its own, and its whole value, on more lines if it needs them. Old data is `{components.stale}`, with
//! its age in the first heading; what is said of it stays over it, in `{colors.bad}`.
//!
//! It scrolls with ↑↓, PgUp, PgDn, Home and End, with how many lines are before and after what is in
//! sight. Every line leaves the scroll mark's columns free, so that scrolling does not change them, but for
//! a heading and the figures of Alignment, which end where the content does.

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::figure::{self, Figure, Piece};
use super::glyphs;
use super::heading::Heading;
use super::list::LABEL;
use super::meter::Meter;
use super::said::{self, Said};
use super::scroll::{self, Window};
use super::text::{cut, paint, put, width, wrap};
use super::theme::{Look, Part, Token};
use super::widget::{Answer, Draw, ESC, Hint, columns, plain, up_down};

/// The columns from which two rows share a line.
pub const TWO: u16 = 70;
/// The most columns of a meter.
pub const METER: u16 = 40;
/// Before a row's label, a space; its value starts in `{spacing.label}`.
const LEAD: usize = 1;
/// Between two columns, and what the scroll mark takes.
const GAP: usize = 2;
/// What a value under its label is moved in.
const UNDER: usize = 4;
/// The widest label that has its value beside it.
const BESIDE: usize = LABEL - LEAD - 1;
/// The columns from which a sparkline is the wider one, and those of its label (E03-REQ-124.9, 124.10).
pub const WIDE_SPARK: u16 = 69;
const SPARK_LABEL: usize = 14;

/// What a row says after its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    /// A text with a meter, that full of 100.
    Meter(String, u64),
    /// A sparkline, as wide and as narrow as it is drawn, with a text after it.
    Spark([String; 2], String),
    /// A text on lines of its own, under its label.
    Under(String),
    /// A sentence, with no label.
    Says(String),
    /// A warning, with no label.
    Warns(String),
    /// The signals of the sides of a link, to read from afar, with no label.
    Figures(Vec<Figure>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub label: String,
    pub value: Value,
}

impl Row {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: Value::Text(value.into()),
        }
    }

    /// One with no label: a sentence, a warning or the figures.
    pub fn alone(value: Value) -> Self {
        Self {
            label: String::new(),
            value,
        }
    }

    /// Whether it may share a line whose halves have room for `room` columns of a value.
    fn shares(&self, room: usize) -> bool {
        match &self.value {
            Value::Text(value) => {
                width(&self.label) <= BESIDE && !value.contains('\n') && width(value) <= room
            }
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Empty for one with no heading.
    pub title: String,
    pub rows: Vec<Row>,
}

/// A text of a line, the column where it starts, and whether it is a label.
type At = (usize, String, bool);

/// A line of its drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Empty,
    Heading(String),
    Texts(Vec<At>),
    Warns(String),
    /// A label and a value with its meter: where that starts, and how full it is.
    Meter(Vec<At>, usize, u64),
    /// Of the figures.
    Pieces(Vec<Piece>),
}

/// What the lines are made for.
#[derive(Clone, Copy, Debug)]
struct Room {
    /// The columns of the place.
    across: u16,
    /// Those of its last ones that the figures leave free.
    mark: usize,
    /// Whether it has the rows of the big ones.
    tall: bool,
}

/// Its groups, and how far they are scrolled.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    groups: Vec<Group>,
    /// What is said over them, and their age, in the first heading.
    pub said: Said,
    offset: usize,
    window: Cell<Window>,
    /// The last line that can be the first one in sight.
    last: Cell<usize>,
}

impl Sheet {
    pub fn new(groups: Vec<Group>) -> Self {
        Self {
            groups,
            ..Self::default()
        }
    }

    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// Other groups in place of those that it had, at the same line (E03-REQ-122.13).
    pub fn set_groups(&mut self, groups: Vec<Group>) {
        self.groups = groups;
    }

    /// The first line in sight.
    pub fn offset(&self) -> usize {
        self.offset.min(self.last.get())
    }

    /// ↑↓, PgUp, PgDn, Home and End scroll; Esc and ← go back.
    ///
    /// It never stops at the second line: what says that there is one before would take the place of the
    /// first one, and nothing else would change.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<()> {
        let (last, window) = (self.last.get(), self.window.get());
        // (from what was in sight: fewer rows, or a wider window, may have left the offset past it)
        let offset = self.offset();
        let up = |lines| match offset.saturating_sub(lines) {
            1 => 0,
            at => at,
        };
        // (the lines that fit beside both marks: at either end one of them is not there)
        let at_an_end = window.offset == 0 || window.below() == 0;
        let between = window.shown.saturating_sub(usize::from(at_an_end));
        self.offset = match plain(event) {
            Some(KeyCode::Up) => up(1),
            Some(KeyCode::Down) => (offset + 1).max(2).min(last),
            Some(KeyCode::PageUp) => up(between.max(1)),
            Some(KeyCode::PageDown) => (offset + window.shown.max(1)).min(last),
            Some(KeyCode::Home) => 0,
            Some(KeyCode::End) => last,
            Some(KeyCode::Esc | KeyCode::Left) => return Answer::Cancelled,
            _ => return Answer::Ignored,
        };
        Answer::Going
    }

    pub fn hints(&self) -> Vec<Hint> {
        let mut out = Vec::new();
        if self.window.get().scrolls() {
            out.push(Hint::new(up_down(), tr("scroll", &[])));
        }
        out.push(Hint::new(ESC, tr("back", &[])));
        out
    }

    /// Its lines in `area`, where `left` rows are for them. The figures take the columns of the scroll mark
    /// too, but where the lines do not fit; or would not, with the line of no answer over them: nothing
    /// changes its size as that one comes, nor are they small for that mark.
    fn laid(&self, area: Rect, left: u16) -> Vec<Line> {
        let room = Room {
            across: area.width,
            mark: 0,
            tall: area.height >= figure::TALL,
        };
        let whole = self.lines(room);
        let rows = left.min(area.height.saturating_sub(said::ROWS));
        if whole.len() <= usize::from(rows) || !self.has_figures() {
            return whole;
        }
        self.lines(Room { mark: GAP, ..room })
    }

    fn has_figures(&self) -> bool {
        let mut rows = self.groups.iter().flat_map(|group| &group.rows);
        rows.any(|row| matches!(row.value, Value::Figures(_)))
    }

    fn lines(&self, room: Room) -> Vec<Line> {
        let mut out = Vec::new();
        for (i, group) in self.groups.iter().enumerate() {
            if i > 0 {
                out.push(Line::Empty);
            }
            if !group.title.is_empty() {
                let age = self.said.age.as_deref().filter(|_| i == 0);
                out.extend(headed(&group.title, age, room.across));
            }
            out.extend(group_lines(&group.rows, room));
        }
        out
    }

    fn draw_line(&self, line: &Line, at: Rect, buf: &mut Buffer, look: &Look) {
        let texts = |texts: &[At], buf: &mut Buffer| {
            for (x, text, label) in texts {
                let part = if self.said.muted || *label {
                    Part::Muted
                } else {
                    Part::Plain
                };
                let x = at.x.saturating_add(columns(*x));
                let room = at.right().saturating_sub(x);
                put(buf, (x, at.y), text, room, look.style(part), look);
            }
        };
        match line {
            Line::Empty => {}
            Line::Heading(title) => {
                Heading::new(title.as_str()).draw(at, buf, look);
            }
            Line::Texts(all) => texts(all, buf),
            Line::Warns(text) => {
                let style = if self.said.muted {
                    look.style(Part::Muted)
                } else {
                    look.ink(Token::Warn)
                };
                let x = at.x + columns(LEAD);
                put(buf, (x, at.y), text, at.width, style, look);
            }
            Line::Meter(all, x, full) => {
                texts(all, buf);
                let x = at.x.saturating_add(columns(*x));
                let left = at.right().saturating_sub(x);
                let meter = Meter {
                    done: *full,
                    of: 100,
                    value: if self.said.muted {
                        Token::Muted
                    } else {
                        Token::Ink
                    },
                };
                meter.draw(Rect::new(x, at.y, left.min(METER), 1), buf, look);
            }
            Line::Pieces(pieces) => {
                for piece in pieces {
                    piece.draw(at, self.said.muted, buf, look);
                }
            }
        }
    }
}

/// A heading's lines: its title, with the age that it keeps where both do not fit; the title goes whole
/// under it then.
fn headed(title: &str, age: Option<&str>, across: u16) -> Vec<Line> {
    let age = age.map_or_else(String::new, |age| format!(" {} {age}", glyphs::DOT));
    // (`─ ` before it and ` ─` after it, and the scroll mark)
    let room = usize::from(across).saturating_sub(4 + GAP);
    let room = room.saturating_sub(width(&age));
    let mut out = vec![Line::Heading(format!("{}{age}", cut(title, room)))];
    if width(title) > room {
        let room = usize::from(across).saturating_sub(LEAD + GAP);
        let whole = wrap(title, room).into_iter();
        out.extend(whole.map(|line| Line::Texts(vec![(LEAD, line, false)])));
    }
    out
}

/// The lines of a group's rows.
fn group_lines(rows: &[Row], of: Room) -> Vec<Line> {
    let across = of.across;
    let wide = usize::from(across);
    let half = wide.saturating_sub(LEAD) / 2;
    let room = half.saturating_sub(LABEL - LEAD + GAP);
    // (each half ends in a gap: the right one's is the scroll mark's)
    let shares = |row: &Row| across >= TWO && row.shares(room);
    let meters = rows.iter().filter_map(|row| match &row.value {
        Value::Meter(value, _) => Some(width(value)),
        _ => None,
    });
    let meters = LABEL + meters.max().unwrap_or(0) + GAP;
    let mut out = Vec::new();
    let mut rest = rows;
    while let Some((row, after)) = rest.split_first() {
        rest = after;
        match &row.value {
            Value::Text(value) if shares(row) && after.first().is_some_and(shares) => {
                let mut line = beside(row, value, 0);
                if let Some((next, after)) = after.split_first()
                    && let Value::Text(value) = &next.value
                {
                    line.extend(beside(next, value, half));
                    rest = after;
                }
                out.push(Line::Texts(line));
            }
            Value::Meter(value, full) if meters + GAP < wide => {
                out.push(Line::Meter(beside(row, value, 0), meters, *full));
            }
            Value::Spark(sparks, value) => {
                out.push(Line::Texts(sparked(&row.label, sparks, value, across)));
            }
            Value::Figures(sides) => {
                let lines = figure::lines(sides, wide, of.mark, of.tall);
                out.extend(lines.into_iter().map(Line::Pieces));
            }
            _ => out.extend(row_lines(row, wide)),
        }
    }
    out
}

/// A row's label and its value, from the column `x`.
fn beside(row: &Row, value: &str, x: usize) -> Vec<At> {
    let label = (x + LEAD, row.label.clone(), true);
    vec![label, (x + LABEL, value.to_owned(), false)]
}

/// A row with a sparkline: its label, the sparkline that has room, and its value after it.
fn sparked(label: &str, [wider, narrower]: &[String; 2], value: &str, across: u16) -> Vec<At> {
    let spark = if across >= WIDE_SPARK {
        wider
    } else {
        narrower
    };
    let x = LEAD + SPARK_LABEL;
    let after = x + width(spark) + GAP;
    vec![
        (LEAD, cut(label, SPARK_LABEL), true),
        (x, spark.clone(), false),
        (after, value.to_owned(), false),
    ]
}

/// The lines of a row that shares none: a label that takes more than its column has its own.
fn row_lines(row: &Row, wide: usize) -> Vec<Line> {
    let from = |x: usize, text: &str| {
        let lines = wrap(text, wide.saturating_sub(x + GAP));
        lines.into_iter().map(move |line| (x, line))
    };
    let alone = |x, text: &str| {
        let lines = from(x, text).map(|(x, line)| Line::Texts(vec![(x, line, false)]));
        lines.collect::<Vec<_>>()
    };
    let value = match &row.value {
        Value::Says(text) => return alone(LEAD, text),
        Value::Warns(text) => return from(LEAD, text).map(|(_, l)| Line::Warns(l)).collect(),
        Value::Under(value) => {
            let mut out = alone(LEAD, &row.label);
            if !value.is_empty() {
                out.extend(alone(LEAD + UNDER, value));
            }
            return out;
        }
        Value::Text(value) | Value::Meter(value, _) | Value::Spark(_, value) => value,
        Value::Figures(_) => return Vec::new(), // (`figure`'s)
    };
    if width(&row.label) > BESIDE {
        let mut out = alone(LEAD, &row.label);
        out.extend(alone(LABEL, value));
        return out;
    }
    let mut out = alone(LABEL, value);
    if let Some(Line::Texts(first)) = out.first_mut() {
        first.insert(0, (LEAD, row.label.clone(), true));
    }
    out
}

/// What is in sight of `total` lines from `offset`, in `rows` rows, one of which says how many are
/// before, if there are some, and another one how many are after; and the last offset that shows a
/// line.
fn in_sight(offset: usize, rows: usize, total: usize) -> (Window, usize) {
    if total <= rows {
        let all = Window {
            offset: 0,
            shown: total,
            total,
        };
        return (all, 0);
    }
    let last = total - rows.saturating_sub(1);
    let offset = offset.min(last);
    let mut shown = rows.saturating_sub(usize::from(offset > 0));
    if offset + shown < total {
        shown = shown.saturating_sub(1);
    }
    let window = Window {
        offset,
        shown,
        total,
    };
    (window, last)
}

impl Draw for Sheet {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        let place = self.said.draw(area, buf, look);
        if place.is_empty() {
            return None;
        }
        let lines = self.laid(area, place.height);
        let (window, last) = in_sight(self.offset, usize::from(place.height), lines.len());
        self.window.set(window);
        self.last.set(last);
        let mark = if window.scrolls() { columns(GAP) } else { 0 };
        let across = area.width.saturating_sub(mark);
        let note = Rect::new(place.x + 1, place.y, across.saturating_sub(1), 1);
        scroll::above(note, buf, window, look);
        let top = place.y + u16::from(window.offset > 0);
        let shown = lines.iter().skip(window.offset).take(window.shown);
        for (line, y) in shown.zip(top..place.bottom()) {
            // (a heading's rule and the figures go to the end where nothing scrolls, and a meter of a
            // row never does)
            let across = match line {
                Line::Heading(_) | Line::Pieces(_) => across,
                _ => area.width.saturating_sub(columns(GAP)),
            };
            self.draw_line(line, Rect::new(area.x, y, across, 1), buf, look);
        }
        let bottom = place.bottom() - 1;
        scroll::left(Rect { y: bottom, ..note }, buf, window, look);
        let column = Rect::new(area.right() - 1, place.y, 1, place.height);
        scroll::mark(column, buf, window, look);
        Some(Position::new(area.x + 1, top))
    }
}
