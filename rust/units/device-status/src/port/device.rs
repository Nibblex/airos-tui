//! The device's own group of Status.

use airos_tui_core_config::port::config::dict;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_services::port::uisp::unms_state;
use serde_json::Value;

use super::formats::{fmt_uptime, fmt_version, netmode_label};
use super::num::{Num, busy_share, fixed, free_share};
use super::rows::{Row, RowName, row, shown};
use super::value::{Fields, get, part, some, strip};

/// `_date_rows`: the airOS 8 web's Date: synchronized or not, and its NTP (whether the client is on,
/// from the configuration: `ntp`).
fn date_rows(st: &Fields, ntp: Option<bool>) -> Result<Vec<Row>, String> {
    let time = get(part(st, "host")?, "time").clone();
    let mut date = row(RowName::Date, n_("Date"), time);
    let Some(ntp) = ntp else {
        return Ok(vec![date]);
    };
    let synced = if ntp {
        some(part(st, "ntpclient")?, "last_sync").map(py::py_str)
    } else {
        None
    };
    let (state, client) = match synced {
        Some(time) => {
            let time = [("time", Arg::Str(&time))];
            (tr("Synced", &[]), tr("NTP Client synced at {time}", &time))
        }
        None if ntp => (tr("Not Synced", &[]), tr("NTP Client not synced", &[])),
        None => (tr("Not Synced", &[]), tr("NTP Client disabled", &[])),
    };
    date.label = format!("{} ({state})", date.label);
    Ok(vec![date, row(RowName::Ntp, "NTP", client)])
}

/// `f"{x:.0f} %"` of the CPU's load: airOS 6 answers how much of its time was busy.
fn cpu(h: &Fields) -> Result<Option<String>, String> {
    let busy = get(h, "cpubusy");
    let load = match some(h, "cputotal").filter(|_| !busy.is_null()) {
        Some(total) => Some(busy_share(busy, total)?),
        None => Num::of(get(h, "cpuload")).map(Num::float),
    };
    Ok(load.map(|load| format!("{} %", fixed(load, 0))))
}

/// The memory in use, and its size.
fn memory_used(h: &Fields) -> Result<Option<String>, String> {
    let free = get(h, "freeram");
    let Some(total) = some(h, "totalram").filter(|_| !free.is_null()) else {
        return Ok(None);
    };
    let used = fixed(100.0 - free_share(free, total)?, 0);
    // (a number: any other fails above)
    let size = Num::of(total).map(|total| total.times_over(1, Num::Int(1_048_576)));
    let size = fixed(size.unwrap_or_default(), 0);
    let values = [("used", Arg::Str(&used)), ("total", Arg::Str(&size))];
    Ok(Some(tr("{used} % of {total} MB", &values)))
}

/// `_device_rows`: name, model, version, role, date, uptime, CPU, memory and UISP.
pub fn device_rows(
    st: &Fields,
    flavor: Option<&str>,
    full_version: &str,
    ntp: Option<bool>,
) -> Result<Vec<Row>, String> {
    let h = part(st, "host")?;
    let model = some(h, "devmodel").map_or(Ok(""), strip)?;
    let v8 = flavor == Some("v8");
    let firmware = if v8 && !full_version.is_empty() {
        fmt_version(&full_version.into()).unwrap_or_default()
    } else {
        let parts = ["fwprefix", "fwversion"].into_iter();
        let parts = parts.filter_map(|key| some(h, key).map(py::py_str));
        parts.collect::<Vec<_>>().join(" ")
    };
    let mut rows = vec![
        row(RowName::Name, n_("Name"), get(h, "hostname").clone()),
        row(RowName::Model, n_("Model"), model),
        row(RowName::Firmware, "Firmware", firmware),
        row(
            RowName::NetworkRole,
            n_("Network role"),
            netmode_label(get(h, "netrole"))?,
        ),
    ];
    if v8 {
        rows.extend(date_rows(st, ntp)?);
    }
    let uptime = fmt_uptime(get(h, "uptime"))?;
    rows.extend([
        row(RowName::Uptime, n_("Running for"), uptime),
        row(RowName::Cpu, "CPU", cpu(h)?),
        row(RowName::Memory, n_("Memory used"), memory_used(h)?),
    ]);
    if v8 && dict(get(st, "unms")).is_ok() {
        rows.push(row(RowName::Uisp, "UISP", unms_state(st)?));
    }
    Ok(shown(rows))
}

/// `wlan_disabled`: whether status.cgi says its wireless interface (ath0) is off: then each web's main
/// page shows the wireless as disabled (airOS 8: "Wireless Disabled"; airOS 6: its mode, "Disabled",
/// and the rest "-").
pub fn wlan_disabled(st: &Fields) -> Result<bool, String> {
    let ifaces = super::value::each(st, "interfaces")?;
    let mut ifaces = ifaces.iter().filter_map(|iface| dict(iface).ok());
    let ath0 = ifaces.find(|iface| get(iface, "ifname") == "ath0");
    Ok(ath0.is_some_and(|ath0| *get(ath0, "enabled") == Value::Bool(false)))
}
