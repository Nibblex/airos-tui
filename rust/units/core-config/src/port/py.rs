//! Python's semantics for the units of the program (AD-34): what `str()`, `repr()`, `int()`,
//! `float()` and `re` make of a value. The simulator has its own in `sim-data`, a second copy on
//! purpose: shared by both programs, a fault here would not show when they are compared.
//!
//! A value is the bridge's JSON: JSON's kinds, and three of rust-anything's markers: `$num`
//! (`NaN`, `Infinity`, `-Infinity`, `-0`), `$int` (the digits of an int beyond JSON's) and `$object`
//! (a dict that would read as a marker). A unit whose values hold another one adds it to `kind`.
//!
//! A value that is an int beyond `i64` is its nearest end here (`saturated`), a known difference
//! that the maintainer accepted (`docs/design.md`).

use std::sync::OnceLock;

use airos_tui_core_i18n::port::repr::repr;
pub use regex::Captures;
use regex::{Regex, Replacer};
use serde_json::{Map, Value};

/// The zero of each run of ten decimal digits (Unicode's `Nd`, 0 to 9 in order), Unicode 17.0,
/// which CPython 3.15 has.
const ZEROS: [u32; 77] = [
    0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
    0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90,
    0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10,
    0x104a0, 0x10d30, 0x10d40, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0,
    0x11650, 0x116c0, 0x116d0, 0x116da, 0x11730, 0x118e0, 0x11950, 0x11bf0, 0x11c50, 0x11d50,
    0x11da0, 0x11de0, 0x11f50, 0x16130, 0x16a60, 0x16ac0, 0x16b50, 0x16d70, 0x1ccf0, 0x1d7ce,
    0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e5f1, 0x1e950, 0x1fbf0,
];

/// The letters and numbers that Unicode 17.0 added, which the `regex` crate does not have yet, as
/// the inside of a class. `tests/py.rs` fails when it does, and this can go.
const NEW_WORD: &str = concat!(
    r"\x{88F}\x{C5C}\x{CDC}\x{A7CE}\x{A7CF}\x{A7D2}\x{A7D4}\x{A7F1}\x{10940}-\x{10959}",
    r"\x{10EC5}-\x{10EC7}\x{11DB0}-\x{11DDB}\x{11DE0}-\x{11DE9}\x{16EA0}-\x{16EB8}",
    r"\x{16EBB}-\x{16ED3}\x{16FF2}-\x{16FF6}\x{187F8}-\x{187FF}\x{18D09}-\x{18D1E}",
    r"\x{18D80}-\x{18DF2}\x{1E6C0}-\x{1E6DE}\x{1E6E0}-\x{1E6E2}\x{1E6E4}\x{1E6E5}",
    r"\x{1E6E7}-\x{1E6ED}\x{1E6F0}-\x{1E6F4}\x{1E6FE}\x{1E6FF}\x{2B73A}-\x{2B73F}",
    r"\x{2CEA2}-\x{2CEAD}\x{323B0}-\x{33479}",
);

/// What a value is in Python.
pub enum Kind<'a> {
    None,
    Bool(bool),
    /// An int's digits: Python's have no end.
    Int(String),
    Float(f64),
    Str(&'a str),
    List(&'a [Value]),
    Dict(&'a Map<String, Value>),
}

/// What `v` is in Python.
pub fn kind(v: &Value) -> Kind<'_> {
    match v {
        Value::Null => Kind::None,
        Value::Bool(b) => Kind::Bool(*b),
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() => Kind::Float(x),
            _ => Kind::Int(n.to_string()),
        },
        Value::String(s) => Kind::Str(s),
        Value::Array(items) => Kind::List(items),
        Value::Object(map) => marked(map).unwrap_or(Kind::Dict(map)),
    }
}

/// The value that a marker stands for; `None` for any other dict.
fn marked(map: &Map<String, Value>) -> Option<Kind<'_>> {
    let (key, inner) = map.iter().next().filter(|_| map.len() == 1)?;
    match (key.as_str(), inner) {
        ("$int", Value::String(digits)) => Some(Kind::Int(digits.clone())),
        ("$num", Value::String(name)) => match name.as_str() {
            "NaN" => Some(Kind::Float(f64::NAN)),
            "Infinity" => Some(Kind::Float(f64::INFINITY)),
            "-Infinity" => Some(Kind::Float(f64::NEG_INFINITY)),
            "-0" => Some(Kind::Float(-0.0)),
            _ => None,
        },
        ("$object", Value::Object(map)) => Some(Kind::Dict(map)),
        _ => None,
    }
}

/// `type(v).__name__`.
pub fn py_type(v: &Value) -> &'static str {
    match kind(v) {
        Kind::None => "NoneType",
        Kind::Bool(_) => "bool",
        Kind::Int(_) => "int",
        Kind::Float(_) => "float",
        Kind::Str(_) => "str",
        Kind::List(_) => "list",
        Kind::Dict(_) => "dict",
    }
}

/// `bool(v)`, what `v or other` looks at.
pub fn truthy(v: &Value) -> bool {
    match kind(v) {
        Kind::None => false,
        Kind::Bool(b) => b,
        Kind::Int(digits) => digits != "0",
        Kind::Float(x) => x != 0.0,
        Kind::Str(s) => !s.is_empty(),
        Kind::List(items) => !items.is_empty(),
        Kind::Dict(map) => !map.is_empty(),
    }
}

/// `str(v)`: a text as it is; anything else as `repr()` writes it.
pub fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        _ => py_repr(v),
    }
}

/// `repr(v)`; a text through `core-i18n`'s `repr` (C6).
pub fn py_repr(v: &Value) -> String {
    match kind(v) {
        Kind::None => "None".to_owned(),
        Kind::Bool(b) => if b { "True" } else { "False" }.to_owned(),
        Kind::Int(digits) => digits,
        Kind::Float(x) => float_repr(x),
        Kind::Str(s) => repr(s),
        Kind::List(items) => {
            let items: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", items.join(", "))
        }
        Kind::Dict(map) => {
            let items = map
                .iter()
                .map(|(k, v)| format!("{}: {}", repr(k), py_repr(v)));
            format!("{{{}}}", items.collect::<Vec<_>>().join(", "))
        }
    }
}

/// `repr()` of a float. Rust's `{:?}` writes as many digits and turns to an exponent at the same
/// sizes; of two texts as near to it, Python takes the even one, as Rust does with a precision.
/// Python's exponent has a sign and two digits at least.
pub fn float_repr(x: f64) -> String {
    let shortest = format!("{x:?}");
    let digits = shortest.split('e').next().unwrap_or_default();
    let places = digits.split_once('.').map_or(0, |(_, places)| places.len());
    let even = if shortest.contains('e') {
        format!("{x:.places$e}")
    } else {
        format!("{x:.places$}")
    };
    // (beside a power of two, the nearest text may be another float's)
    let text = if even.parse() == Ok(x) {
        even
    } else {
        shortest
    };
    match text.split_once('e') {
        Some((digits, exponent)) => match exponent.strip_prefix('-') {
            Some(exponent) => format!("{digits}e-{exponent:0>2}"),
            None => format!("{digits}e+{exponent:0>2}"),
        },
        None if x.is_nan() => "nan".to_owned(),
        None => text,
    }
}

/// `str(int(x))` of a whole float: every digit of it, as Python's ints have no end.
pub fn whole_str(x: f64) -> String {
    format!("{:.0}", x + 0.0) // (-0.0 becomes 0.0)
}

/// `c.isspace()`, and `\s` of a text pattern: Rust's white space, and U+001C to U+001F.
pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `text.strip()`.
pub fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

/// `text.splitlines()`: at `\n`, `\r`, `\r\n`, `\v`, `\f`, U+001C to U+001E, U+0085, U+2028 and
/// U+2029, with no empty line after the last of them.
pub fn splitlines(text: &str) -> Vec<&str> {
    let ends =
        |c| ('\n'..='\r').contains(&c) || "\u{1c}\u{1d}\u{1e}\u{85}\u{2028}\u{2029}".contains(c);
    let (mut lines, mut rest) = (Vec::new(), text);
    while !rest.is_empty() {
        let (line, end) = rest.split_at(rest.find(ends).unwrap_or(rest.len()));
        lines.push(line);
        let after = end.strip_prefix("\r\n").or_else(|| end.strip_prefix(ends));
        rest = after.unwrap_or_default();
    }
    lines
}

/// The value of a decimal digit of any script (`Nd`), as `int()` and `float()` read it; `None`
/// for anything else.
pub fn py_decimal(c: char) -> Option<u8> {
    let code = u32::from(c);
    let zero = ZEROS.iter().rev().find(|&&zero| zero <= code)?;
    u8::try_from(code - zero).ok().filter(|&digit| digit < 10)
}

/// The int that `digits` write, as `str()` writes one: beyond `i64`, its nearest end.
pub fn saturated(digits: &str) -> i64 {
    let end = if digits.starts_with('-') {
        i64::MIN
    } else {
        i64::MAX
    };
    digits.parse().unwrap_or(end)
}

/// `int(text)`, base 10: `int_str` as an `i64`.
pub fn py_int(text: &str) -> Result<i64, String> {
    Ok(saturated(&int_str(text)?))
}

/// `str(int(text))`, base 10, with every digit: decimal ones of any script after an optional sign,
/// with single `_` between them, and white space around (not U+001C to U+001F). Its errors carry
/// Python's text: an invalid literal, its `repr` cut at 200 chars, and more than 4,300 digits
/// (which Python says first when a NUL follows them).
pub fn int_str(text: &str) -> Result<String, String> {
    let invalid = || {
        let literal: String = repr(text).chars().take(200).collect();
        format!("ValueError: invalid literal for int() with base 10: {literal}")
    };
    let body = text.trim_matches(char::is_whitespace);
    let sign = if body.starts_with('-') { "-" } else { "" };
    let (mut digits, mut after_digit) = (String::new(), false);
    for c in body.strip_prefix(['+', '-']).unwrap_or(body).chars() {
        match py_decimal(c) {
            Some(digit) => digits.push(char::from(b'0' + digit)),
            None if c == '_' && after_digit => {}
            None => return Err(invalid()),
        }
        after_digit = c != '_';
    }
    if !after_digit {
        return Err(invalid());
    }
    if digits.len() > 4300 {
        return Err(format!(
            "ValueError: Exceeds the limit (4300 digits) for integer string conversion: value \
             has {} digits; use sys.set_int_max_str_digits() to increase the limit",
            digits.len()
        ));
    }
    Ok(match digits.trim_start_matches('0') {
        "" => "0".to_owned(),
        whole => format!("{sign}{whole}"),
    })
}

/// `x`, if an int can be made of it: Python's errors for NaN and the infinities.
pub fn finite(x: f64) -> Result<f64, String> {
    match x {
        _ if x.is_nan() => Err("ValueError: cannot convert float NaN to integer".to_owned()),
        _ if x.is_infinite() => {
            Err("OverflowError: cannot convert float infinity to integer".to_owned())
        }
        _ => Ok(x),
    }
}

/// `int(v)`: a bool is 0 or 1, a float loses its fraction, a text goes through `py_int`, and the
/// other kinds are Python's `TypeError`.
pub fn py_int_of(v: &Value) -> Result<i64, String> {
    match kind(v) {
        Kind::Bool(b) => Ok(i64::from(b)),
        Kind::Int(digits) => Ok(saturated(&digits)),
        Kind::Float(x) => finite(x).map(|x| x as i64), // (`as` gives the nearest end too)
        Kind::Str(text) => py_int(text),
        Kind::None | Kind::List(_) | Kind::Dict(_) => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, \
             not '{}'",
            py_type(v)
        )),
    }
}

/// `float(text)`, or `None` where it raises `ValueError`: what Rust reads as a float, with decimal
/// digits of any script, a `_` between two of them, and white space around as `int()` takes it.
pub fn py_float(text: &str) -> Option<f64> {
    let (mut ascii, mut last) = (String::with_capacity(text.len()), ' ');
    for c in text.trim_matches(char::is_whitespace).chars() {
        let c = py_decimal(c).map_or(c, |digit| char::from(b'0' + digit));
        if (c == '_' && !last.is_ascii_digit()) || (last == '_' && !c.is_ascii_digit()) {
            return None;
        }
        if c != '_' {
            ascii.push(c);
        }
        last = c;
    }
    ascii.parse().ok().filter(|_| last != '_')
}

/// A pattern of Python's `re`, compiled at its first use (rust/RULES.md, Regexes). They are
/// constants that compile, and the tests use each: a debug build panics at one that does not.
pub struct Pattern {
    text: &'static str,
    regex: OnceLock<Option<Regex>>,
}

impl Pattern {
    /// The pattern as the `regex` crate writes it, anchored as its Python callers do: `\A` where
    /// they use `match`, `\z` too for `fullmatch`, and `\n?\z` for Python's `$`. Its `\d`, `\s` and
    /// `\w` are Python's, if no `(?i)` covers them: there, the crate's `\w` takes U+0345 too.
    pub const fn new(text: &'static str) -> Self {
        let regex = OnceLock::new();
        Self { text, regex }
    }

    fn regex(&self) -> Option<&Regex> {
        let compile = || {
            let word = format!(r"[\p{{L}}\p{{N}}_{NEW_WORD}]");
            let text = (self.text.replace(r"\d", r"[\d\x{11DE0}-\x{11DE9}]"))
                .replace(r"\s", r"[\s\x1C-\x1F]")
                .replace(r"\w", &word);
            let regex = Regex::new(&text);
            debug_assert!(regex.is_ok(), "{regex:?}");
            regex.ok()
        };
        self.regex.get_or_init(compile).as_ref()
    }

    /// Whether `text` matches.
    pub fn is_match(&self, text: &str) -> bool {
        self.regex().is_some_and(|regex| regex.is_match(text))
    }

    /// The part of `text` that matches.
    pub fn find<'t>(&self, text: &'t str) -> Option<&'t str> {
        Some(self.regex()?.find(text)?.as_str())
    }

    /// The groups of the first match, as `re.match`, `search` or `fullmatch` give them, by how the
    /// pattern is anchored; a group that took no part is `None`, where Python's is too.
    pub fn captures<'t>(&self, text: &'t str) -> Option<Captures<'t>> {
        self.regex()?.captures(text)
    }

    /// The groups of each match, in order: `re.findall`, for a pattern that matches no empty text
    /// (Python and the crate place an empty one after another match apart).
    pub fn captures_iter<'t>(&self, text: &'t str) -> Vec<Captures<'t>> {
        let found = self
            .regex()
            .map(|regex| regex.captures_iter(text).collect());
        found.unwrap_or_default()
    }

    /// `re.sub()`: `text` with each match replaced, by a text (`$` in it names a group) or by what a
    /// function makes of the match's `Captures`.
    pub fn replace_all(&self, text: &str, with: impl Replacer) -> String {
        match self.regex() {
            Some(regex) => regex.replace_all(text, with).into_owned(),
            None => text.to_owned(),
        }
    }
}
