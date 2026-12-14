//! Python's `float()` of a text, which `sim-data`'s helpers lack: the command line's `type=float`
//! and `device.py`'s `float(c["system.height"])`.

use airos_tui_core_i18n::port::repr::repr;
use airos_tui_sim_data::port::py;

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
    let trimmed = ascii.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'));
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

#[cfg(test)]
mod tests {
    use super::py_float;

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
