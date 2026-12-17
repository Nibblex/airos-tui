//! JavaScript's numbers, as the webs compute what they show (`airos_tui/core/config.py`). Where the
//! Python takes any value, these take its `str()`.

use super::py::{self, Pattern};

/// The number that a text starts with.
static NUMBER_RE: Pattern =
    Pattern::new(r"\A[+-]?(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?");

/// JavaScript's `Math.round`: halves go up (Python's `round` goes to the even one).
pub fn js_round(value: f64) -> Result<i64, String> {
    rounded(value).map(|n| n as i64) // (`as` gives the nearest end of `i64`)
}

/// `js_round`, whole: a float holds its own floor, however big.
fn rounded(value: f64) -> Result<f64, String> {
    py::finite((value + 0.5).floor())
}

/// The web's `toFixed`: `Math.round(value * 10^digits)`, with the point put back. Up to 22 digits
/// (its callers use 6 at most), the last power of ten that a float holds exactly, as the Python's
/// ints do.
pub fn js_to_fixed(value: f64, digits: usize) -> Result<String, String> {
    let power = number(&format!("1e{digits}"));
    let n = rounded(value.abs() * power)?;
    let sign = if value < 0.0 && n != 0.0 { "-" } else { "" };
    Ok(format!("{sign}{:.digits$}", n / power))
}

/// JavaScript's `parseInt` (with no radix): the whole number the text starts with, in hex after
/// `0x` (`None` if there is none). An error only for more than 4,300 decimal digits, which `int()`
/// refuses.
pub fn js_parse_int(text: &str) -> Result<Option<i64>, String> {
    Ok(parse_int(text)?.map(|n| py::saturated(&n)))
}

/// `js_parse_int`, whole: the number as `str()` writes it.
fn parse_int(text: &str) -> Result<Option<String>, String> {
    let text = text.trim_start_matches(py::py_isspace);
    let rest = text.strip_prefix(['+', '-']).unwrap_or(text);
    let digits = match hex(rest) {
        Some(hex) => decimal(leading(hex, 16)),
        None => leading(rest, 10).to_owned(),
    };
    if digits.is_empty() {
        return Ok(None);
    }
    let sign = if text.starts_with('-') { "-" } else { "" };
    py::int_str(&format!("{sign}{digits}")).map(Some)
}

/// What follows `0x`, in a text that starts with it.
fn hex(text: &str) -> Option<&str> {
    text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))
}

/// The digits that `text` starts with.
fn leading(text: &str, radix: u32) -> &str {
    let end = text.find(|c: char| !c.is_digit(radix));
    text.split_at(end.unwrap_or(text.len())).0
}

/// The decimal digits of a hexadecimal number, none if it has none. Of a number past 300 digits it
/// reads those: it is beyond `i64` and beyond a float as well.
fn decimal(hex: &str) -> String {
    let mut digits: Vec<u32> = Vec::new(); // (the last one first)
    let whole = hex.trim_start_matches('0');
    for mut carry in whole.chars().take(300).filter_map(|c| c.to_digit(16)) {
        for digit in &mut digits {
            carry += *digit * 16;
            *digit = carry % 10;
            carry /= 10;
        }
        while carry > 0 {
            digits.push(carry % 10);
            carry /= 10;
        }
    }
    if whole.is_empty() && !hex.is_empty() {
        digits.push(0);
    }
    (digits.iter().rev())
        .filter_map(|&digit| char::from_digit(digit, 10))
        .collect()
}

/// JavaScript's `Number()` of a text (NaN if it is not a number): trimmed, an empty one is 0, and
/// only the digits 0 to 9 count. An error only for a hexadecimal one beyond a float.
pub fn js_number(text: &str) -> Result<f64, String> {
    let text = py::py_strip(text);
    if let Some(hex) = hex(text).filter(|hex| !hex.is_empty() && leading(hex, 16) == *hex) {
        return Some(number(&decimal(hex)))
            .filter(|n| n.is_finite())
            .ok_or_else(|| "OverflowError: int too large to convert to float".to_owned());
    }
    Ok(match text {
        "" => 0.0,
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ if NUMBER_RE.find(text) == Some(text) => number(text),
        _ => f64::NAN,
    })
}

/// `float()` of a text that `NUMBER_RE` takes, or of digits.
fn number(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}

/// The number if `parseInt(text) == text` in JavaScript (as the webs' validators check). Compared
/// as Python does an int and a float: digit by digit, not as two floats.
pub fn js_int_like(text: &str) -> Result<Option<i64>, String> {
    let (n, v) = (parse_int(text)?, js_number(text)?);
    let n = n.filter(|n| v.fract() == 0.0 && *n == py::whole_str(v));
    Ok(n.map(|n| py::saturated(&n)))
}

/// The airOS 8 web's port validator: `None` if valid (empty too), `invalid` for a bad range `a:b`
/// and `range` for a single port out of 1..65535. A space inside (`1000 : 2000`), which its
/// parseInt takes, is `invalid` here: written as it is, it would break the rule.
pub fn port_kind(text: &str) -> Result<Option<&'static str>, String> {
    let text = py::py_strip(text);
    let port = |text| Ok::<_, String>(js_int_like(text)?.filter(|n| (1..=65535).contains(n)));
    if text.contains(py::py_isspace) {
        return Ok(Some("invalid"));
    }
    if text.is_empty() {
        return Ok(None);
    }
    if let Some((a, b)) = text.split_once(':') {
        let (x, y) = (port(a)?, port(b)?);
        return Ok(if x.is_some() && y.is_some() && x <= y {
            None
        } else {
            Some("invalid")
        });
    }
    Ok(if port(text)?.is_some() {
        None
    } else {
        Some("range")
    })
}

/// JavaScript's `parseFloat`: the number the text starts with (`None` if there is none).
pub fn js_parse_float(text: &str) -> Option<f64> {
    let text = text.trim_start_matches(py::py_isspace);
    NUMBER_RE.find(text).map(number)
}

/// A value as JavaScript writes it: 1, not 1.0.
pub fn js_str(value: &serde_json::Value) -> String {
    match py::kind(value) {
        py::Kind::Float(x) if x.fract() == 0.0 => py::whole_str(x),
        _ => py::py_str(value),
    }
}
