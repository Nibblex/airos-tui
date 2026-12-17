//! Validation of single values, as each web checks its fields, and the quick settings
//! (`airos_tui/core/validation.py`). What is wrong with a value is a message for the user, `None`
//! if nothing is.

use std::net::Ipv4Addr;
use std::ops::RangeInclusive;

use airos_tui_core_config::port::config::{
    self, Config, INT_RE, IPV4_KEY_RE, NETMASK_KEY_RE, ROUTE_MASK_RE, Updates, is_digits,
};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};

/// Services that clash if they share a port: port key -> status key.
pub const SERVICE_PORTS: [(&str, &str); 4] = [
    ("httpd.port", "httpd.status"),
    ("httpd.https.port", "httpd.https.status"),
    ("sshd.port", "sshd.status"),
    ("telnetd.port", "telnetd.status"),
];

/// Whether `v` has a number of characters in `length`, all of them printable ASCII ones.
fn printable(v: &str, length: RangeInclusive<usize>) -> bool {
    length.contains(&v.len()) && v.bytes().all(|b| (b' '..=b'~').contains(&b))
}

/// The message of a value that is not right.
fn unless(right: bool, msgid: &str) -> Option<String> {
    (!right).then(|| tr(msgid, &[]))
}

pub fn v_hostname(v: &str) -> Option<String> {
    let msgid = n_("Between 1 and 64 printable ASCII characters.");
    unless(printable(v, 1..=64), msgid)
}

pub fn v_ssid(v: &str) -> Option<String> {
    let msgid = n_("The SSID must have between 1 and 32 printable ASCII characters.");
    unless(printable(v, 1..=32), msgid)
}

pub fn v_psk(v: &str) -> Option<String> {
    let hexadecimal = v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit());
    let msgid = n_("The WPA2 key must have between 8 and 63 characters (or 64 hexadecimal ones).");
    unless(hexadecimal || printable(v, 8..=63), msgid)
}

/// The range is checked later against the device's real limits (`check_config`).
pub fn v_txpower(v: &str) -> Option<String> {
    let msgid = n_("The power must be a whole number in dBm.");
    unless(INT_RE.is_match(v), msgid)
}

/// `_is_netmask`: an IPv4 netmask with contiguous ones (255.255.255.0 yes, 255.0.255.0 no).
pub fn is_netmask(value: &str) -> bool {
    let mask = value.parse::<Ipv4Addr>().map(u32::from);
    mask.is_ok_and(|mask| mask.leading_ones() == mask.count_ones())
}

/// Whether `value` is a whole number in `range`, written with digits alone. An error only for one
/// of more than 4,300 digits, which `int()` refuses.
fn is_whole(value: &str, range: RangeInclusive<i64>) -> Result<bool, String> {
    Ok(is_digits(value) && range.contains(&py::py_int(value)?))
}

/// Format of a value. `orig` is the previous value (used to infer the type).
pub fn validate_value(
    key: &str,
    value: &str,
    orig: Option<&str>,
) -> Result<Option<String>, String> {
    let wrong = |msgid| Ok(Some(tr(msgid, &[("key", Arg::Str(key))])));
    let is_switch = |value: &str| ["enabled", "disabled"].contains(&value);
    if value.contains(['\n', '\r']) {
        return wrong(n_("The value cannot contain line breaks."));
    }
    if NETMASK_KEY_RE.is_match(key) {
        if !is_netmask(value) {
            return wrong(n_(
                "{key} must be a valid netmask (for example 255.255.255.0).",
            ));
        }
    } else if ROUTE_MASK_RE.is_match(key) {
        if key.starts_with("route6.") {
            if !is_whole(value, 0..=128)? {
                return wrong(n_("{key} must be an IPv6 prefix from 0 to 128."));
            }
        } else if !is_whole(value, 0..=32)? && !is_netmask(value) {
            let msgid = n_("{key} must be a netmask (255.255.255.0) or a prefix from 0 to 32.");
            return wrong(msgid);
        }
    } else if IPV4_KEY_RE.is_match(key) && value.parse::<Ipv4Addr>().is_err() {
        return wrong(n_(
            "{key} must be an IPv4 address (for example 192.168.1.20).",
        ));
    }
    if SERVICE_PORTS.iter().any(|(port, _)| *port == key) && !is_whole(value, 1..=65535)? {
        return wrong(n_("A port must be a number between 1 and 65535."));
    }
    if key.ends_with(".ssid") {
        return Ok(v_ssid(value));
    }
    if key.ends_with(".psk") {
        return Ok(v_psk(value));
    }
    if key == "radio.1.txpower" {
        return Ok(v_txpower(value));
    }
    if ["radio.1.antenna.gain", "radio.1.cable.loss"].contains(&key) && !is_whole(value, 0..=40)? {
        let msgid = n_("It must be a whole number from 0 to 40 (the same limits as the web).");
        return wrong(msgid);
    }
    if orig.is_some_and(is_switch) && !is_switch(value) {
        return wrong(n_(r#"This key only accepts "enabled" or "disabled"."#));
    }
    if orig.is_some_and(|orig| INT_RE.is_match(orig)) && !INT_RE.is_match(value) {
        return wrong(n_("This key is numeric: type a whole number."));
    }
    Ok(None)
}

/// How much a problem matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Not accepted: the Python's `error`.
    Error,
    /// Asks for confirmation: its `warning`.
    Warning,
}

/// What is wrong with a configuration, and the key to blame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub level: Level,
    pub key: String,
    pub msg: String,
}

/// A web setting that touches several system.cfg keys at once.
pub struct QuickSetting {
    /// A msgid.
    pub label: &'static str,
    pub keys: &'static [&'static str],
    pub validate: fn(&str) -> Option<String>,
    /// Whether to create the first key if it does not exist.
    pub create: bool,
    /// Auxiliary keys to set, each with its value.
    pub also: &'static [(&'static str, &'static str)],
    /// The key to show first in AP mode, and last in any other.
    pub ap_prefers: Option<&'static str>,
}

impl QuickSetting {
    /// Its value in `cfg`: the first of its keys' that is not empty, or else of those there are.
    pub fn current<'a>(&self, cfg: &'a Config) -> Option<&'a str> {
        let mode = cfg.get("radio.1.mode").unwrap_or_default();
        let is_ap = mode.to_lowercase() == "master";
        let mut keys = self.keys.to_vec();
        keys.sort_by_key(|key| (Some(*key) == self.ap_prefers) != is_ap);
        let mut values = keys.into_iter().filter_map(|key| cfg.get(key)).peekable();
        let first = values.peek().copied();
        values.find(|value| !value.is_empty()).or(first)
    }

    /// Keys that must change in `cfg` to set this setting.
    pub fn updates(&self, cfg: &Config, value: &str) -> Updates {
        let text = |key: &str, value: &str| (key.to_owned(), Some(value.to_owned()));
        let created = self.keys.first().filter(|_| self.create);
        let keys = self.keys.iter();
        let keys = keys.filter(|&key| cfg.contains(key) || Some(key) == created);
        let mut out: Updates = keys.map(|key| text(key, value)).collect();
        if !out.is_empty() {
            out.extend(self.also.iter().map(|(key, value)| text(key, value)));
        }
        out
    }

    /// Sets it in `cfg`, and says which keys it wrote.
    pub fn apply(&self, cfg: &mut Config, value: &str) -> Vec<String> {
        let changes = self.updates(cfg, value);
        config::merge(cfg, &changes);
        changes.into_keys().collect()
    }
}

/// Keys checked against the airOS 8 web (changing the SSID also sets the one of the wpa_supplicant
/// profile and the aaa one; the WPA2 key is saved on both sides).
pub static QUICK_SETTINGS: [QuickSetting; 4] = [
    // (the app edits the device name as the System page does: system.device_name_*)
    QuickSetting {
        label: n_("Device name"),
        keys: &["resolv.host.1.name"],
        validate: v_hostname,
        create: true,
        also: &[("resolv.host.1.status", "enabled")],
        ap_prefers: None,
    },
    QuickSetting {
        label: "SSID",
        keys: &[
            "wireless.1.ssid",
            "wpasupplicant.profile.1.network.1.ssid",
            "aaa.1.ssid",
            "wireless.3.ssid",
        ],
        validate: v_ssid,
        create: true,
        also: &[],
        ap_prefers: None,
    },
    QuickSetting {
        label: n_("WPA2 key (PSK)"),
        keys: &["aaa.1.wpa.psk", "wpasupplicant.profile.1.network.1.psk"],
        validate: v_psk,
        create: false,
        also: &[],
        ap_prefers: Some("aaa.1.wpa.psk"),
    },
    QuickSetting {
        label: n_("Transmit power (dBm)"),
        keys: &["radio.1.txpower"],
        validate: v_txpower,
        create: true,
        also: &[],
        ap_prefers: None,
    },
];
/// The quick settings that go through the Wireless page (all but on airOS 8 Gen3 boards).
pub const QUICK_WIRELESS: [&str; 3] = ["wireless.1.ssid", "aaa.1.wpa.psk", "radio.1.txpower"];
