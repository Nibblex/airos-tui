//! Python's integers, of any size: an `i64`, or past it the digits that `str()` gives. What a float
//! is as an integer, and how the two compare, are here too.

use std::cmp::Ordering;

use airos_tui_sim_data::port::py;
use serde_json::{Value, json};

/// An int as Python's `int()` gives it, which may not fit an `i64`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Int {
    Small(i64),
    /// Its `str()`.
    Big(String),
}

impl Int {
    /// `int(text)`.
    pub fn parse(text: &str) -> Result<Int, String> {
        match py::py_int(text) {
            Ok(value) => Ok(Int::Small(value)),
            Err(error) if error == py::INT_TOO_LARGE => Ok(Int::Big(int_text(text))),
            Err(error) => Err(error),
        }
    }

    /// The value, when it fits an `i64`.
    pub(crate) fn small(&self) -> Option<i64> {
        match self {
            Int::Small(value) => Some(*value),
            Int::Big(_) => None,
        }
    }

    /// The value in JSON: a number, or `sim-data`'s `$int` marker past `i64`.
    pub fn json(&self) -> Value {
        match self {
            Int::Small(value) => json!(value),
            Int::Big(text) => json!({"$int": text}),
        }
    }

    /// The value for comparisons and small sums: past `i64`, a value past any other.
    pub fn saturated(&self) -> i128 {
        match self {
            Int::Small(value) => i128::from(*value),
            Int::Big(text) if text.starts_with('-') => -(1_i128 << 100),
            Int::Big(_) => 1 << 100,
        }
    }

    pub fn is_zero(&self) -> bool {
        *self == Int::Small(0)
    }

    /// `self // 1000`.
    pub(crate) fn floor_div_1000(&self) -> Int {
        match self {
            Int::Small(value) => Int::Small(value.div_euclid(1000)),
            Int::Big(text) => {
                let (negative, digits) = match text.strip_prefix('-') {
                    Some(digits) => (true, digits),
                    None => (false, text.as_str()),
                };
                let (high, low) = digits.split_at(digits.len().saturating_sub(3));
                let mut high = if high.is_empty() {
                    "0".to_owned()
                } else {
                    high.to_owned()
                };
                if negative && low.chars().any(|c| c != '0') {
                    high = increment(&high);
                }
                let text = if negative { format!("-{high}") } else { high };
                Int::parse(&text).unwrap_or(Int::Big(text))
            }
        }
    }

    /// `str(self)`.
    pub fn text(&self) -> String {
        match self {
            Int::Small(value) => value.to_string(),
            Int::Big(text) => text.clone(),
        }
    }

    /// `float(self)`, correctly rounded (`as` and `parse` round to nearest, ties to even, as
    /// CPython does); past the floats, Python's `OverflowError`.
    pub fn to_f64(&self) -> Result<f64, String> {
        let x = match self {
            Int::Small(value) => *value as f64,
            Int::Big(text) => text.parse::<f64>().unwrap_or(f64::INFINITY),
        };
        if x.is_infinite() {
            return Err("OverflowError: int too large to convert to float".to_owned());
        }
        Ok(x)
    }
}

/// Two magnitudes' digits, without leading zeros.
fn cmp_digits(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// Ints by value, as Python orders them (`sorted` of a set of them).
impl Ord for Int {
    fn cmp(&self, other: &Int) -> Ordering {
        if let (Int::Small(a), Int::Small(b)) = (self, other) {
            return a.cmp(b);
        }
        let (a, b) = (self.text(), other.text());
        match (a.strip_prefix('-'), b.strip_prefix('-')) {
            (None, None) => cmp_digits(&a, &b),
            (Some(a), Some(b)) => cmp_digits(b, a),
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
        }
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Int) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `x` against `i` as Python compares a float with an int (`float_richcompare`): exactly, by the
/// float's whole part and then its fraction; `None` for NaN, which every comparison calls false.
pub fn cmp_float_int(x: f64, i: &Int) -> Option<Ordering> {
    if x.is_nan() {
        return None;
    }
    if x.is_infinite() {
        return Some(if x > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Less
        });
    }
    let whole = x.trunc();
    // (a whole float's `{:.0}` is its exact digits)
    let text = format!("{whole:.0}");
    let int = Int::parse(&text).unwrap_or(Int::Big(text));
    let fraction = (x - whole).partial_cmp(&0.0).unwrap_or(Ordering::Equal);
    Some(int.cmp(i).then(fraction))
}

/// A decimal text plus one.
fn increment(digits: &str) -> String {
    let mut out: Vec<u8> = digits.bytes().rev().collect();
    let mut carry = true;
    for digit in out.iter_mut() {
        if !carry {
            break;
        }
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            carry = false;
        }
    }
    if carry {
        out.push(b'1');
    }
    out.iter().rev().map(|&b| char::from(b)).collect()
}

/// `int(x)` of a float: truncated; NaN and the infinities raise as in Python.
pub fn int_of_float(x: f64) -> Result<i64, String> {
    if x.is_nan() {
        return Err("ValueError: cannot convert float NaN to integer".to_owned());
    }
    if x.is_infinite() {
        return Err("OverflowError: cannot convert float infinity to integer".to_owned());
    }
    Ok(x.trunc() as i64)
}

/// The `i64` nearest to `x`.
pub(crate) fn nearest_i64(x: i128) -> i64 {
    x.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64
}

/// `str(int(text))` of a valid int literal that does not fit an `i64`: its sign and its digits,
/// as ASCII, without `_` or leading zeros.
fn int_text(text: &str) -> String {
    let body = text.trim_matches(char::is_whitespace);
    let negative = body.starts_with('-');
    let digits: String = body
        .chars()
        .filter_map(|c| py::py_decimal(c).and_then(|d| char::from_digit(d, 10)))
        .collect();
    let digits = digits.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    if negative && digits != "0" {
        format!("-{digits}")
    } else {
        digits.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_division_of_big_ints() {
        let big = |t: &str| Int::Big(t.into());
        assert_eq!(
            big("123456789012345678901234").floor_div_1000(),
            big("123456789012345678901")
        );
        assert_eq!(
            big("-123456789012345678901001").floor_div_1000(),
            big("-123456789012345678902")
        );
        assert_eq!(Int::Small(-1).floor_div_1000(), Int::Small(-1));
        assert_eq!(increment("999"), "1000");
    }

    #[test]
    fn int_text_is_python_str_of_int() {
        assert_eq!(int_text(" -000_123 "), "-123");
        assert_eq!(int_text("\u{661}\u{662}"), "12");
        assert_eq!(int_text("-0"), "0");
    }
}
