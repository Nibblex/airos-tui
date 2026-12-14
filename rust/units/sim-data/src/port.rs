//! The Rust port of `airos_simulator/data.py`.
//!
//! This file holds only the four recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The simulator's Python-semantics helpers live in
//! `port/py.rs`, CPython's `Random` in `port/pyrandom.rs`, the data in `port/tables.rs`, and
//! `airview_payload`, which the bridge keeps in Python and the fingerprint test proves, in
//! `port/airview.rs` (AD-25, AD-26).

#![forbid(unsafe_code)]

pub mod airview;
pub mod py;
pub mod pyrandom;
pub mod tables;

use serde_json::{Value, json};

/// Port of `channels_of` (`airos_simulator/data.py:294`): each channel as the tuple Python
/// returns; `cc` of any shape, read as `_cc` reads it.
pub fn channels_of(cc: Value) -> Result<Vec<Value>, String> {
    let channels = tables::channels(tables::cc(&cc)?);
    Ok(channels
        .iter()
        .map(|&(f, c, w, e)| json!({"$tuple": [f, c, w, e]}))
        .collect())
}

/// Port of `regdomain_v8` (`airos_simulator/data.py:305`).
///
/// The login's rd and /api/regdomain's data, as a real 8.7.25 gives them (checked against its
/// API, emulated): a line with the country, then one per channel: control and center
/// frequencies, channel, band, width, maximum EIRP, a code (1 from 10 to 30 MHz; from 40 to 60,
/// 2 or 4, its extension above or below; 8 at 80; plus 128 with DFS) and two 1s. A country it
/// does not know: nothing.
///
/// `cc` defaults to `484` in the source. It is an `i64`, as the bridge typed it from that
/// default, while the source reads any value through `_cc`: a native caller passes
/// `tables::cc(&value)?`, or `484` for the default (`regdomain_v8(x)` is
/// `regdomain_v8(_cc(x))`, checked on every recorded `cc`).
pub fn regdomain_v8(cc: i64) -> Result<Vec<String>, String> {
    let Some((name, iso, chans)) = tables::country(cc).filter(|(_, _, chans)| !chans.is_empty())
    else {
        return Ok(Vec::new());
    };
    let mut lines = vec![format!(
        "{name} ({iso}, 0x0, {cc}) RD_SIM (0x0, 0) X (gain=0)"
    )];
    for &(f, c, bw, e) in chans {
        let mut code = if bw <= 30 {
            1
        } else if bw >= 80 {
            8
        } else if c >= f {
            2
        } else {
            4
        };
        code |= if tables::DFS.contains(&f) { 128 } else { 0 };
        let band = if c > 4000 { "A" } else { "G" };
        let channel = (f - 5000).div_euclid(5);
        lines.push(format!(
            "{f} {c} {channel:3} {band} {bw} {:.1} {code:3}  1  1",
            e as f64
        ));
    }
    Ok(lines)
}

/// Port of `regdomain_v6` (`airos_simulator/data.py:323`).
///
/// airOS 6's regdomain_by_country.cgi, as a list the simulator sends as JSON: a line with the
/// country, then one per channel of width `bw` (flags 1, plus 2 or 4 above or below at 40 MHz,
/// plus 8 with DFS), then an empty one, as the source ends it; a country it does not know: two
/// empty lines.
///
/// `cc` defaults to `484` in the source. As in `regdomain_v8`, it is an `i64` where the source
/// reads any value through `_cc`: a native caller passes `tables::cc(&value)?`, or `484`.
pub fn regdomain_v6(bw: i64, cc: i64) -> Result<Vec<String>, String> {
    let Some((name, iso, chans)) = tables::country(cc).filter(|(_, _, chans)| !chans.is_empty())
    else {
        return Ok(vec![String::new(); 2]);
    };
    let mut lines = vec![format!("{name} ({iso}), 0x0, {cc}")];
    // columns: frequency, channel, mode, width, EIRP, flags (1 + 2 above + 4 below; 8 DFS),
    // ubnt, obey
    for &(f, c, b, e) in chans.iter().filter(|&&(_, _, b, _)| b == bw) {
        let side = if b == 40 {
            if c > f { 2 } else { 4 }
        } else {
            0
        };
        let flags = 1 | (if tables::DFS.contains(&f) { 8 } else { 0 }) | side;
        lines.push(format!(
            "{f} {} A {b} {e}.0 {flags} 1 1",
            (f - 5000).div_euclid(5)
        ));
    }
    lines.push(String::new());
    Ok(lines)
}

/// Port of `country_options` (`airos_simulator/data.py:337`): the `<option>`s cc_change.cgi
/// lists (airOS 6), by name.
pub fn country_options() -> Result<String, String> {
    let mut countries: Vec<_> = tables::COUNTRIES.iter().collect();
    countries.sort_by_key(|(_, (name, _, _))| *name);
    let options = countries
        .iter()
        .map(|(cc, (name, _, _))| format!("<option value=\"{cc}\">{name}</option>"));
    Ok(options.collect())
}
