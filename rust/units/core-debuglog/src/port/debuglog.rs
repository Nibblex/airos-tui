//! What `--debug` shows of a request and its answer, without what is secret
//! (`airos_tui/core/debuglog.py`): passwords and their hashes, WPA keys, RADIUS secrets, SNMP
//! communities, the session's cookies and token, an uploaded file (a backup, a firmware).
//!
//! It writes nothing (E02-REQ-18): `airos-tui-io` owns `debug.log`.

use std::borrow::Cow;

use airos_tui_core_config::port::py::{Captures, Pattern};

/// Characters of each body it shows.
pub const DEBUG_BODY: usize = 600;
/// What it shows in the place of a secret.
pub const HIDDEN: &str = "***";

/// `_SECRET`: a name that holds a secret, of a form's field, a JSON key or a key of the
/// configuration. Only its words are in any case, so that `\w` stays Python's; and Python's `i`,
/// in any case, is also `İ` and `ı`.
macro_rules! secret {
    () => {
        concat!(
            r"[\w.-]*(?i:pass|pwd|psk|secret|key|token|commun[iİı]ty|new_conf[iİı]g|cfgf[iİı]le)",
            r"[\w.-]*"
        )
    };
}

/// `key=value` lines.
static LINE_RE: Pattern = Pattern::new(concat!(r"(?m)^(\s*", secret!(), r"\s*=).*$"));
static JSON_RE: Pattern = Pattern::new(concat!(
    "(\"",
    secret!(),
    r#""\s*:\s*)(?:"(?:[^"\\]|\\.)*"|[^,}\]\s]+)"#
));
static FORM_RE: Pattern = Pattern::new(concat!(r"((?:\A|[?&])", secret!(), r"=)[^&\s]*"));
/// `crypt` hashes.
static HASH_RE: Pattern = Pattern::new(r#"\$(?:1|5|6|2[aby]?)\$[^\s"'&:;,]+"#);
static SECRET_NAME: Pattern = Pattern::new(concat!(r"\A(?:", secret!(), r")\z"));
static COOKIE_RE: Pattern = Pattern::new(r"(\A|;\s*)([^=;\s]+)=([^;]*)");

/// The attributes of a `Set-Cookie`, which are no secret.
const ATTRIBUTES: [&str; 5] = ["path", "expires", "max-age", "domain", "samesite"];

/// `text` without its secrets: those of the configuration's lines, of JSON, of a form or a query
/// string, and any password hash.
pub fn hide_secrets(text: &str) -> String {
    let hidden = |m: &Captures<'_>| format!("{}{HIDDEN}", &m[1]);
    let text = LINE_RE.replace_all(text, hidden);
    let text = JSON_RE.replace_all(&text, |m: &Captures<'_>| format!("{}\"{HIDDEN}\"", &m[1]));
    let text = FORM_RE.replace_all(&text, hidden);
    HASH_RE.replace_all(&text, HIDDEN)
}

/// `_cookies`: a `Cookie` or `Set-Cookie` header with its values hidden. Their names and the
/// attributes stay: which session, its path…
fn cookies(value: &str) -> String {
    COOKIE_RE.replace_all(value, |m: &Captures<'_>| {
        let shown = if ATTRIBUTES.contains(&m[2].to_lowercase().as_str()) {
            &m[3]
        } else {
            HIDDEN
        };
        format!("{}{}={shown}", &m[1], &m[2])
    })
}

/// `_headers`: a `name: value` line for each.
pub fn headers<'a>(items: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<String> {
    let shown = |(name, value): (&str, &'a str)| {
        let value = match name.to_lowercase().as_str() {
            "cookie" | "set-cookie" => Cow::Owned(cookies(value)),
            "x-csrf-id" | "authorization" => Cow::Borrowed(HIDDEN),
            _ => Cow::Borrowed(value),
        };
        format!("{name}: {value}")
    };
    items.into_iter().map(shown).collect()
}

/// `_is_text`: whether a body is text to show: of a text type (or none said) and without the
/// control characters of binary data.
fn is_text(ctype: &str, text: &str) -> bool {
    let texts = ["json", "javascript", "xml"];
    let texty = ctype.is_empty()
        || ctype.starts_with("text/")
        || texts.iter().any(|text| ctype.contains(text));
    let binary = |c| matches!(c, '\0'..='\u{8}' | '\u{e}'..='\u{1f}');
    texty && !text.chars().take(2048).any(binary)
}

/// `_body`: a body as it is shown: text with its secrets hidden, cut at `DEBUG_BODY`; a file or
/// binary data, only its size.
pub fn body(data: &[u8], content_type: &str) -> String {
    if data.is_empty() {
        return String::new();
    }
    let ctype = content_type.to_lowercase();
    if ctype.contains("multipart") {
        return format!("<{} bytes, a form with a file: not shown>", data.len());
    }
    let mut text = String::from_utf8_lossy(data).into_owned();
    if ctype.contains("x-www-form-urlencoded") {
        text = form(&text);
    } else if !is_text(&ctype, &text) {
        let kind = Some(content_type).filter(|kind| !kind.is_empty());
        let kind = kind.unwrap_or("binary");
        return format!("<{} bytes ({kind}): not shown>", data.len());
    }
    let text = hide_secrets(&text);
    match text.char_indices().nth(DEBUG_BODY) {
        Some((end, _)) => {
            let (shown, count) = (text.split_at(end).0, text.chars().count());
            format!("{shown}… ({count} characters)")
        }
        None => text,
    }
}

/// A form's fields, decoded (`urllib.parse.parse_qsl` with `keep_blank_values`), with the value
/// of the secret ones hidden.
fn form(text: &str) -> String {
    let fields = text.split('&').filter(|field| !field.is_empty());
    let shown = fields.map(|field| {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let name = unquote_plus(name);
        if SECRET_NAME.is_match(&name) {
            format!("{name}={HIDDEN}")
        } else {
            format!("{name}={}", unquote_plus(value))
        }
    });
    shown.collect::<Vec<_>>().join("&")
}

/// `urllib.parse.unquote_plus`: a `+` is a space, and `%xx` a byte of UTF-8. A `%` with no two
/// hexadecimal digits stays.
fn unquote_plus(text: &str) -> String {
    let text = text.replace('+', " ");
    let mut parts = text.split('%');
    let mut out = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        let hex = |code: &&str| code.bytes().all(|b| b.is_ascii_hexdigit());
        let code = part.get(..2).filter(hex);
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                out.push(byte);
                out.extend(part.bytes().skip(2));
            }
            None => {
                out.push(b'%');
                out.extend(part.bytes());
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
