//! Python's texts where `sim-data`'s helpers lack them: `str.strip()`, `str.split()` and
//! `str.isdigit()`, a text cut at `str.splitlines()`'s boundaries, the white space of ASCII
//! patterns, `bytes.hex()`, and the regexes, compiled once.

use airos_tui_sim_data::port::py::{py_decimal, py_isspace};
use regex::Regex;

/// `text.strip()`: without Python's whitespace around it.
pub(crate) fn strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

/// `text.split()`: the words between runs of Python's whitespace.
pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(py_isspace).filter(|w| !w.is_empty())
}

/// The lines of a text, split at each char that is a line boundary for `str.splitlines()`. It gives
/// empty lines that Python does not: one inside each `\r\n`, one after a final boundary, and one for
/// an empty text.
pub(crate) fn py_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| {
        matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        )
    })
}

/// The chars whose `str.isdigit()` is true beyond the decimal digits (`Numeric_Type=Digit`:
/// superscripts, circled digits…), Unicode 17.0 as CPython 3.15's (`py::UNICODE_VERSION`).
const DIGITS: [(u32, u32); 20] = [
    (0xb2, 0xb3),
    (0xb9, 0xb9),
    (0x1369, 0x1371),
    (0x19da, 0x19da),
    (0x2070, 0x2070),
    (0x2074, 0x2079),
    (0x2080, 0x2089),
    (0x2460, 0x2468),
    (0x2474, 0x247c),
    (0x2488, 0x2490),
    (0x24ea, 0x24ea),
    (0x24f5, 0x24fd),
    (0x24ff, 0x24ff),
    (0x2776, 0x277e),
    (0x2780, 0x2788),
    (0x278a, 0x2792),
    (0x10a40, 0x10a43),
    (0x10e60, 0x10e68),
    (0x11052, 0x1105a),
    (0x1f100, 0x1f10a),
];

/// `text.isdigit()`: not empty, and every char a decimal digit or one of `DIGITS`, which
/// `int()` then refuses.
pub fn py_isdigit(text: &str) -> bool {
    let digit = |c: char| {
        py_decimal(c).is_some()
            || DIGITS
                .iter()
                .any(|&(low, high)| (low..=high).contains(&u32::from(c)))
    };
    !text.is_empty() && text.chars().all(digit)
}

/// The white space of ASCII: what `\s` is in an ASCII pattern, what `textwrap` cuts at, and what
/// `float()` takes around a number.
pub(crate) fn ascii_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c')
}

/// `data.hex()`.
pub(crate) fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// A pattern compiled once (rust/RULES.md, Regexes). The simulator's are constants that compile (a
/// unit test beside each checks it); were one not to, it would match nothing.
pub(crate) fn compiled(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isdigit_as_python() {
        assert!(py_isdigit("123"));
        assert!(py_isdigit("\u{b2}"));
        assert!(py_isdigit("\u{661}\u{662}"));
        assert!(!py_isdigit(""));
        assert!(!py_isdigit("1 "));
        assert!(!py_isdigit("-1"));
        assert!(!py_isdigit("\u{bd}"));
    }
}
