//! The devices that discovery finds, as `discovery.py`'s dicts: their keys in the Python's order,
//! their MACs a set and their address pairs tuples (`bridge.rs`). What the active search found,
//! and the merges of what each protocol found into one entry a device. A key that is missing is the
//! Python's `KeyError`; a value of another kind than the program gives is an error of the port's
//! own.

use std::collections::BTreeSet;

use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value, json};

use super::bridge::{self, list, set, truthy, tuple, type_name};
use super::packets::{norm_mac, plain};
use super::plans::{IpKey, ip_key};

/// A device, as the Python's dict.
pub type Device = Map<String, Value>;

/// `PROTOCOL_NAMES`: each protocol that finds a device, in the lists' order, and its name.
pub const PROTOCOL_NAMES: [(&str, &str); 5] = [
    ("ubnt", "Ubiquiti"),
    ("cdp", "CDP"),
    ("lldp", "LLDP"),
    ("web", "web"),
    ("arp", "ARP"),
];

/// A dict of the bridge: a device, or a device's web.
pub fn dict(v: &Value) -> Result<&Device, String> {
    match v {
        Value::Object(map) if bridge::items(v).is_none() => Ok(map),
        _ => Err(format!("TypeError: a dict, not {}", type_name(v))),
    }
}

/// The bridge's devices, as dicts.
pub fn devices(found: Vec<Value>) -> Result<Vec<Device>, String> {
    found.into_iter().map(device).collect()
}

/// The bridge's device, as a dict.
pub fn device(v: Value) -> Result<Device, String> {
    dict(&v)?;
    match v {
        Value::Object(map) => Ok(map),
        other => Err(format!("TypeError: a dict, not {}", type_name(&other))),
    }
}

/// `d[key]`.
pub fn get<'a>(d: &'a Device, key: &str) -> Result<&'a Value, String> {
    d.get(key).ok_or_else(|| format!("KeyError: {}", repr(key)))
}

/// `d[key]`, a text.
pub fn text<'a>(d: &'a Device, key: &str) -> Result<&'a str, String> {
    let v = get(d, key)?;
    v.as_str()
        .ok_or_else(|| format!("TypeError: {key} is {}", type_name(v)))
}

/// `d.get(key) or {}`, a dict inside: the device's web, if it has one.
pub fn inner<'a>(d: &'a Device, key: &str) -> Result<Option<&'a Device>, String> {
    match d.get(key) {
        Some(v) if truthy(v) => dict(v).map(Some),
        _ => Ok(None),
    }
}

/// Whether the web of `d` says `key`: `(d.get("web") or {}).get(key)`.
pub fn web_says(d: &Device, key: &str) -> Result<bool, String> {
    Ok(inner(d, "web")?
        .and_then(|web| web.get(key))
        .is_some_and(truthy))
}

/// `d.get("protocols") or ["ubnt"]`, as a list.
pub fn protocols(d: &Device) -> Result<Vec<Value>, String> {
    match d.get("protocols") {
        Some(found) if truthy(found) => list(found),
        _ => Ok(vec![json!("ubnt")]),
    }
}

/// `is_airos`: whether it is an airOS antenna (6 or 8), by the firmware it announces or by what its
/// web answers: the only devices the lists show.
pub fn is_airos(d: &Device) -> Result<bool, String> {
    Ok(d.get("version").is_some_and(truthy) || web_says(d, "airos")?)
}

/// `_active_entry`: an antenna that the active search found, as discovery's answers are, with the
/// protocols `web` and, when ARP gave its MAC, `arp`.
pub fn active_entry(ip: &str, iface: &str, web: &Value, arp_mac: &str) -> Result<Device, String> {
    let mut web = dict(web)?.clone();
    let model = plain(text(&web, "model")?);
    web.insert("model".to_owned(), json!(model));
    let found = get(&web, "mac")?;
    let mac = match found {
        _ if !truthy(found) => arp_mac,
        Value::String(mac) => mac.as_str(),
        _ => return Err(format!("TypeError: mac is {}", type_name(found))),
    };
    let macs = [norm_mac(mac), norm_mac(arp_mac)];
    let macs: BTreeSet<String> = macs.into_iter().filter(|m| !m.is_empty()).collect();
    let paired = if arp_mac.is_empty() { mac } else { arp_mac };
    let pairs = if mac.is_empty() {
        vec![]
    } else {
        vec![tuple(json!([paired, ip]))]
    };
    let mut protocols = vec!["web"];
    if !arp_mac.is_empty() {
        protocols.push("arp");
    }
    let entries = [
        ("ip", json!(ip)),
        ("src", json!(ip)),
        ("mac", json!(mac)),
        ("macs", set(macs)),
        ("addrs", json!([ip])),
        ("pairs", Value::Array(pairs)),
        ("hostname", json!("")),
        ("model", json!(model)),
        ("platform", json!("")),
        ("fw", json!("")),
        ("version", json!("")),
        ("essid", json!("")),
        ("wmode", Value::Null),
        ("uptime", Value::Null),
        ("local", json!(iface)),
        ("port", json!("")),
        ("protocols", json!(protocols)),
        ("web", Value::Object(web.clone())),
    ];
    let entries = entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value));
    Ok(entries.collect())
}

/// What the merges start from: a copy of each device found, with its protocols in a list of its
/// own (`dict(d, protocols=list(d.get("protocols") or ["ubnt"]))`).
fn start(found: &[Device]) -> Result<Vec<Device>, String> {
    let copy = |d: &Device| -> Result<Device, String> {
        let mut d = d.clone();
        d.insert("protocols".to_owned(), Value::Array(protocols(&d)?));
        Ok(d)
    };
    found.iter().map(copy).collect()
}

/// A device that no other was: `dict(new, protocols=list(new["protocols"]), addrs=list(new["addrs"]))`.
fn fresh(new: &Device) -> Result<Device, String> {
    let protocols = list(get(new, "protocols")?)?;
    let addrs = list(get(new, "addrs")?)?;
    let mut d = new.clone();
    d.insert("protocols".to_owned(), Value::Array(protocols));
    d.insert("addrs".to_owned(), Value::Array(addrs));
    Ok(d)
}

/// The first device of `out` that shares a MAC with `new`: two at one address, as two antennas
/// just out of the box, are two.
fn same_mac(out: &[Device], new: &Device) -> Result<Option<usize>, String> {
    for (i, d) in out.iter().enumerate() {
        let mine = bridge::texts(get(d, "macs")?)?;
        if !mine.is_disjoint(&bridge::texts(get(new, "macs")?)?) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// The values of `key` in `new` that `same` lacks, in order: each one against what `same` had.
fn missing(same: &Device, new: &Device, key: &str) -> Result<Vec<Value>, String> {
    let had = list(get(same, key)?)?;
    let more = list(get(new, key)?)?;
    Ok(more.into_iter().filter(|v| !had.contains(v)).collect())
}

/// What `same` and `new` both say: their protocols (`same["protocols"] += …`) and their MACs.
fn join(same: &mut Device, new: &Device) -> Result<(), String> {
    let more = missing(same, new, "protocols")?;
    if let Some(Value::Array(protocols)) = same.get_mut("protocols") {
        protocols.extend(more);
    }
    let macs = bridge::texts(get(same, "macs")?)?;
    let macs = &macs | &bridge::texts(get(new, "macs")?)?;
    same.insert("macs".to_owned(), set(macs));
    Ok(())
}

/// `if not same.get(key) and new.get(key): same[key] = new[key]`, for each key.
fn fill(same: &mut Device, new: &Device, keys: &[&str]) {
    for &key in keys {
        let given = new.get(key).filter(|v| truthy(v));
        if let Some(value) = given.filter(|_| !same.get(key).is_some_and(truthy)) {
            same.insert(key.to_owned(), value.clone());
        }
    }
}

/// `same["pairs"] = [(same["mac"], ip) for ip in same["addrs"]]`.
fn pair(same: &mut Device) -> Result<(), String> {
    let mac = get(same, "mac")?;
    let addrs = list(get(same, "addrs")?)?;
    let pairs = (addrs.into_iter())
        .map(|ip| tuple(json!([mac, ip])))
        .collect();
    same.insert("pairs".to_owned(), Value::Array(pairs));
    Ok(())
}

/// Each device's protocols in the lists' order (`.sort(key=list(PROTOCOL_NAMES).index)`), and the
/// devices by address (those with none last) and MAC.
fn sorted(mut out: Vec<Device>) -> Result<Vec<Device>, String> {
    let not_listed = || "ValueError: list.index(x): x not in list".to_owned();
    let mut keys = Vec::with_capacity(out.len());
    for d in &mut out {
        if let Some(Value::Array(protocols)) = d.get_mut("protocols") {
            let mut order = Vec::with_capacity(protocols.len());
            for p in protocols.drain(..) {
                let index = PROTOCOL_NAMES.iter().position(|(key, _)| p == *key);
                order.push((index.ok_or_else(not_listed)?, p));
            }
            order.sort_by_key(|(index, _)| *index);
            protocols.extend(order.into_iter().map(|(_, p)| p));
        }
    }
    for d in &out {
        let ip = text(d, "ip")?;
        let ip = if ip.is_empty() {
            IpKey::Empty
        } else {
            ip_key(ip)
        };
        keys.push((ip, text(d, "mac")?.to_owned()));
    }
    let mut keyed: Vec<_> = keys.into_iter().zip(out).collect();
    keyed.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(keyed.into_iter().map(|(_, d)| d).collect())
}

/// `merge_neighbors`: the answers of Ubiquiti discovery plus what CDP and LLDP announced, each
/// device once (the same MAC, or else an address), with every protocol that found it.
pub fn merge_neighbors(found: &[Device], heard: &[Device]) -> Result<Vec<Device>, String> {
    let mut out = start(found)?;
    for h in heard {
        let index = match same_mac(&out, h)? {
            Some(i) => Some(i),
            None => same_address(&out, h)?,
        };
        let Some(i) = index else {
            out.push(fresh(h)?);
            continue;
        };
        let same = &mut out[i];
        join(same, h)?;
        let more = missing(same, h, "addrs")?;
        let mut addrs = list(get(same, "addrs")?)?;
        addrs.extend(more);
        same.insert("addrs".to_owned(), Value::Array(addrs));
        let keys = ["ip", "hostname", "model", "fw", "version", "port", "local"];
        fill(same, h, &keys);
        if !truthy(get(same, "pairs")?) {
            pair(same)?;
        }
    }
    sorted(out)
}

/// The first device of `out` with an address that `new` announces: `set(new["addrs"]) &
/// (set(d["addrs"]) | {d["ip"]})`.
fn same_address(out: &[Device], new: &Device) -> Result<Option<usize>, String> {
    for (i, d) in out.iter().enumerate() {
        let announced = list(get(new, "addrs")?)?;
        let mut mine = list(get(d, "addrs")?)?;
        mine.push(get(d, "ip")?.clone());
        if announced.iter().any(|ip| mine.contains(ip)) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// `merge_active`: the devices that discovery found plus the antennas that the active search did,
/// each device once (the same MAC, or else its address), with every protocol that found it and its
/// web.
pub fn merge_active(found: &[Device], active: &[Device]) -> Result<Vec<Device>, String> {
    let mut out = start(found)?;
    for a in active {
        let index = match same_mac(&out, a)? {
            Some(i) => Some(i),
            None => same_ip(&out, a)?,
        };
        let Some(i) = index else {
            out.push(fresh(a)?);
            continue;
        };
        let same = &mut out[i];
        join(same, a)?;
        same.insert("web".to_owned(), get(a, "web")?.clone());
        fill(same, a, &["mac", "model", "local"]);
        if !truthy(get(same, "pairs")?) && truthy(get(same, "mac")?) {
            pair(same)?;
        }
    }
    sorted(out)
}

/// The first device of `out` that has the address of `new`: `new["ip"] in {*d["addrs"], d["ip"],
/// d["src"]}`.
fn same_ip(out: &[Device], new: &Device) -> Result<Option<usize>, String> {
    for (i, d) in out.iter().enumerate() {
        let ip = get(new, "ip")?;
        let mut mine = list(get(d, "addrs")?)?;
        mine.extend([get(d, "ip")?.clone(), get(d, "src")?.clone()]);
        if mine.contains(ip) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}
