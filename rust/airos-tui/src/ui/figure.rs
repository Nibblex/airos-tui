//! A signal to read from afar (EXPERIENCE.md, Alignment; DESIGN.md, `{typography.figure}`; pictures 10 and
//! 11): each side of a link, with its name, its figure, its meter and what is said under them. Where there
//! is room, both sides are next to each other, each with a big figure of ten rows; else each one has a row,
//! under the other.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::glyphs;
use super::heading::Heading;
use super::list::LABEL;
use super::meter::Meter;
use super::text::{put, width, wrap};
use super::theme::{Look, Token};
use super::widget::{Draw, columns};

/// The rows of a place that has room for big figures.
pub const TALL: u16 = 25;
/// Between two sides that are next to each other.
const APART: usize = 4;
/// Between two digits, and between a big figure and the end of its side, where it has room.
const GAP: usize = 2;
/// The pixels of a digit, one above the other; the columns and the rows of each.
const PIXELS: usize = 5;
const WIDE: usize = 4;
const HIGH: usize = 2;
/// What is in the place of a signal has the room of one of two digits, and its row starts its meter where
/// that one does.
const TWO_DIGITS: &str = "-00 dBm";
/// Before a text that is under a name of its own.
const LEAD: usize = 1;
/// Before what is under a side of one row.
const UNDER: usize = 3;

/// A side of a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    pub name: String,
    /// Its signal, with its unit; or what is in its place, `-` or `…`.
    pub value: String,
    /// How full its meter is, of 100; none where it has no meter.
    pub full: Option<u64>,
    /// The color of its value, of its meter and of the first text under them.
    pub color: Token,
    pub first: Option<String>,
    /// The other text under them.
    pub then: Option<String>,
}

/// A part of a line: the column where it starts, its columns, and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    x: usize,
    across: usize,
    what: What,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    /// The name of a side, over its big figure.
    Name(String),
    Text(String, Token),
    Meter(u64, Token),
}

impl Piece {
    /// Draws it in its line, `at`; `muted` where it is old data.
    pub fn draw(&self, at: Rect, muted: bool, buf: &mut Buffer, look: &Look) {
        let x = at.x.saturating_add(columns(self.x));
        let across = columns(self.across).min(at.right().saturating_sub(x));
        let place = Rect::new(x, at.y, across, 1);
        let color = |token| if muted { Token::Muted } else { token };
        match &self.what {
            What::Name(name) => {
                Heading::new(name.as_str()).draw(place, buf, look);
            }
            What::Text(text, token) => {
                put(buf, (x, at.y), text, across, look.ink(color(*token)), look);
            }
            What::Meter(full, token) => {
                let meter = Meter {
                    done: *full,
                    of: 100,
                    value: color(*token),
                };
                meter.draw(place, buf, look);
            }
        }
    }
}

/// The lines of the sides of a link, in a place of `across` columns, the last `mark` of which are left free:
/// with big figures if the place is `tall` and each side has the columns of its own, whatever `mark` is.
pub fn lines(of: &[Figure], across: usize, mark: usize, tall: bool) -> Vec<Vec<Piece>> {
    let count = of.len().max(1);
    let side = |across: usize| across.saturating_sub(APART * (count - 1)) / count;
    let own = of.iter().map(|figure| {
        let big = big(&figure.value).or_else(|| big(TWO_DIGITS));
        big.map_or(usize::MAX, |rows| wide(&rows))
    });
    let own = own.max().unwrap_or(0);
    let left = across.saturating_sub(mark);
    if tall && own <= side(across) {
        // (a side that would lack some of them takes them from those between the sides)
        let side = side(left).max(own);
        let apart = left.saturating_sub(side * count) / (count - 1).max(1);
        next_to(of, side, apart.min(APART), left)
    } else {
        under(of, left)
    }
}

/// Next to each other, with big figures. The last side takes the columns that are left.
fn next_to(of: &[Figure], side: usize, apart: usize, across: usize) -> Vec<Vec<Piece>> {
    let mut out: Vec<Vec<Piece>> = Vec::new();
    for (i, figure) in of.iter().enumerate() {
        let x = i * (side + apart);
        let across = if i + 1 == of.len() {
            across.saturating_sub(x)
        } else {
            side
        };
        for (n, piece) in column(figure, x, across).into_iter().enumerate() {
            if out.len() == n {
                out.push(Vec::new());
            }
            out[n].extend(piece);
        }
    }
    out
}

/// A side with its big figure, line by line, from the column `x`.
fn column(figure: &Figure, x: usize, across: usize) -> Vec<Option<Piece>> {
    let whole = |what| Some(Piece { x, across, what });
    let mut out = vec![None, whole(What::Name(figure.name.clone())), None];
    let rows = big(&figure.value).unwrap_or_else(|| {
        let mut rows = vec![String::new(); PIXELS * HIGH - 1];
        rows.push(figure.value.clone());
        rows
    });
    let wide = wide(&rows);
    // (each one ends where the others do, so that its unit stays in its place)
    let before = across.saturating_sub(wide);
    let before = before.saturating_sub(GAP.min(before));
    out.extend(rows.into_iter().map(|row| {
        (!row.is_empty()).then(|| Piece {
            x: x + before,
            across: across - before,
            what: What::Text(row, figure.color),
        })
    }));
    out.push(None);
    out.push(
        figure
            .full
            .and_then(|full| whole(What::Meter(full, figure.color))),
    );
    out.extend(said(figure, x + LEAD, across.saturating_sub(LEAD)).map(Some));
    out
}

/// Each side in a row, with what is under it.
fn under(of: &[Figure], across: usize) -> Vec<Vec<Piece>> {
    let values = of.iter().map(|figure| width(&figure.value));
    let value = values.fold(width(TWO_DIGITS), usize::max);
    let meter = LABEL + value + GAP;
    let mut out = Vec::new();
    for (i, figure) in of.iter().enumerate() {
        if i > 0 {
            out.push(Vec::new());
        }
        let piece = |x: usize, across, what| Piece { x, across, what };
        let mut row = vec![
            piece(
                LEAD,
                LABEL - LEAD,
                What::Text(figure.name.clone(), Token::Muted),
            ),
            piece(
                LABEL,
                across.saturating_sub(LABEL),
                What::Text(figure.value.clone(), figure.color),
            ),
        ];
        let room = across.saturating_sub(meter);
        if let Some(full) = figure.full.filter(|_| room > 0) {
            row.push(piece(meter, room, What::Meter(full, figure.color)));
        }
        out.push(row);
        let said = said(figure, UNDER, across.saturating_sub(UNDER));
        out.extend(said.map(|piece| vec![piece]));
    }
    out
}

/// What is said under a side, on as many lines as it needs.
fn said(figure: &Figure, x: usize, across: usize) -> impl Iterator<Item = Piece> {
    let texts = [(&figure.first, figure.color), (&figure.then, Token::Ink)];
    texts.into_iter().flat_map(move |(text, color)| {
        let lines = text.iter().flat_map(move |text| wrap(text, across));
        lines.map(move |line| Piece {
            x,
            across,
            what: What::Text(line, color),
        })
    })
}

fn wide(rows: &[String]) -> usize {
    rows.iter().map(|row| width(row)).max().unwrap_or(0)
}

/// The rows of a value with a big figure for each digit, and its unit after the last one; none if it is no
/// signal.
fn big(value: &str) -> Option<Vec<String>> {
    let (number, unit) = value.split_once(' ')?;
    let shapes: Vec<[&str; PIXELS]> = number.chars().map(shape).collect::<Option<_>>()?;
    let between = " ".repeat(GAP);
    let mut out = Vec::new();
    for n in 0..PIXELS {
        let digits: Vec<String> = shapes.iter().map(|shape| pixels(shape[n])).collect();
        out.extend(vec![digits.join(&between); HIGH]);
    }
    if let Some(last) = out.last_mut() {
        last.push(' ');
        last.push_str(unit);
    }
    Some(out)
}

/// A row of a shape, each pixel as wide as it is drawn.
fn pixels(row: &str) -> String {
    let pixel = |c| if c == '#' { glyphs::FULL } else { " " };
    row.chars().map(|c| pixel(c).repeat(WIDE)).collect()
}

/// The shape of each digit, and of the minus of a signal (E03-REQ-126.11).
fn shape(of: char) -> Option<[&'static str; PIXELS]> {
    Some(match of {
        '0' => ["###", "# #", "# #", "# #", "###"],
        '1' => ["  #", "  #", "  #", "  #", "  #"],
        '2' => ["###", "  #", "###", "#  ", "###"],
        '3' => ["###", "  #", "###", "  #", "###"],
        '4' => ["# #", "# #", "###", "  #", "  #"],
        '5' => ["###", "#  ", "###", "  #", "###"],
        '6' => ["###", "#  ", "###", "# #", "###"],
        '7' => ["###", "  #", "  #", "  #", "  #"],
        '8' => ["###", "# #", "###", "# #", "###"],
        '9' => ["###", "# #", "###", "  #", "###"],
        '-' => ["  ", "  ", "##", "  ", "  "],
        _ => return None,
    })
}
