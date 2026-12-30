//! What a group of a list has in the place of its rows (EXPERIENCE.md of the read-only connection,
//! Searching): a text, or what is under way. It takes no key, and the focus passes it by.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::meter::Meter;
use super::text::{put, wrap};
use super::theme::{Look, Part};
use super::widget::Draw as _;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Still {
    /// A text and, if there is one, what of it stays where it does not fit whole with the groups after
    /// it (E03-REQ-137.5).
    Text {
        whole: String,
        short: Option<String>,
    },
    /// What it does now; how much is done, of how much, over a meter; and the time that is left, as it
    /// is shown. The list keeps it whole in sight (E03-REQ-101.7).
    Progress {
        doing: String,
        done: Option<(u64, u64)>,
        left: Option<String>,
    },
}

/// A line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Text(String),
    Muted(String),
    Meter(u64, u64),
}

impl Still {
    /// Whether it has a shorter text.
    pub(super) fn shortens(&self) -> bool {
        matches!(self, Self::Text { short: Some(_), .. })
    }

    /// Its lines in so many `columns`, whole or as short as it is.
    pub(super) fn lines(&self, columns: usize, is_whole: bool) -> Vec<Line> {
        let text = |text: &str| wrap(text, columns).into_iter().map(Line::Text);
        match self {
            Self::Text { whole, short } => {
                let short = short.as_ref().filter(|_| !is_whole);
                text(short.unwrap_or(whole)).collect()
            }
            Self::Progress { doing, done, left } => {
                let meter = done.map(|(done, of)| Line::Meter(done, of));
                let left = left.clone().map(Line::Muted);
                text(doing).chain(meter).chain(left).collect()
            }
        }
    }
}

impl Line {
    /// Draws it in the first row of `at`.
    pub(super) fn draw(&self, at: Rect, buf: &mut Buffer, look: &Look) {
        let (text, part) = match self {
            Self::Text(text) => (text, Part::Plain),
            Self::Muted(text) => (text, Part::Muted),
            Self::Meter(done, of) => {
                Meter::new(*done, *of).draw(at, buf, look);
                return;
            }
        };
        put(buf, (at.x, at.y), text, at.width, look.style(part), look);
    }
}
