//! The colors (AD-54; DESIGN.md, Colors and Components): every token of both sets, in xterm's 256
//! colors and in the 16, and the style of each component. No other module names a color
//! (E03-REQ-73).
//!
//! Each style gives its background: the component's, or `{colors.surface}`, which the program paints
//! itself, so nothing takes the terminal's own (E03-REQ-72.2).

use airos_tui_io::settings::Colors;
use ratatui::crossterm::style::available_color_count;
use ratatui::style::{Color, Modifier, Style};

use super::glyphs;

/// How many colors the screen gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// xterm's 256-color palette.
    Full,
    /// The 16 of a terminal that says that it has no more, or of the text console.
    Sixteen,
}

/// E03-REQ-76: the 16 colors with the text console's fallback, or when the terminal says that it
/// has fewer than 256 (`count`, crossterm's `available_color_count()`).
pub fn depth(fallback: bool, count: u16) -> Depth {
    if fallback || count < 256 {
        Depth::Sixteen
    } else {
        Depth::Full
    }
}

/// How the screen is drawn: given to every drawing, never global, so that a test draws any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub colors: Colors,
    pub depth: Depth,
    /// Whether the text console's fallback is on (`glyphs`).
    pub fallback: bool,
}

impl Look {
    /// This terminal's, with `colors`: the fallback that `TERM` and tmux tell, and the depth that
    /// `COLORTERM` and `TERM` say. It may run tmux, for 3 s at most.
    pub fn detect(colors: Colors) -> Self {
        let fallback = glyphs::console_here();
        let depth = depth(fallback, available_color_count());
        Self {
            colors,
            depth,
            fallback,
        }
    }
}

/// DESIGN.md's tokens: the components name the dark one, and the light set swaps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Surface,
    Ink,
    Muted,
    Line,
    Accent,
    OnAccent,
    Ok,
    Warn,
    Bad,
    Bar,
    BarInk,
    Resting,
    RestingInk,
    Alert,
    OnAlert,
}

/// "white" of the 16 colors is their 7, which the text console has as a background too; "bright
/// black" is their 8.
const WHITE: Color = Color::Gray;
const BRIGHT_BLACK: Color = Color::DarkGray;

impl Look {
    /// The color of a token in this look.
    pub fn color(&self, token: Token) -> Color {
        let light = self.colors == Colors::Light;
        match self.depth {
            Depth::Full => Color::Indexed(xterm(token, light)),
            Depth::Sixteen => sixteen(token, light),
        }
    }

    /// The text of a token, on `{colors.surface}`: bold where the 16 dark colors ask for it.
    pub fn ink(&self, token: Token) -> Style {
        self.on(token, Token::Surface)
    }

    /// The text of `fg` on `bg`.
    pub fn on(&self, fg: Token, bg: Token) -> Style {
        let style = Style::new().fg(self.color(fg)).bg(self.color(bg));
        let bold = self.depth == Depth::Sixteen
            && self.colors == Colors::Dark
            && matches!(fg, Token::Ok | Token::Warn | Token::Bad);
        if bold {
            style.add_modifier(Modifier::BOLD)
        } else {
            style
        }
    }

    /// A component's style (DESIGN.md, Components).
    pub fn style(&self, part: Part) -> Style {
        let strong = |style: Style| style.add_modifier(Modifier::BOLD);
        match part {
            Part::Plain => self.ink(Token::Ink),
            Part::Muted => self.ink(Token::Muted),
            Part::Rule => self.ink(Token::Line),
            Part::Heading => self.ink(Token::Accent),
            Part::Bar => self.on(Token::BarInk, Token::Bar),
            Part::Focused => strong(self.on(Token::OnAccent, Token::Accent)),
            Part::Resting => self.on(Token::RestingInk, Token::Resting),
            Part::Wrong => self.ink(Token::Bad),
            Part::Border(Kind::Plain) => self.ink(Token::Accent),
            Part::Border(Kind::Warning) => self.ink(Token::Warn),
            Part::Border(Kind::Error) => self.ink(Token::Bad),
            Part::Meter(token) => self.ink(token),
            Part::Track => self.ink(Token::Line),
        }
    }
}

/// What a box says by its border (DESIGN.md: `box`, `box-warning`, `box-error`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Plain,
    Warning,
    Error,
}

/// The components, by what their style is (DESIGN.md, Components).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// `row`, `panel`, a box's inside, the help line: ink on surface.
    Plain,
    /// Labels, notes, a list's heading row, old data (`stale`).
    Muted,
    /// A heading's rule, the panel's divider, the help's rule.
    Rule,
    /// A heading's title.
    Heading,
    /// `bar`: the first and the last row.
    Bar,
    /// `row-focused`, `button-focused`, a focused field.
    Focused,
    /// `row-resting`, `field`, `button`.
    Resting,
    /// A field's error, after its `!`.
    Wrong,
    /// A box's border.
    Border(Kind),
    /// `meter`: the color of its value.
    Meter(Token),
    /// `meter`'s track.
    Track,
}

/// DESIGN.md's number of each token in xterm's palette (its `colors`; the surfaces and their inks,
/// `#000000` and `#FFFFFF`, are 16 and 231).
fn xterm(token: Token, light: bool) -> u8 {
    let (dark, light_one) = match token {
        Token::Surface => (16, 231),
        Token::Ink => (252, 16),
        Token::Muted => (244, 240),
        Token::Line => (240, 244),
        Token::Accent => (81, 25),
        Token::OnAccent => (16, 231),
        Token::Ok => (114, 22),
        Token::Warn => (221, 94),
        Token::Bad => (203, 124),
        Token::Bar => (236, 16),
        Token::BarInk => (252, 231),
        Token::Resting => (238, 252),
        Token::RestingInk => (252, 16),
        Token::Alert => (221, 220),
        Token::OnAlert => (16, 16),
    };
    if light { light_one } else { dark }
}

/// DESIGN.md's sixteen colors.
fn sixteen(token: Token, light: bool) -> Color {
    let (dark, light_one) = match token {
        Token::Surface => (Color::Black, WHITE),
        Token::Ink => (WHITE, Color::Black),
        Token::Muted | Token::Line => (BRIGHT_BLACK, BRIGHT_BLACK),
        Token::Accent => (Color::Cyan, Color::Blue),
        Token::OnAccent => (Color::Black, WHITE),
        Token::Ok => (Color::Green, Color::Green),
        Token::Warn => (Color::Yellow, Color::Magenta),
        Token::Bad => (Color::Red, Color::Red),
        Token::Bar | Token::Resting => (WHITE, Color::Black),
        Token::BarInk | Token::RestingInk => (Color::Black, WHITE),
        Token::Alert => (Color::Yellow, Color::Yellow),
        Token::OnAlert => (Color::Black, Color::Black),
    };
    if light { light_one } else { dark }
}
