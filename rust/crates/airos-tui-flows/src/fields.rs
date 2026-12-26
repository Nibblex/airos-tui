//! The checks of what is typed in a field (AD-51): those of `_ask_ip`, `_ask_mask` and `_ask_int` of
//! `airos_tui/screens/app.py`, with their words. Each gives the value that the Python's function
//! would, or why the text is not one.

use airos_tui_core_config::port::config::is_digits;
use airos_tui_core_config::port::py::{py_int, py_strip};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_network::port::{ipv4, network};

/// `_ask_ip`: an IPv4 address but `0.0.0.0`; or none, empty, if it `may_be_empty`.
pub fn address(text: &str, may_be_empty: bool) -> Result<String, String> {
    let value = py_strip(text);
    let is_one = ipv4::address(value).is_some_and(|address| !address.is_unspecified());
    if is_one || (value.is_empty() && may_be_empty) {
        return Ok(value.to_owned());
    }
    Err(tr(
        "\"{value}\" is not a valid IPv4 address (for example 192.168.1.20).",
        &[("value", Arg::Str(value))],
    ))
}

/// `_ask_mask`: a netmask, also from its prefix (`24`, `/24`).
pub fn netmask(text: &str) -> Result<String, String> {
    // (its error: a number of more than 4,300 digits, which is as wrong as any other)
    let mask = network::parse_mask(text).ok().flatten();
    let value = [("value", Arg::Str(text))];
    mask.ok_or_else(|| tr("\"{value}\" is not a valid netmask.", &value))
}

/// `_ask_int`: a whole number, from `from` to `to`.
pub fn number(text: &str, from: i64, to: i64) -> Result<i64, String> {
    let value = py_strip(text);
    // (its error: more than 4,300 digits, as above)
    let number = Some(value).filter(|value| is_digits(value));
    let number = number.and_then(|value| py_int(value).ok());
    number.filter(|n| (from..=to).contains(n)).ok_or_else(|| {
        tr(
            "\"{value}\" is not valid: type a whole number from {lo} to {hi}.",
            &[
                ("value", Arg::Str(value)),
                ("lo", Arg::Num(from.to_string())),
                ("hi", Arg::Num(to.to_string())),
            ],
        )
    })
}
