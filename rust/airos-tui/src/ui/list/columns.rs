//! The columns of a list with a heading row (E03-REQ-78.11, 123.20, 140 to 140.5): the title of each,
//! its side, and what becomes of it where they do not all fit. The site survey's are to be as the
//! stations' (story 15), so the rule is here, and a list says which column does what.

/// Between two cells.
pub(super) const GAP: usize = 2;

/// What becomes of a column where a row has no room for all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Narrow {
    #[default]
    Stays,
    /// It goes, from every row and from the heading row, the last one of these first: once the one that
    /// is cut would have less than it keeps.
    Goes,
    /// It is cut with `…`, and keeps those columns while another one can go.
    IsCut(usize),
}

/// A column: its title, and how its cells are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Column {
    pub title: String,
    /// Whether its cells end together, and not start together: numbers.
    pub ends: bool,
    narrow: Narrow,
}

impl Column {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// Its cells end together.
    #[must_use]
    pub fn at_the_end(self) -> Self {
        Self { ends: true, ..self }
    }

    /// It is the one to go where the one that is cut has no room.
    #[must_use]
    pub fn goes(self) -> Self {
        let narrow = Narrow::Goes;
        Self { narrow, ..self }
    }

    /// It is the one that is cut. While another one can go, it keeps `least` columns.
    #[must_use]
    pub fn is_cut(self, least: usize) -> Self {
        let narrow = Narrow::IsCut(least);
        Self { narrow, ..self }
    }
}

impl From<&str> for Column {
    fn from(title: &str) -> Self {
        Self::new(title)
    }
}

/// The columns that each one takes in a row of `text` columns, its gap included, from what it `needs`,
/// with its gap too: none for one that goes, and what is left for the last one, whose cells have no gap
/// after them.
pub(super) fn widths(columns: &[Column], needs: &[usize], text: usize) -> Vec<usize> {
    let mut takes = needs.to_vec();
    let cut = columns
        .iter()
        .enumerate()
        .find_map(|(i, column)| match column.narrow {
            Narrow::IsCut(least) => Some((i, least)),
            _ => None,
        });
    if let Some((at, least)) = cut
        && let Some(&needed) = needs.get(at)
    {
        // (what the others leave to its text: the gap after it is the one that the last column lacks)
        let left = |takes: &[usize]| text.saturating_sub(takes.iter().sum::<usize>() - takes[at]);
        while left(&takes) < least.min(needed.saturating_sub(GAP))
            && let Some(goes) = (0..takes.len()).rev().find(|i| {
                takes[*i] > 0 && columns.get(*i).is_some_and(|c| c.narrow == Narrow::Goes)
            })
        {
            takes[goes] = 0;
        }
        takes[at] = needed.min(left(&takes) + GAP);
    }
    let last = takes.len().saturating_sub(1);
    // (the gap after the one before the last is out of the row, where the last one went)
    let mut left = text + if takes.get(last) == Some(&0) { GAP } else { 0 };
    for (i, takes) in takes.iter_mut().enumerate() {
        let ends = columns.get(i).is_some_and(|column| column.ends);
        *takes = match *takes {
            0 => 0,
            needed if i == last && ends => needed.saturating_sub(GAP).min(left),
            _ if i == last => left,
            needed => needed.min(left),
        };
        left -= *takes;
    }
    takes
}
