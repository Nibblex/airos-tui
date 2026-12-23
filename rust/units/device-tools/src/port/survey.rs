//! The site survey: the access points around and what choosing one prepares, as the airOS 8 web's
//! Wireless page does (its SiteSurveyCollection and its models' selectAp).

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::py::{self, Kind};
use serde_json::{Map, Value, json};

use super::value::{each, float, get, item, lower, some, text};

/// /survey.json.cgi: whether it is still scanning, and the access points found.
pub fn survey_aps(data: &Value) -> Result<(bool, Vec<Value>), String> {
    let Kind::Dict(data) = py::kind(data) else {
        return Ok((false, Vec::new()));
    };
    let mut aps = Vec::new();
    for e in each(data, "scan_data")?.iter() {
        let Kind::Dict(e) = py::kind(e) else {
            continue;
        };
        let (ieee, airmax) = (text(e, "ieee_mode"), get(e, "airmax_ie") == "enabled");
        let mode = if ieee.contains("ac") { "AC" } else { &ieee };
        let mode = match (airmax, mode) {
            (true, "AC") => "airMAX AC".to_owned(),
            (true, _) => format!("{mode} airMAX"),
            (false, _) => mode.to_owned(),
        };
        aps.push(json!({
            "mac": text(e, "mac"),
            "essid": text(e, "essid"),
            "hostname": text(e, "hostname"),
            "mode": mode,
            // Master, Ad-Hoc…
            "op_mode": text(e, "mode"),
            "airmax": airmax,
            "airmax_mode": text(e, "airmax_mode"),
            "htcap": int(get(e, "htcap"))?,
            "signal": int(get(e, "signal_level"))?,
            "noise": int(get(e, "noise_level"))?,
            "encryption": text(e, "encryption").to_uppercase(),
            "auth": text(e, "auth_suites"),
            "frequency": get(e, "frequency"),
            "center": get(e, "center1"),
        }));
    }
    Ok((get(data, "scan_status") == "scanning", aps))
}

/// The station mode that an access point asks for, as the device names it.
fn station_mode(ap: &Map<String, Value>) -> Result<String, String> {
    let mode = py::py_str(item(ap, "airmax_mode")?);
    Ok(format!("sta-{mode}"))
}

/// canConnect: an airMAX access point with a visible SSID, a station mode the device has and a width
/// it can follow. `ap` is one of `survey_aps`.
pub fn survey_selectable(
    ap: &Map<String, Value>,
    status_chanbw: i64,
    modes: &[String],
) -> Result<bool, String> {
    Ok(modes.contains(&station_mode(ap)?)
        && !(status_chanbw == 0 && *item(ap, "htcap")? == 2)
        && py::truthy(item(ap, "airmax")?)
        && py::truthy(item(ap, "essid")?)
        && item(ap, "op_mode")? != "Ad-Hoc")
}

/// What choosing this access point prepares on a station (selectAp): its PtP or PtMP mode, the SSID
/// (and its MAC with "Lock to AP"), the security it announces and, as the web, the channel width it
/// is using now (automatic for 20, 40 and 80 MHz). `ap` is one of `survey_aps`, and `st` the state of
/// the Wireless page.
pub fn survey_changes(
    ap: &Map<String, Value>,
    st: &Map<String, Value>,
    status_chanbw: i64,
    modes: &[String],
    lock: bool,
) -> Result<Map<String, Value>, String> {
    let mut changes = Map::new();
    let mut set = |key: &str, value: Value| changes.insert(key.to_owned(), value);
    let want = station_mode(ap)?;
    let ptp = py::truthy(item(st, "ptp")?);
    let current = format!("sta-{}", if ptp { "ptp" } else { "ptmp" });
    if modes.contains(&want) && want != current {
        set("ptp", (want == "sta-ptp").into());
    }
    let essid = item(ap, "essid")?;
    let hidden = !py::truthy(essid);
    set("ssid", if hidden { "any".into() } else { essid.clone() });
    let mac = if hidden || lock {
        item(ap, "mac")?.clone()
    } else {
        "".into()
    };
    set("ap_mac", mac);
    // (the airOS 8 web offers no other)
    match lower(ap, "encryption")?.as_str() {
        "-" | "" | "none" => {
            set("security", "none".into());
        }
        "wpa" | "wpa2" => {
            set("security", "wpa2".into());
        }
        _ => {}
    }
    let eap = lower(ap, "auth")?.contains("802.1x");
    set("wpa_auth", if eap { "WPA-EAP" } else { "WPA-PSK" }.into());
    let automatic = matches!(status_chanbw, 0 | 20 | 40 | 80);
    let width = if automatic { 0 } else { status_chanbw };
    if *item(st, "chanbw")? != width {
        set("chanbw", width.into());
    }
    Ok(changes)
}

/// The frequency as the web shows it (GHz).
pub fn survey_frequency(ap: &Map<String, Value>) -> Result<String, String> {
    let value = match float(get(ap, "frequency")) {
        Ok(value) => value,
        Err(error) if error.starts_with("OverflowError") => return Err(error),
        Err(_) => return Ok(some(ap, "frequency").map(py::py_str).unwrap_or_default()),
    };
    let value = if value > 100.0 { value / 1000.0 } else { value };
    Ok(if value.is_nan() {
        "nan".to_owned()
    } else {
        format!("{value:.3}")
    })
}
