//! The airOS 8 web's Speed Test: its rules (its SpeedTestModel), its figures and its panel.

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::js::js_to_fixed;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{n_, tr};
use airos_tui_device_limits::port::limits::SYSTEM_PORTS;
use serde_json::{Map, Value};

use super::network::between;
use super::value::{each, float, get, item, number, some, typed, whole_number};

pub const SPEEDTEST_PORT: &str = "80";
/// In seconds.
pub const SPEEDTEST_DURATION: i64 = 30;
pub const SPEEDTEST_DURATIONS: (i64, i64) = (10, 99);
pub const SPEEDTEST_DIRECTIONS: [(&str, &str); 3] = [
    ("dx", n_("Duplex")),
    ("rx", n_("Receive")),
    ("tx", n_("Transmit")),
];

/// What the web says of a value of its Speed Test, or `None`.
pub fn speedtest_problem(field: &str, value: &Value) -> Result<Option<String>, String> {
    let text = typed(value);
    let required = |message| text.is_empty().then(|| tr(message, &[]));
    match field {
        "port" => {
            if text.is_empty() {
                return Ok(required(n_("Port is required")));
            }
            let Some(n) = whole_number(&text)?.filter(|n| (1..=65535).contains(n)) else {
                return Ok(Some(between(
                    n_("Port must be between {low} and {high}"),
                    (1, 65535),
                )));
            };
            let used = SYSTEM_PORTS.iter().any(|&(port, _)| port == n);
            Ok(used.then(|| tr("Port is used by system", &[])))
        }
        "duration" => {
            if text.is_empty() {
                return Ok(required(n_("Duration is required")));
            }
            let (low, high) = SPEEDTEST_DURATIONS;
            let inside = whole_number(&text)?.is_some_and(|n| (low..=high).contains(&n));
            let out = n_("Duration must be between {low} and {high}");
            Ok((!inside).then(|| between(out, SPEEDTEST_DURATIONS)))
        }
        "user" => Ok(required(n_("User is required"))),
        _ => Ok(required(n_("Password is required"))),
    }
}

/// The figures of a status answer as its web keeps them: those of the other direction at zero, and
/// the current one, the last of each series.
pub fn speedtest_values(
    res: &Map<String, Value>,
    direction: &str,
) -> Result<Map<String, Value>, String> {
    let zero = || Value::from(0);
    // (the side that the direction leaves out, `tx` for `rx`)
    let out = |key: &str| {
        (key.ends_with("rx") && direction == "tx") || (key.ends_with("tx") && direction == "rx")
    };
    let mut v = Map::new();
    for key in ["avg_rx", "avg_tx", "max_rx", "max_tx", "min_rx", "min_tx"] {
        let value = some(res, key).filter(|_| !out(key));
        v.insert(key.to_owned(), value.cloned().unwrap_or_else(zero));
    }
    for (key, series) in [("curr_rx", "rx_speed"), ("curr_tx", "tx_speed")] {
        let series = each(res, series)?;
        let last = series.last().filter(|_| !out(key));
        v.insert(key.to_owned(), last.cloned().unwrap_or_else(zero));
    }
    Ok(v)
}

/// Its end: the state 10, or the time asked for gone by.
pub fn speedtest_done(res: &Map<String, Value>, duration: i64) -> Result<bool, String> {
    if int(get(res, "state"))? == Some(10) {
        return Ok(true);
    }
    let gone = some(res, "duration").map_or(Ok(0.0), float)?;
    Ok(gone >= duration as f64)
}

/// The web's msToTime: minutes:seconds:milliseconds.
pub fn ms_to_time(ms: f64) -> Result<String, String> {
    let ms = py::finite(ms)? as i64; // (`as` drops the decimals, and gives the nearest end)
    let (minutes, seconds) = (ms.div_euclid(60_000), ms.div_euclid(1000));
    let [minutes, seconds] = [minutes, seconds].map(|n| n.rem_euclid(60));
    Ok(format!(
        "{minutes:02}:{seconds:02}:{:03}",
        ms.rem_euclid(1000)
    ))
}

/// Its panel: the stage and the time, the ping, and TX and RX (Mbps) as asked. `v` is what
/// `speedtest_values` gives.
pub fn speedtest_text(
    v: &Map<String, Value>,
    direction: &str,
    ping: Option<f64>,
    stage: &str,
    elapsed_ms: f64,
) -> Result<String, String> {
    let elapsed = ms_to_time(elapsed_ms)?;
    let ping = match ping {
        Some(ping) if ping != 0.0 => format!("{} ms", js_to_fixed(ping, 2)?),
        _ => tr("N/A", &[]),
    };
    let mut lines = vec![
        format!("{stage}  {elapsed}"),
        format!("{}: {ping}", tr("Ping", &[])),
    ];
    for (side, name) in [("tx", "TX"), ("rx", "RX")] {
        if direction != side && direction != "dx" {
            continue;
        }
        let mbps = |of: &str| {
            let value = item(v, &format!("{of}_{side}"))?;
            let kind = py::py_type(value);
            let error = || format!("TypeError: bad operand type for abs(): '{kind}'");
            js_to_fixed(number(value)?.ok_or_else(error)?, 2)
        };
        lines.push(format!(
            "{name}: {} Mbps   {} {} Mbps   {} {} Mbps",
            mbps("curr")?,
            tr("avg.", &[]),
            mbps("avg")?,
            tr("max", &[]),
            mbps("max")?
        ));
    }
    Ok(lines.join("\n"))
}
