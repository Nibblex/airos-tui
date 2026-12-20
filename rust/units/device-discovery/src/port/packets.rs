//! What the devices of the network say of themselves, as `discovery.py` reads it: Ubiquiti
//! discovery's answers and announcements (UDP 10001), and the CDP and LLDP frames of the link. Each
//! device is a dict with the Python's keys in its order (`device.rs`). A packet that is cut or
//! malformed gives what was read before the fault, or none, as in the Python; nothing here panics on
//! one.

use std::collections::BTreeSet;

use airos_tui_core_config::port::py::{self, Pattern};
use serde_json::{Value, json};

use super::bridge::{set, tuple};
use super::device::Device;

/// `CDP_MAC`, where CDP frames go.
const CDP_MAC: [u8; 6] = [0x01, 0x00, 0x0c, 0xcc, 0xcc, 0xcc];
/// `CDP_SNAP`: LLC and SNAP (Cisco's OUI, type 0x2000) before a CDP packet.
const CDP_SNAP: [u8; 8] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0x0c, 0x20, 0x00];
/// `ETH_P_LLDP`.
pub const ETH_P_LLDP: usize = 0x88CC;
/// `AIROS_FW_PREFIXES`: the airMAX firmwares with airOS 6 (XM, XW, TI) and airOS 8 (WA, XC, 2XC,
/// 2WA).
const AIROS_FW_PREFIXES: [&str; 7] = ["XM", "XW", "TI", "WA", "XC", "2XC", "2WA"];
static FIRMWARE: Pattern = Pattern::new(r"\A([0-9A-Za-z]+)\..*?[vV](\d+\.\d+(?:\.\d+)?)");

/// `_mac`: bytes as `68:D7:9A:98:FB:FF`.
pub fn mac(raw: &[u8]) -> String {
    let pairs: Vec<String> = raw.iter().map(|b| format!("{b:02X}")).collect();
    pairs.join(":")
}

/// `norm_mac`: `68:d7:9a:98:fb:ff` or `68D79A98FBFF` -> `68D79A98FBFF`; empty if it is no MAC.
pub fn norm_mac(mac: &str) -> String {
    let m: String = (mac.chars())
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if m.len() == 12 { m } else { String::new() }
}

/// `_colon_mac`: any form of a MAC -> `68:D7:9A:98:FB:FF`, as discovery shows them; empty if it is
/// none.
pub fn colon_mac(mac: &str) -> String {
    let m = norm_mac(mac);
    let pairs: Vec<String> = (m.as_bytes().chunks(2))
        .map(|pair| pair.iter().copied().map(char::from).collect())
        .collect();
    pairs.join(":")
}

/// `airos_version`: `WA.ar934x.v8.7.19.48279…` or `WA.V8.7.17` -> `8.7.19`; empty if it is not
/// airOS.
pub fn airos_version(fw: &str) -> String {
    let found = FIRMWARE.captures(fw).filter(|m| {
        let prefix = m[1].to_ascii_uppercase();
        AIROS_FW_PREFIXES.contains(&prefix.as_str())
    });
    found.map(|m| m[2].to_owned()).unwrap_or_default()
}

/// Whether an address can be used to get in: neither `0.0.0.0` nor a link-local one.
pub fn usable(ip: &str) -> bool {
    ip != "0.0.0.0" && !ip.starts_with("169.254.")
}

/// `data[start:end]`, as Python slices bytes: cut at their end, and empty past it.
fn cut(data: &[u8], start: usize, end: usize) -> &[u8] {
    let end = end.min(data.len());
    data.get(start.min(end)..end).unwrap_or_default()
}

/// `int.from_bytes(data, "big")`, for up to 4 bytes.
fn number(data: &[u8]) -> usize {
    data.iter().fold(0, |n, &b| (n << 8) | usize::from(b))
}

/// An IPv4 address's bytes as `".".join(map(str, data))`.
fn dotted(data: &[u8]) -> String {
    let parts: Vec<String> = data.iter().map(u8::to_string).collect();
    parts.join(".")
}

/// `_CONTROL`: what a terminal obeys (C0, DEL and C1), and the characters with no width of their own.
fn is_control(c: char) -> bool {
    matches!(c,
        '\0'..='\x1f' | '\x7f'..='\u{9f}' | '\u{ad}' | '\u{61c}' | '\u{180e}'
        | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
        | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

/// `_plain`: what a device says of itself, as it can be shown: each character of `is_control`, a
/// space, and then its white space stripped.
pub fn plain(text: &str) -> String {
    py::py_strip(&text.replace(is_control, " ")).to_owned()
}

/// `_text`: a field's text.
fn text(value: &[u8]) -> String {
    plain(&String::from_utf8_lossy(value))
}

/// A device as a packet tells it, before it is a dict.
#[derive(Default)]
struct Found {
    ip: String,
    src: String,
    mac: String,
    macs: BTreeSet<String>,
    addrs: Vec<String>,
    pairs: Vec<(String, String)>,
    hostname: String,
    model: String,
    platform: String,
    fw: String,
    version: String,
    essid: String,
    wmode: Option<u8>,
    uptime: Option<usize>,
    port: String,
    /// The protocol of a neighbor (CDP or LLDP), whose dict also has `port` and `protocols`.
    protocol: Option<&'static str>,
}

impl Found {
    /// `_neighbor`: a device heard through CDP or LLDP from the MAC `src`.
    fn neighbor(protocol: &'static str, src: &[u8]) -> Self {
        let mac = mac(src);
        Self {
            macs: BTreeSet::from([norm_mac(&mac)]),
            mac,
            protocol: Some(protocol),
            ..Self::default()
        }
    }

    /// `_finish_neighbor`: its address (the first usable one, or the first), its pairs and the
    /// airOS version of the first word of its description that names one.
    fn finish(mut self) -> Device {
        let first = self.addrs.iter().find(|ip| usable(ip));
        self.ip = (first.or(self.addrs.first()).cloned()).unwrap_or_default();
        self.pairs = (self.addrs.iter())
            .map(|ip| (self.mac.clone(), ip.clone()))
            .collect();
        let words = self.fw.split(py::py_isspace);
        self.version = (words.map(airos_version).find(|v| !v.is_empty())).unwrap_or_default();
        self.into_device()
    }

    /// The dict, with the Python's keys in its order.
    fn into_device(self) -> Device {
        let pairs = (self.pairs.into_iter())
            .map(|(mac, ip)| tuple(json!([mac, ip])))
            .collect();
        let mut device: Device = [
            ("ip", Value::from(self.ip)),
            ("src", self.src.into()),
            ("mac", self.mac.into()),
            ("macs", set(self.macs)),
            ("addrs", self.addrs.into()),
            ("pairs", Value::Array(pairs)),
            ("hostname", self.hostname.into()),
            ("model", self.model.into()),
            ("platform", self.platform.into()),
            ("fw", self.fw.into()),
            ("version", self.version.into()),
            ("essid", self.essid.into()),
            ("wmode", self.wmode.into()),
            ("uptime", self.uptime.into()),
            ("local", "".into()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
        if let Some(protocol) = self.protocol {
            device.insert("port".to_owned(), self.port.into());
            device.insert("protocols".to_owned(), json!([protocol]));
        }
        device
    }
}

/// `parse_discovery`: a Ubiquiti discovery v1 packet from `src`, `01 CC LL LL` (CC 00 answers the
/// query, 06 is a periodic announcement) and TLVs with a 1-byte type and a 2-byte length.
pub fn parse_discovery(data: &[u8], src: &str) -> Option<Device> {
    if !matches!(data, [1, 0x00 | 0x06, _, _, ..]) {
        return None;
    }
    let mut found = Found {
        ip: src.to_owned(),
        src: src.to_owned(),
        ..Found::default()
    };
    let mut off = 4;
    while off + 3 <= data.len() {
        let (kind, length) = (data[off], number(&data[off + 1..off + 3]));
        let value = cut(data, off + 3, off + 3 + length);
        off += 3 + length;
        if value.len() < length {
            break;
        }
        match (kind, value) {
            // (a MAC: 0x00 in announcements)
            (0x00 | 0x01, [_, _, _, _, _, _]) => {
                found.mac = mac(value);
                found.macs.insert(norm_mac(&found.mac));
            }
            // (the MAC and IPv4 address of each interface)
            (0x02, [a, b, c, d, e, f, ip @ ..]) if length == 10 => {
                let mac = mac(&[*a, *b, *c, *d, *e, *f]);
                found.macs.insert(norm_mac(&mac));
                found.addrs.push(dotted(ip));
                found.pairs.push((mac, dotted(ip)));
            }
            (0x03, _) => found.fw = text(value),
            (0x0A, [_, _, _, _]) => found.uptime = Some(number(value)),
            (0x0B, _) => found.hostname = text(value),
            (0x0C, _) => found.platform = text(value),
            (0x0D, _) => found.essid = text(value),
            (0x0E, [mode]) => found.wmode = Some(*mode),
            (0x14, _) => found.model = text(value),
            _ => {}
        }
    }
    let first = found.macs.first()?;
    if found.mac.is_empty() {
        found.mac = colon_mac(first);
    }
    if found.model.is_empty() {
        found.model.clone_from(&found.platform);
    }
    found.version = airos_version(&found.fw);
    let first_usable = found.addrs.iter().find(|ip| usable(ip));
    if !found.addrs.iter().any(|ip| ip == src)
        && let Some(ip) = first_usable
    {
        found.ip = ip.clone();
    }
    Some(found.into_device())
}

/// `parse_lldp`: an LLDPDU (IEEE 802.1AB) from the MAC `src`, TLVs with a 7-bit type and a 9-bit
/// length. None without the chassis, the port and the TTL that every LLDPDU has.
pub fn parse_lldp(data: &[u8], src: &[u8]) -> Option<Device> {
    let mut found = Found::neighbor("lldp", src);
    let (mut seen, mut off) = (BTreeSet::new(), 0);
    while off + 2 <= data.len() {
        let head = number(&data[off..off + 2]);
        let (kind, length) = (head >> 9, head & 0x1FF);
        let value = cut(data, off + 2, off + 2 + length);
        off += 2 + length;
        if kind == 0 || value.len() < length {
            break;
        }
        seen.insert(kind);
        match (kind, value) {
            // (the chassis: a MAC, or an IPv4 address)
            (1, [4, chassis @ ..]) if value.len() == 7 => {
                found.mac = mac(chassis);
                found.macs.insert(norm_mac(&found.mac));
            }
            (1, [5, 1, ip @ ..]) if value.len() == 6 => found.addrs.push(dotted(ip)),
            (2, [subtype, port @ ..]) => {
                found.port = if *subtype == 3 && value.len() == 7 {
                    mac(port)
                } else {
                    text(port)
                };
            }
            (5, _) => found.hostname = text(value),
            // (the system's description)
            (6, _) => found.fw = text(value),
            // (a management IPv4 address)
            (8, [5, 1, a, b, c, d, ..]) => {
                let ip = dotted(&[*a, *b, *c, *d]);
                if !found.addrs.contains(&ip) {
                    found.addrs.push(ip);
                }
            }
            _ => {}
        }
    }
    [1, 2, 3]
        .iter()
        .all(|kind| seen.contains(kind))
        .then(|| found.finish())
}

/// `_cdp_addresses`: CDP's list of addresses, a count and then each one's protocol type, protocol,
/// length and address. Its IPv4 ones.
fn cdp_addresses(value: &[u8]) -> Vec<String> {
    let (mut out, mut off) = (Vec::new(), 4);
    let count = if value.len() >= 4 {
        number(&value[..4])
    } else {
        0
    };
    // (each one moves `off` 4 bytes at least, so a count past the value ends at its end)
    for _ in 0..count {
        if off + 2 > value.len() {
            break;
        }
        let (ptype, plen) = (value[off], usize::from(value[off + 1]));
        let proto = cut(value, off + 2, off + 2 + plen);
        off += 2 + plen;
        if off + 2 > value.len() {
            break;
        }
        let alen = number(&value[off..off + 2]);
        let addr = cut(value, off + 2, off + 2 + alen);
        off += 2 + alen;
        // (NLPID's IPv4)
        if ptype == 1 && proto == [0xcc] && addr.len() == 4 {
            out.push(dotted(addr));
        }
    }
    out
}

/// `parse_cdp`: a CDP packet after LLC and SNAP, from the MAC `src`: version, TTL, checksum and
/// TLVs (a type, and a length that counts their head).
pub fn parse_cdp(data: &[u8], src: &[u8]) -> Option<Device> {
    if !matches!(data, [1 | 2, _, _, _, ..]) {
        return None;
    }
    let (mut found, mut off) = (Found::neighbor("cdp", src), 4);
    while off + 4 <= data.len() {
        let kind = number(&data[off..off + 2]);
        let length = number(&data[off + 2..off + 4]);
        if length < 4 || off + length > data.len() {
            break;
        }
        let value = &data[off + 4..off + length];
        off += length;
        match kind {
            // (its device ID)
            0x0001 => found.hostname = text(value),
            // (its addresses, and its management ones: each list against those before it)
            0x0002 | 0x0016 => {
                let new: Vec<String> = (cdp_addresses(value).into_iter())
                    .filter(|ip| !found.addrs.contains(ip))
                    .collect();
                found.addrs.extend(new);
            }
            0x0003 => found.port = text(value),
            // (its software's version)
            0x0005 => found.fw = text(value),
            // (its platform)
            0x0006 => found.model = text(value),
            _ => {}
        }
    }
    Some(found.finish())
}

/// `parse_neighbor_frame`: a CDP or LLDP Ethernet frame, with or without an 802.1Q tag; None for
/// any other.
pub fn parse_neighbor_frame(frame: &[u8]) -> Option<Device> {
    if frame.len() < 14 {
        return None;
    }
    let (dst, src) = (&frame[..6], &frame[6..12]);
    let (mut etype, mut off) = (number(&frame[12..14]), 14);
    if etype == 0x8100 && frame.len() >= 18 {
        (etype, off) = (number(&frame[16..18]), 18);
    }
    if etype == ETH_P_LLDP {
        return parse_lldp(&frame[off..], src);
    }
    if etype <= 1500 && dst == CDP_MAC && cut(frame, off, off + 8) == CDP_SNAP {
        return parse_cdp(cut(frame, off + 8, off + etype), src);
    }
    None
}
