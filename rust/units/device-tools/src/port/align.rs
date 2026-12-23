//! The antenna alignment: the signals of status.cgi, computed as the airOS 8 web's alignment tool
//! does (its status model and its AntennaAlignView), and its screen.

use airos_tui_core_config::port::config::{dict, int};
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Map, Value, json};

use super::value::{each, get, item, part, some};

/// dBm: above it the signal saturates the receiver.
pub const SIGNAL_OVERSATURATION_LIMIT: i64 = -25;
/// dB between the two chains: above it, too high.
pub const CHAIN_DIFF_LIMIT: i64 = 5;
/// The RSSI that fills a signal bar.
pub const RSSI_MAX: i64 = 36;

/// The columns of a bar.
const BAR: usize = 20;

/// How many bits a mask has.
fn bits(mask: &Value) -> Result<u32, String> {
    Ok(int(mask)?.unwrap_or(0).unsigned_abs().count_ones())
}

/// The signal of chains 0 and 1: chainrssi + (signal - rssi), `None` for a chain that is off (the
/// web's rssi_to_signal).
fn chains(entry: &Map<String, Value>, mask: &Value) -> Result<[Option<i64>; 2], String> {
    let (signal, rssi) = (int(get(entry, "signal"))?, int(get(entry, "rssi"))?);
    let chains = get(entry, "chainrssi").as_array();
    let (Some(signal), Some(rssi), Some(chains)) = (signal, rssi, chains) else {
        return Ok([None; 2]);
    };
    let (mut out, mask) = ([None; 2], int(mask)?.unwrap_or(0));
    for (i, out) in out.iter_mut().enumerate() {
        let value = chains.get(i).map_or(Ok(None), int)?;
        let on = mask & (1 << i) != 0;
        *out = value
            .filter(|_| on)
            .map(|value| value.saturating_add(signal).saturating_sub(rssi));
    }
    Ok(out)
}

/// What the screen shows of a side of the link.
fn side(entry: &Map<String, Value>, mask: &Value) -> Result<Value, String> {
    let (signal, rssi) = (int(get(entry, "signal"))?, int(get(entry, "rssi"))?);
    let chains = chains(entry, mask)?;
    let imbalance = match chains {
        [Some(a), Some(b)] if bits(mask)? >= 2 => a.saturating_sub(b).saturating_abs(),
        _ => 0,
    };
    let percent = |rssi: i64| rssi.saturating_mul(100).div_euclid(RSSI_MAX).clamp(0, 100);
    let noise = entry.get("noisefloor").unwrap_or(get(entry, "noisef"));
    Ok(json!({
        "signal": signal.filter(|&signal| signal < 0),
        "percent": rssi.map_or(0, percent),
        "chains": chains,
        "imbalance": imbalance,
        "imbalance_high": imbalance > CHAIN_DIFF_LIMIT,
        "saturated": signal.is_some_and(|n| n != 0 && n > SIGNAL_OVERSATURATION_LIMIT),
        "noise": int(noise)?,
    }))
}

/// The signals of the link to align: local and (airOS 8) remote, of the station with that MAC (the
/// first one if `None`). `None` if there is no link.
pub fn align_link(
    status: &Map<String, Value>,
    flavor: &str,
    mac: Option<&str>,
) -> Result<Option<Value>, String> {
    let empty = Map::new();
    let w = part(status, "wireless")?.unwrap_or(&empty);
    let text = |value: Option<&Value>| value.cloned().unwrap_or_else(|| "".into());
    let local = |entry| side(entry, get(w, "rx_chainmask"));
    if flavor != "v8" {
        // (airOS 6: status.cgi has only the local side)
        if int(get(w, "signal"))?.unwrap_or(0) == 0 {
            return Ok(None);
        }
        return Ok(Some(
            json!({"name": text(some(w, "essid")), "local": local(w)?, "remote": null,
                              "cinr": null}),
        ));
    }
    let stations = each(w, "sta")?;
    let mut stations = stations.iter().filter_map(|station| dict(station).ok());
    let wanted = |s: &&Map<String, Value>| mac.is_none_or(|mac| get(s, "mac") == mac);
    let Some(sta) = stations.find(wanted) else {
        return Ok(None);
    };
    let remote = part(sta, "remote")?;
    let name = remote.and_then(|remote| some(remote, "hostname"));
    let local = local(sta)?;
    let remote = remote.map(|remote| side(remote, get(remote, "rx_chainmask")));
    let remote = remote.transpose()?;
    let airmax = part(sta, "airmax")?.unwrap_or(&empty);
    let cinr = |key| Ok::<_, String>(part(airmax, key)?.map_or(&Value::Null, |of| get(of, "cinr")));
    Ok(Some(json!({
        "name": text(name.or(some(sta, "mac"))),
        "local": local,
        "remote": remote,
        "cinr": {"$tuple": [cinr("rx")?, cinr("tx")?]},
    })))
}

fn bar(percent: i64) -> String {
    let full = (percent as f64 * BAR as f64 / 100.0).round_ties_even();
    let full = (full as usize).min(BAR); // (`as` gives 0 for one under it)
    "█".repeat(full) + &"░".repeat(BAR - full)
}

fn dbm(value: Option<i64>) -> String {
    value
        .filter(|&value| value < 0)
        .map_or_else(|| "-".to_owned(), |value| format!("{value} dBm"))
}

/// What the web warns of a side: `label` is its name.
fn warnings(side: &Map<String, Value>, label: &str) -> Result<Vec<String>, String> {
    let warning = |text, limit: i64| {
        let values = [
            ("side", Arg::Str(label)),
            ("limit", Arg::Num(limit.to_string())),
        ];
        tr(text, &values)
    };
    let mut out = Vec::new();
    if py::truthy(item(side, "imbalance_high")?) {
        let text = n_(concat!(
            "{side}: the two chains differ by more than {limit} dB (cable, ",
            "connector or polarization).",
        ));
        out.push(warning(text, CHAIN_DIFF_LIMIT));
    }
    if py::truthy(item(side, "saturated")?) {
        let text = n_(concat!(
            "{side}: above {limit} dBm the signal saturates the receiver ",
            "(too close or too much power).",
        ));
        out.push(warning(text, SIGNAL_OVERSATURATION_LIMIT));
    }
    Ok(out)
}

/// The alignment screen: the signal of each side with its bar, the best one seen (`best` keeps it
/// between refreshes), each chain and the warnings of the web. `link` is what `align_link` gives.
pub fn align_text(
    link: Option<&Map<String, Value>>,
    best: &mut Map<String, Value>,
) -> Result<String, String> {
    let Some(link) = link else {
        let text = n_(concat!(
            "No link: the device is not connected (to an access point, or no station ",
            "is connected to it). The signal shows up as soon as there is one.",
        ));
        return Ok(tr(text, &[]));
    };
    let title = |name| tr("Link with {name}", &[("name", Arg::Str(&py::py_str(name)))]);
    let title = Some(item(link, "name")?)
        .filter(|name| py::truthy(name))
        .map(title);
    let mut lines = vec![title.unwrap_or_default(), String::new()];
    let local = dict(item(link, "local")?)?;
    let mut sides = vec![("local", tr("Local signal", &[]), local)];
    if py::truthy(item(link, "remote")?) {
        let remote = dict(item(link, "remote")?)?;
        sides.push(("remote", tr("Remote signal", &[]), remote));
    }
    let mut warns = Vec::new();
    for (key, label, side) in sides {
        let signal = item(side, "signal")?.as_i64();
        let seen = get(best, key).as_i64();
        if signal.is_some_and(|signal| seen.is_none_or(|seen| signal > seen)) {
            best.insert(key.to_owned(), signal.into());
        }
        let percent = item(side, "percent")?
            .as_i64()
            .filter(|_| signal.is_some_and(|n| n != 0));
        let highest = dbm(get(best, key).as_i64());
        let highest = tr("best {signal}", &[("signal", Arg::Str(&highest))]);
        let bar = bar(percent.unwrap_or(0));
        lines.push(format!("{label:<16}{:>9}  {bar}  {highest}", dbm(signal)));
        let chains = item(side, "chains")?
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        if chains.iter().any(|chain| !chain.is_null()) {
            let chains: Vec<String> = chains.iter().map(|chain| dbm(chain.as_i64())).collect();
            let difference = py::py_str(item(side, "imbalance")?);
            let values = [
                ("chains", Arg::Str(&chains.join(" / "))),
                ("diff", Arg::Num(difference)),
            ];
            let text = tr("chains 0 / 1: {chains} (difference {diff} dB)", &values);
            lines.push(format!("  {text}"));
        }
        warns.extend(warnings(side, &label)?);
    }
    let mut extra = Vec::new();
    let noise = item(local, "noise")?.as_i64().filter(|&noise| noise != 0);
    if noise.is_some() {
        extra.push(tr(
            "noise floor {noise}",
            &[("noise", Arg::Str(&dbm(noise)))],
        ));
    }
    // (a tuple, or none; 3 is what the web gives of no figure)
    let cinr = item(link, "cinr")?.get("$tuple").and_then(Value::as_array);
    let whole = |c: &&Value| matches!(py::kind(c), Kind::Int(_) | Kind::Bool(_)) && **c != 3;
    let cinr: Vec<&Value> = cinr.into_iter().flatten().filter(whole).collect();
    if let [rx, tx] = cinr[..] {
        let values = [
            ("rx", Arg::Num(py::py_str(rx))),
            ("tx", Arg::Num(py::py_str(tx))),
        ];
        extra.push(tr("CINR RX/TX {rx} / {tx} dB", &values));
    }
    if !extra.is_empty() {
        lines.extend([String::new(), extra.join(" · ")]);
    }
    if !warns.is_empty() {
        lines.push(String::new());
        lines.extend(warns.iter().map(|warning| format!("⚠ {warning}")));
    }
    Ok(lines.join("\n").trim_matches('\n').to_owned())
}
