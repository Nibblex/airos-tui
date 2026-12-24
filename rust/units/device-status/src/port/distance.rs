//! The distance between both ends: the one that the web measures, the one between their coordinates,
//! and when the web warns of it; and its GPS group.

use std::hint::black_box;

use airos_tui_core_config::port::config::{Config, int};
use airos_tui_core_config::port::js::{js_parse_float, js_round, js_to_fixed};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_wireless::port::tables::NO_ACK_DISTANCE;
use serde_json::Value;

use super::formats::whole;
use super::num::{Num, over, unsupported};
use super::rows::{Row, RowName, row};
use super::value::{Fields, get, part, some, text};

/// m: the web never shows less.
pub const MIN_DISTANCE: i64 = 300;
/// Its margin for the distance it warns about in PtMP with "Flexible (legacy)" framing (the limit of
/// each channel width, its `getNoAckDistance`, is `device-wireless`'s `NO_ACK_DISTANCE`).
pub const DISTANCE_TOLERANCE: f64 = 0.17;
/// m, as its `calculateDistanceFromCoordinates`.
pub const EARTH_RADIUS: i64 = 6_378_137;

/// What an antenna says of a distance that it is still measuring.
const MEASURING: i64 = 100_000;

/// A latitude and a longitude.
pub type Place = (f64, f64);

/// A pair of floats, a tuple or a list of the bridge.
pub fn place_of(value: &Value) -> Result<Place, String> {
    let items = value.get("$tuple").unwrap_or(value).as_array();
    match items.map(Vec::as_slice) {
        Some([lat, lon]) => (Num::of(lat).zip(Num::of(lon)))
            .map(|(lat, lon)| (lat.float(), lon.float()))
            .ok_or_else(|| "TypeError: two numbers were expected".to_owned()),
        _ => Err("TypeError: a latitude and a longitude were expected".to_owned()),
    }
}

/// The web's `_formatDistance`, miles and km, of a distance as it comes, with no minimum.
pub fn fmt_meters(meters: Num) -> Result<String, String> {
    let km = match meters {
        Num::Int(m) => over(m.into(), 1000),
        Num::Float(m) => m / 1000.0,
    };
    let miles = js_to_fixed(meters.float() / 1609.344, 1)?;
    let km = js_to_fixed(km, 1)?;
    let values = [("miles", Arg::Str(&miles)), ("km", Arg::Str(&km))];
    Ok(tr("{miles} miles ({km} km)", &values))
}

/// The web's `_formatDistance`: never less than 300 m.
pub fn fmt_distance(meters: &Value) -> Result<Option<String>, String> {
    int(meters)?.map(measured_text).transpose()
}

fn measured_text(meters: i64) -> Result<String, String> {
    if meters == MEASURING {
        Ok(tr("measuring", &[]))
    } else {
        fmt_meters(Num::Int(meters.max(MIN_DISTANCE)))
    }
}

/// `fmt_distance` with no minimum, of a value of any kind.
pub fn fmt_any_distance(meters: &Value) -> Result<Option<String>, String> {
    if meters.is_null() {
        return Ok(None);
    }
    let error = || unsupported('/', py::py_type(meters), "float");
    fmt_meters(Num::of(meters).ok_or_else(error)?).map(Some)
}

pub fn no_ack_distance(chanbw: &Value) -> Result<i64, String> {
    let width = int(chanbw)?;
    let known = NO_ACK_DISTANCE.iter().find(|(of, _)| Some(*of) == width);
    Ok(known.map_or(22500, |(_, distance)| *distance))
}

/// Its `_isDistanceLimitReached`: in PtMP, with a frame neither fixed nor flexible (that is,
/// "Flexible (legacy)"), when the distance and its 17 % reach that channel width's limit.
pub fn distance_limit_reached(meters: f64, st: &Fields) -> Result<bool, String> {
    let w = part(st, "wireless")?;
    if !text(w, "mode").ends_with("-ptmp") {
        return Ok(false);
    }
    let poll = part(w, "polling")?;
    if some(poll, "fixed_frame").is_some() || whole(poll, "flex_mode")? > 0 {
        return Ok(false);
    }
    let limit = no_ack_distance(get(w, "chanbw"))? as f64;
    Ok(meters * (1.0 + DISTANCE_TOLERANCE) >= limit)
}

/// `_degrees`: `parseFloat(value).toFixed(6)`, as a number (NaN: 0).
fn degrees(value: &str) -> Result<f64, String> {
    match js_parse_float(value) {
        Some(n) if !n.is_nan() => Ok(js_to_fixed(n, 6)?.parse().unwrap_or_default()),
        _ => Ok(0.0),
    }
}

/// The degrees of a GPS: `lat` and `lon`, 0 without them.
fn position(gps: &Fields) -> Result<Place, String> {
    let of = |key| degrees(&gps.get(key).map(py::py_str).unwrap_or_default());
    Ok((of("lat")?, of("lon")?))
}

/// None without both.
fn place((lat, lon): Place) -> Option<Place> {
    (lat != 0.0 && lon != 0.0).then_some((lat, lon))
}

/// Its `getGpsInfo` of this device: its GPS, with a fix; without one, the Location of its System page
/// (`cfg`).
pub fn coordinates(st: &Fields, cfg: Option<&Config>) -> Result<Option<Place>, String> {
    let gps = part(st, "gps")?;
    if some(gps, "fix").is_some() {
        return Ok(place(position(gps)?));
    }
    let Some(cfg) = cfg else {
        return Ok(None);
    };
    let of = |key| degrees(cfg.get(key).unwrap_or_default());
    Ok(place((of("system.latitude")?, of("system.longitude")?)))
}

/// Its `getGpsInfo` of the other end: its `remote.gps`.
pub fn other_coordinates(sta: &Fields) -> Result<Option<Place>, String> {
    let gps = part(part(sta, "remote")?, "gps")?;
    Ok(place(position(gps)?))
}

/// Its `calculateDistanceFromCoordinates` (meters).
pub fn distance_between(a: Place, b: Place) -> Result<f64, String> {
    // (Python's `** 2` is C's `pow`, whose last digit is not always that of `x * x`, which the
    // compiler makes of an exponent that it sees)
    let square = |x: f64| x.powf(black_box(2.0));
    let (dlat, dlon) = ((b.0 - a.0).to_radians(), (b.1 - a.1).to_radians());
    let north = square(taken("finite", dlat / 2.0)?.sin());
    let cosines =
        taken("finite", a.0.to_radians())?.cos() * taken("finite", b.0.to_radians())?.cos();
    let h = north + cosines * square(taken("finite", dlon / 2.0)?.sin());
    let (root, rest) = (taken("nonnegative", h)?, taken("nonnegative", 1.0 - h)?);
    Ok((EARTH_RADIUS * 2) as f64 * root.sqrt().atan2(rest.sqrt()))
}

/// `x`, or the error of Python's `math` where `sin` and `cos` want a finite one, or `sqrt` one that is
/// not under 0. (NaN goes through both.)
fn taken(wanted: &str, x: f64) -> Result<f64, String> {
    if x.is_infinite() || (wanted == "nonnegative" && x < 0.0) {
        let x = py::float_repr(x);
        return Err(format!("ValueError: expected a {wanted} input, got {x}"));
    }
    Ok(x)
}

/// Its `_getGpsSignal`: the GPS signal from its dilution of precision (with a fix). Above the first of
/// these it is 10 %, above the second one 20 %, and so on.
const GPS_DOP: [f64; 10] = [20.0, 15.0, 10.0, 7.0, 5.0, 3.5, 2.0, 1.5, 1.0, 0.0];

/// Its GPS group: satellites, signal, location and altitude; a msgid each, and its value.
pub fn gps_rows(gps: &Fields) -> Result<[(RowName, &'static str, String); 4], String> {
    let none = || "-".to_owned();
    let fix = int(get(gps, "fix"))? == Some(1);
    let number = |key| js_parse_float(&py::py_str(get(gps, key)));
    let dop = number("dop").unwrap_or(0.0);
    let signal = GPS_DOP.iter().position(|limit| fix && dop > *limit);
    let signal = signal.map_or_else(none, |i| format!("{} %", (i + 1) * 10));
    let place = place(position(gps)?);
    let altitude = number("alt").filter(|_| fix);
    let satellites = whole(gps, "sats")?.to_string();
    let place = place.map_or_else(
        || Ok(none()),
        |(lat, lon)| {
            Ok::<_, String>(format!(
                "{} / {}",
                js_to_fixed(lat, 6)?,
                js_to_fixed(lon, 6)?
            ))
        },
    )?;
    let altitude = altitude.map_or_else(
        || Ok(none()),
        |m| Ok::<_, String>(format!("{} m ({} ft)", js_round(m)?, js_round(3.2808 * m)?)),
    )?;
    Ok([
        (RowName::Satellites, n_("Satellites tracked"), satellites),
        (RowName::GpsSignal, n_("GPS Signal"), signal),
        (RowName::Location, n_("Location"), place),
        (RowName::Altitude, n_("Altitude"), altitude),
    ])
}

/// `_distance_rows`: the distance that it measures (marked when it warns about it) and, if both ends
/// have coordinates (GPS, or the Location of its System page), the one between them.
pub fn distance_rows(
    st: &Fields,
    remote: Option<&Fields>,
    cfg: Option<&Config>,
) -> Result<Vec<Row>, String> {
    let w = part(st, "wireless")?;
    let measured = int(get(remote.unwrap_or(w), "distance"))?;
    let Some(measured) = measured.filter(|_| some(w, "distance").is_some()) else {
        return Ok(Vec::new());
    };
    let marked = |text: String, warn: bool| if warn { text + "  ⚠" } else { text };
    let least = measured.max(MIN_DISTANCE);
    let mut warn = measured != MEASURING && distance_limit_reached(least as f64, st)?;
    let distance = marked(measured_text(measured)?, warn);
    let mut rows = vec![row(RowName::Distance, n_("Distance"), distance)];
    let here = coordinates(st, cfg)?;
    let there = remote.map_or(Ok(None), other_coordinates)?;
    if let Some((here, there)) = here.zip(there) {
        let (between, least) = (distance_between(here, there)?, least as f64);
        let limit = distance_limit_reached(between, st)?;
        let distance = marked(fmt_meters(Num::Float(between))?, limit);
        rows.push(row(
            RowName::CoordinateDistance,
            n_("Distance (coord.)"),
            distance,
        ));
        warn = warn || limit;
        let margin = if least <= MIN_DISTANCE as f64 {
            MIN_DISTANCE as f64
        } else {
            between.max(least) * DISTANCE_TOLERANCE
        };
        if (between - least).abs() > margin && least <= between {
            let message = n_(concat!(
                "⚠ Coordinate-based and propagation-based distances do not ",
                "match."
            ));
            rows.push(row(RowName::DistanceMismatch, "", tr(message, &[])));
        }
    }
    if warn {
        let chanbw = get(w, "chanbw");
        let width = int(chanbw)?.map_or("None".to_owned(), |width| width.to_string());
        let km = js_to_fixed(no_ack_distance(chanbw)? as f64 / 1000.0, 1)?;
        let message = n_(concat!(
            "⚠ In PtMP with \"Flexible (legacy)\" framing, its web warns from ",
            "{km} km at {width} MHz (with a 17 % margin); not with a fixed or ",
            "\"Flexible\" frame."
        ));
        let values = [("width", Arg::Str(&width)), ("km", Arg::Str(&km))];
        rows.push(row(RowName::DistanceLimit, "", tr(message, &values)));
    }
    Ok(rows)
}
