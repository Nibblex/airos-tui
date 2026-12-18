//! What the device's HTTP client reads of an antenna's answers (`airos_tui/device/client.py`):
//! addresses, redirects, short bodies, airOS 6's login page and both PPPoE statuses, and the steps
//! of a first access. Nothing here opens a connection: `AirOS`, `reachable`, `_tls_context` and
//! `_multipart` stay in the Python, and `AirOS` is airos-tui-io's in Rust (E02-REQ-18).

use std::net::{Ipv4Addr, Ipv6Addr};

use airos_tui_core_config::port::config::fmt_countdown;
use airos_tui_core_config::port::py::{self, Kind, Pattern};
use airos_tui_core_i18n::port::catalog::tr;
use serde_json::{Map, Value};

use super::html::unescape;
use super::url::urlsplit;

static TAG: Pattern = Pattern::new(r"<[^>]+>");
static ANY_TAG: Pattern = Pattern::new(r"<[^>]*>");
static SPACES: Pattern = Pattern::new(r"\s+");
static LABEL: Pattern = Pattern::new(r#"(?s)<label for="username">(.*?)</label>"#);
/// `<input[^>]*\bid="username"[^>]*\brealname="([^"]*)"`: each `\b` before a word char is a char
/// that is none, or no char, after the quote that closes the id. Public for `tests/client.rs`.
pub static REALNAME: Pattern =
    Pattern::new(r#"<input[^>]*[^>\w]id="username"(?:[^>]*[^>\w])?realname="([^"]*)""#);
static PPPOE_ERROR: Pattern = Pattern::new(r#"(?s)<td valign="top" colspan="2">(.*?)</td>"#);
static PPPOE_VALUE: Pattern = Pattern::new(r#"(?s)<td class="f">.*?</td>\s*<td>(.*?)</td>"#);

/// `_bracket_ipv6`: an IPv6 address typed without its brackets (`fe80::1`,
/// `https://2001:db8::20`), with them: its colons are not a port.
pub fn bracket_ipv6(target: &str) -> String {
    let (scheme, rest) = match target.rfind("://") {
        Some(at) => target.split_at(at + 3),
        None => ("", target),
    };
    let bare = rest.trim_end_matches('/');
    let address = bare.split_once('%').map_or(bare, |(address, _)| address);
    if address.parse::<Ipv6Addr>().is_err() {
        return target.to_owned();
    }
    format!("{scheme}[{bare}]")
}

/// `_elsewhere`: whether a redirect's `Location` sends to another web than `scheme://…:port`
/// (another scheme or port); a path alone is the same one.
pub fn elsewhere(location: &Value, scheme: &str, port: i64) -> Result<bool, String> {
    let text = Some(location).filter(|v| py::truthy(v)).map(py::py_str);
    let url = urlsplit(&text.unwrap_or_default())?;
    if url.scheme.is_empty() {
        return Ok(false);
    }
    let Ok(found) = url.port() else {
        // (not a port: not this web)
        return Ok(true);
    };
    let default = if url.scheme == "https" { 443 } else { 80 };
    let to_port = found.filter(|&p| p != 0).unwrap_or(default);
    Ok(url.scheme != scheme || to_port != port)
}

/// `_short`: a body's text without its tags and with its white space as single spaces, cut at
/// `n` chars.
pub fn short(data: &[u8], n: i64) -> String {
    let text = TAG.replace_all(&String::from_utf8_lossy(data), " ");
    let text = SPACES.replace_all(&text, " ");
    let text = py::py_strip(&text);
    let len = text.chars().count() as i128;
    let end = if n < 0 {
        (len + i128::from(n)).max(0)
    } else {
        len.min(i128::from(n))
    };
    let mut out: String = text.chars().take(end as usize).collect();
    if len > i128::from(n) {
        out.push('…');
    }
    out
}

/// A part of a page as text: without its tags, its references read, the space around it gone.
fn plain(tags: &Pattern, s: &str) -> Result<String, String> {
    Ok(py::py_strip(&unescape(&tags.replace_all(s, ""))?).to_owned())
}

/// `_v6_username_changeable`: whether airOS 6.3's login page lets the administrator's name be
/// changed (while it is ubnt, with the factory password). Its label then says «Administrator
/// User Name», otherwise «User Name», as its field's realname always does: in its page's
/// language, so the two are compared. In English, without them.
pub fn v6_username_changeable(page: &str) -> Result<bool, String> {
    let (Some(label), Some(real)) = (LABEL.captures(page), REALNAME.captures(page)) else {
        return Ok(page.contains("Administrator User Name"));
    };
    let shown = plain(&ANY_TAG, &label[1])?;
    // (the page adds it)
    let shown = shown.strip_suffix(':').unwrap_or(&shown);
    Ok(py::py_strip(shown) != plain(&ANY_TAG, &real[1])?)
}

/// `parse_pppoe_v8`: `GET /api/pppoe/info` on airOS 8.
pub fn parse_pppoe_v8(info: &Value) -> Result<Map<String, Value>, String> {
    let error = |text: String| Map::from_iter([("error".to_owned(), Value::String(text))]);
    let Kind::Dict(info) = py::kind(info) else {
        return Ok(error(tr("Invalid response.", &[])));
    };
    if let Some(found) = info.get("error").filter(|v| py::truthy(v)) {
        return Ok(error(py::py_str(found)));
    }
    let first = match info.get("interfaces").map(py::kind) {
        Some(Kind::List([first, ..])) => match py::kind(first) {
            Kind::Dict(first) => first,
            _ => info,
        },
        _ => info,
    };
    let mut out = Map::new();
    for key in ["name", "iplocal", "ipremote", "dns1", "dns2"] {
        let value = first.get(key).filter(|v| py::truthy(v)).map(py::py_str);
        out.insert(key.to_owned(), value.unwrap_or_default().into());
    }
    let duration = fmt_countdown(first.get("duration").unwrap_or(&Value::Null))?;
    out.insert("duration".to_owned(), duration.into());
    if out.get("iplocal").is_some_and(|v| v.as_str() == Some("")) {
        return Ok(error("Not connected".to_owned()));
    }
    Ok(out)
}

/// `parse_pppoe_v6`: `pppinfo.cgi` on airOS 6. Its labels are in the web's language, so it is read
/// by position: name, local IP, remote IP, DNS 1, [DNS 2], connection time.
pub fn parse_pppoe_v6(page: &str) -> Result<Map<String, Value>, String> {
    let error = |text: String| Map::from_iter([("error".to_owned(), Value::String(text))]);
    if let Some(found) = PPPOE_ERROR.captures(page) {
        let text = plain(&TAG, &found[1])?;
        let text = Some(text).filter(|text| !text.is_empty());
        return Ok(error(text.unwrap_or_else(|| tr("No PPPoE data.", &[]))));
    }
    let mut vals = Vec::new();
    for found in PPPOE_VALUE.captures_iter(page) {
        vals.push(plain(&TAG, &found[1])?);
    }
    if vals.len() < 5 {
        return Ok(error(tr("Could not read the PPPoE status.", &[])));
    }
    let mut out = Map::new();
    for (key, value) in ["name", "iplocal", "ipremote", "dns1"]
        .into_iter()
        .zip(&vals)
    {
        out.insert(key.to_owned(), value.as_str().into());
    }
    let mut rest = &vals[4..];
    let dns2 = match rest.first() {
        Some(dns2) if dns2.parse::<Ipv4Addr>().is_ok() => {
            rest = &rest[1..];
            dns2.as_str()
        }
        _ => "",
    };
    out.insert("dns2".to_owned(), dns2.into());
    let duration = rest.first().map_or("", String::as_str);
    out.insert("duration".to_owned(), duration.into());
    Ok(out)
}

/// `setup_steps`: the steps of its web's first access (`LoginViewMain.collectSteps`), from what
/// `/api/info/public` says: the country, the language and its terms, while its setup is not done
/// (`setup_data` without `setup_complete`); and the administrator's user and password, while it
/// has the factory ones (`default_password`).
pub fn setup_steps(info: Option<&Value>) -> (bool, bool) {
    let Some(Kind::Dict(info)) = info.map(py::kind) else {
        return (false, false);
    };
    let truthy = |key: &str| info.get(key).is_some_and(py::truthy);
    let setup_data = info.get("setup_data").map(py::kind);
    let first = matches!(setup_data, Some(Kind::Dict(_))) && !truthy("setup_complete");
    (first, truthy("default_password"))
}
