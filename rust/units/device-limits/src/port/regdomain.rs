//! A country's channels, as each web reads them (`Channel`, `parse_regdomain_v8` and
//! `parse_regdomain_v6` of `airos_tui/device/limits.py`). None crosses the bridge, which carries no
//! `NamedTuple`: `tests/limits.rs` compares them with the Python's (AD-37).
//!
//! A channel's frequency, width or flags past 64 bits is its nearest end here, where the Python
//! keeps every digit (`docs/design.md`); its EIRP is read as `float()` reads it.

use airos_tui_core_config::port::config::{INT_RE, int, is_digits};
use airos_tui_core_config::port::py::{self, Kind};
use serde_json::{Map, Value};

/// One channel that a country allows.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    /// `A` (5 GHz), `G` (2.4 GHz), `AD` (60 GHz).
    pub band: String,
    /// Its width in MHz.
    pub bw: i64,
    /// Its control frequency (`radio.1.freq`).
    pub control: i64,
    /// Its center frequency (`radio.1.center.1.freq` on airOS 8).
    pub center: i64,
    /// The highest EIRP that the country allows, in dBm.
    pub eirp: f64,
    pub dfs: bool,
    /// airOS 6: the web offers it with "obey regulations" on.
    pub obey_ok: bool,
    /// airOS 6: the regdomain's flags (the extension channel above: `&3 == 3`, below: `&5 == 5`).
    pub ext: i64,
}

/// `_band_of`: the band of a center frequency.
pub fn band_of(center: i64) -> &'static str {
    if center > 50000 {
        "AD"
    } else if center > 4000 {
        "A"
    } else {
        "G"
    }
}

/// `float(v)`, or `None` where it raises the `TypeError` or `ValueError` that the Python's loop
/// catches. An int is rounded once, as Python's is; past a float's range it is Python's
/// `OverflowError`, which goes up.
fn float(v: &Value) -> Result<Option<f64>, String> {
    Ok(match py::kind(v) {
        Kind::Bool(b) => Some(f64::from(u8::from(b))),
        Kind::Int(digits) => match digits.parse::<f64>() {
            Ok(x) if x.is_finite() => Some(x),
            _ => return Err("OverflowError: int too large to convert to float".to_owned()),
        },
        Kind::Float(x) => Some(x),
        Kind::Str(text) => py::py_float(text),
        Kind::None | Kind::List(_) | Kind::Dict(_) => None,
    })
}

/// `text.split()`: the words between Python's white space.
fn words(text: &str) -> Vec<&str> {
    text.split(py::py_isspace)
        .filter(|w| !w.is_empty())
        .collect()
}

/// `int(p[i]) if len(p) > i and INT_RE.fullmatch(p[i]) else None`; `Err` where `int()` raises.
fn flag(p: &[&str], i: usize) -> Result<Option<i64>, String> {
    let word = p.get(i).filter(|word| INT_RE.is_match(word));
    word.map(|word| py::py_int(word)).transpose()
}

/// airOS 8's channels: `rd` from the login, or `data` from `/api/regdomain`, as objects or as text
/// lines. Only an `OverflowError` (`int()` of an infinity, `float()` of a huge int) goes up, as in
/// the Python.
pub fn parse_regdomain_v8(data: &Value) -> Result<Vec<Channel>, String> {
    let mut out = Vec::new();
    let Kind::List(items) = py::kind(data) else {
        return Ok(out);
    };
    for item in items {
        let found = match py::kind(item) {
            Kind::Dict(map) => from_object(map)?,
            Kind::Str(line) => from_line(line),
            _ => None,
        };
        out.extend(found);
    }
    Ok(out)
}

/// A channel of `/api/regdomain`'s objects; `None` where a key is missing or `int()` or `float()`
/// refuse its value.
fn from_object(item: &Map<String, Value>) -> Result<Option<Channel>, String> {
    let Some(control) = item.get("control").map_or(Ok(None), int)? else {
        return Ok(None);
    };
    let center = match item.get("center").filter(|center| py::truthy(center)) {
        Some(center) => int(center)?,
        None => Some(control),
    };
    let Some(center) = center else {
        return Ok(None);
    };
    let Some(bw) = item.get("bw").map_or(Ok(None), int)? else {
        return Ok(None);
    };
    let Some(eirp) = item.get("maxEirp").map_or(Ok(None), float)? else {
        return Ok(None);
    };
    let dfs = item.get("dfs").is_some_and(py::truthy);
    let band = band_of(center).to_owned();
    let (obey_ok, ext) = (true, 0);
    Ok(Some(Channel {
        band,
        bw,
        control,
        center,
        eirp,
        dfs,
        obey_ok,
        ext,
    }))
}

/// A channel of a text line: control, center, channel, mode, width, power and flags; `None` for a
/// line that is not one, or that `int()` or `float()` refuse.
fn from_line(line: &str) -> Option<Channel> {
    let p = words(line);
    if p.len() < 6 || !is_digits(p[0]) {
        return None;
    }
    let ext = flag(&p, 6).ok()?.unwrap_or(0);
    Some(Channel {
        band: p[3].to_uppercase(),
        bw: py::py_int(p[4]).ok()?,
        control: py::py_int(p[0]).ok()?,
        center: py::py_int(p[1]).ok()?,
        eirp: py::py_float(p[5])?,
        dfs: ext & 128 != 0,
        obey_ok: true,
        ext: 0,
    })
}

/// airOS 6's channels: the lines of `/regdomain_by_country.cgi`, the columns that its
/// `parse_full_regdomain` reads.
pub fn parse_regdomain_v6(lines: &Value) -> Vec<Channel> {
    let Kind::List(lines) = py::kind(lines) else {
        return Vec::new();
    };
    let channel = |line: &str| -> Option<Channel> {
        let p = words(line);
        if p.len() < 5 || !is_digits(p[0]) {
            return None;
        }
        let flags = flag(&p, 5).ok()?.unwrap_or(0);
        let obey_ok = flag(&p, 7).ok()?.is_none_or(|obey| obey != 0);
        let freq = py::py_int(p[0]).ok()?;
        Some(Channel {
            band: p[2].to_uppercase(),
            bw: py::py_int(p[3]).ok()?,
            control: freq,
            center: freq,
            eirp: py::py_float(p[4])?,
            dfs: flags & 9 == 9,
            obey_ok,
            ext: flags,
        })
    };
    lines
        .iter()
        .filter_map(Value::as_str)
        .filter_map(channel)
        .collect()
}
