//! Python's floats where `sim-data`'s helpers lack them: `float()` of a text (the command line's
//! `type=float` and `device.py`'s `float(c["system.height"])`), a float in JSON, `round(x,
//! ndigits)` and the built-in `sum()` of floats (the tools' times and the speed test's figures).

use airos_tui_core_i18n::port::repr::repr;
use airos_tui_sim_data::port::py;
use serde_json::{Value, json};

use crate::pytext::ascii_space;

/// `float(text)`, as CPython 3.15 reads it: non-ASCII whitespace as a space and non-ASCII
/// decimal digits as their ASCII digit (any other non-ASCII char makes it invalid), `_` only
/// between digits, ASCII whitespace around it, then an optional sign and `inf`, `infinity`,
/// `nan` (any case) or a decimal literal, which rounds correctly and overflows to an infinity.
/// The error is Python's `ValueError`, with the text's `repr`.
pub fn py_float(text: &str) -> Result<f64, String> {
    let error = || {
        format!(
            "ValueError: could not convert string to float: {}",
            repr(text)
        )
    };
    let mut ascii = String::with_capacity(text.len());
    for c in text.chars() {
        if u32::from(c) < 127 {
            ascii.push(c);
        } else if py::py_isspace(c) {
            ascii.push(' ');
        } else {
            let digit = py::py_decimal(c).and_then(|d| char::from_digit(d, 10));
            ascii.push(digit.ok_or_else(error)?);
        }
    }
    if ascii.contains('_') {
        let mut kept = String::with_capacity(ascii.len());
        let mut prev = '\0';
        for c in ascii.chars() {
            if c == '_' {
                if !prev.is_ascii_digit() {
                    return Err(error());
                }
            } else {
                if prev == '_' && !c.is_ascii_digit() {
                    return Err(error());
                }
                kept.push(c);
            }
            prev = c;
        }
        if prev == '_' {
            return Err(error());
        }
        ascii = kept;
    }
    let trimmed = ascii.trim_matches(ascii_space);
    // Rust's grammar is Python's for these texts (sign, inf, infinity, nan, decimal literals),
    // but for the chars Python never lets through to it.
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    {
        return Err(error());
    }
    trimmed.parse::<f64>().map_err(|_| error())
}

/// A float in JSON: a number, or `sim-data`'s `$num` marker for what JSON lacks.
pub fn float_json(x: f64) -> Value {
    match x {
        _ if x.is_nan() => json!({"$num": "NaN"}),
        f64::INFINITY => json!({"$num": "Infinity"}),
        f64::NEG_INFINITY => json!({"$num": "-Infinity"}),
        _ => json!(x),
    }
}

/// `round(x, ndigits)` of a float, as CPython's `double_round`: the exact binary value rounded
/// to `ndigits` decimals, ties to even (`_Py_dg_dtoa`'s mode 3, which `{:.N}` also is), read
/// back as the nearest float; NaN and the infinities as they are.
pub fn py_round(x: f64, ndigits: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.ndigits$}").parse().unwrap_or(x)
}

/// The built-in `sum(xs)` of floats, as CPython 3.12 and later add them: from the int 0, with
/// Neumaier's compensation, the compensation added at the end unless it is 0 or not finite.
pub fn py_sum(xs: &[f64]) -> f64 {
    let (mut sum, mut compensation) = (0.0_f64, 0.0_f64);
    for &x in xs {
        let t = sum + x;
        compensation += if sum.abs() >= x.abs() {
            (sum - t) + x
        } else {
            (x - t) + sum
        };
        sum = t;
    }
    if compensation != 0.0 && compensation.is_finite() {
        sum += compensation;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::{py_float, py_round, py_sum};

    #[test]
    fn rounds_and_sums_as_python() {
        for (x, n, rounded) in [
            (0.125, 2, 0.12),
            (0.375, 2, 0.38),
            (2.675, 2, 2.67),
            (0.6900000000000001, 3, 0.69),
            (2.5, 0, 2.0),
            (1e300, 2, 1e300),
        ] {
            assert_eq!(py_round(x, n), rounded, "{x}");
        }
        assert!(py_round(-0.04, 1).is_sign_negative());
        assert!(py_round(f64::NAN, 2).is_nan());
        assert_eq!(py_round(f64::INFINITY, 1), f64::INFINITY);
        // CPython 3.12's compensated sum (a plain one gives 0.9999999999999999 and 0.0)
        assert_eq!(py_sum(&[0.1; 10]), 1.0);
        assert_eq!(py_sum(&[1e100, 1.0, -1e100]), 1.0);
        assert_eq!(py_sum(&[]), 0.0);
    }

    #[test]
    fn reads_what_python_reads() {
        assert_eq!(py_float(" 1_0.5 "), Ok(10.5));
        assert_eq!(py_float("-Infinity"), Ok(f64::NEG_INFINITY));
        assert!(py_float("nan").is_ok_and(f64::is_nan));
        assert_eq!(py_float("1e400"), Ok(f64::INFINITY));
        assert_eq!(py_float("\u{661}.\u{665}"), Ok(1.5));
        assert_eq!(py_float("\u{a0}2\u{3000}"), Ok(2.0));
        assert_eq!(py_float(".5"), Ok(0.5));
        assert_eq!(py_float("5."), Ok(5.0));
        for bad in [
            "", " ", "1_", "_1", "1__0", "1e", "0x10", "1\u{1c}", "1,5", "é",
        ] {
            assert!(py_float(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            py_float("x"),
            Err("ValueError: could not convert string to float: 'x'".to_owned())
        );
    }
}
