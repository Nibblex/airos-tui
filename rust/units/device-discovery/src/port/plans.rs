//! Where discovery asks, and what it reads without a socket (`discovery.py`): the target typed,
//! the ranges, this computer's networks, what Ubiquiti discovery and the active search ask; and,
//! with the I/O as a parameter (C15), a name through a resolver, the bytes of the ARP table and
//! airOS 6's cookie. A network is device-network's `Network`, the one type of them (C15).

use std::borrow::Borrow;
use std::collections::HashSet;
use std::net::Ipv4Addr;

use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::url::urlsplit;
use airos_tui_device_network::port::ipv4::{Network, address, network};
use indexmap::IndexMap;
use serde_json::{Value, json};

use super::bridge::{list, tuple, type_name, unpack};
use super::device::{Device, get};
use super::packets::{colon_mac, norm_mac};

/// `BROADCAST`, the general one.
pub const BROADCAST: &str = "255.255.255.255";
/// `MAX_SWEEP`: a range that is not one of this computer's networks is asked address by address,
/// this many at most (a /22).
pub const MAX_SWEEP: u64 = 1024;
/// `_REDIRECTS`.
const REDIRECTS: [i64; 5] = [301, 302, 303, 307, 308];
/// `_RANGE`: what looks like a range, IP/bits or IP/netmask (`fullmatch`).
static RANGE: Pattern = Pattern::new(r"\A(?:[0-9.]+\s*/\s*[0-9.]+)\z");
/// `_AIROS6_COOKIE`.
static AIROS6_COOKIE: Pattern = Pattern::new(r"AIROS_([0-9A-Fa-f]{12})=");

/// An IPv4 address of one of this computer's interfaces, as `local_ipv4` gives it: the interface's
/// index and name, its IP and its netmask. One with several addresses has an `Interface` for each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interface {
    pub index: i64,
    pub name: String,
    pub ip: String,
    pub mask: String,
}

impl Interface {
    /// `_network(ip, mask)`: its network, if its IP and netmask make one.
    pub fn network(&self) -> Option<Network> {
        network(&self.ip, &self.mask)
    }

    /// Its network, if that is one to search: more than two addresses (`prefixlen < 31`).
    fn searched(&self) -> Option<Network> {
        self.network().filter(|net| net.prefix() < 31)
    }

    /// The bridge's tuple, `(index, name, ip, mask)`.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let [index, name, ip, mask] = unpack::<4>(v)?;
        let kind_error = |v: &Value| format!("TypeError: an interface of {}", type_name(v));
        let text = |v: &Value| v.as_str().map(str::to_owned).ok_or_else(|| kind_error(v));
        Ok(Self {
            index: index.as_i64().ok_or_else(|| kind_error(index))?,
            name: text(name)?,
            ip: text(ip)?,
            mask: text(mask)?,
        })
    }

    /// The bridge's tuple.
    pub fn to_value(&self) -> Value {
        tuple(json!([self.index, self.name, self.ip, self.mask]))
    }
}

/// The bridge's list of interfaces.
pub fn interfaces(v: &Value) -> Result<Vec<Interface>, String> {
    list(v)?.iter().map(Interface::from_value).collect()
}

/// `_ip_key`: an IPv4 address by its number, before any other text; the merges put a device with
/// no address after both.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IpKey {
    Address(u32),
    Text(String),
    Empty,
}

/// `_ip_key`.
pub fn ip_key(ip: &str) -> IpKey {
    match address(ip) {
        Some(found) => IpKey::Address(found.into()),
        None => IpKey::Text(ip.to_owned()),
    }
}

impl IpKey {
    /// The Python's tuple: `(0, n)`, `(1, text)` or `(2, "")`.
    pub fn to_value(&self) -> Value {
        tuple(match self {
            Self::Address(n) => json!([0, n]),
            Self::Text(text) => json!([1, text]),
            Self::Empty => json!([2, ""]),
        })
    }
}

/// Whether `net` is inside `of` (`subnet_of`).
fn inside(net: &Network, of: &Network) -> bool {
    of.first() <= net.first() && net.last() <= of.last()
}

/// `hosts()`: the addresses of a network but its first and last; both of a /31, the one of a /32.
pub fn hosts(net: &Network) -> impl Iterator<Item = Ipv4Addr> + use<> {
    let (first, last) = (u32::from(net.first()), u32::from(net.last()));
    let (start, end) = if net.prefix() >= 31 {
        (first, last)
    } else {
        (first + 1, last - 1)
    };
    (start..=end).map(Ipv4Addr::from)
}

/// `_local_iface_for`: the name of the interface whose network holds `ip`, `lo` for 127.*, empty
/// if none does.
pub fn local_iface_for(ip: &str, ifaces: &[Interface]) -> String {
    if ip.starts_with("127.") {
        return "lo".to_owned();
    }
    let Some(found) = address(ip) else {
        return String::new();
    };
    let mine = ifaces
        .iter()
        .find(|i| i.network().is_some_and(|net| net.contains(found)));
    mine.map(|i| i.name.clone()).unwrap_or_default()
}

/// `target_range`: the range of a target in CIDR notation (`10.3.0.0/24`; the IP may be any of the
/// range's, and the bits a netmask: `10.3.0.5/255.255.0.0`), or `None` if it is not one.
pub fn target_range(target: &str) -> Option<Network> {
    if !RANGE.is_match(py::py_strip(target)) {
        return None;
    }
    let text: String = target.chars().filter(|&c| !py::py_isspace(c)).collect();
    Network::parse(&text)
}

/// `_on_loopback`: whether a target is in 127.0.0.0/8: a range whole, an IP, or a name by the address
/// that `resolve` gives it (as in `target_problem`). One that does not resolve is not.
pub fn on_loopback(
    target: &str,
    mut resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> bool {
    match target_range(target) {
        Some(net) => net.first().is_loopback() && net.last().is_loopback(),
        None => resolve(target).is_ok_and(|ip| ip.is_loopback()),
    }
}

/// `_local_for`: the interfaces whose network holds the whole range.
pub fn local_for(net: &Network, ifaces: &[Interface]) -> Vec<Interface> {
    let holds = |i: &&Interface| i.searched().is_some_and(|own| inside(net, &own));
    ifaces.iter().filter(holds).cloned().collect()
}

/// `_once_per_network`: of the addresses of an interface in the same network, only the first one.
pub fn once_per_network(ifaces: &[Interface]) -> Vec<Interface> {
    let mut seen = HashSet::new();
    let first = ifaces.iter().filter(|&i| {
        let net = i.network();
        // (one that makes no network is by itself)
        let alone = net.is_none().then_some(i.ip.as_str());
        seen.insert((i.index, net, alone))
    });
    first.cloned().collect()
}

/// `probe_plan`: where the query goes and through which interfaces. The general broadcast through
/// all of them; the broadcast of one of this computer's networks as the general one, only through
/// that interface (an airOS 8.7.14 answers only that or its own IP); anything else as it is.
pub fn probe_plan(target: &str, ifaces: &[Interface]) -> (String, Vec<Interface>) {
    if target == BROADCAST {
        return (BROADCAST.to_owned(), ifaces.to_vec());
    }
    let ends = |i: &&Interface| {
        i.searched()
            .is_some_and(|net| net.last().to_string() == target)
    };
    let mine: Vec<Interface> = ifaces.iter().filter(ends).cloned().collect();
    let dest = if mine.is_empty() { target } else { BROADCAST };
    (dest.to_owned(), mine)
}

/// What `query_plan` gives: where the query goes, through which interfaces, and the range its
/// answers must come from (`None`: any).
pub type QueryPlan = (Vec<String>, Vec<Interface>, Option<Network>);

/// `query_plan`: `probe_plan` for any target, ranges too. A range inside one of this computer's
/// networks goes as that network's broadcast, through its interface, and not from its address in a
/// wider network too (a part of it keeps the answers from that part); any other, address by address,
/// `ValueError` past `MAX_SWEEP`.
pub fn query_plan(target: &str, ifaces: &[Interface]) -> Result<QueryPlan, String> {
    let Some(net) = target_range(target) else {
        let (dest, per_iface) = probe_plan(target, ifaces);
        return Ok((vec![dest], per_iface, None));
    };
    let mut mine = local_for(&net, ifaces);
    if !mine.is_empty() {
        let is_whole = |i: &Interface| i.network() == Some(net);
        // (the interfaces in it)
        let whole: HashSet<i64> = (mine.iter().filter(|i| is_whole(i)))
            .map(|i| i.index)
            .collect();
        mine.retain(|i| !whole.contains(&i.index) || is_whole(i));
        let within = whole.is_empty().then_some(net);
        return Ok((vec![BROADCAST.to_owned()], mine, within));
    }
    if net.size() > MAX_SWEEP {
        let size = net.size();
        return Err(format!(
            "ValueError: {net}: {size} addresses, more than {MAX_SWEEP}"
        ));
    }
    let dests = hosts(&net).map(|host| host.to_string()).collect();
    Ok((dests, Vec::new(), Some(net)))
}

/// Whether a resolver's error is of one of the classes that the Python catches: `gaierror` and
/// `UnicodeError` (with its subclasses), and those of `also`.
fn caught(error: &str, also: &[&str]) -> bool {
    let class = error.split(": ").next().unwrap_or_default();
    let unicode = class.starts_with("Unicode") && class.ends_with("Error");
    unicode || class.ends_with("gaierror") || also.contains(&class)
}

/// The message of a range that is none.
fn not_a_range(target: &str) -> String {
    let values = [("target", Arg::Str(target))];
    tr(
        r#""{target}" is not a valid range (for example 10.3.0.0/24)."#,
        &values,
    )
}

/// The message of a target that does not resolve.
fn unresolved(target: &str) -> String {
    let values = [("target", Arg::Str(target))];
    tr(
        r#""{target}" is not an IP or a name that can be resolved."#,
        &values,
    )
}

/// `target_problem`: why discovery cannot ask there, `None` if it can: a range that is not one, or
/// one too big to ask address by address; a target that is neither an IP nor a name that `resolve`
/// resolves (its first IPv4, or its error as `<class>: <message>`). An error of another class is
/// the Python's own: it goes on.
pub fn target_problem(
    target: &str,
    ifaces: &[Interface],
    mut resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> Result<Option<String>, String> {
    // (not any "/": `http://[x` is no range)
    if RANGE.is_match(py::py_strip(target)) {
        let Some(net) = target_range(target) else {
            return Ok(Some(not_a_range(target)));
        };
        if net.size() > MAX_SWEEP && local_for(&net, ifaces).is_empty() {
            let range = net.to_string();
            let values = [
                ("range", Arg::Str(&range)),
                ("count", Arg::Num(net.size().to_string())),
                ("most", Arg::Num(MAX_SWEEP.to_string())),
            ];
            let message = concat!(
                "{range} has {count} addresses: outside your networks discovery asks ",
                "them one by one, {most} at most (a /22). Search a smaller range."
            );
            return Ok(Some(tr(message, &values)));
        }
        return Ok(None);
    }
    match resolve(target) {
        Ok(_) => Ok(None),
        Err(error) if caught(&error, &[]) => Ok(Some(unresolved(target))),
        Err(error) => Err(error),
    }
}

/// `_in_range`: whether a device that answered has an address in the range: the one it answered
/// from, or one of those it announces.
pub fn in_range(info: &Device, net: &Network) -> Result<bool, String> {
    let mut all = vec![get(info, "src")?.clone(), get(info, "ip")?.clone()];
    all.extend(list(get(info, "addrs")?)?);
    let found = |ip: &Value| ip.as_str().and_then(address);
    Ok(all
        .iter()
        .any(|ip| found(ip).is_some_and(|ip| net.contains(ip))))
}

/// `_too_big_to_scan`.
fn too_big_to_scan(net: &Network) -> String {
    let range = net.to_string();
    let values = [
        ("range", Arg::Str(&range)),
        ("count", Arg::Num(net.size().to_string())),
        ("most", Arg::Num(MAX_SWEEP.to_string())),
    ];
    let message = concat!(
        "{range} has {count} addresses: the active search asks them one by one, {most} at ",
        "most (a /22). Search a smaller range."
    );
    tr(message, &values)
}

/// What `scan_ranges` gives: the ranges to ask, and the notes on the networks left out.
pub type ScanRanges = (Vec<Network>, Vec<String>);

/// `scan_ranges`: what the active search asks, address by address. With the general broadcast,
/// each network of this computer (beyond a /22 left out, with a note); the broadcast of one of
/// them, that network; a range, that range; an IP or a name, its address, through `resolve` (as in
/// `target_problem`). `ValueError`, with what to say, where it cannot.
pub fn scan_ranges(
    target: &str,
    ifaces: &[Interface],
    mut resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> Result<ScanRanges, String> {
    let mut own: Vec<(Network, &str)> = Vec::new();
    for i in ifaces {
        if let Some(net) = i.searched()
            && !own.iter().any(|(n, _)| *n == net)
        {
            own.push((net, i.ip.as_str()));
        }
    }
    if target == BROADCAST {
        let (mut nets, mut notes) = (Vec::new(), Vec::new());
        for (net, ip) in own {
            if net.size() <= MAX_SWEEP {
                nets.push(net);
                continue;
            }
            let part = network(ip, "24").map(|part| part.to_string());
            let range = net.to_string();
            let values = [
                ("range", Arg::Str(&range)),
                ("count", Arg::Num(net.size().to_string())),
                ("part", Arg::Str(part.as_deref().unwrap_or_default())),
            ];
            let message = concat!(
                "Your network {range} ({count} addresses) is left out: the ",
                "active search asks a /22 at most. Search a part of it, for ",
                "example {part}."
            );
            notes.push(tr(message, &values));
        }
        return Ok((nets, notes));
    }
    let ends = own.iter().find(|(n, _)| n.last().to_string() == target);
    let mut found = ends.map(|(n, _)| *n);
    if found.is_none() && RANGE.is_match(py::py_strip(target)) {
        let range = target_range(target);
        found = Some(range.ok_or_else(|| format!("ValueError: {}", not_a_range(target)))?);
    }
    if let Some(net) = found {
        if net.size() > MAX_SWEEP {
            return Err(format!("ValueError: {}", too_big_to_scan(&net)));
        }
        return Ok((vec![net], Vec::new()));
    }
    match resolve(target) {
        Ok(ip) => Ok((Network::new(ip, 32).into_iter().collect(), Vec::new())),
        Err(error) if caught(&error, &["IndexError", "ValueError"]) => {
            Err(format!("ValueError: {}", unresolved(target)))
        }
        Err(error) => Err(error),
    }
}

/// `scan_addresses`: the addresses of those ranges that the active search asks, each once and in
/// order: their hosts, but this computer's own addresses.
pub fn scan_addresses(ranges: &[Network], ifaces: &[Interface]) -> Vec<String> {
    let own: HashSet<&str> = ifaces.iter().map(|i| i.ip.as_str()).collect();
    let (mut seen, mut out) = (HashSet::new(), Vec::new());
    for host in ranges.iter().flat_map(hosts) {
        let ip = host.to_string();
        if !own.contains(ip.as_str()) && seen.insert(host) {
            out.push(ip);
        }
    }
    out
}

/// `discovery_host`: where to ask, from what is typed: an IP, a name, a broadcast or a range in
/// CIDR notation, also as the device is given to connect (`IP:port`, `http(s)://IP:port`:
/// discovery has its own port). `None` if it cannot be one.
pub fn discovery_host(text: &str) -> Option<String> {
    let t = py::py_strip(text);
    if RANGE.is_match(t) {
        return target_range(t).map(|net| net.to_string());
    }
    let url = if t.contains("://") {
        t.to_owned()
    } else {
        format!("//{t}")
    };
    // (`[::1` or `http://[x` is no URL)
    urlsplit(&url).ok()?.hostname()
}

/// `parse_ports`: `443, 80,8443` -> `[443, 80, 8443]`, in that order, each once. `ValueError` if one
/// is not a port, or there is none.
pub fn parse_ports(text: &str) -> Result<Vec<i64>, String> {
    let mut ports = Vec::new();
    let words = py::py_strip(text).split(|c: char| c == ',' || py::py_isspace(c));
    for word in words.filter(|word| !word.is_empty()) {
        let digits = (1..=5).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit());
        let port = (word.parse::<i64>().ok()).filter(|port| digits && (1..=65535).contains(port));
        let Some(port) = port else {
            return Err(format!("ValueError: {word}"));
        };
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    if ports.is_empty() {
        return Err(format!("ValueError: {text}"));
    }
    Ok(ports)
}

/// `_https_port`: the port of this same address's HTTPS where a redirect sends (an HTTP that only
/// sends there, as airOS 8's), or `None` if it is not that.
pub fn https_port(ip: &str, status: i64, location: &str) -> Option<i64> {
    // (not a URL, or not a port)
    let url = urlsplit(location).ok()?;
    let port = url.port().ok()?;
    let here = url.hostname().is_none_or(|host| host == ip);
    let to_https = REDIRECTS.contains(&status) && url.scheme == "https" && here;
    to_https.then(|| port.filter(|&port| port != 0).unwrap_or(443))
}

/// `_airos6_mac`: airOS 6's answer to a request without a session, from its `Set-Cookie` values and
/// its first `Location` (or `""`): its session cookie `AIROS_<its MAC>`, or the page that checks
/// for cookies. Its MAC (empty if it did not say it), or `None` if it is not that.
pub fn airos6_mac<S: Borrow<str>>(cookies: &[S], location: &str) -> Option<String> {
    let cookies = cookies.join(" ");
    let found = AIROS6_COOKIE.captures(&cookies);
    if found.is_none() && !location.contains("cookiechecker") {
        return None;
    }
    Some(found.map(|m| colon_mac(&m[1])).unwrap_or_default())
}

/// Whether `int(text, 16) & 0x2` is not zero; `None` where `int()` raises `ValueError`. Only the
/// last digit tells that bit, of a negative number too.
fn flag_2(text: &str) -> Option<bool> {
    let (negative, body) = match text.strip_prefix('-') {
        Some(body) => (true, body),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let digits = match body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        Some(digits) => digits.strip_prefix('_').unwrap_or(digits),
        None => body,
    };
    let hex = |c: char| c == '_' || c.is_ascii_hexdigit();
    let edges = digits.starts_with('_') || digits.ends_with('_') || digits.contains("__");
    let last = digits.chars().next_back()?.to_digit(16)?;
    let mod_4 = if negative {
        (4 - last % 4) % 4
    } else {
        last % 4
    };
    (!edges && digits.chars().all(hex)).then_some((mod_4 & 2) != 0)
}

/// What `read_arp` makes of the kernel's ARP table (`/proc/net/arp`), from its bytes: IP -> (MAC,
/// interface) of what answered (complete entries only), in the table's order. The bytes are read
/// as the Python's `open(…, encoding="ascii", errors="replace")` reads them: a U+FFFD for each byte
/// past 127, the lines ending at `\n`, `\r\n` or `\r`, the first one the heading. A flag that is no
/// number empties the whole table, as the Python's `ValueError` does.
pub fn parse_arp(table: &[u8]) -> IndexMap<String, (String, String)> {
    let ascii = |&b: &u8| {
        if b.is_ascii() {
            char::from(b)
        } else {
            '\u{fffd}'
        }
    };
    let text: String = table.iter().map(ascii).collect();
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = IndexMap::new();
    for line in text.split('\n').skip(1) {
        let cols: Vec<&str> = (line.split(py::py_isspace))
            .filter(|col| !col.is_empty())
            .collect();
        let [ip, _, flags, mac, _, iface, ..] = cols[..] else {
            continue;
        };
        let Some(complete) = flag_2(flags) else {
            return IndexMap::new();
        };
        if complete && !norm_mac(mac).trim_matches('0').is_empty() {
            out.insert(ip.to_owned(), (colon_mac(mac), iface.to_owned()));
        }
    }
    out
}
