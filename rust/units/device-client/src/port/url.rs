//! `urllib.parse.urlsplit` of CPython 3.15, and its result's `.port`: what the client and
//! discovery read of an address or a redirect's `Location`. The simulator has its own, which
//! leaves out `_checknetloc` and `_hostinfo` (`airos-tui-sim/src/http.rs`).

use std::net::{Ipv4Addr, Ipv6Addr};

use airos_tui_core_config::port::config::is_digits;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::repr::repr;

/// The code points whose NFKC holds one of `/?#@:`, which `_checknetloc` looks for (Unicode 17.0).
const NFKC_SEPARATORS: [char; 19] = [
    '\u{2047}', '\u{2048}', '\u{2049}', '\u{2100}', '\u{2101}', '\u{2105}', '\u{2106}', '\u{2a74}',
    '\u{fe13}', '\u{fe16}', '\u{fe55}', '\u{fe56}', '\u{fe5f}', '\u{fe6b}', '\u{ff03}', '\u{ff0f}',
    '\u{ff1a}', '\u{ff1f}', '\u{ff20}',
];

/// What `urlsplit` gives, with `''` for a part that is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitResult {
    pub scheme: String,
    pub netloc: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

fn value_error(message: &str) -> String {
    format!("ValueError: {message}")
}

/// `urlsplit(url)`; `Err` where Python raises `ValueError`.
pub fn urlsplit(url: &str) -> Result<SplitResult, String> {
    let url = url.trim_start_matches(|c: char| c <= ' ');
    let mut url: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let mut scheme = String::new();
    if let Some(colon) = url.find(':')
        && colon > 0
        && url.starts_with(|c: char| c.is_ascii_alphabetic())
        && (url[..colon].chars()).all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    {
        scheme = url[..colon].to_ascii_lowercase();
        url.replace_range(..=colon, "");
    }
    let mut netloc = String::new();
    if url.starts_with("//") {
        let end = url[2..]
            .find(['/', '?', '#'])
            .map_or(url.len(), |at| at + 2);
        netloc = url[2..end].to_owned();
        url.replace_range(..end, "");
        if netloc.contains('[') != netloc.contains(']') {
            return Err(value_error("Invalid IPv6 URL"));
        }
        if netloc.contains('[') {
            check_bracketed_netloc(&netloc)?;
        }
    }
    let (rest, fragment) = url.split_once('#').unwrap_or((&url, ""));
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let [path, query, fragment] = [path, query, fragment].map(str::to_owned);
    check_netloc(&netloc)?;
    Ok(SplitResult {
        scheme,
        netloc,
        path,
        query,
        fragment,
    })
}

/// `_check_bracketed_netloc`: nothing before the bracket, a port after it, and the host
/// (`_check_bracketed_host`: an IPvFuture, or an IPv6 address, not an IPv4 one).
fn check_bracketed_netloc(netloc: &str) -> Result<(), String> {
    let host_port = netloc.rsplit_once('@').map_or(netloc, |(_, rest)| rest);
    let host = match host_port.split_once('[') {
        Some((before, bracketed)) => {
            let (host, port) = bracketed.split_once(']').unwrap_or((bracketed, ""));
            if !before.is_empty() || !(port.is_empty() || port.starts_with(':')) {
                return Err(value_error("Invalid IPv6 URL"));
            }
            host
        }
        None => host_port
            .split_once(':')
            .map_or(host_port, |(host, _)| host),
    };
    if let Some(future) = host.strip_prefix(['v', 'V']) {
        // (`[vV][a-fA-F0-9]+\..+`, the whole of it, `.` being no line end)
        let valid = future.split_once('.').is_some_and(|(hex, rest)| {
            let hex = !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit());
            hex && !rest.is_empty() && !rest.contains('\n')
        });
        return match valid {
            true => Ok(()),
            false => Err(value_error("IPvFuture address is invalid")),
        };
    }
    if host.parse::<Ipv4Addr>().is_ok() {
        return Err(value_error("An IPv4 address cannot be in brackets"));
    }
    let (address, scope) = match host.split_once('%') {
        Some((address, scope)) => (address, Some(scope)),
        None => (host, None),
    };
    let scoped = scope.is_none_or(|scope| !scope.is_empty() && !scope.contains('%'));
    if scoped && address.parse::<Ipv6Addr>().is_ok() {
        return Ok(());
    }
    let message = format!(
        "{} does not appear to be an IPv4 or IPv6 address",
        repr(host)
    );
    Err(value_error(&message))
}

/// `_checknetloc`: a netloc that is not ASCII must not hold what NFKC turns into a separator.
fn check_netloc(netloc: &str) -> Result<(), String> {
    if netloc.is_ascii() || !netloc.contains(NFKC_SEPARATORS) {
        return Ok(());
    }
    let message = format!("netloc '{netloc}' contains invalid characters under NFKC normalization");
    Err(value_error(&message))
}

impl SplitResult {
    /// `.hostname`: the host without the user, the brackets and the port, `None` if there is none;
    /// lower-cased, but for the zone of a scoped IPv6 address, after its `%`.
    pub fn hostname(&self) -> Option<String> {
        let netloc = self.netloc.as_str();
        let host_port = netloc.rsplit_once('@').map_or(netloc, |(_, rest)| rest);
        let host = match host_port.split_once('[') {
            Some((_, bracketed)) => bracketed
                .split_once(']')
                .map_or(bracketed, |(host, _)| host),
            None => host_port
                .split_once(':')
                .map_or(host_port, |(host, _)| host),
        };
        let (address, zone) = match host.split_once('%') {
            Some((address, zone)) => (address, format!("%{zone}")),
            None => (host, String::new()),
        };
        (!host.is_empty()).then(|| address.to_lowercase() + &zone)
    }

    /// `.port`: the number after the host, if there is one; `Err` where Python raises
    /// `ValueError`.
    pub fn port(&self) -> Result<Option<i64>, String> {
        let netloc = self.netloc.as_str();
        let host_port = netloc.rsplit_once('@').map_or(netloc, |(_, rest)| rest);
        fn after(text: &str, mark: char) -> &str {
            text.split_once(mark).map_or("", |(_, rest)| rest)
        }
        let port = match host_port.split_once('[') {
            Some((_, bracketed)) => after(after(bracketed, ']'), ':'),
            None => after(host_port, ':'),
        };
        if port.is_empty() {
            return Ok(None);
        }
        if !is_digits(port) {
            let message = format!("Port could not be cast to integer value as {}", repr(port));
            return Err(value_error(&message));
        }
        match py::int_str(port)?.parse::<i64>() {
            Ok(n) if n <= 65535 => Ok(Some(n)),
            _ => Err(value_error("Port out of range 0-65535")),
        }
    }
}
