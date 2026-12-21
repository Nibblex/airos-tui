//! What the tests of the interface share: every window size, language and look of E03-REQ-78, a
//! drawing on ratatui's `TestBackend`, and the checks that every drawing passes: each cell has a
//! background of its look (E03-REQ-72.2), and each symbol is in the text console's font, or in its
//! fallback table while the fallback is off (E03-REQ-79).
//!
//! The language is one for the process (`core-i18n`): the tests that draw take it in turns.

#![allow(dead_code)] // (each test binary uses some of them)

use std::collections::BTreeSet;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use airos_tui::ui::frame::Frame;
use airos_tui::ui::glyphs::CONSOLE_GLYPHS;
use airos_tui::ui::keys;
use airos_tui::ui::text::paint;
use airos_tui::ui::theme::{Depth, Look, Part, Token};
use airos_tui::ui::widget::Hint;
use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_io::data::DataDir;
use airos_tui_io::settings::Colors;
use ratatui::Terminal;
use ratatui::backend::{Backend as _, TestBackend};
use ratatui::buffer::{Buffer, Cell};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;

/// The windows of E03-REQ-78.
pub const SIZES: [(u16, u16); 3] = [(98, 30), (80, 22), (60, 18)];
pub const LANGUAGES: [&str; 2] = ["en", "es"];

/// Every look: both sets of colors, in 256 and in 16, and with the text console's fallback, which
/// takes the 16.
pub fn looks() -> Vec<Look> {
    let mut out = Vec::new();
    for colors in [Colors::Dark, Colors::Light] {
        for (depth, fallback) in [
            (Depth::Full, false),
            (Depth::Sixteen, false),
            (Depth::Sixteen, true),
        ] {
            out.push(Look {
                colors,
                depth,
                fallback,
            });
        }
    }
    out
}

/// The look of a test that does not go through them all.
pub const DARK: Look = Look {
    colors: Colors::Dark,
    depth: Depth::Full,
    fallback: false,
};

static LANGUAGE: Mutex<()> = Mutex::new(());

/// The language `language`, for this test alone until what it gives is dropped.
pub fn speaking(language: &str) -> MutexGuard<'static, ()> {
    let turn = LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner);
    install(airos_tui_catalog::ES);
    set_language(language);
    turn
}

/// One window, language and look.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub size: (u16, u16),
    pub language: &'static str,
    pub look: Look,
}

/// Runs `test` in every case, each in its language.
pub fn every(mut test: impl FnMut(&Case)) {
    for size in SIZES {
        for language in LANGUAGES {
            for look in looks() {
                let _turn = speaking(language);
                test(&Case {
                    size,
                    language,
                    look,
                });
            }
        }
    }
}

/// The characters of the text console's font, `tests/console-font.txt`.
pub static FONT: LazyLock<BTreeSet<char>> = LazyLock::new(|| {
    let text = include_str!("../console-font.txt");
    let point = |line: &str| u32::from_str_radix(line.strip_prefix("U+")?, 16).ok();
    let font: BTreeSet<char> = (text.lines().filter_map(point))
        .filter_map(char::from_u32)
        .collect();
    assert_eq!(font.len(), 791, "tests/console-font.txt");
    font
});

/// What a drawing left: the window, and the terminal's cursor.
pub struct Drawn {
    pub buffer: Buffer,
    pub cursor: Option<Position>,
    pub look: Look,
}

/// Draws with `draw` in a window of `size`, as the terminal draws it, over the surface that the
/// frame paints first, and checks it.
pub fn drawn(
    size: (u16, u16),
    look: Look,
    draw: impl FnOnce(Rect, &mut Buffer, &Look) -> Option<Position>,
) -> Drawn {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(size.0, size.1));
    let mut cursor = None;
    let Ok(_) = terminal.draw(|frame| {
        let area = frame.area();
        paint(frame.buffer_mut(), area, look.style(Part::Plain));
        cursor = draw(area, frame.buffer_mut(), &look);
        if let Some(at) = cursor {
            frame.set_cursor_position(at);
        }
    });
    // (E03-REQ-78.21: the terminal's cursor, where the drawing says, and hidden when it says none)
    assert_eq!(terminal.backend().cursor_visible(), cursor.is_some());
    if let Some(at) = cursor {
        let Ok(shown) = terminal.backend_mut().get_cursor_position();
        assert_eq!(shown, at);
    }
    let buffer = terminal.backend().buffer().clone();
    checked(&buffer, &look);
    Drawn {
        buffer,
        cursor,
        look,
    }
}

/// E03-REQ-72.2, E03-REQ-79: every cell on a background of its look, the surface or a
/// component's, with a color of its look; every symbol drawable on the text console.
pub fn checked(buffer: &Buffer, look: &Look) {
    let backgrounds = [Token::Surface, Token::Accent, Token::Resting, Token::Bar];
    let backgrounds: Vec<Color> = backgrounds.iter().map(|t| look.color(*t)).collect();
    let fallback: BTreeSet<char> = CONSOLE_GLYPHS.iter().map(|(glyph, _)| *glyph).collect();
    for (i, cell) in buffer.content().iter().enumerate() {
        let at = buffer.pos_of(i);
        assert!(
            backgrounds.contains(&cell.bg),
            "{at:?}: {cell:?} in {look:?}"
        );
        assert!(cell.fg != Color::Reset, "{at:?}: {cell:?} in {look:?}");
        for c in cell.symbol().chars() {
            let drawable = FONT.contains(&c) || (!look.fallback && fallback.contains(&c));
            assert!(drawable, "{at:?}: {c:?} ({:04X}) in {look:?}", u32::from(c));
        }
    }
}

impl Drawn {
    /// Row `y`, as its symbols.
    pub fn row(&self, y: u16) -> String {
        let area = self.buffer.area;
        (area.left()..area.right())
            .map(|x| self.buffer[(x, y)].symbol())
            .collect()
    }

    /// `columns` symbols of row `y` from column `x`.
    pub fn span(&self, x: u16, y: u16, columns: u16) -> String {
        (x..x + columns)
            .map(|x| self.buffer[(x, y)].symbol())
            .collect()
    }

    /// Every row, as their symbols, with no spaces at their end.
    pub fn rows(&self) -> Vec<String> {
        let area = self.buffer.area;
        (area.top()..area.bottom())
            .map(|y| self.row(y).trim_end().to_owned())
            .collect()
    }

    /// Where `text` is first, in its row and its column.
    pub fn find(&self, text: &str) -> Option<(u16, u16)> {
        let area = self.buffer.area;
        (area.top()..area.bottom()).find_map(|y| {
            // (the row's text, and where each of its columns starts in it)
            let mut row = String::new();
            let mut starts = Vec::new();
            for x in area.left()..area.right() {
                starts.push(row.len());
                row.push_str(self.buffer[(x, y)].symbol());
            }
            let at = row.find(text)?;
            let x = starts.iter().position(|start| *start == at)?;
            Some((area.x + u16::try_from(x).ok()?, y))
        })
    }

    /// Whether `text` is in the window.
    pub fn has(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    pub fn cell(&self, x: u16, y: u16) -> &Cell {
        &self.buffer[(x, y)]
    }

    /// The text color and the background of a cell, as tokens of its look.
    pub fn colors(&self, x: u16, y: u16) -> (Color, Color) {
        let cell = self.cell(x, y);
        (cell.fg, cell.bg)
    }

    /// Whether a cell has `fg` on `bg` of its look.
    pub fn is(&self, at: (u16, u16), fg: Token, bg: Token) -> bool {
        self.colors(at.0, at.1) == (self.look.color(fg), self.look.color(bg))
    }
}

/// The content's place in a window of `size`, beside the panel or alone, as the frame gives it.
pub fn content(size: (u16, u16)) -> Rect {
    let mut frame = Frame::new(DARK, DataDir::at("/nonexistent/airos-tui"));
    frame.to_content();
    let zones = frame.zones(Rect::new(0, 0, size.0, size.1));
    let content = zones.content.unwrap_or_default();
    assert!(!content.is_empty(), "no content in {size:?}");
    content
}

/// The text in English or in Spanish, as the case speaks.
pub fn spoken(case: &Case, english: &str, spanish: &str) -> String {
    if case.language == "es" {
        spanish
    } else {
        english
    }
    .to_owned()
}

/// What the keys row says for `hints`.
pub fn said(hints: &[Hint]) -> String {
    keys::line(hints)
}

/// A key pressed, with no modifiers.
pub fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A character typed.
pub fn letter(c: char) -> KeyEvent {
    key(KeyCode::Char(c))
}
