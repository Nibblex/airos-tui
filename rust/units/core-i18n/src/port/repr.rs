//! Python's `repr()` of a text, once for the whole port (C6): `{name!r}` of the catalog uses it,
//! and `core-config` and `sim-data` call it instead of copying it.

use std::fmt::Write as _;

/// Python's `repr()` of `text`, as CPython's `unicode_repr` writes it: in `'`, or in `"` when the
/// text holds a `'` and no `"`; the quote and `\` escaped; `\t`, `\n` and `\r`; other ASCII
/// controls as `\xhh`; past ASCII, what Python does not print as `\xhh`, `\uhhhh` or
/// `\Uhhhhhhhh`.
pub fn repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(text.len() + 2);
    let mut probe = String::with_capacity(8);
    out.push(quote);
    for c in text.chars() {
        let code = u32::from(c);
        let _ = match c {
            _ if c == quote || c == '\\' => write!(out, "\\{c}"),
            '\t' => write!(out, "\\t"),
            '\n' => write!(out, "\\n"),
            '\r' => write!(out, "\\r"),
            '\0'..='\u{1f}' | '\u{7f}' => write!(out, "\\x{code:02x}"),
            ' '..='~' => write!(out, "{c}"),
            _ if printable(c, &mut probe) => write!(out, "{c}"),
            '\u{80}'..='\u{ff}' => write!(out, "\\x{code:02x}"),
            '\u{100}'..='\u{ffff}' => write!(out, "\\u{code:04x}"),
            _ => write!(out, "\\U{code:08x}"),
        };
    }
    out.push(quote);
    out
}

/// CPython's `Py_UNICODE_ISPRINTABLE` of a char past ASCII. Rust's `str::escape_debug` leaves
/// the same chars as they are, after a first char (which it also escapes when it extends a
/// grapheme), save nine ranges of default-ignorable marks and fillers that Rust escapes and
/// CPython prints. Measured over every code point: Rust 1.99.1 against CPython 3.15.3, whose
/// Unicode is 17.0.0.
fn printable(c: char, probe: &mut String) -> bool {
    probe.clear();
    probe.push(' ');
    probe.push(c);
    probe.escape_debug().nth(1) == Some(c)
        || matches!(c, '\u{34f}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180d}' | '\u{180f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}'
            | '\u{ffa0}' | '\u{e0100}'..='\u{e01ef}')
}
