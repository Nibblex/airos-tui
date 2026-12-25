//! A form, or a query, as Python's `urllib.parse.urlencode` writes it.

/// `urlencode(fields)`: each name and its value, in UTF-8. A space is a `+`, and any byte but an
/// ASCII letter, a digit, `_`, `.`, `-` and `~` is a `%` and two digits.
pub fn urlencode(fields: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (name, value) in fields {
        if !out.is_empty() {
            out.push('&');
        }
        quote(&mut out, name);
        out.push('=');
        quote(&mut out, value);
    }
    out
}

/// `quote_plus(text)`.
fn quote(out: &mut String, text: &str) {
    for byte in text.bytes() {
        match byte {
            b' ' => out.push('+'),
            b'_' | b'.' | b'-' | b'~' => out.push(char::from(byte)),
            _ if byte.is_ascii_alphanumeric() => out.push(char::from(byte)),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
}
