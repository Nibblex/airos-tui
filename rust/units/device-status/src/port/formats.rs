//! The formats of the airOS 8 web's main page, and those of the program's own rows.

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::js::{js_round, js_to_fixed};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_firmware::port::firmware;
use airos_tui_device_network::port::network;
use serde_json::Value;

use super::num::{Num, floor_over, over};
use super::value::{Fields, get, hashable, part, some};

/// The states of the automatic power control.
pub const ATPC_LABELS: [(i64, &str); 4] = [
    (1, n_("adjusting")),
    (2, n_("automatic")),
    (3, n_("automatic, failed")),
    (4, n_("automatic, at the limit")),
];

pub const WIRELESS_MODES: [(&str, &str); 9] = [
    ("ap-ptp", n_("Access point PtP")),
    ("ap-ptmp", n_("Access point PtMP")),
    ("sta-ptp", n_("Station PtP")),
    ("sta-ptmp", n_("Station PtMP")),
    ("ap", n_("Access point")),
    ("sta", n_("Station")),
    ("aprepeater", n_("Repeater")),
    ("apwds", n_("Access point WDS")),
    ("stawds", n_("Station WDS")),
];

/// `_int(fields.get(key)) or 0`.
pub fn whole(fields: &Fields, key: &str) -> Result<i64, String> {
    Ok(int(get(fields, key))?.unwrap_or(0))
}

/// `_fmt_uptime`.
pub fn fmt_uptime(seconds: &Value) -> Result<Option<String>, String> {
    let Some(s) = int(seconds)? else {
        return Ok(None);
    };
    let (d, s) = (s.div_euclid(86400), s.rem_euclid(86400));
    let days = if d == 0 {
        String::new()
    } else {
        format!("{d} d ")
    };
    Ok(Some(format!("{days}{} h {} min", s / 3600, s % 3600 / 60)))
}

/// `_freq`: the frequency, with its channel and its center.
pub fn freq(w: &Fields) -> Option<String> {
    let f = get(w, "frequency");
    let number = Num::of(f).map(Num::float);
    if f.is_null() || f == "" || number == Some(0.0) {
        return None;
    }
    let mut text = py::py_str(f);
    if number.is_some() {
        text.push_str(" MHz");
    }
    if let Some(channel) = some(w, "channel").map(py::py_str) {
        let values = [("freq", Arg::Str(&text)), ("channel", Arg::Str(&channel))];
        text = tr("{freq} (channel {channel})", &values);
    }
    let center = some(w, "center1_freq").map(py::py_str);
    if let Some(center) = center.filter(|center| !text.contains(center)) {
        let values = [("freq", Arg::Str(&text)), ("center", Arg::Str(&center))];
        text = tr("{freq}, center {center} MHz", &values);
    }
    Some(text)
}

/// The name of a wireless mode, or the value itself if it is unknown.
pub fn wireless_mode_label(mode: &Value) -> Result<Value, String> {
    let mode = hashable(mode)?;
    let known = WIRELESS_MODES.iter().find(|(known, _)| mode == known);
    Ok(known.map_or_else(|| mode.clone(), |(_, label)| tr(label, &[]).into()))
}

/// `netmode_label` of a value of any kind.
pub fn netmode_label(mode: &Value) -> Result<Value, String> {
    let mode = hashable(mode)?;
    let known = mode
        .as_str()
        .and_then(|mode| network::netmode_label(Some(mode)));
    Ok(known.map_or_else(|| mode.clone(), Value::from))
}

/// `fmt_version` of a value of any kind.
pub fn fmt_version(version: &Value) -> Option<String> {
    let version = Some(version).filter(|version| py::truthy(version));
    version.and_then(|version| firmware::fmt_version(&py::py_str(version)))
}

/// The web's `formatBytesIf`: 107 M, 18.5 M, 14.0 G…
pub fn fmt_bytes_if(n: &Value) -> Result<String, String> {
    let bytes = int(n)?.unwrap_or(0) as f64;
    let (mut t, mut unit) = (bytes / 1e9, "G");
    for (by, smaller) in [(1.0, ""), (1e3, "K"), (1e6, "M")] {
        if js_round(bytes / by)? < 1000 {
            (t, unit) = (bytes / by, smaller);
            break;
        }
    }
    let digits = match t {
        _ if t > 100.0 => 0,
        _ if t > 10.0 => 1,
        _ => 2,
    };
    let value = if t == 0.0 {
        "0".to_owned()
    } else {
        js_to_fixed(t, digits)?
    };
    Ok(format!("{value} {unit}").trim_end().to_owned())
}

/// Both byte counters of an interface, or `None` without the first.
pub fn bytes(fields: &Fields) -> Result<Option<String>, String> {
    let tx = get(fields, "tx_bytes");
    if tx.is_null() {
        return Ok(None);
    }
    let (tx, rx) = (fmt_bytes_if(tx)?, fmt_bytes_if(get(fields, "rx_bytes"))?);
    Ok(Some(format!("{tx} / {rx}")))
}

/// The web's "Service uptime": the time with link over the time in service. `None` for what is no
/// dict.
pub fn service_uptime(service: &Value) -> Result<Option<String>, String> {
    let Ok(service) = airos_tui_core_config::port::config::dict(service) else {
        return Ok(None);
    };
    let total = whole(service, "time")?;
    if total == 0 {
        return Ok(Some("0.000%".to_owned()));
    }
    let value = over(whole(service, "link")?.into(), total) * 100.0;
    let share = if value == 100.0 {
        "100".to_owned()
    } else {
        js_to_fixed(value, 3)?
    };
    Ok(Some(format!("{share}%")))
}

/// The web's "TDD Framing".
pub fn tdd_framing(polling: &Fields) -> Result<String, String> {
    if some(polling, "fixed_frame").is_some() {
        let frame = whole(polling, "ff_frame_dur")?;
        let text = format!("{} ({frame}ms)", tr("Fixed", &[]));
        return Ok(match some(polling, "gps_sync") {
            Some(_) => format!("{text} & {}", tr("GPS Synced", &[])),
            None => text,
        });
    }
    Ok(if whole(polling, "flex_mode")? > 0 {
        tr("Flexible", &[])
    } else {
        tr("Flexible (legacy)", &[])
    })
}

/// `_cinr`.
pub fn cinr(value: &Value) -> Result<String, String> {
    Ok(match int(value)? {
        None | Some(3) => "-".to_owned(),
        Some(v) => format!("+{v} dB"),
    })
}

/// `_memory`: the share in use of a memory, or `None` without its size.
pub fn memory(total: &Value, free: &Value) -> Result<Option<String>, String> {
    let (total, free) = (int(total)?.unwrap_or(0), int(free)?.unwrap_or(0));
    let (total, free) = (i128::from(total), i128::from(free));
    if total == 0 {
        return Ok(None);
    }
    let used = floor_over(100 * (total - free), total).clamp(0, 100);
    Ok(Some(format!("{used} %")))
}

/// The label of `polling.atpc_status`, if it is one of the states.
pub fn atpc(w: &Fields) -> Result<Option<String>, String> {
    let state = whole(part(w, "polling")?, "atpc_status")?;
    let known = ATPC_LABELS.iter().find(|(known, _)| *known == state);
    Ok(known.map(|(_, label)| tr(label, &[])))
}

/// `_txpower_text`: the power that the radio reports (not the configured one), with the ATPC state.
pub fn txpower_text(w: &Fields) -> Result<Option<String>, String> {
    let power = get(w, "txpower");
    if power.is_null() || power == "" {
        return Ok(None);
    }
    let atpc = atpc(w)?.map(|state| format!(" (ATPC: {state})"));
    let power = py::py_str(power);
    Ok(Some(format!("{power} dBm{}", atpc.unwrap_or_default())))
}
