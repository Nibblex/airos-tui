//! Every symbol that a screen draws, and the text console's fallback (AD-54; DESIGN.md, Glyphs).
//! Each drawn text passes through `shown`, also one of the antenna or of the catalog
//! (E03-REQ-74), and a ratatui widget takes its border from here, never from ratatui's own sets
//! (E03-REQ-74.1).
//!
//! The fallback is on where the screen is Linux's text console, as the Python's `linux_console`
//! tells it, and draws what its font lacks with what it has (`CONSOLE_GLYPHS`).

use std::borrow::Cow;
use std::io::Read as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ratatui::symbols::border;

/// Rules and boxes.
pub const HORIZONTAL: &str = "─";
pub const VERTICAL: &str = "│";
pub const TOP_LEFT: &str = "┌";
pub const TOP_RIGHT: &str = "┐";
pub const BOTTOM_LEFT: &str = "└";
pub const BOTTOM_RIGHT: &str = "┘";
/// Meters, scroll marks and figures: full, and the empty part.
pub const FULL: &str = "█";
pub const EMPTY: &str = "░";
/// A password's character.
pub const BULLET: &str = "•";
/// Between parts of a line.
pub const DOT: &str = "·";
/// Arrows.
pub const LEFT: &str = "←";
pub const RIGHT: &str = "→";
pub const UP: &str = "↑";
pub const DOWN: &str = "↓";
pub const UP_DOWN: &str = "↑↓";
pub const LEFT_RIGHT: &str = "←→";
/// The end of a cut text.
pub const CUT: &str = "…";
/// A field's error.
pub const WRONG: &str = "!";

/// The border of a box, for a ratatui widget that draws one.
pub const BORDER: border::Set<'static> = border::Set {
    top_left: TOP_LEFT,
    top_right: TOP_RIGHT,
    bottom_left: BOTTOM_LEFT,
    bottom_right: BOTTOM_RIGHT,
    vertical_left: VERTICAL,
    vertical_right: VERTICAL,
    horizontal_top: HORIZONTAL,
    horizontal_bottom: HORIZONTAL,
};

/// `CONSOLE_GLYPHS`: what the text console's font (Terminus of `console-setup`) lacks, and what it
/// is drawn with there (E03-REQ-75.2): a sparkline in four steps, `_░▒█`.
pub const CONSOLE_GLYPHS: [(char, char); 9] = [
    ('⚠', '!'),
    ('▁', '_'),
    ('▂', '_'),
    ('▃', '░'),
    ('▄', '░'),
    ('▅', '▒'),
    ('▆', '▒'),
    ('▇', '█'),
    ('▓', '#'),
];

/// `text` as the screen can draw it: with the fallback, what the font lacks becomes what it has.
pub fn shown(text: &str, fallback: bool) -> Cow<'_, str> {
    let lacking = |c: char| CONSOLE_GLYPHS.iter().any(|(glyph, _)| *glyph == c);
    if !fallback || !text.contains(lacking) {
        return Cow::Borrowed(text);
    }
    let instead = |c: char| CONSOLE_GLYPHS.iter().find(|(glyph, _)| *glyph == c);
    Cow::Owned(
        text.chars()
            .map(|c| instead(c).map_or(c, |g| g.1))
            .collect(),
    )
}

/// How long tmux has to say its client's terminal, as the Python waits.
pub const TMUX_WAIT: Duration = Duration::from_secs(3);

/// `linux_console`: whether the screen is Linux's text console (E03-REQ-75): `term`, the value of
/// `TERM`, starts with `linux`; or tmux runs there, which is asked (`ask`) only while `TMUX` is set
/// (`tmux`), and whose `#{client_termname}` starts with `linux` (E03-REQ-75.1). No answer is no
/// console (E03-REQ-75.3).
pub fn console(term: Option<&str>, tmux: bool, ask: impl FnOnce() -> Option<String>) -> bool {
    if term.is_some_and(|term| term.starts_with("linux")) {
        return true;
    }
    tmux && ask().is_some_and(|name| name.trim().starts_with("linux"))
}

/// Whether this program's screen is the text console, by its own environment.
pub fn console_here() -> bool {
    let term = std::env::var_os("TERM").map(|term| term.to_string_lossy().into_owned());
    let tmux = std::env::var_os("TMUX").is_some_and(|tmux| !tmux.is_empty());
    console(term.as_deref(), tmux, ask_tmux)
}

/// What tmux says on its standard output to `display-message -p '#{client_termname}'`, as the
/// Python's `subprocess.run` takes it; or nothing if tmux cannot be run or has not ended within
/// `TMUX_WAIT`, when it is stopped. Nothing of it reaches the screen.
pub fn ask_tmux() -> Option<String> {
    let mut tmux = Command::new("tmux")
        .args(["display-message", "-p", "#{client_termname}"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let until = Instant::now() + TMUX_WAIT;
    let ended = loop {
        match tmux.try_wait() {
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(10)),
            Ok(Some(_)) => break true,
            _ => break false,
        }
    };
    if !ended {
        let _ = tmux.kill();
        let _ = tmux.wait();
        return None;
    }
    let mut said = Vec::new();
    tmux.stdout.take()?.read_to_end(&mut said).ok()?;
    Some(String::from_utf8_lossy(&said).into_owned())
}
