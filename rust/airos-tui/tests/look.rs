//! The look (AD-54): DESIGN.md's tokens in both sets and at both depths (E03-REQ-72, 72.1, 76), the
//! text console's fallback and how it is told (E03-REQ-74, 75 to 75.3), and a text made drawable,
//! cut and wrapped (E03-REQ-77 to 77.4, 78.5, 78.6). How a terminal of the environment is told is
//! `tests/terminal.rs`'s.

mod screens;

use std::cell::Cell;

use airos_tui::ui::glyphs::{CONSOLE_GLYPHS, console, shown};
use airos_tui::ui::page::Page;
use airos_tui::ui::text::{clean, cut, lines, paint, put, width, wrap};
use airos_tui::ui::theme::{Depth, Kind, Look, Part, Token, depth};
use airos_tui::ui::widget::Draw as _;
use airos_tui_io::settings::Colors;
use ratatui::style::{Color, Modifier};
use screens::{DARK, FONT, drawn, looks, speaking};

fn look(colors: Colors, depth: Depth) -> Look {
    Look {
        colors,
        depth,
        fallback: false,
    }
}

/// E03-REQ-72, E03-REQ-72.1: each token, dark and light, is DESIGN.md's number of xterm's palette.
#[test]
fn the_tokens_are_design_md_s_in_256_colors() {
    let tokens = [
        (Token::Surface, 16, 231),
        (Token::Ink, 252, 16),
        (Token::Muted, 244, 240),
        (Token::Line, 240, 244),
        (Token::Accent, 81, 25),
        (Token::OnAccent, 16, 231),
        (Token::Ok, 114, 22),
        (Token::Warn, 221, 94),
        (Token::Bad, 203, 124),
        (Token::Bar, 236, 16),
        (Token::BarInk, 252, 231),
        (Token::Resting, 238, 252),
        (Token::RestingInk, 252, 16),
        (Token::Alert, 221, 220),
        (Token::OnAlert, 16, 16),
    ];
    let (dark, light) = (
        look(Colors::Dark, Depth::Full),
        look(Colors::Light, Depth::Full),
    );
    for (token, on_dark, on_light) in tokens {
        assert_eq!(dark.color(token), Color::Indexed(on_dark), "{token:?}");
        assert_eq!(light.color(token), Color::Indexed(on_light), "{token:?}");
    }
}

/// E03-REQ-72, E03-REQ-76: DESIGN.md's sixteen colors, "white" being their 7.
#[test]
fn the_tokens_are_design_md_s_in_16_colors() {
    let (white, bright_black) = (Color::Gray, Color::DarkGray);
    let tokens = [
        (Token::Surface, Color::Black, white),
        (Token::Ink, white, Color::Black),
        (Token::Muted, bright_black, bright_black),
        (Token::Line, bright_black, bright_black),
        (Token::Accent, Color::Cyan, Color::Blue),
        (Token::OnAccent, Color::Black, white),
        (Token::Ok, Color::Green, Color::Green),
        (Token::Warn, Color::Yellow, Color::Magenta),
        (Token::Bad, Color::Red, Color::Red),
        (Token::Bar, white, Color::Black),
        (Token::BarInk, Color::Black, white),
        (Token::Resting, white, Color::Black),
        (Token::RestingInk, Color::Black, white),
        (Token::Alert, Color::Yellow, Color::Yellow),
        (Token::OnAlert, Color::Black, Color::Black),
    ];
    let (dark, light) = (
        look(Colors::Dark, Depth::Sixteen),
        look(Colors::Light, Depth::Sixteen),
    );
    for (token, on_dark, on_light) in tokens {
        assert_eq!(dark.color(token), on_dark, "{token:?}");
        assert_eq!(light.color(token), on_light, "{token:?}");
    }
    // ("ok / warn / bad: green / yellow / red, bold" on the dark set)
    for token in [Token::Ok, Token::Warn, Token::Bad] {
        assert!(dark.ink(token).add_modifier.contains(Modifier::BOLD));
        assert!(!light.ink(token).add_modifier.contains(Modifier::BOLD));
        let full = look(Colors::Dark, Depth::Full);
        assert!(!full.ink(token).add_modifier.contains(Modifier::BOLD));
    }
}

/// E03-REQ-72.1, E03-REQ-72.2: each component's tokens, the light set's in the light colors, and
/// `{colors.surface}` where it gives no background.
#[test]
fn each_component_takes_its_tokens_and_the_surface() {
    let parts = [
        (Part::Plain, Token::Ink, Token::Surface, false),
        (Part::Muted, Token::Muted, Token::Surface, false),
        (Part::Rule, Token::Line, Token::Surface, false),
        (Part::Heading, Token::Accent, Token::Surface, false),
        (Part::Bar, Token::BarInk, Token::Bar, false),
        (Part::Focused, Token::OnAccent, Token::Accent, true),
        (Part::Resting, Token::RestingInk, Token::Resting, false),
        (Part::Wrong, Token::Bad, Token::Surface, false),
        (
            Part::Border(Kind::Plain),
            Token::Accent,
            Token::Surface,
            false,
        ),
        (
            Part::Border(Kind::Warning),
            Token::Warn,
            Token::Surface,
            false,
        ),
        (Part::Border(Kind::Error), Token::Bad, Token::Surface, false),
        (Part::Meter(Token::Ok), Token::Ok, Token::Surface, false),
        (Part::Meter(Token::Warn), Token::Warn, Token::Surface, false),
        (Part::Track, Token::Line, Token::Surface, false),
    ];
    for look in looks() {
        for (part, fg, bg, strong) in parts {
            let style = look.style(part);
            assert_eq!(style.fg, Some(look.color(fg)), "{part:?} {look:?}");
            assert_eq!(style.bg, Some(look.color(bg)), "{part:?} {look:?}");
            let bold = style.add_modifier.contains(Modifier::BOLD);
            assert!(!strong || bold, "{part:?} {look:?}");
        }
    }
    let light = look(Colors::Light, Depth::Full);
    assert_eq!(light.style(Part::Focused).bg, Some(Color::Indexed(25)));
    assert_eq!(light.style(Part::Plain).bg, Some(Color::Indexed(231)));
}

/// E03-REQ-76: the 16 colors with the fallback, or below 256.
#[test]
fn sixteen_colors_with_the_fallback_or_fewer_than_256() {
    assert_eq!(depth(false, 8), Depth::Sixteen);
    assert_eq!(depth(false, 255), Depth::Sixteen);
    assert_eq!(depth(false, 256), Depth::Full);
    assert_eq!(depth(false, u16::MAX), Depth::Full);
    assert_eq!(depth(true, 256), Depth::Sixteen);
    assert_eq!(depth(true, u16::MAX), Depth::Sixteen);
}

/// E03-REQ-75 to E03-REQ-75.3, with given values: tmux is asked only while `TMUX` is set, and only
/// when `TERM` does not tell it first.
#[test]
fn the_console_is_told_by_term_or_by_tmux() {
    let asked = Cell::new(0);
    let answer = |said: Option<&str>| {
        let said = said.map(str::to_owned);
        || {
            asked.set(asked.get() + 1);
            said
        }
    };
    let cases = [
        (Some("linux"), true, Some("xterm"), true, 0),
        (Some("linux-16color"), false, None, true, 0),
        (Some("xterm"), false, Some("linux"), false, 0),
        (None, false, Some("linux"), false, 0),
        (Some("xterm-256color"), true, Some("linux\n"), true, 1),
        (Some("tmux-256color"), true, Some("linux-16color"), true, 1),
        (Some("screen"), true, Some("xterm-256color\n"), false, 1),
        (Some("screen"), true, Some(" Linux"), false, 1),
        (Some("screen"), true, Some(""), false, 1),
        (Some("screen"), true, None, false, 1),
        (Some("Linux"), false, None, false, 0),
    ];
    for (term, tmux, said, on, asks) in cases {
        asked.set(0);
        assert_eq!(
            console(term, tmux, answer(said)),
            on,
            "{term:?} {tmux} {said:?}"
        );
        assert_eq!(asked.get(), asks, "{term:?} {tmux} {said:?}");
    }
}

/// E03-REQ-74, E03-REQ-75.2: with the fallback, each glyph of DESIGN.md's fallback column in its
/// place; without, as it is.
#[test]
fn the_fallback_draws_what_the_console_has() {
    let all = "⚠ ▓ ▁▂▃▄▅▆▇█ ─│┌┐└┘ █░▒·• ←→↑↓… ñá";
    assert_eq!(shown(all, true), "! # __░░▒▒██ ─│┌┐└┘ █░▒·• ←→↑↓… ñá");
    assert_eq!(shown(all, false), all);
    for (glyph, instead) in CONSOLE_GLYPHS {
        assert!(!FONT.contains(&glyph), "{glyph}");
        assert!(FONT.contains(&instead), "{instead}");
    }
    // (drawn: every text passes through the fallback)
    let fallback = Look {
        fallback: true,
        ..DARK
    };
    let screen = drawn((20, 1), fallback, |area, buf, look| {
        paint(buf, area, look.style(Part::Plain));
        put(
            buf,
            (0, 0),
            "⚠ ▓▃ ok",
            area.width,
            look.style(Part::Plain),
            look,
        );
        None
    });
    assert_eq!(screen.row(0).trim_end(), "! #░ ok");
}

/// E03-REQ-77 to E03-REQ-77.2, E03-REQ-77.4: in a row, NUL goes, a tab is a space, any other
/// control character and both line ends are `?`.
#[test]
fn a_row_draws_no_control_character() {
    assert_eq!(clean("a\0b\tc\x01d\x7fe\u{85}f"), "ab c?d?e?f");
    assert_eq!(clean("l1\r\nl2\nl3"), "l1??l2?l3");
    assert_eq!(clean("\u{1f}\u{80}\u{9f}\u{a0}ñ"), "???\u{a0}ñ");
    assert_eq!(clean("plain"), "plain");
    let screen = drawn((20, 2), DARK, |area, buf, look| {
        let plain = look.style(Part::Plain);
        paint(buf, area, plain);
        put(
            buf,
            (0, 0),
            "a\0b\tc\x01d\x7fe\u{85}f",
            area.width,
            plain,
            look,
        );
        put(buf, (0, 1), "l1\r\nl2\nl3", area.width, plain, look);
        None
    });
    assert_eq!(screen.rows(), ["ab c?d?e?f", "l1??l2?l3"]);
}

/// E03-REQ-77.3: a paragraph ends its lines at a line feed, `\r\n` being one.
#[test]
fn a_paragraph_ends_its_lines_at_a_line_feed() {
    assert_eq!(lines("l1\r\nl2\nl3"), ["l1", "l2", "l3"]);
    assert_eq!(lines("a\rb\n\nc\0\t"), ["a?b", "", "c "]);
    // (a `\r` at the end, which no line feed follows, is no line end)
    assert_eq!(lines("a\r"), ["a?"]);
    assert_eq!(lines("a\r\nb\r"), ["a", "b?"]);
    assert_eq!(lines("a\r\n"), ["a", ""]);
    let _turn = speaking("en");
    let page = Page::new("", "l1\r\nl2\nl3");
    let screen = drawn((20, 4), DARK, |area, buf, look| page.draw(area, buf, look));
    assert_eq!(screen.rows(), [" l1", " l2", " l3", ""]);
}

/// E03-REQ-78.5: a text wider than its place is cut with `…` in its last column, in columns.
#[test]
fn a_text_is_cut_with_an_ellipsis_in_its_last_column() {
    assert_eq!(cut("abcdef", 6), "abcdef");
    assert_eq!(cut("abcdef", 5), "abcd…");
    assert_eq!(cut("abcdef", 1), "…");
    assert_eq!(cut("abcdef", 0), "");
    assert_eq!(cut("日本語", 6), "日本語");
    assert_eq!(cut("日本語", 5), "日本…");
    assert_eq!(cut("日本語", 4), "日…");
    assert_eq!(cut("a\tb\0c", 4), "a bc");
    assert_eq!(cut("a\tb\0c", 3), "a …");
    assert_eq!(width("日本\u{301}a"), 5);
    let screen = drawn((6, 1), DARK, |area, buf, look| {
        paint(buf, area, look.style(Part::Plain));
        put(buf, (1, 0), "abcdefgh", 4, look.style(Part::Plain), look);
        None
    });
    assert_eq!(screen.row(0), " abc… ");
}

/// E03-REQ-78.6: a paragraph wraps between words, and only a word wider than a line is split.
#[test]
fn a_paragraph_wraps_between_words() {
    assert_eq!(wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(wrap("one two three", 8), ["one two", "three"]);
    assert_eq!(wrap("one  two", 20), ["one  two"]);
    assert_eq!(wrap("abcdefghij xy", 4), ["abcd", "efgh", "ij", "xy"]);
    assert_eq!(wrap("ab abcdefghij", 4), ["ab", "abcd", "efgh", "ij"]);
    assert_eq!(wrap("  indented line", 10), ["  indented", "line"]);
    assert_eq!(wrap("  indented line", 9), ["indented", "line"]);
    assert_eq!(wrap("a\n\nb ", 5), ["a", "", "b"]);
    assert_eq!(wrap("", 5), [""]);
    assert_eq!(wrap("日本語", 3), ["日", "本", "語"]);
    for (text, columns) in [("one two three four five six", 7), ("señal muy baja", 5)] {
        for line in wrap(text, columns) {
            assert!(width(&line) <= columns, "{line:?}");
        }
    }
}
