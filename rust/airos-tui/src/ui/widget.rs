//! What every widget shares (AD-51, AD-54; EXPERIENCE.md, What each widget gives back): its answer
//! to a key, the keys that it gives the keys row, and its drawing, which says where the terminal's
//! cursor goes (E03-REQ-78.21).

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::theme::Look;

/// A widget's answer to a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer<T> {
    /// Not its key: the frame's or the section's.
    Ignored,
    /// Taken: what it holds may have changed, and it gives nothing yet.
    Going,
    /// What it gives back.
    Given(T),
    /// Esc, or ← where it goes back: what it was given is as it was.
    Cancelled,
}

/// A key of the keys row: the key, and what it does now, both in the language in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    pub key: String,
    pub does: String,
}

impl Hint {
    pub fn new(key: &str, does: String) -> Self {
        Self {
            key: key.to_owned(),
            does,
        }
    }
}

/// The keys by their names on the keys row: arrows are drawn, Enter is named in the language in use.
pub fn up_down() -> &'static str {
    glyphs::UP_DOWN
}

pub fn enter() -> String {
    tr("Enter", &[])
}

pub const ESC: &str = "Esc";
pub const TAB: &str = "Tab";

/// What a widget draws, and where the terminal's cursor stands in it, if anywhere.
pub trait Draw {
    /// Draws it in `area`.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position>;

    /// The columns and rows that it wants in `room`, for a box placed over the content; all of it by
    /// default.
    fn size(&self, room: Rect) -> (u16, u16) {
        (room.width, room.height)
    }
}

/// The key that `event` presses, with its modifiers: none for a release.
pub fn pressed(event: &KeyEvent) -> Option<(KeyCode, KeyModifiers)> {
    (event.kind != KeyEventKind::Release).then_some((event.code, event.modifiers))
}

/// The character that `event` writes in a field, if it writes one: Shift may go with it, Ctrl and
/// Alt not.
pub fn written(event: &KeyEvent) -> Option<char> {
    match pressed(event)? {
        (KeyCode::Char(c), modifiers)
            if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
            Some(c)
        }
        _ => None,
    }
}

/// The key that `event` presses with no Ctrl and no Alt: what the widgets read.
pub fn plain(event: &KeyEvent) -> Option<KeyCode> {
    match pressed(event)? {
        (code, modifiers) if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
            Some(code)
        }
        _ => None,
    }
}

/// `n` as a column count, at most what a row holds.
pub fn columns(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}
