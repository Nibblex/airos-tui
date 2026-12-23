//! A mean as Python 3.15 computes it: its `sum()`, which adds up ints without loss and floats with
//! Neumaier's compensation, and its division of an int. A plain loop gives another tenth of a
//! millisecond in the mean of some groups of latencies.

use airos_tui_core_config::port::py::{self, Kind};
use serde_json::Value;

/// A number of Python: `sum()` does not add them all in the same way.
#[derive(Clone, Copy, Debug)]
pub enum Num {
    Bool(bool),
    Int(i128),
    Float(f64),
}

/// How `sum()` goes on: with ints of 64 bits, with compensated floats, or one plain `+` after
/// another.
enum Phase {
    Ints,
    Floats,
    Plain,
}

impl Num {
    /// The number that `v` is, or Python's `TypeError` for one of another kind. An int past 128 bits
    /// is its nearest float.
    pub fn of(v: &Value) -> Result<Self, String> {
        match py::kind(v) {
            Kind::Bool(b) => Ok(Self::Bool(b)),
            Kind::Int(digits) => match digits.parse() {
                Ok(n) => Ok(Self::Int(n)),
                Err(_) => float(v).map(Self::Float),
            },
            Kind::Float(x) => Ok(Self::Float(x)),
            _ => Err(not_a_number(v)),
        }
    }

    /// `1000 * n`, an int for a bool too.
    pub fn thousand(self) -> Self {
        match self {
            Self::Bool(b) => Self::Int(i128::from(b) * 1000),
            Self::Int(n) => (n.checked_mul(1000)).map_or(Self::Float(1000.0 * n as f64), Self::Int),
            Self::Float(x) => Self::Float(1000.0 * x),
        }
    }

    fn float(self) -> f64 {
        match self {
            Self::Bool(b) => f64::from(u8::from(b)),
            Self::Int(n) => n as f64,
            Self::Float(x) => x,
        }
    }

    /// `self + other`.
    fn plus(self, other: Self) -> Self {
        let int = |n: Self| match n {
            Self::Bool(b) => Some(i128::from(b)),
            Self::Int(n) => Some(n),
            Self::Float(_) => None,
        };
        let whole = int(self)
            .zip(int(other))
            .and_then(|(a, b)| a.checked_add(b));
        whole.map_or(Self::Float(self.float() + other.float()), Self::Int)
    }
}

/// `float(v)`: a text that is a number is one too.
pub fn float(v: &Value) -> Result<f64, String> {
    match py::kind(v) {
        Kind::Bool(b) => Ok(f64::from(u8::from(b))),
        Kind::Int(digits) => (digits.parse().ok().filter(|x: &f64| x.is_finite()))
            .ok_or_else(|| "OverflowError: int too large to convert to float".to_owned()),
        Kind::Float(x) => Ok(x),
        Kind::Str(text) => py::py_float(text).ok_or_else(|| {
            let text = py::py_repr(v);
            format!("ValueError: could not convert string to float: {text}")
        }),
        _ => Err(not_a_number(v)),
    }
}

fn not_a_number(v: &Value) -> String {
    format!("TypeError: a number was expected, not '{}'", py::py_type(v))
}

/// `sum(items)`, with what CPython 3.15 does of each kind: a bool among floats ends the
/// compensation, and an int does not.
pub fn sum(items: &[Num]) -> Num {
    let (mut total, mut lost, mut phase) = (Num::Int(0), 0.0, Phase::Ints);
    // (what the compensation adds at its end, if it is a number)
    let whole = |sum: f64, lost: f64| Num::Float(if lost.is_finite() { sum + lost } else { sum });
    for &item in items {
        if let (Phase::Floats, Num::Float(sum)) = (&phase, total) {
            if !matches!(item, Num::Bool(_)) {
                let x = item.float();
                let next = sum + x;
                lost += if sum.abs() >= x.abs() {
                    (sum - next) + x
                } else {
                    (x - next) + sum
                };
                total = Num::Float(next);
                continue;
            }
            total = whole(sum, lost);
            phase = Phase::Plain;
        }
        total = total.plus(item);
        phase = match (phase, total) {
            (Phase::Ints, Num::Int(n)) if i64::try_from(n).is_ok() => Phase::Ints,
            (Phase::Ints, Num::Float(_)) => Phase::Floats,
            _ => Phase::Plain,
        };
    }
    match (phase, total) {
        (Phase::Floats, Num::Float(sum)) => whole(sum, lost),
        _ => total,
    }
}

/// `_mean`: NaN with no values.
pub fn mean(values: &[Num]) -> f64 {
    match sum(values) {
        _ if values.is_empty() => f64::NAN,
        Num::Int(n) => quotient(n, values.len()),
        total => total.float() / values.len() as f64,
    }
}

/// `n / by` of two ints, which Python rounds once. Two floats round `n` first when it is past 2^53,
/// so the division is of ints here, with more bits than a float holds; what is left of it only says
/// that the quotient is not exact.
fn quotient(n: i128, by: usize) -> f64 {
    let by = by as u128;
    let bits = n.unsigned_abs().leading_zeros().min(127);
    let wide = n.unsigned_abs() << bits;
    let whole = (wide / by) | u128::from(!wide.is_multiple_of(by));
    let quotient = whole as f64 / (1_u128 << bits) as f64;
    if n < 0 { -quotient } else { quotient }
}
