//! Each station as data, and as it crosses the bridge.

use std::collections::BTreeMap;

use airos_tui_core_config::port::config::{dict, int};
use airos_tui_core_config::port::py;
use airos_tui_device_firmware::port::firmware::fmt_version;
use airos_tui_device_status::port::num::Num;
use airos_tui_device_status::port::other_end::{Panel, is_ptmp_ap, remote_rows};
use airos_tui_device_status::port::rows::Row;
use airos_tui_device_status::port::value::{Fields, each, get, item, part, text};
use serde_json::{Value, json};

use super::formats::{airtime, link_potential, mbps};

/// "Kick All": the web kicks this one.
pub const BROADCAST_MAC: &str = "ff:ff:ff:ff:ff:ff";

/// The bytes of a station, received and sent.
pub type Bytes = [Option<i64>; 2];

/// What the web's table shows of a station, and the panel of its main page for that end.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub mac: String,
    pub name: String,
    pub model: String,
    pub firmware: String,
    pub signal: Option<i64>,
    pub remote_signal: Option<i64>,
    pub noise: Option<i64>,
    pub latency: Option<i64>,
    pub distance: Option<i64>,
    pub ip: String,
    pub uptime: Option<i64>,
    pub downlink: String,
    pub uplink: String,
    pub airtime_tx: String,
    pub airtime_rx: String,
    pub potential: String,
    pub bytes: Bytes,
    /// Received and sent, in bits a second: from two reads.
    pub throughput: [Option<f64>; 2],
    pub panel: Panel,
}

/// The stations of status.cgi. `before` and `seconds`: the bytes of each station in an earlier read,
/// by its MAC, and the time since then, for the throughput (the web takes it from its own reads, too).
pub fn stations(
    status: &Fields,
    before: &BTreeMap<String, Bytes>,
    seconds: Option<f64>,
) -> Result<Vec<Station>, String> {
    let w = part(status, "wireless")?;
    let ptmp_ap = is_ptmp_ap(&text(w, "mode"));
    let seconds = seconds.filter(|seconds| *seconds > 0.0);
    let all = each(w, "sta")?;
    let all = all.iter().filter_map(|sta| dict(sta).ok());
    all.map(|sta| station(sta, ptmp_ap, before, seconds))
        .collect()
}

fn station(
    sta: &Fields,
    ptmp_ap: bool,
    before: &BTreeMap<String, Bytes>,
    seconds: Option<f64>,
) -> Result<Station, String> {
    let whole = |fields: &Fields, key: &str| int(get(fields, key));
    let mac = text(sta, "mac");
    let stats = part(sta, "stats")?;
    let bytes = [whole(stats, "rx_bytes")?, whole(stats, "tx_bytes")?];
    let mut throughput = [None; 2];
    if let ([Some(rx), Some(tx)], Some([Some(old_rx), Some(old_tx)]), Some(seconds)) =
        (bytes, before.get(&mac).copied(), seconds)
    {
        let speed = |now: i64, old: i64| {
            let more = (i128::from(now) - i128::from(old)).max(0);
            Some((more * 8) as f64 / seconds)
        };
        throughput = [speed(rx, old_rx), speed(tx, old_tx)];
    }
    let remote = part(sta, "remote")?;
    // (fields in the Python's order: the first that fails is its error)
    let [name, model, version] = ["hostname", "platform", "version"].map(|key| text(remote, key));
    let signal = whole(sta, "signal")?;
    let remote_signal = whole(remote, "signal")?;
    let [noise, latency, distance, uptime] =
        ["noisefloor", "tx_latency", "distance", "uptime"].map(|key| whole(sta, key));
    let (noise, latency, distance, uptime) = (noise?, latency?, distance?, uptime?);
    let airmax = part(sta, "airmax")?;
    Ok(Station {
        mac,
        name,
        model,
        firmware: fmt_version(&version).unwrap_or_default(),
        signal,
        remote_signal,
        noise,
        latency,
        distance,
        ip: text(sta, "lastip"),
        uptime,
        downlink: mbps(get(airmax, "dl_capacity"))?,
        uplink: mbps(get(airmax, "ul_capacity"))?,
        airtime_tx: airtime(part(airmax, "tx")?)?,
        airtime_rx: airtime(part(airmax, "rx")?)?,
        potential: link_potential(sta)?,
        bytes,
        throughput,
        panel: remote_rows(sta, ptmp_ap)?,
    })
}

impl Station {
    /// A row of `station_rows`, a dict of the bridge.
    pub fn to_value(&self) -> Value {
        let speed = |speed: Option<f64>| match speed {
            Some(speed) if speed.is_infinite() => json!({"$num": "Infinity"}),
            _ => json!(speed),
        };
        let [rx, tx] = self.throughput.map(speed);
        json!({
            "mac": self.mac, "name": self.name, "model": self.model, "firmware": self.firmware,
            "signal": self.signal, "remote_signal": self.remote_signal, "noise": self.noise,
            "latency": self.latency, "distance": self.distance, "ip": self.ip,
            "uptime": self.uptime, "downlink": self.downlink, "uplink": self.uplink,
            "airtime_tx": self.airtime_tx, "airtime_rx": self.airtime_rx,
            "potential": self.potential, "bytes": { "$tuple": self.bytes }, "throughput_rx": rx,
            "throughput_tx": tx, "panel": self.panel.to_value(),
        })
    }

    /// One of `station_rows`, which the Python's `station_text` is given: its panel's rows come with
    /// their labels, and no name.
    pub fn from_value(row: &Fields) -> Result<Self, String> {
        let said = |key| Ok::<_, String>(py::py_str(item(row, key)?));
        let whole = |key| int(item(row, key)?);
        let speed = |key| Ok::<_, String>(Num::of(item(row, key)?).map(Num::float));
        let panel = part(row, "panel")?;
        Ok(Self {
            ip: said("ip")?,
            name: said("name")?,
            model: said("model")?,
            firmware: said("firmware")?,
            mac: said("mac")?,
            signal: whole("signal")?,
            remote_signal: whole("remote_signal")?,
            noise: whole("noise")?,
            latency: whole("latency")?,
            distance: whole("distance")?,
            downlink: said("downlink")?,
            uplink: said("uplink")?,
            airtime_tx: said("airtime_tx")?,
            airtime_rx: said("airtime_rx")?,
            throughput: [speed("throughput_rx")?, speed("throughput_tx")?],
            potential: said("potential")?,
            uptime: whole("uptime")?,
            // (its text does not say them)
            bytes: [None; 2],
            panel: Panel {
                main: labelled(panel, "main")?,
                wireless: labelled(panel, "wireless")?,
                ethernet: labelled(panel, "ethernet")?,
            },
        })
    }
}

/// The rows of a group of the panel: `(label, value)` each.
fn labelled(panel: &Fields, group: &str) -> Result<Vec<Row>, String> {
    let row = |pair: &Value| match pair.get("$tuple").unwrap_or(pair).as_array()?.as_slice() {
        [label, value] => Some(Row {
            name: None,
            label: py::py_str(label),
            value: value.clone(),
        }),
        _ => None,
    };
    let rows = each(panel, group)?.iter().map(row).collect::<Option<_>>();
    rows.ok_or_else(|| "TypeError: a label and its value were expected".to_owned())
}

/// The bytes of an earlier read, by MAC, as the bridge gives them; a station with no pair of numbers
/// counts as missing.
pub fn earlier(before: &Fields) -> BTreeMap<String, Bytes> {
    let bytes = |value: &Value| match value.get("$tuple").unwrap_or(value).as_array()?.as_slice() {
        [rx, tx] => Some([rx.as_i64(), tx.as_i64()]),
        _ => None,
    };
    let known = before.iter();
    known
        .filter_map(|(mac, value)| Some((mac.clone(), bytes(value)?)))
        .collect()
}
