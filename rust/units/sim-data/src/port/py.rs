//! The simulator's Python-semantics helpers (C7, AD-25): what Python's `type()`, `str()`,
//! `repr()`, `int()` and `json.dumps` make of a value, for the units and the simulator alike.
//!
//! A value is the bridge's JSON: JSON's own kinds, plus the markers of `src/pyconv.rs` for what
//! JSON lacks. These helpers read `$tuple`, `$int` (an int's digits), `$num` (`NaN`, `Infinity`,
//! `-Infinity`, `-0`), `$bytes`, `$set`, `$dict` (pairs whose keys are not all texts), a dict
//! escaped as `{"$object": {...}}`, and an instance (`{"$object": name, "attrs": {...}}`), whose
//! class name `py_type` gives. No Python type is known here for any other marker (`$utf16`,
//! `$path`, `$repr`, …): `py_type` gives its key (`$path`), `py_str` and `py_repr` write its JSON
//! text, as they do for an instance, and `dumps` and `py_int_of` raise the `TypeError` of a type
//! by that name. A set is written in the marker's order (the recorder's sorted order), which is
//! Python's only where its hashes keep that order, as with small ints.

use std::fmt::Write as _;

use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value};

/// `json.dumps`' separators by default: between items, and between a key and its value.
pub const DEFAULT_SEPARATORS: (&str, &str) = (", ", ": ");

/// What `int()` of an int beyond `i64` gives here: Python holds it, a port cannot. It is the
/// one difference of `py_int` from `int()` on a text or bytes; `py_int_of` also names a text
/// with a lone surrogate (`$utf16`) by its marker.
pub const INT_TOO_LARGE: &str = "OverflowError: Python int too large to convert to C long";

/// The Unicode version of `ZEROS`, which `py_int` reads digits from (CPython 3.15's).
pub const UNICODE_VERSION: &str = "17.0.0";

/// The markers of the bridge, as `MARKERS` in `src/pyconv.rs`: a dict with one of these as its
/// only key is a marker, and a dict that looks like one crosses under `$object`.
const MARKERS: &str = concat!(
    " $bytes $codepoints $complex $cycle $date $datetime $decimal $dict $float $fraction $int $num",
    " $numpy $object $path $range $repr $set $time $timedelta $tuple $undefined $utf16 $uuid "
);

/// The zero of each run of ten decimal digits (Unicode's `Nd`, 0 to 9 in order), Unicode 17.0.
const ZEROS: [u32; 77] = [
    0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
    0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90,
    0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10,
    0x104a0, 0x10d30, 0x10d40, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0,
    0x11650, 0x116c0, 0x116d0, 0x116da, 0x11730, 0x118e0, 0x11950, 0x11bf0, 0x11c50, 0x11d50,
    0x11da0, 0x11de0, 0x11f50, 0x16130, 0x16a60, 0x16ac0, 0x16b50, 0x16d70, 0x1ccf0, 0x1d7ce,
    0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e5f1, 0x1e950, 0x1fbf0,
];

/// What a value is in Python.
enum Kind<'a> {
    None,
    Bool(bool),
    Int(String),
    Float(f64),
    Str(&'a str),
    List(&'a [Value]),
    Tuple(&'a [Value]),
    Dict(&'a Map<String, Value>),
    Pairs(&'a [Value]),
    Bytes(Vec<u8>),
    Set(&'a [Value]),
    Instance(&'a str),
    Other(&'a str),
}

fn kind(v: &Value) -> Kind<'_> {
    match v {
        Value::Null => Kind::None,
        Value::Bool(b) => Kind::Bool(*b),
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() => Kind::Float(x),
            _ => Kind::Int(n.to_string()),
        },
        Value::String(s) => Kind::Str(s),
        Value::Array(items) => Kind::List(items),
        Value::Object(map) => object_kind(map),
    }
}

fn object_kind(map: &Map<String, Value>) -> Kind<'_> {
    if map.len() == 2
        && map.contains_key("attrs")
        && let Some(Value::String(name)) = map.get("$object")
    {
        return Kind::Instance(name);
    }
    if map.len() == 2 && map.contains_key("$repr") && map.contains_key("text") {
        return Kind::Other("$repr");
    }
    let Some((key, inner)) = map.iter().next().filter(|(key, _)| {
        map.len() == 1 && key.starts_with('$') && MARKERS.split(' ').any(|m| m == *key)
    }) else {
        return Kind::Dict(map);
    };
    match (key.as_str(), inner) {
        ("$tuple", Value::Array(items)) => Kind::Tuple(items),
        ("$set", Value::Array(items)) => Kind::Set(items),
        ("$object", Value::Object(map)) => Kind::Dict(map),
        ("$int", Value::String(digits)) => Kind::Int(digits.clone()),
        ("$num", Value::String(name)) => match name.as_str() {
            "NaN" => Kind::Float(f64::NAN),
            "Infinity" => Kind::Float(f64::INFINITY),
            "-Infinity" => Kind::Float(f64::NEG_INFINITY),
            "-0" => Kind::Float(-0.0),
            _ => Kind::Other(key),
        },
        ("$dict", Value::Array(pairs))
            if pairs
                .iter()
                .all(|p| p.as_array().is_some_and(|p| p.len() == 2)) =>
        {
            Kind::Pairs(pairs)
        }
        ("$bytes", Value::Array(items)) => items
            .iter()
            .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
            .collect::<Option<Vec<u8>>>()
            .map_or(Kind::Other(key), Kind::Bytes),
        _ => Kind::Other(key),
    }
}

/// `type(v).__name__`.
pub fn py_type(v: &Value) -> String {
    match kind(v) {
        Kind::None => "NoneType",
        Kind::Bool(_) => "bool",
        Kind::Int(_) => "int",
        Kind::Float(_) => "float",
        Kind::Str(_) => "str",
        Kind::List(_) => "list",
        Kind::Tuple(_) => "tuple",
        Kind::Dict(_) | Kind::Pairs(_) => "dict",
        Kind::Bytes(_) => "bytes",
        Kind::Set(_) => "set",
        Kind::Instance(name) | Kind::Other(name) => name,
    }
    .to_owned()
}

/// A dict as the bridge writes it (`marker_shaped` in `src/pyconv.rs`): under `{"$object": ...}`
/// when it reads like a marker (one key that is a marker's exact name, or the two keys of an
/// object, `$object` and `attrs`, or of a repr, `$repr` and `text`), else as it is.
pub fn escaped(map: Map<String, Value>) -> Value {
    let marker = match map.len() {
        1 => map
            .keys()
            .all(|key| MARKERS.split_whitespace().any(|m| m == key)),
        2 => {
            (map.contains_key("$object") && map.contains_key("attrs"))
                || (map.contains_key("$repr") && map.contains_key("text"))
        }
        _ => false,
    };
    let map = Value::Object(map);
    if marker {
        Value::Object(Map::from_iter([("$object".to_owned(), map)]))
    } else {
        map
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
    let mut out = String::new();
    write_repr(&mut out, v);
    out
}

fn write_repr(out: &mut String, v: &Value) {
    match kind(v) {
        Kind::None => out.push_str("None"),
        Kind::Bool(b) => out.push_str(if b { "True" } else { "False" }),
        Kind::Int(digits) => out.push_str(&digits),
        Kind::Float(x) => out.push_str(&float_repr(x)),
        Kind::Str(s) => out.push_str(&repr(s)),
        Kind::List(items) => write_items(out, ("[", "]"), items),
        Kind::Tuple([one]) => {
            out.push('(');
            write_repr(out, one);
            out.push_str(",)");
        }
        Kind::Tuple(items) => write_items(out, ("(", ")"), items),
        Kind::Set([]) => out.push_str("set()"),
        Kind::Set(items) => write_items(out, ("{", "}"), items),
        Kind::Dict(map) => {
            out.push('{');
            for (i, (key, value)) in map.iter().enumerate() {
                out.push_str(if i == 0 { "" } else { ", " });
                out.push_str(&repr(key));
                out.push_str(": ");
                write_repr(out, value);
            }
            out.push('}');
        }
        Kind::Pairs(pairs) => {
            out.push('{');
            for (i, pair) in pairs.iter().enumerate() {
                out.push_str(if i == 0 { "" } else { ", " });
                write_repr(out, &pair[0]);
                out.push_str(": ");
                write_repr(out, &pair[1]);
            }
            out.push('}');
        }
        Kind::Bytes(bytes) => out.push_str(&bytes_repr(&bytes)),
        Kind::Instance(_) | Kind::Other(_) => out.push_str(&v.to_string()),
    }
}

fn write_items(out: &mut String, (open, close): (&str, &str), items: &[Value]) {
    out.push_str(open);
    for (i, item) in items.iter().enumerate() {
        out.push_str(if i == 0 { "" } else { ", " });
        write_repr(out, item);
    }
    out.push_str(close);
}

/// `repr()` of a `bytes`, as CPython's `bytes_repr` writes it.
pub fn bytes_repr(bytes: &[u8]) -> String {
    let quote = if bytes.contains(&b'\'') && !bytes.contains(&b'"') {
        '"'
    } else {
        '\''
    };
    let mut out = format!("b{quote}");
    for &b in bytes {
        let _ = match b {
            _ if char::from(b) == quote || b == b'\\' => write!(out, "\\{}", char::from(b)),
            b'\t' => write!(out, "\\t"),
            b'\n' => write!(out, "\\n"),
            b'\r' => write!(out, "\\r"),
            b' '..=b'~' => write!(out, "{}", char::from(b)),
            _ => write!(out, "\\x{b:02x}"),
        };
    }
    out.push(quote);
    out
}

/// `repr()` of a float, as Python 3 writes it: the shortest digits that read back the same, in
/// fixed notation (with `.0` when whole) while the decimal point falls from 4 places left of the
/// first digit to 16 right of it, else as `d.ddde±XX`; `nan`, `inf` and `-inf`.
pub fn float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_owned();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let shortest = format!("{x:e}");
    let (mantissa, exponent) = shortest.split_once('e').unwrap_or((&shortest, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let (sign, mantissa) = mantissa
        .strip_prefix('-')
        .map_or(("", mantissa), |m| ("-", m));
    let digits = mantissa.replace('.', "");
    let point = exponent + 1;
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    match point {
        -3..=0 => format!(
            "{sign}0.{}{digits}",
            "0".repeat(point.unsigned_abs() as usize)
        ),
        1..=16 if count <= point => {
            format!(
                "{sign}{digits}{}.0",
                "0".repeat((point - count).unsigned_abs() as usize)
            )
        }
        1..=16 => {
            let (whole, fraction) = digits.split_at(point.unsigned_abs() as usize);
            format!("{sign}{whole}.{fraction}")
        }
        _ => {
            let (first, rest) = digits.split_at(1);
            let rest = if rest.is_empty() {
                String::new()
            } else {
                format!(".{rest}")
            };
            let exp_sign = if exponent < 0 { '-' } else { '+' };
            format!(
                "{sign}{first}{rest}e{exp_sign}{:02}",
                exponent.unsigned_abs()
            )
        }
    }
}

/// `c.isspace()`: Rust's whitespace and the separators U+001C to U+001F.
pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// The value of a decimal digit (`Nd`), as `unicodedata.decimal(c)`; `None` for anything else.
pub fn py_decimal(c: char) -> Option<u32> {
    let code = u32::from(c);
    let zero = ZEROS.iter().rev().find(|&&zero| zero <= code)?;
    (code - zero < 10).then_some(code - zero)
}

/// Why a text is not an int for `int()`.
enum NotInt {
    Literal,
    Digits(usize),
    TooLarge,
}

/// `int(text)`, base 10: the text without Python's whitespace around it (ASCII ` \t\n\v\f\r` and
/// the non-ASCII `str.isspace` chars, not U+001C to U+001F), an optional sign, then decimal digits
/// of any script (Unicode 17's, as CPython 3.15: `UNICODE_VERSION`), with one `_` between two of
/// them. As CPython, it reads the literal up to a NUL, and a text holding one is invalid unless
/// what precedes it is a literal of more than 4,300 digits. Errors carry Python's text: the
/// literal's `repr` cut at 200 chars; more than 4,300 digits (`_` not counted); and
/// `INT_TOO_LARGE` for a valid int beyond `i64`, where Python gives the int.
pub fn py_int(text: &str) -> Result<i64, String> {
    parse_int(text).map_err(|not| int_error(not, || repr(text)))
}

fn parse_int(text: &str) -> Result<i64, NotInt> {
    // CPython parses a C string: the literal ends at the first NUL, and its length then differs.
    if let Some((head, _)) = text.split_once('\0') {
        return match parse_int(head) {
            Err(NotInt::Digits(count)) => Err(NotInt::Digits(count)),
            _ => Err(NotInt::Literal),
        };
    }
    let body = text.trim_matches(char::is_whitespace);
    let negative = body.starts_with('-');
    let body = body.strip_prefix(['+', '-']).unwrap_or(body);
    let (mut digits, mut magnitude, mut after_digit) = (0, Some(0_u64), false);
    for c in body.chars() {
        if c == '_' && after_digit {
            after_digit = false;
            continue;
        }
        let digit = py_decimal(c).ok_or(NotInt::Literal)?;
        digits += 1;
        after_digit = true;
        magnitude = magnitude.and_then(|m| m.checked_mul(10)?.checked_add(u64::from(digit)));
    }
    if !after_digit {
        return Err(NotInt::Literal);
    }
    if digits > 4300 {
        return Err(NotInt::Digits(digits));
    }
    let magnitude = i128::from(magnitude.ok_or(NotInt::TooLarge)?);
    i64::try_from(if negative { -magnitude } else { magnitude }).map_err(|_| NotInt::TooLarge)
}

fn int_error(not: NotInt, literal: impl FnOnce() -> String) -> String {
    match not {
        NotInt::Literal => format!(
            "ValueError: invalid literal for int() with base 10: {}",
            literal().chars().take(200).collect::<String>()
        ),
        // CPython 3.11's wording on (3.10 writes "the limit (4300) for"), as the recording's.
        NotInt::Digits(count) => format!(
            "ValueError: Exceeds the limit (4300 digits) for integer string conversion: value \
             has {count} digits; use sys.set_int_max_str_digits() to increase the limit"
        ),
        NotInt::TooLarge => INT_TOO_LARGE.to_owned(),
    }
}

/// `int(v)`: a bool is 0 or 1; a float loses its fraction (NaN and the infinities raise as in
/// Python); a text goes through `py_int`, and so does a `bytes` of ASCII, whose errors show the
/// bytes' `repr` (any other byte makes it an invalid literal). `None`, lists, tuples, sets,
/// dicts, instances and the markers this module does not read raise Python's `TypeError`, as a
/// type without `__int__` does (a text with a lone surrogate, `$utf16`, too, where Python raises
/// `ValueError`). An int beyond `i64`, from a float too, gives `INT_TOO_LARGE`.
pub fn py_int_of(v: &Value) -> Result<i64, String> {
    match kind(v) {
        Kind::Bool(b) => Ok(i64::from(b)),
        Kind::Int(digits) => py_int(&digits),
        Kind::Float(x) if x.is_nan() => {
            Err("ValueError: cannot convert float NaN to integer".to_owned())
        }
        Kind::Float(x) if x.is_infinite() => {
            // Python's own error, which channels_of passes on (AD-5).
            Err("OverflowError: cannot convert float infinity to integer".to_owned())
        }
        Kind::Float(x) => {
            let whole = x.trunc();
            let bound = 2_f64.powi(63);
            if (-bound..bound).contains(&whole) {
                Ok(whole as i64)
            } else {
                Err(INT_TOO_LARGE.to_owned())
            }
        }
        Kind::Str(text) => py_int(text),
        Kind::Bytes(bytes) => {
            // CPython reads them up to the first NUL: the bytes after it never count.
            let end = bytes
                .iter()
                .position(|&b| b == 0)
                .map_or(bytes.len(), |nul| nul + 1);
            let text = std::str::from_utf8(&bytes[..end])
                .ok()
                .filter(|text| text.is_ascii());
            text.map_or(Err(NotInt::Literal), parse_int)
                // CPython writes the repr of the first 200 bytes only, its quote chosen from them.
                .map_err(|not| int_error(not, || bytes_repr(&bytes[..bytes.len().min(200)])))
        }
        _ => Err(format!(
            "TypeError: int() argument must be a string, a bytes-like object or a real number, \
             not '{}'",
            py_type(v).chars().take(200).collect::<String>() // `%.200s`
        )),
    }
}

/// `json.dumps(v, separators=(item, key))`, with its other defaults: `ensure_ascii` (`\u00XX`,
/// surrogate pairs past U+FFFF), `NaN` and `Infinity`, a tuple as a list, and the keys of a
/// `$dict` written as texts (a float's by `float_repr`). A value it cannot write gives Python's
/// `TypeError`.
pub fn dumps(v: &Value, (item, key): (&str, &str)) -> Result<String, String> {
    let mut out = String::new();
    write_json(
        &mut out,
        v,
        &Style {
            item,
            key,
            indent: None,
        },
        0,
    )?;
    Ok(out)
}

/// `json.dumps(v, indent=indent)`, with its other defaults: the separators become `","` between
/// items and `": "` after a key, each item goes on a line of its own behind `indent` spaces per
/// level (none when 0), and an empty list or dict stays `[]` or `{}`.
pub fn dumps_indented(v: &Value, indent: usize) -> Result<String, String> {
    let mut out = String::new();
    let indent = " ".repeat(indent);
    let style = Style {
        item: ",",
        key: ": ",
        indent: Some(&indent),
    };
    write_json(&mut out, v, &style, 0)?;
    Ok(out)
}

/// How `write_json` writes a list or a dict: its separators, and the indent of one level.
struct Style<'a> {
    item: &'a str,
    key: &'a str,
    indent: Option<&'a str>,
}

impl Style<'_> {
    /// What opens an item: its separator after the first, then (indented) a new line and the
    /// item's level of indent, as `_iterencode_list` and `_iterencode_dict` write them.
    fn before(&self, out: &mut String, i: usize, level: usize) {
        out.push_str(if i == 0 { "" } else { self.item });
        if let Some(indent) = self.indent {
            out.push('\n');
            out.push_str(&indent.repeat(level + 1));
        }
    }

    /// What closes a list or a dict that has items: (indented) a new line at its own level.
    fn close(&self, out: &mut String, level: usize) {
        if let Some(indent) = self.indent {
            out.push('\n');
            out.push_str(&indent.repeat(level));
        }
    }
}

fn write_json(out: &mut String, v: &Value, style: &Style, level: usize) -> Result<(), String> {
    match kind(v) {
        Kind::None => out.push_str("null"),
        Kind::Bool(b) => out.push_str(if b { "true" } else { "false" }),
        Kind::Int(digits) => out.push_str(&digits),
        Kind::Float(x) => out.push_str(&json_float(x)),
        Kind::Str(s) => json_str(out, s),
        Kind::List([]) | Kind::Tuple([]) => out.push_str("[]"),
        Kind::List(items) | Kind::Tuple(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                style.before(out, i, level);
                write_json(out, item, style, level + 1)?;
            }
            style.close(out, level);
            out.push(']');
        }
        Kind::Dict(map) if map.is_empty() => out.push_str("{}"),
        Kind::Dict(map) => {
            out.push('{');
            for (i, (key, value)) in map.iter().enumerate() {
                style.before(out, i, level);
                json_str(out, key);
                out.push_str(style.key);
                write_json(out, value, style, level + 1)?;
            }
            style.close(out, level);
            out.push('}');
        }
        Kind::Pairs([]) => out.push_str("{}"),
        Kind::Pairs(pairs) => {
            out.push('{');
            for (i, pair) in pairs.iter().enumerate() {
                style.before(out, i, level);
                json_str(out, &json_key(&pair[0])?);
                out.push_str(style.key);
                write_json(out, &pair[1], style, level + 1)?;
            }
            style.close(out, level);
            out.push('}');
        }
        _ => {
            return Err(format!(
                "TypeError: Object of type {} is not JSON serializable",
                py_type(v)
            ));
        }
    }
    Ok(())
}

fn json_float(x: f64) -> String {
    match x {
        _ if x.is_nan() => "NaN".to_owned(),
        f64::INFINITY => "Infinity".to_owned(),
        f64::NEG_INFINITY => "-Infinity".to_owned(),
        _ => float_repr(x),
    }
}

fn json_key(key: &Value) -> Result<String, String> {
    Ok(match kind(key) {
        Kind::Str(s) => s.to_owned(),
        Kind::Int(digits) => digits,
        Kind::Float(x) => json_float(x),
        Kind::Bool(b) => if b { "true" } else { "false" }.to_owned(),
        Kind::None => "null".to_owned(),
        _ => {
            return Err(format!(
                "TypeError: keys must be str, int, float, bool or None, not {}",
                py_type(key)
            ));
        }
    })
}

fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        let _ = match c {
            '"' => write!(out, "\\\""),
            '\\' => write!(out, "\\\\"),
            '\n' => write!(out, "\\n"),
            '\r' => write!(out, "\\r"),
            '\t' => write!(out, "\\t"),
            '\u{8}' => write!(out, "\\b"),
            '\u{c}' => write!(out, "\\f"),
            ' '..='~' => write!(out, "{c}"),
            _ => c
                .encode_utf16(&mut [0; 2])
                .iter()
                .try_for_each(|unit| write!(out, "\\u{unit:04x}")),
        };
    }
    out.push('"');
}
