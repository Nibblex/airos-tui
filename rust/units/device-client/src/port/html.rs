//! `html.unescape` of CPython 3.15: HTML5's character references, named and numeric, with the
//! standard's rules for those that are not valid.

use airos_tui_core_config::port::py::{self, Captures, Pattern};

use super::entities::entity;

/// `_charref`.
static CHARREF: Pattern = Pattern::new(r"&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\t\n\f <&#;]{1,32};?)");

/// `_invalid_charrefs` from 0x80 to 0x9F: what the standard reads Windows-1252's as.
const WINDOWS_1252: [u32; 32] = [
    0x20ac, 0x81, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039,
    0x152, 0x8d, 0x17d, 0x8f, 0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc,
    0x2122, 0x161, 0x203a, 0x153, 0x9d, 0x17e, 0x178,
];

/// `html.unescape(s)`. A decimal reference of more than 4,300 digits is `int()`'s `ValueError`, as
/// in the Python.
pub fn unescape(s: &str) -> Result<String, String> {
    if !s.contains('&') {
        return Ok(s.to_owned());
    }
    let mut error = None;
    let replaced = CHARREF.replace_all(s, |found: &Captures| {
        replace(&found[1]).unwrap_or_else(|e| {
            error.get_or_insert(e);
            String::new()
        })
    });
    error.map_or(Ok(replaced), Err)
}

/// `_replace_charref` of what follows a `&`.
fn replace(s: &str) -> Result<String, String> {
    let Some(number) = s.strip_prefix('#') else {
        return Ok(named(s));
    };
    let number = number.trim_end_matches(';');
    // (`None`: past every code point)
    let num = match number.strip_prefix(['x', 'X']) {
        Some(hex) => match hex.trim_start_matches('0') {
            "" => Some(0),
            hex if hex.len() <= 6 => u32::from_str_radix(hex, 16).ok(),
            _ => None,
        },
        None => {
            let digits = py::int_str(number)?;
            if digits.len() > 7 {
                None
            } else {
                digits.parse().ok()
            }
        }
    };
    // (0x0D's is its own char, as `_invalid_charrefs` has it)
    let found = match num {
        Some(0 | 0xd800..=0xdfff | 0x11_0000..) | None => Some(char::REPLACEMENT_CHARACTER),
        Some(num @ 0x80..=0x9f) => char::from_u32(WINDOWS_1252[num as usize - 0x80]),
        Some(num) if invalid(num) => None,
        Some(num) => char::from_u32(num),
    };
    Ok(found.map(String::from).unwrap_or_default())
}

/// `_invalid_codepoints`, which a reference leaves out (0x80 to 0x9F are mapped before).
fn invalid(num: u32) -> bool {
    matches!(num, 0x1..=0x8 | 0xb | 0xe..=0x1f | 0x7f..=0x9f | 0xfdd0..=0xfdef)
        || num & 0xfffe == 0xfffe
}

/// A named reference: the name, or else its longest prefix of two chars at least that is one,
/// and what follows it; or else the text as it was.
fn named(s: &str) -> String {
    if let Some(text) = entity(s) {
        return text.to_owned();
    }
    let ends: Vec<usize> = s.char_indices().map(|(at, _)| at).skip(2).collect();
    for &end in ends.iter().rev() {
        if let Some(text) = entity(&s[..end]) {
            return format!("{text}{}", &s[end..]);
        }
    }
    format!("&{s}")
}
