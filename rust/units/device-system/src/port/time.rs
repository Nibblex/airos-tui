//! The date settings of the System page (airOS 8: its DateModel): the time zones that its web offers,
//! the startup date and the NTP client.

use airos_tui_core_config::port::config::{Config, gen3, is_digits};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use serde_json::{Map, Value, json};

use super::date::Date;
use super::text::{item, or_none};

/// A time zone: the value that the web saves (a POSIX TZ string) and its label.
pub type Zone = (&'static str, &'static str);

/// The time zones that its web offers.
pub static TIME_ZONES: [Zone; 33] = [
    ("GMT+12", "(GMT-12:00) International Date Line West"),
    ("SST11", "(GMT-11:00) Midway Island, Samoa"),
    ("HST10", "(GMT-10:00) Hawaii"),
    ("AKST9AKDT,M3.2.0,M11.1.0", "(GMT-09:00) Alaska"),
    (
        "PST8PDT,M3.2.0,M11.1.0",
        "(GMT-08:00) Pacific Standard Time",
    ),
    (
        "MST7MDT,M3.2.0,M11.1.0",
        "(GMT-07:00) Mountain Standard Time",
    ),
    (
        "CST6CDT,M3.2.0,M11.1.0",
        "(GMT-06:00) Central Standard Time",
    ),
    (
        "EST5EDT,M3.2.0,M11.1.0",
        "(GMT-05:00) Eastern Standard Time",
    ),
    ("VET4:30", "(GMT-04:30) Caracas"),
    ("AST4", "(GMT-04:00) Eastern Caribbean Time"),
    (
        "NST3:30NDT,M3.2.0/0:01,M11.1.0/0:01",
        "(GMT-03:30) Newfoundland",
    ),
    ("ART3", "(GMT-03:00) Greenland, Buenos Aires"),
    ("GST2", "(GMT-02:00) Mid-Atlantic"),
    ("CVT1", "(GMT-01:00) Cape Verde Time"),
    ("WET0WEST,M3.5.0/1,M10.5.0", "(GMT) Western European Time"),
    ("UTC", "(UTC/GMT) Universal Time Coordinated"),
    (
        "CET-1CEST,M3.5.0,M10.5.0/3",
        "(GMT+01:00) Central European Time",
    ),
    (
        "EET-2EEST,M3.5.0/3,M10.5.0/4",
        "(GMT+02:00) Eastern European Time",
    ),
    ("AST-3", "(GMT+03:00) Baghdad, Riyadh, St. Petersburg"),
    ("IRST-3:30IRDT,80/0,264/0", "(GMT+03:30) Tehran"),
    ("GST-4", "(GMT+04:00) Abu Dhabi, Muscat, Baku, Tbilisi"),
    ("AFT-4:30", "(GMT+04:30) Kabul"),
    (
        "YEKT-5YEKST,M3.5.0,M10.5.0/3",
        "(GMT+05:00) Ekaterinburg, Islamabad, Karachi, Tashkent",
    ),
    (
        "IST-5:30",
        "(GMT+05:30) Bombay, Calcutta, Madras, New Delhi",
    ),
    ("NPT-5:45", "(GMT+05:45) Kathmandu"),
    ("BDT-6", "(GMT+06:00) Almaty, Dhaka, Colombo"),
    ("WIT-7", "(GMT+07:00) Bangkok, Hanoi, Jakarta"),
    ("WST-8", "(GMT+08:00) Beijing, Perth, Singapore, Hong Kong"),
    ("JST-9", "(GMT+09:00) Tokyo, Seoul, Osaka, Sapporo, Yakutsk"),
    (
        "CST-9:30CST,M10.1.0,M4.1.0/3",
        "(GMT+09:30) Adelaide, Darwin",
    ),
    ("EST-10", "(GMT+10:00) Eastern Australia, Guam, Vladivostok"),
    (
        "MAGT-11MAGST,M3.5.0,M10.5.0/3",
        "(GMT+11:00) Magadan, Solomon Islands, New Caledonia",
    ),
    (
        "NZST-12NZDT,M9.5.0,M4.1.0/3",
        "(GMT+12:00) Auckland, Wellington, Fiji, Kamchatka",
    ),
];
/// On Gen3 boards (60 GHz) its list has these two, at the same places.
const GEN3_ZONES: [(usize, Zone); 2] = [
    (14, ("GMT0BST,M3.5.0/1,M10.5.0", "(GMT/BST) Europe/London")),
    (15, ("UTC", "(GMT) Western Europe Time")),
];
/// Its default.
pub const NTP_SERVER: &str = "0.ubnt.pool.ntp.org";
pub const DATE_KEYS: [&str; 6] = [
    "system.timezone",
    "system.date.status",
    "system.date.timestamp",
    "ntpclient.status",
    "ntpclient.1.status",
    "ntpclient.1.server",
];

/// The time zones that its web offers on this board.
pub fn time_zones(board: &Map<String, Value>) -> Result<Vec<Zone>, String> {
    let mut zones = TIME_ZONES.to_vec();
    if gen3(board)? {
        for (place, zone) in GEN3_ZONES {
            zones[place] = zone;
        }
    }
    Ok(zones)
}

/// The time zone as its web's list names it (as it is, if not in the list).
pub fn zone_label<'a>(zone: &'a str, board: &Map<String, Value>) -> Result<&'a str, String> {
    let zones = time_zones(board)?;
    let found = zones.into_iter().find(|(value, _)| *value == zone);
    Ok(found.map_or(zone, |(_, label)| label))
}

/// Its offset, as the label starts with it (GMT-03:00), or the value itself.
pub fn zone_short<'a>(zone: &'a str, board: &Map<String, Value>) -> Result<&'a str, String> {
    let label = zone_label(zone, board)?;
    let offset = label
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(')'));
    Ok(offset.map_or(zone, |(offset, _)| offset))
}

/// The date settings as its web reads them (its model's load): a missing key keeps the model's
/// default (UTC, no startup date, the NTP client off, with 0.ubnt.pool.ntp.org).
pub fn date_settings(cfg: &Config) -> Value {
    let on = |key: &str| matches!(cfg.get(key), Some("enabled" | "true" | "1"));
    let stamp = cfg.get("system.date.timestamp").unwrap_or_default();
    // (the day, and four digits of the hour; Python's `$` lets a line end follow them)
    let stamp = stamp.strip_suffix('\n').unwrap_or(stamp);
    let date = if stamp.len() == 12 && is_digits(stamp) {
        format!("{}/{}/{}", &stamp[4..6], &stamp[6..8], &stamp[..4])
    } else {
        String::new()
    };
    json!({
        "zone": cfg.get("system.timezone").unwrap_or("UTC"),
        "startup": on("system.date.status"),
        "date": date,
        "ntp": on("ntpclient.status"),
        "server": cfg.get("ntpclient.1.server").unwrap_or(NTP_SERVER),
    })
}

/// A date as its web's field takes it: MM/DD/YYYY, as its calendar writes it (and YYYY-MM-DD).
pub fn startup_date(text: &str) -> Option<Date> {
    Date::parse(py::py_strip(text))
}

/// What the web says of the startup date and the NTP server (their rules apply while each one is on).
/// An empty date is an invalid one there too: its check comes first.
pub fn date_problem(field: &str, value: &Value) -> Option<String> {
    let text = py::py_str(value);
    if field == "server" {
        let empty = py::py_strip(&text).is_empty();
        return empty.then(|| tr("NTP Server is required", &[]));
    }
    let wrong = startup_date(&text).is_none();
    wrong.then(|| tr("Invalid Startup Date", &[]))
}

/// The keys that its web saves for the date settings (null: delete, as its configuration leaves empty
/// values out): the startup date as YYYYMMDD0000, the NTP client in both its keys.
pub fn plan_date(ds: &Map<String, Value>) -> Result<Value, String> {
    // (in the Python's order, which says the first setting that is missing)
    let date = Some(item(ds, "date")?).filter(|date| py::truthy(date));
    let day = date.and_then(|date| startup_date(&py::py_str(date)));
    let state = |key: &str| {
        let on = py::truthy(item(ds, key)?);
        Ok::<_, String>(if on { "enabled" } else { "disabled" })
    };
    let ntp = state("ntp")?;
    Ok(json!({
        "system.timezone": or_none(item(ds, "zone")?),
        "system.date.status": state("startup")?,
        "system.date.timestamp": day.map(|day| format!("{}0000", day.digits())),
        "ntpclient.status": ntp,
        "ntpclient.1.status": ntp,
        "ntpclient.1.server": or_none(item(ds, "server")?),
    }))
}
