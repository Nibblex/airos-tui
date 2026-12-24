//! The Rust port of `airos_tui/device/status.py`.
//!
//! This file holds only the 18 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). `port/status.rs` gives Status as groups of rows, which
//! `format_status` joins; `port/rows.rs` has the names of the groups and of the rows, and their text.
//! The device's rows are in `port/device.rs`, the link's in `port/link.rs`, its distances and GPS in
//! `port/distance.rs`, the Ethernet ports' in `port/ethernet.rs`, the other end's and the stations' in
//! `port/other_end.rs`, and PPPoE in `port/pppoe.rs`. The web's formats are in `port/formats.rs`, and
//! what Python makes of a field and of its numbers, in `port/value.rs` and `port/num.rs`.
//! `tests/status.rs` compares the constants with the Python's, and `tests/rows.rs` the rows with the
//! text. A configuration and a board cross as plain dicts (AD-36).

#![forbid(unsafe_code)]

pub mod device;
pub mod distance;
pub mod ethernet;
pub mod formats;
pub mod link;
pub mod num;
pub mod other_end;
pub mod pppoe;
pub mod rows;
pub mod status;
pub mod value;

use airos_tui_core_config::port::config::{Config, dict};
use rows::Row;
use serde_json::{Value, json};

/// Port of `format_pppoe` (`airos_tui/device/status.py`).
pub fn format_pppoe(info: Value) -> Result<String, String> {
    pppoe::format_pppoe(dict(&info)?)
}

/// Port of `pppoe_line` (`airos_tui/device/status.py`).
pub fn pppoe_line(info: Value) -> Result<String, String> {
    pppoe::pppoe_line(dict(&info)?)
}

/// Port of `wireless_mode_label` (`airos_tui/device/status.py`): an unknown mode comes back as it is.
pub fn wireless_mode_label(mode: Value) -> Result<Value, String> {
    formats::wireless_mode_label(&mode)
}

/// Port of `fmt_bytes_if` (`airos_tui/device/status.py`).
pub fn fmt_bytes_if(n: Value) -> Result<String, String> {
    formats::fmt_bytes_if(&n)
}

/// Port of `fmt_distance` (`airos_tui/device/status.py`): with no `minimum`, of a number or of
/// `None`.
///
/// `minimum` defaults to `True` in the source.
pub fn fmt_distance(meters: Value, minimum: bool) -> Result<Option<String>, String> {
    if minimum {
        distance::fmt_distance(&meters)
    } else {
        distance::fmt_any_distance(&meters)
    }
}

/// Port of `no_ack_distance` (`airos_tui/device/status.py`).
pub fn no_ack_distance(chanbw: Value) -> Result<i64, String> {
    distance::no_ack_distance(&chanbw)
}

/// Port of `distance_limit_reached` (`airos_tui/device/status.py`).
pub fn distance_limit_reached(meters: f64, st: Value) -> Result<bool, String> {
    distance::distance_limit_reached(meters, dict(&st)?)
}

/// Port of `coordinates` (`airos_tui/device/status.py`), a tuple of the bridge.
///
/// `cfg` and `sta` default to `None` in the source.
pub fn coordinates(
    st: Value,
    cfg: Option<Value>,
    sta: Option<Value>,
) -> Result<Option<Value>, String> {
    let place = match sta {
        Some(sta) => distance::other_coordinates(dict(&sta)?)?,
        None => {
            let cfg = cfg.as_ref().map(Config::from_value).transpose()?;
            distance::coordinates(dict(&st)?, cfg.as_ref())?
        }
    };
    Ok(place.map(|(lat, lon)| json!({ "$tuple": [lat, lon] })))
}

/// Port of `distance_between` (`airos_tui/device/status.py`), of two tuples.
pub fn distance_between(a: Value, b: Value) -> Result<f64, String> {
    distance::distance_between(distance::place_of(&a)?, distance::place_of(&b)?)
}

/// Port of `gps_rows` (`airos_tui/device/status.py`): their labels are msgids.
pub fn gps_rows(gps: Value) -> Result<Vec<Value>, String> {
    let rows = distance::gps_rows(dict(&gps)?)?.into_iter();
    Ok(rows
        .map(|(_, label, value)| json!({ "$tuple": [label, value] }))
        .collect())
}

/// Port of `service_uptime` (`airos_tui/device/status.py`).
pub fn service_uptime(service: Value) -> Result<Option<String>, String> {
    formats::service_uptime(&service)
}

/// Port of `tdd_framing` (`airos_tui/device/status.py`).
pub fn tdd_framing(polling: Value) -> Result<String, String> {
    formats::tdd_framing(dict(&polling)?)
}

/// Port of `ethernet_rows` (`airos_tui/device/status.py`).
pub fn ethernet_rows(ifaces: Vec<Value>) -> Result<Vec<Value>, String> {
    let rows = ethernet::ethernet_rows(&ifaces)?;
    Ok(rows.iter().map(Row::to_value).collect())
}

/// Port of `remote_rows` (`airos_tui/device/status.py`).
pub fn remote_rows(sta: Value, ptmp_ap: bool) -> Result<Value, String> {
    Ok(other_end::remote_rows(dict(&sta)?, ptmp_ap)?.to_value())
}

/// Port of `wlan_disabled` (`airos_tui/device/status.py`).
pub fn wlan_disabled(st: Value) -> Result<bool, String> {
    device::wlan_disabled(dict(&st)?)
}

/// Port of `format_status` (`airos_tui/device/status.py`).
///
/// `full_version` defaults to `""` in the source, and `ntp`, `cfg` and `board` to `None`.
pub fn format_status(
    st: Value,
    flavor: Option<String>,
    full_version: String,
    ntp: Option<bool>,
    cfg: Option<Value>,
    board: Option<Value>,
) -> Result<String, String> {
    let cfg = cfg.as_ref().map(Config::from_value).transpose()?;
    let board = board.as_ref().map(dict).transpose()?;
    let (st, flavor) = (dict(&st)?, flavor.as_deref());
    status::format_status(st, flavor, &full_version, ntp, cfg.as_ref(), board)
}

/// Port of `short_status` (`airos_tui/device/status.py`).
pub fn short_status(st: Value) -> Result<String, String> {
    status::short_status(dict(&st)?)
}

/// Port of `power_report` (`airos_tui/device/status.py`): `changes` are `Config.diff`'s.
pub fn power_report(changes: Value, st: Value) -> Result<String, String> {
    status::power_report(&status::changes_of(&changes)?, dict(&st)?)
}
