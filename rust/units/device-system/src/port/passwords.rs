//! The rules of a new password: the airOS 8 web's (its ChangePasswordView, with its strength check)
//! and those of airOS 6.3's first login (its pstrength.js).

use airos_tui_core_i18n::port::catalog::{Arg, tr};

use super::text::js_len;

/// The maxlength of the web's password fields.
pub const PASSWORD_MAX: i64 = 63;
/// Its MIN_LENGTH (and MIN_LENGTH_GOOD) and MIN_LENGTH_GREAT.
const PWD_MIN: usize = 12;
const PWD_GREAT: usize = 20;
const PWD_KNOWN: [&str; 2] = ["ubnt", "password"];

/// The message of a password past its field's length.
fn too_long(new: &str, longest: i64) -> Option<String> {
    let long = i64::try_from(js_len(new)).unwrap_or(i64::MAX) > longest;
    let max = [("max", Arg::Num(longest.to_string()))];
    long.then(|| tr("At most {max} characters.", &max))
}

/// Whether a UTF-16 unit comes three times in a row, line feeds apart: `(.)\1{2,}` as JavaScript
/// runs it, which the `regex` crate cannot write.
fn repeated(text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut threes = units.windows(3);
    threes.any(|three| three[0] != u16::from(b'\n') && three.iter().all(|unit| *unit == three[0]))
}

/// What the airOS 8 web says of a new password, or `None` if it takes it: different from the current
/// one, then its strength check (its field takes `longest` characters at most).
pub fn password_problem(new: &str, current: &str, longest: i64) -> Option<String> {
    if new.is_empty() {
        return Some(tr("Type the new password.", &[]));
    }
    if let Some(long) = too_long(new, longest) {
        return Some(long);
    }
    if new == current {
        return Some(tr(
            "Entered password is the same as current. Please choose a different one.",
            &[],
        ));
    }
    let n = js_len(new);
    if n >= PWD_GREAT {
        return None;
    }
    if n < PWD_MIN {
        return Some(tr("Use at least 12 characters.", &[]));
    }
    // (of the Python's `_owasp_strong`, only this test can fail from 12 characters on: a passphrase.
    // The groups of characters, which a shorter one needs, and their message have no way here)
    if repeated(new) {
        return Some(tr(
            concat!(
                "The password may not contain sequences of three or more repeated ",
                "characters."
            ),
            &[],
        ));
    }
    let lower = new.to_lowercase();
    PWD_KNOWN.iter().any(|word| lower.contains(word)).then(|| {
        tr(
            concat!(
                "Please avoid using known facts like 'ubnt', 'password', your username or ",
                "hostname."
            ),
            &[],
        )
    })
}

/// What the dialog for the read-only password says of it. It has no current password, so its checks
/// (which need one) do not run: any password; here, not an empty one.
pub fn ro_password_problem(new: &str) -> Option<String> {
    if new.is_empty() {
        return Some(tr("Type the new password.", &[]));
    }
    too_long(new, PASSWORD_MAX)
}

/// How many units pstrength.js's checkRepetition leaves of a text without its runs of an `n`-unit
/// piece.
fn left(n: usize, text: &[u16]) -> i64 {
    let (mut i, mut left) = (0, 0);
    while i < text.len() {
        let next = text.get(i + n..i + 2 * n);
        if next.is_some_and(|next| next == &text[i..i + n]) {
            i += n;
        } else {
            left += 1;
            i += 1;
        }
    }
    left
}

/// pstrength.js's calculateScore, as airOS 6.3's login page uses it: `short`, `weak`, `normal` or
/// `strong` (it lets the new password through when `normal` or `strong`). As JavaScript runs it: on
/// UTF-16 units; its `.` takes no line terminator, so a password with one (`\n`, `\r`, U+2028,
/// U+2029) is weak.
pub fn v6_password_verdict(password: &str, username: &str) -> &'static str {
    if js_len(password) < 12 {
        return "short";
    }
    let count = |of: fn(char) -> bool| password.chars().filter(|&c| of(c)).count();
    let digits = count(|c| c.is_ascii_digit());
    let kinds = [
        count(|c| c.is_ascii_uppercase()),
        count(|c| c.is_ascii_lowercase()),
        digits,
        count(|c| !c.is_ascii_alphanumeric()),
    ];
    let ends = count(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'));
    let (lower, user) = (password.to_lowercase(), username.to_lowercase());
    if kinds.contains(&0) || ends > 0 || lower == user {
        return "weak";
    }
    let units: Vec<u16> = password.encode_utf16().collect();
    // (its `length * 4`, and for each piece of 1 to 4 units what is left less the length)
    let mut score: i64 = (1..=4).map(|n| left(n, &units)).sum();
    if lower.contains(&user) {
        score -= 10;
    }
    if user.contains(&lower) {
        score -= 10;
    }
    if digits >= 3 {
        score += 5;
    }
    let symbols = count(|c| "!,@#$%^&*?_~".contains(c));
    if symbols >= 2 {
        score += 5;
    }
    // (with letters of both cases and a digit, which it has here: 10 for the cases, 15 for a letter
    // and a digit; and with a symbol, 15 for it and a digit and 15 for it and a letter)
    score += 10 + 15;
    if symbols > 0 {
        score += 15 + 15;
    }
    if password
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        score -= 12;
    }
    match score {
        ..34 => "weak",
        34..68 => "normal",
        _ => "strong",
    }
}

/// What airOS 6.3's login page says of a new password (its button stays off until the meter says
/// "Normal" or "Strong"; its server refuses ubnt, which is too short here), or `None` if it takes it.
pub fn v6_password_problem(new: &str, username: &str) -> Option<String> {
    if let Some(long) = too_long(new, PASSWORD_MAX) {
        return Some(long);
    }
    match v6_password_verdict(new, username) {
        "short" => Some(tr(
            "Too short: its web asks for at least 12 characters.",
            &[],
        )),
        "weak" => Some(tr(
            concat!(
                "Weak: its web asks for upper and lower case letters, numbers and symbols, ",
                "not the user name, and not too repetitive."
            ),
            &[],
        )),
        _ => None,
    }
}
