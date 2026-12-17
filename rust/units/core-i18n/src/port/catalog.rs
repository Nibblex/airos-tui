//! C6, the catalog API (E01's arch-epic): airos-tui's messages in the language in use, as
//! `airos_tui/core/i18n.py` gives them. Messages are written in English, which needs no catalog;
//! the Spanish one is given to `install` (C13; E02's AD-35), since a unit that embeds texts of its
//! own recording does not pass gate. The binaries install `airos-tui-catalog`'s, and a test that
//! wants Spanish, one of its own.
//!
//! The catalog and the language are process-wide, as the Python module's globals are.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use super::repr::repr;

/// A value for a `{name}` placeholder of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg<'a> {
    /// A text: `{name}` writes it, `{name!r}` writes Python's `repr()` of it.
    Str(&'a str),
    /// A number, already written as Python's `format()` writes it (through `core-config`'s
    /// helpers): `{name}` and `{name!r}` both write it as is, since Python's `str()` and `repr()`
    /// of a number agree.
    Num(String),
}

/// The Spanish catalog, once `install` has one. Until then `set_language("es")` leaves English, as
/// the Python's does when it cannot read its file.
static CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Whether Spanish is in use; English otherwise, as when the program starts.
static SPANISH: AtomicBool = AtomicBool::new(false);

/// The locale variables `detect_language` reads, in order, after the explicit language.
const LOCALE_VARIABLES: [&str; 4] = ["AIROS_LANG", "LC_ALL", "LC_MESSAGES", "LANG"];

/// Installs the Spanish catalog, the JSON text of an object from each msgid to its Spanish; it goes
/// before `set_language`. Whether a catalog is in place: this one, or an earlier one, which stays
/// whatever this one is. `false` only when there was none and this one does not parse.
pub fn install(json: &str) -> bool {
    if CATALOG.get().is_none() {
        let Ok(catalog) = serde_json::from_str(json) else {
            return false;
        };
        // (one that another thread installed meanwhile stays)
        let _ = CATALOG.set(catalog);
    }
    true
}

/// `N_`: marks a msgid for the catalog without translating it (labels kept in constants).
pub const fn n_(msgid: &str) -> &str {
    msgid
}

/// `tr`: the msgid in the language in use, its Spanish entry or else itself. With values, its
/// placeholders are filled in, as Python's `str.format(**values)` does; without, the text is
/// returned as is, `{{` included, since the Python formats only when it gets values.
pub fn tr(msgid: &str, values: &[(&str, Arg<'_>)]) -> String {
    let spanish = CATALOG.get().filter(|_| SPANISH.load(Ordering::Relaxed));
    let text = spanish
        .and_then(|catalog| catalog.get(msgid))
        .map_or(msgid, String::as_str);
    if values.is_empty() {
        text.to_owned()
    } else {
        fill(text, values)
    }
}

/// `current_language`: `es` or `en`.
pub fn current_language() -> &'static str {
    if SPANISH.load(Ordering::Relaxed) {
        "es"
    } else {
        "en"
    }
}

/// `set_language`: Spanish for `es`, English for any other language. Returns the language in
/// use, which is English while no catalog is installed.
pub fn set_language(lang: &str) -> &'static str {
    SPANISH.store(lang == "es" && CATALOG.get().is_some(), Ordering::Relaxed);
    current_language()
}

/// `detect_language`: the language that `--lang` (`explicit`), else `AIROS_LANG`, else the
/// system locale (`LC_ALL`, `LC_MESSAGES`, `LANG`) names. A variable that is not Unicode is read
/// lossily, as only its language code matters.
pub fn detect_language(explicit: Option<&str>) -> &'static str {
    detect_language_from(explicit, |name| {
        std::env::var_os(name).map(|value| value.to_string_lossy().into_owned())
    })
}

/// `detect_language` over `env`, which reads one variable: the first non-empty value decides,
/// so the variables after it are never read.
pub fn detect_language_from(
    explicit: Option<&str>,
    mut env: impl FnMut(&str) -> Option<String>,
) -> &'static str {
    let variables = LOCALE_VARIABLES.into_iter().map(&mut env);
    let mut sources = std::iter::once(explicit.map(str::to_owned)).chain(variables);
    match sources.find_map(|value| value.filter(|value| !value.is_empty())) {
        Some(value) => language_of(&value),
        None => "en",
    }
}

/// The language a locale value names: its code before the first `.`, `_` or `-`, lower-cased;
/// English for any code but Spanish's.
fn language_of(value: &str) -> &'static str {
    let code = value.split(['.', '_', '-']).next().unwrap_or_default();
    if code.to_lowercase() == "es" {
        "es"
    } else {
        "en"
    }
}

/// Python's `text.format(**values)` for the placeholders the catalog uses, `{name}` and
/// `{name!r}`, with `{{` and `}}` for a brace. What C6 does not support (another conversion, a
/// format spec) and what Python raises on (an unknown name, a lone brace) stay as written.
fn fill(text: &str, values: &[(&str, Arg<'_>)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let used = if rest.starts_with("{{") || rest.starts_with("}}") {
            out.push_str(&rest[..1]);
            2
        } else if let Some(end) = field_end(rest) {
            match value(&rest[1..end], values) {
                Some(value) => out.push_str(&value),
                None => out.push_str(&rest[..=end]),
            }
            end + 1
        } else {
            out.push_str(&rest[..1]);
            1
        };
        rest = &rest[used..];
    }
    out.push_str(rest);
    out
}

/// Where the field that `rest` starts with ends: the index of its `}`, when a `{` opens it and
/// no other brace comes before.
fn field_end(rest: &str) -> Option<usize> {
    let inner = rest.strip_prefix('{')?;
    let end = inner.find(['{', '}'])?;
    inner[end..].starts_with('}').then_some(end + 1)
}

/// The text of a field, `name` or `name!r`, from the value of that name.
fn value(field: &str, values: &[(&str, Arg<'_>)]) -> Option<String> {
    let (name, quoted) = field
        .strip_suffix("!r")
        .map_or((field, false), |name| (name, true));
    let (_, arg) = values.iter().find(|(key, _)| *key == name)?;
    Some(match arg {
        Arg::Str(text) if quoted => repr(text),
        Arg::Str(text) => (*text).to_owned(),
        Arg::Num(number) => number.clone(),
    })
}
