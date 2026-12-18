//! What discovery shows of the devices it found (`discovery.py`): a device's line in a list, what a
//! list's mark means, everything a device tells without a login, the table and the JSON of
//! `--discover`.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::fmt_countdown;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Map, Value, json};

use super::bridge::{items, list, truthy, tuple, type_name, unpack, unpack_error};
use super::device::{Device, PROTOCOL_NAMES, get, inner, protocols, text, web_says};
use super::packets::usable;

/// `SETUP_MARK`: what marks, in a list, a device that waits for its first setup or keeps its
/// factory password.
pub const SETUP_MARK: &str = "⚠";

/// `DISCOVERY_WMODES`: the wireless modes that the discovery tool of both webs tells apart
/// (`decodeWmode`), with the short name and the long one.
const DISCOVERY_WMODES: [(f64, &str, &str); 2] =
    [(2.0, "STA", n_("station")), (3.0, "AP", n_("access point"))];

/// The type that keeps `v` from being a dict's key: a list, a set or a dict, also inside a tuple;
/// `None` for a value that hashes.
fn unhashable(v: &Value) -> Option<&'static str> {
    if let Value::Object(map) = v
        && map.len() == 1
        && map.contains_key("$bytes")
    {
        return None;
    }
    match type_name(v) {
        "tuple" => items(v)?.iter().find_map(unhashable),
        name @ ("list" | "set" | "dict") => Some(name),
        _ => None,
    }
}

/// `DISCOVERY_WMODES.get(wmode)`, which looks the number up by Python's equality (2.0 is 2), and
/// raises Python's `TypeError` for a value that does not hash.
fn wmode(v: &Value) -> Result<Option<(&'static str, &'static str)>, String> {
    if let Some(inner) = unhashable(v) {
        let outer = type_name(v);
        let message = format!("cannot use '{outer}' as a dict key (unhashable type: '{inner}')");
        return Err(format!("TypeError: {message}"));
    }
    let Some(n) = v.as_f64() else {
        return Ok(None);
    };
    let found = DISCOVERY_WMODES.iter().find(|(mode, _, _)| *mode == n);
    Ok(found.map(|(_, short, long)| (*short, *long)))
}

/// The value of a text that Python joins or formats as one: `str()` of it, and it has to be a text.
fn as_text(v: &Value) -> Result<String, String> {
    match v {
        Value::String(text) => Ok(text.clone()),
        _ => Err(format!("TypeError: {} is no text", py::py_repr(v))),
    }
}

/// `protocols_label`: who found it, as the lists name them (its web with its scheme and port).
pub fn protocols_label(d: &Device) -> Result<String, String> {
    let web = d.get("web").filter(|web| truthy(web));
    let mut labels = Vec::new();
    for p in protocols(d)? {
        if let (Some(web), Some("web")) = (web, p.as_str()) {
            let web = super::device::dict(web)?;
            let (scheme, port) = (get(web, "scheme")?, get(web, "port")?);
            labels.push(format!("web {}:{}", py::py_str(scheme), py::py_str(port)));
            continue;
        }
        let name = PROTOCOL_NAMES.iter().find(|(key, _)| p == *key);
        let name = name.ok_or_else(|| format!("KeyError: {}", py::py_repr(&p)))?;
        labels.push(name.1.to_owned());
    }
    Ok(labels.join(", "))
}

/// `_announced`: whether it announced itself (Ubiquiti discovery, CDP or LLDP), rather than only
/// being found by the active search.
fn announced(d: &Device) -> Result<bool, String> {
    let protocols = protocols(d)?;
    Ok(["ubnt", "cdp", "lldp"]
        .iter()
        .any(|announcer| protocols.iter().any(|p| p == announcer)))
}

/// `_fw_label`: its airOS, the version it announces, or 6 or 8 as its web answers.
fn fw_label(d: &Device) -> Result<String, String> {
    let version = get(d, "version")?;
    let label = if truthy(version) {
        py::py_str(version)
    } else {
        let airos = inner(d, "web")?.and_then(|web| web.get("airos"));
        let airos = airos.filter(|airos| truthy(airos));
        airos.map_or_else(|| "?".to_owned(), py::py_str)
    };
    Ok(format!("airOS {label}"))
}

/// `_setup_warning`: airOS 8's state before its login, as its web reads it: what it still lacks.
pub fn setup_warning(d: &Device) -> Result<String, String> {
    if web_says(d, "first_setup")? {
        return Ok(tr("waiting for its first setup", &[]));
    }
    if web_says(d, "factory_password")? {
        return Ok(tr("factory password", &[]));
    }
    Ok(String::new())
}

/// `discovery_line`: a device's line in a list, what it is and, at its end, what airOS 8 still
/// lacks before its login. `marked`: that as `SETUP_MARK` after its IP instead, where a narrow
/// window does not cut it off (see `setup_legend`).
pub fn discovery_line(d: &Device, marked: bool) -> Result<String, String> {
    let announced = announced(d)?;
    let hostname = get(d, "hostname")?;
    let name = if truthy(hostname) {
        as_text(hostname)?
    } else {
        let mac = if announced {
            None
        } else {
            Some(get(d, "mac")?)
        };
        match mac.filter(|mac| truthy(mac)) {
            Some(mac) => as_text(mac)?,
            None => tr("(no name)", &[]),
        }
    };
    let mut parts = vec![name];
    let model = get(d, "model")?;
    if announced || truthy(model) {
        parts.push(match truthy(model) {
            true => as_text(model)?,
            false => "?".to_owned(),
        });
    }
    if let Some((short, _)) = wmode(get(d, "wmode")?)? {
        parts.push(short.to_owned());
    }
    let warning = setup_warning(d)?;
    if marked {
        let mark = if warning.is_empty() { " " } else { SETUP_MARK };
        let head = format!("{:<15} {mark} ", text(d, "ip")?);
        parts.push(fw_label(d)?);
        return Ok(head + &parts.join(" · "));
    }
    parts.push(fw_label(d)?);
    if !warning.is_empty() {
        parts.push(warning);
    }
    Ok(format!("{:<15} ", text(d, "ip")?) + &parts.join(" · "))
}

/// `setup_legend`: what `SETUP_MARK` means in a list of these devices, to add to its text (empty if
/// none has it): which of the two it is, when they all have the same one.
pub fn setup_legend(found: &[Device]) -> Result<String, String> {
    let mut kinds = BTreeSet::new();
    for d in found {
        if !setup_warning(d)?.is_empty() {
            kinds.insert(web_says(d, "first_setup")?);
        }
    }
    let legend = match (kinds.contains(&true), kinds.contains(&false)) {
        (false, false) => return Ok(String::new()),
        (true, false) => tr("⚠ = it waits for its first setup.", &[]),
        (false, true) => tr("⚠ = it keeps the factory password.", &[]),
        (true, true) => tr(
            concat!(
                "⚠ = it waits for its first setup or keeps the factory password (its ",
                "data say which)."
            ),
            &[],
        ),
    };
    Ok(format!("\n{legend}"))
}

/// `_suggest_ip`: an IP of the same /24 as `ip` to put on this computer (.100, or .101).
fn suggest_ip(ip: &str) -> Result<String, String> {
    let parts: Vec<&str> = ip.split('.').collect();
    let [a, b, c, last] = parts[..] else {
        return Err(unpack_error(4, parts.len()));
    };
    let host = if last == "100" { 101 } else { 100 };
    Ok(format!("{a}.{b}.{c}.{host}"))
}

/// A text, and after it what `extra` makes of a value of `d` when that is truthy.
fn with(
    base: &str,
    d: &Device,
    key: &str,
    extra: impl Fn(&str) -> String,
) -> Result<String, String> {
    let value = get(d, key)?;
    let more = if truthy(value) {
        extra(&py::py_str(value))
    } else {
        String::new()
    };
    Ok(format!("{base}{more}"))
}

/// `format_discovered`: everything the device announces, or its web answers, without logging into
/// it.
pub fn format_discovered(d: &Device) -> Result<String, String> {
    let web = d.get("web").filter(|web| truthy(web));
    let mode = wmode(get(d, "wmode")?)?.map_or_else(String::new, |(_, long)| tr(long, &[]));
    let shown = |v: &Value| truthy(v).then(|| py::py_str(v));
    let filled = |text: String| Some(text).filter(|text| !text.is_empty());
    let hostname = shown(get(d, "hostname")?);
    let model = text(d, "model")?;
    let platform = get(d, "platform")?;
    let model = match truthy(platform) && platform.as_str() != Some(model) {
        true => format!("{model} ({})", py::py_str(platform)),
        false => model.to_owned(),
    };
    let fw = with(text(d, "fw")?, d, "version", |v| format!(" (airOS {v})"))?;
    let mode = with(&mode, d, "essid", |essid| format!(", SSID {essid}"))?;
    let uptime = get(d, "uptime")?;
    let uptime = if uptime.is_null() {
        String::new()
    } else {
        fmt_countdown(uptime)?
    };
    let mut rows = vec![
        (n_("Name"), hostname),
        (n_("Model"), filled(model)),
        ("Firmware", filled(fw)),
        (n_("Mode"), filled(mode)),
        (n_("Up for"), filled(uptime)),
        ("MAC", shown(get(d, "mac")?)),
    ];
    if let Some(web) = web {
        let web = super::device::dict(web)?;
        rows.push(("Web", shown(get(web, "url")?)));
    }
    let mut out: Vec<String> = (rows.into_iter())
        .filter_map(|(label, value)| Some(format!("{:<17}{}", tr(label, &[]), value?)))
        .collect();
    let pairs = get(d, "pairs")?;
    let pairs = match truthy(pairs) {
        true => list(pairs)?,
        false => vec![tuple(json!([get(d, "mac")?, get(d, "ip")?]))],
    };
    for (i, pair) in pairs.iter().enumerate() {
        let [mac, ip] = unpack::<2>(pair)?;
        let label = if i == 0 {
            tr("Addresses", &[])
        } else {
            String::new()
        };
        let mut line = format!("{label:<17}{}", py::py_str(ip));
        if truthy(mac) {
            line += &format!(" ({})", py::py_str(mac));
        }
        out.push(line);
    }
    let src = get(d, "src")?;
    if !list(get(d, "addrs")?)?.contains(src) && src != get(d, "ip")? {
        out.push(format!(
            "{:<17}{}",
            tr("Replied from", &[]),
            py::py_str(src)
        ));
    }
    out.push(String::new());
    out.extend(notes(d, web)?);
    Ok(out.join("\n"))
}

/// The notes at the end of `format_discovered`: what its web still waits for, and how to get in.
fn notes(d: &Device, web: Option<&Value>) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    if let Some(web) = web {
        let web = super::device::dict(web)?;
        if truthy(get(web, "first_setup")?) {
            notes.push(tr(
                concat!(
                    "It waits for its first setup (country, language and its terms, and the ",
                    "administrator): connecting to it does it, as its web does."
                ),
                &[],
            ));
        } else if truthy(get(web, "factory_password")?) {
            notes.push(tr(
                concat!(
                    "It still has the factory user and password: connecting to it asks for ",
                    "new ones, as its web does."
                ),
                &[],
            ));
        }
    }
    let ip = text(d, "ip")?;
    if ip.is_empty() || !usable(ip) {
        notes.push(tr(
            concat!(
                "It has no usable IP: get in through the automatic IP 169.254.x.x ",
                "or set one up from the web."
            ),
            &[],
        ));
        return Ok(notes);
    }
    let local = get(d, "local")?;
    if truthy(local) {
        let message = "It is on the network of your interface {iface}: you can connect.";
        notes.push(tr(message, &[("iface", Arg::Str(&py::py_str(local)))]));
    } else if web.is_none() {
        let suggest = suggest_ip(ip)?;
        let values = [("ip", Arg::Str(ip)), ("suggest", Arg::Str(&suggest))];
        let message = concat!(
            "None of your interfaces is on the network of {ip}. If it is on your ",
            "same cable, add an IP of its network to that interface (for example ",
            "{suggest}/24) to be able to get in."
        );
        notes.push(tr(message, &values));
    } else {
        notes.push(tr(
            "Its web answers from this computer: you can connect.",
            &[],
        ));
    }
    Ok(notes)
}

/// `discovery_json`: a device as `--discover --json` writes it.
pub fn discovery_json(d: &Device) -> Result<Value, String> {
    let wmode = get(d, "wmode")?;
    let mode = self::wmode(wmode)?.map(|(short, _)| short.to_lowercase());
    let field = |key: &str| get(d, key).cloned();
    let entries = [
        ("ip", field("ip")?),
        ("mac", field("mac")?),
        ("hostname", field("hostname")?),
        ("model", field("model")?),
        ("platform", field("platform")?),
        ("firmware", field("fw")?),
        ("airos", field("version")?),
        ("mode", json!(mode)),
        ("wmode", wmode.clone()),
        ("essid", field("essid")?),
        ("uptime", field("uptime")?),
        ("interface", field("local")?),
        ("addresses", addresses(d)?),
        ("port", d.get("port").cloned().unwrap_or_else(|| json!(""))),
        ("protocols", Value::Array(protocols(d)?)),
        ("web", web_json(d)?),
    ];
    let entries = entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value));
    Ok(Value::Object(entries.collect()))
}

/// The JSON's `addresses`: each pair as `{"mac": …, "ip": …}`.
fn addresses(d: &Device) -> Result<Value, String> {
    let mut out = Vec::new();
    for pair in list(get(d, "pairs")?)? {
        let [mac, ip] = unpack::<2>(&pair)?;
        out.push(json!({"mac": mac, "ip": ip}));
    }
    Ok(Value::Array(out))
}

/// The JSON's `web`: what its web answered, or `null`.
fn web_json(d: &Device) -> Result<Value, String> {
    let Some(web) = d.get("web").filter(|web| truthy(web)) else {
        return Ok(Value::Null);
    };
    let web = super::device::dict(web)?;
    let mut out = Map::new();
    for key in ["url", "airos", "model", "first_setup", "factory_password"] {
        out.insert(key.to_owned(), get(web, key)?.clone());
    }
    Ok(Value::Object(out))
}

/// `discovery_table`: the list of `--discover`, a column for each field, 32 chars at most.
pub fn discovery_table(found: &[Device]) -> Result<String, String> {
    let head = [
        "IP".to_owned(),
        "MAC".to_owned(),
        tr("Name", &[]),
        tr("Model", &[]),
        tr("Mode", &[]),
        "SSID".to_owned(),
        "Firmware".to_owned(),
        tr("Uptime", &[]),
        tr("Found by", &[]),
    ];
    let mut rows = vec![head];
    for d in found {
        let uptime = |d: &Device| -> Result<String, String> {
            let uptime = get(d, "uptime")?;
            if uptime.is_null() {
                Ok(String::new())
            } else {
                fmt_countdown(uptime)
            }
        };
        let mode = |d: &Device| -> Result<String, String> {
            Ok(wmode(get(d, "wmode")?)?
                .map_or("-", |(short, _)| short)
                .to_owned())
        };
        rows.push([
            py::py_str(get(d, "ip")?),
            py::py_str(get(d, "mac")?),
            py::py_str(get(d, "hostname")?),
            py::py_str(get(d, "model")?),
            mode(d)?,
            py::py_str(get(d, "essid")?),
            fw_label(d)?,
            uptime(d)?,
            protocols_label(d)?,
        ]);
    }
    let width = |i: usize| {
        let widest = rows.iter().map(|row| row[i].chars().count()).max();
        widest.unwrap_or_default().min(32)
    };
    let widths: Vec<usize> = (0..9).map(width).collect();
    let line = |row: &[String; 9]| {
        let cells: Vec<String> = (row.iter().zip(&widths))
            .map(|(cell, &w)| format!("{:<w$}", cell.chars().take(w).collect::<String>()))
            .collect();
        cells.join("  ").trim_end_matches(py::py_isspace).to_owned()
    };
    let lines: Vec<String> = rows.iter().map(line).collect();
    Ok(lines.join("\n"))
}
