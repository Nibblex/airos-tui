//! system.cfg (`airos_tui/core/config.py`): `Config`, the patterns of its keys, the Data folder's
//! path and the helpers that every part uses to read and change a configuration. They keep the
//! Python's names, without the leading `_` (C15).
//!
//! `Config`, `find` and `merge` do not cross the bridge, nor do the patterns and `data_dir`:
//! `tests/config.rs` compares them with the Python's (AD-37).

use std::collections::BTreeSet;
use std::fmt::Display;
use std::net::Ipv6Addr;
use std::path::PathBuf;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use indexmap::IndexMap;
use serde_json::{Map, Value};

use super::py::{self, Kind, Pattern};

/// The webs' "ipv4Address" pattern (Backbone.Validation), whole.
pub static WEB_IPV4_RE: Pattern = Pattern::new(concat!(
    r"\A(?:(?:25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9][0-9]|[0-9])\.){3}",
    r"(?:25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9][0-9]|[0-9])\z"
));
/// Keys that are not edited by hand: passwords (airOS 8 returns them masked as `-`) and metadata
/// the device manages itself.
pub static PROTECTED_RE: Pattern = Pattern::new(concat!(
    r"\A(?:users\.\d+\.password|mac-telnetd\.users\.\d+\.password",
    r"|system\.cfg\.version|system\.cfg\.editor\.webui)\n?\z"
));
/// What the airOS 8 web strips before saving: that way the device keeps the current passwords.
pub static V8_STRIP_RE: Pattern =
    Pattern::new(r"\A(?:users\.\d+\.password|system\.cfg\.editor\.webui)\n?\z");
/// Changes that can cut management access.
pub static NET_RE: Pattern = Pattern::new(
    r"\A(?:netconf\.|dhcpc\.|dhcpd\.|route6?\.|bridge\.|vlan\.|ppp\.|netmode\n?\z|httpd\.)",
);
pub static WIFI_RE: Pattern = Pattern::new(r"\A(?:radio\.|wireless\.|aaa\.|wpasupplicant\.)");
pub static IPV4_KEY_RE: Pattern = Pattern::new(concat!(
    r"\A(?:netconf\.\d+\.ip|route\.\d+\.gateway|resolv\.nameserver\.\d+\.ip",
    r"|dhcpc\.\d+\.fallback|dhcpd\.\d+\.(?:start|end)|ppp\.\d+\.fallback)\n?\z"
));
pub static NETMASK_KEY_RE: Pattern = Pattern::new(concat!(
    r"\A(?:netconf\.\d+\.netmask|dhcpc\.\d+\.fallback_netmask|dhcpd\.\d+\.netmask",
    r"|ppp\.\d+\.fallback_netmask)\n?\z"
));
pub static ROUTE_MASK_RE: Pattern = Pattern::new(r"\Aroute6?\.\d+\.netmask\n?\z");
pub static KEY_NAME_RE: Pattern = Pattern::new(r"\A[A-Za-z0-9][A-Za-z0-9_.\-]*\n?\z");
/// A whole number (not `\d`: `int()` takes "٢٠" too, the device does not).
pub static INT_RE: Pattern = Pattern::new(r"\A-?[0-9]+\z");

/// An index inside a key, which `V8_OFF_BY_DEFAULT` writes `%d`.
static INDEX_RE: Pattern = Pattern::new(r"\.[0-9]+\.");

/// airOS 8: `.status` keys that count as disabled when they are missing (the web's own list); any
/// other missing status counts as enabled.
pub const V8_OFF_BY_DEFAULT: [&str; 48] = [
    "aaa.%d.radius.macacl.status",
    "aaa.status",
    "art.status",
    "bridge.%d.stp.status",
    "dhcp6d.status",
    "dhcp6d.%d.stateful.status",
    "dhcp6d.%d.stateless.status",
    "dnsmasq.status",
    "ebtables.sys.arpnat.status",
    "ebtables.sys.eap.status",
    "ebtables.sys.fw6.status",
    "ebtables.sys.fw.status",
    "ebtables.sys.status",
    "ebtables.sys.vlan.status",
    "ebtables.sys.dhcp_relay.status",
    "gpio.%d.status",
    "gui.network.advanced.status",
    "httpd.https.status",
    "ip6tables.sys.fw6.status",
    "iptables.status",
    "iptables.sys.dmz.status",
    "iptables.sys.dmz.%d.except.status",
    "iptables.sys.fw.status",
    "iptables.sys.masq.status",
    "iptables.sys.mgmt.status",
    "iptables.sys.portfw.status",
    "iptables.sys.status",
    "iptables.sys.tcpmss.status",
    "iptables.sys.upnpd.status",
    "ls_logo.status",
    "netconf.%d.alias.%d.status",
    "netconf.%d.autoip.status",
    "netconf.%d.hwaddr.status",
    "netconf.%d.ip6.status",
    "netconf.%d.phy.%d.status",
    "netconf.status",
    "ppp.1.ipv6.status",
    "radio.%d.airsync.status",
    "radio.%d.ani.status",
    "radio.%d.scan_list.status",
    "syslog.remote.status",
    "syslog.remote.tcp.status",
    "system.date.status",
    "system.modules.blacklist.status",
    "wireless.%d.mac_acl.status",
    "wireless.%d.wds.status",
    "wireless.hideindoor.status",
    "wpasupplicant.status",
];

/// `DATA_DIR`: where airos-tui keeps what it saves, `$XDG_DATA_HOME/airos-tui` or
/// `~/.local/share/airos-tui`. It opens and creates nothing: `airos-tui-io` owns the folder.
pub fn data_dir() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME").filter(|folder| !folder.is_empty());
    let data = data.map(PathBuf::from).unwrap_or_else(|| {
        // (as `os.path.expanduser`: an empty HOME is the root, and with no home at all `~` stays)
        let home = std::env::var_os("HOME").map(PathBuf::from);
        match home.or_else(std::env::home_dir) {
            Some(home) if home.as_os_str().is_empty() => PathBuf::from("/"),
            home => home.unwrap_or_else(|| "~".into()),
        }
        .join(".local/share")
    });
    data.join("airos-tui")
}

/// Which airOS a configuration comes from, and so which of a repeated key's values its web reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    V8,
    V6,
}

/// airOS system.cfg: `key=value` lines. A repeated key has the value its web reads: the last one
/// (airOS 8: its fromPlainText, on what getcfg.cgi hands over, the file sorted), except on airOS 6
/// when the file's first entry is one of them: then that one (its cfg_load, on the file as it is:
/// its list holds the first entry first and then the later lines before the earlier ones; a line
/// `=x` is an entry too, while comments, blank lines and lines without `=` are not). The device may
/// apply another one, so `repeated` is warned of, and `text` writes each key once, where it first
/// appeared: written once, it cannot change by itself (the Python's `Config` tells it whole).
///
/// It is not `Clone`: `copy` leaves `repeated` behind, as the Python's does.
#[derive(Debug, Default)]
pub struct Config {
    entries: IndexMap<String, String>,
    /// The keys with different values, in the order of the text, each with all its values.
    pub repeated: IndexMap<String, Vec<String>>,
}

/// A key that `Config::diff` found changed, its value before and after; `None`: it does not exist.
pub type Change<'a> = (&'a str, Option<&'a str>, Option<&'a str>);

/// What `merge` writes in a configuration: each key with its value, or `None` to delete it.
pub type Updates = IndexMap<String, Option<String>>;

impl Config {
    /// The configuration that `text` holds. The Python's, with no flavor, reads it as airOS 8's.
    pub fn new(text: &str, flavor: Flavor) -> Self {
        let mut entries = IndexMap::new();
        let mut seen: IndexMap<String, Vec<String>> = IndexMap::new();
        for raw in text.replace('\r', "").split('\n') {
            let Some((key, value)) = raw.split_once('=') else {
                continue;
            };
            if raw.trim_start_matches(py::py_isspace).starts_with('#') {
                continue;
            }
            let (key, value) = (py::py_strip(key), value.to_owned());
            let first = seen.first().is_some_and(|(first, _)| first == key);
            seen.entry(key.to_owned()).or_default().push(value.clone());
            // (airOS 6's web reads its first entry's)
            if !key.is_empty() && !(first && flavor == Flavor::V6) {
                entries.insert(key.to_owned(), value);
            }
        }
        seen.retain(|key, values| !key.is_empty() && values.iter().any(|v| *v != values[0]));
        let repeated = seen;
        Self { entries, repeated }
    }

    /// The configuration that a recording holds (AD-36): a dict of texts. Anything else is no
    /// configuration, such as the `{"$object": "Config"}` that the tests' recorder writes.
    pub fn from_value(cfg: &Value) -> Result<Self, String> {
        let entries = dict(cfg)?.iter().map(|(key, value)| match value {
            Value::String(value) => Ok((key.clone(), value.clone())),
            _ => Err(format!(
                "TypeError: a configuration holds texts, and {key} is {}",
                py::py_type(value)
            )),
        });
        Ok(Self {
            entries: entries.collect::<Result<_, String>>()?,
            repeated: IndexMap::new(),
        })
    }

    /// Another one with the same entries, and no `repeated`.
    pub fn copy(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            repeated: IndexMap::new(),
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Gives `key` a value; one that was there keeps its place.
    pub fn set(&mut self, key: &str, value: &str) {
        self.entries.insert(key.to_owned(), value.to_owned());
    }

    pub fn delete(&mut self, key: &str) {
        self.entries.shift_remove(key);
    }

    /// `key in cfg`.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The text of the file, a `key=value` line each, without the keys that match `skip`.
    pub fn text(&self, skip: Option<&Pattern>) -> String {
        let lines = self.entries.iter();
        lines
            .filter(|(key, _)| !skip.is_some_and(|skip| skip.is_match(key)))
            .map(|(key, value)| format!("{key}={value}\n"))
            .collect()
    }

    /// What changes from this one to `new`, by key.
    pub fn diff<'a>(&'a self, new: &'a Self) -> Vec<Change<'a>> {
        let keys: BTreeSet<&str> = self.keys().chain(new.keys()).collect();
        keys.into_iter()
            .map(|key| (key, self.get(key), new.get(key)))
            .filter(|(_, before, after)| before != after)
            .collect()
    }
}

/// A `dict` of the bridge, or Python's error for the `get` of anything else.
pub fn dict(v: &Value) -> Result<&Map<String, Value>, String> {
    match py::kind(v) {
        Kind::Dict(map) => Ok(map),
        _ => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py::py_type(v)
        )),
    }
}

/// An IPv6 address as the webs' "ipv6Address" pattern takes it: in one of its usual forms, with no
/// zone (`fe80::1%eth0`).
pub fn web_ipv6_ok(text: &str) -> bool {
    text.parse::<Ipv6Addr>().is_ok()
}

pub fn looks_like_cfg(text: &str) -> bool {
    let mut lines = py::splitlines(text);
    lines.retain(|line| line.contains('='));
    let known = ["radio.", "netconf.", "wireless."];
    let starts = |line: &&str| known.iter().any(|start| line.starts_with(start));
    lines.len() >= 10 && lines.iter().any(starts)
}

/// `_int`: `int(value)`, or `None` if it is not one. An infinity raises, as in the Python.
pub fn int(value: &Value) -> Result<Option<i64>, String> {
    match py::py_int_of(value) {
        Ok(n) => Ok(Some(n)),
        Err(error) if error.starts_with("OverflowError") => Err(error),
        Err(_) => Ok(None),
    }
}

/// Seconds -> `2 d 03:04:05` or `03:04:05`, as the web shows them.
pub fn fmt_countdown(seconds: &Value) -> Result<String, String> {
    let Some(s) = int(seconds)?.map(|s| s.max(0)) else {
        let text = Some(seconds).filter(|seconds| py::truthy(seconds));
        return Ok(text.map(py::py_str).unwrap_or_default());
    };
    let (d, s) = (s / 86400, s % 86400);
    let text = format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    Ok(if d > 0 { format!("{d} d {text}") } else { text })
}

pub fn on(cfg: &Config, key: &str) -> bool {
    cfg.get(key) == Some("enabled")
}

/// `_indices`: the numbers N of the keys `prefix.N.…`, in order. Other keys are built from them, so
/// one beyond `i64` is an error (`too_big`), where the Python goes on with it (`docs/design.md`);
/// one of more than 4,300 digits is `int()`'s own.
pub fn indices(cfg: &Config, prefix: &str) -> Result<Vec<i64>, String> {
    let index = |key: &str| {
        let (n, _) = key
            .strip_prefix(prefix)?
            .strip_prefix('.')?
            .split_once('.')?;
        let digits = !n.is_empty() && n.chars().all(|c| py::py_decimal(c).is_some());
        digits.then(|| py::int_str(n)?.parse().map_err(|_| too_big(prefix, n)))
    };
    let found: Result<BTreeSet<i64>, String> = cfg.keys().filter_map(index).collect();
    Ok(found?.into_iter().collect())
}

/// The error of an N that does not fit in `i64`, which the user sees (C10).
fn too_big(prefix: &str, n: impl Display) -> String {
    let key = format!("{prefix}.{n}");
    let values = [("key", Arg::Str(&key))];
    let message = tr("The number in {key} is too big for this version.", &values);
    format!("ValueError: {message}")
}

/// `_find`: the first N whose `prefix.N.K` has the value V, for every (K, V) of `wanted`.
pub fn find(cfg: &Config, prefix: &str, wanted: &[(&str, &str)]) -> Result<Option<i64>, String> {
    let has = |n: i64, (k, v): &(&str, &str)| cfg.get(&format!("{prefix}.{n}.{k}")) == Some(*v);
    let mut found = indices(cfg, prefix)?.into_iter();
    Ok(found.find(|&n| wanted.iter().all(|pair| has(n, pair))))
}

/// `_next_index`: the one after the last of them.
pub fn next_index(cfg: &Config, prefix: &str) -> Result<i64, String> {
    let last = indices(cfg, prefix)?.last().copied().unwrap_or(0);
    last.checked_add(1)
        .ok_or_else(|| too_big(prefix, last.unsigned_abs() + 1))
}

/// `_merge`: writes `updates` in `cfg`, in their order.
pub fn merge(cfg: &mut Config, updates: &Updates) {
    for (key, value) in updates {
        match value {
            None => cfg.delete(key),
            Some(value) => cfg.set(key, value),
        }
    }
}

/// Whether the key `prefix`, or one below it, exists.
pub fn has(cfg: &Config, prefix: &str) -> bool {
    cfg.keys().any(|key| {
        key.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    })
}

/// airOS 8's `section.enabled()` for a `.status` key.
pub fn v8_on(cfg: &Config, key: &str) -> bool {
    match cfg.get(key).filter(|value| !value.is_empty()) {
        Some(value) => value.to_lowercase() == "enabled" || py::py_float(value) == Some(1.0),
        None => !V8_OFF_BY_DEFAULT.contains(&INDEX_RE.replace_all(key, ".%d.").as_str()),
    }
}

/// airOS 6's `cfg_get_def()`: the value if the key exists, the default if it does not.
pub fn cfg_def<'a>(cfg: &'a Config, key: &str, default: &'a str) -> &'a str {
    cfg.get(key).unwrap_or(default)
}

/// An airMAX Gen3 board (60 GHz): airOS 8 shows other Wireless and Services pages.
pub fn gen3(board: &Map<String, Value>) -> Result<bool, String> {
    let g3 = board.get("feature.g3").map_or(Ok(None), int)?;
    Ok(g3 == Some(1))
}

/// A frequency list as the webs split it: commas, spaces allowed.
pub fn freqs(text: Option<&str>) -> Vec<i64> {
    let items = text.unwrap_or_default().split(',');
    items.filter_map(|item| py::py_int(item).ok()).collect()
}

/// A yes/no of the airOS 8 web's models (a "bool" field): the key's value if there is one
/// (`enabled`, `true` or `1`), its model's default if not.
pub fn model_bool(cfg: &Config, key: &str, default: bool) -> bool {
    cfg.get(key)
        .map_or(default, |value| ["enabled", "true", "1"].contains(&value))
}

/// Only digits 0 to 9, what a device's field takes.
pub fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}
