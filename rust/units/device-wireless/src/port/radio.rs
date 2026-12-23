//! The radio, as each web computes it: the bands, the modes, the antennas, the widths and the
//! frames of airOS 8; the band, the country and the ACK timings of airOS 6.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::{Config, gen3};
use airos_tui_core_config::port::js::js_round;
use airos_tui_core_config::port::py;
use airos_tui_device_limits::port::limits::{Antenna, V6_CAPS_KEY, board_antennas};
use serde_json::{Map, Value};

use super::tables::{
    BULLET_AC_SYSIDS, CHANBW_AUTO, CHANBW_AUTO_AP, GENERIC_ANTENNAS, LIGHT_HALF, V6_CAP_FAST_CLOCK,
    V6_CAP_NO_HT40,
};
use super::text::{
    State, board_number, board_text, cfg_number, number, quotient, slice, text, yes,
};

type Board = Map<String, Value>;

/// airOS 6, and airOS 8 except the Gen3 boards (their 60 GHz radio is another page).
pub fn wireless_supported(flavor: Option<&str>, board: &Board) -> Result<bool, String> {
    Ok(flavor == Some("v6") || !gen3(board)?)
}

/// A channel width as a text says it before "MHz": airOS 8's automatic one (a station's 20/40/80)
/// as the widths it picks from.
pub fn width_number(chanbw: i64) -> String {
    if chanbw == CHANBW_AUTO {
        "20/40/80".to_owned()
    } else {
        chanbw.to_string()
    }
}

// -- airOS 8 --

/// Whether it has 5 GHz and 2.4 GHz according to `radio.1.ieee_modes` (`hasIeeeModeA/G`).
pub fn v8_bands(board: &Board) -> Result<(bool, bool), String> {
    let modes = board_number(board, "radio.1.ieee_modes")?.unwrap_or(0);
    Ok((modes & 5 != 0, modes & 10 != 0))
}

/// The wireless modes the web offers (`getAvailableModes`); all four if board.info does not say.
pub fn v8_modes(board: &Board) -> Vec<&'static str> {
    let modes = [
        ("ap-ptp", "radio.1.ptp_only"),
        ("ap-ptmp", "radio.1.ptmp_only"),
        ("sta-ptp", "radio.1.ptp_sta"),
        ("sta-ptmp", "radio.1.ptmp_sta"),
    ];
    let says = modes.iter().any(|(_, key)| board.contains_key(*key));
    let offered = |key| match board.get(key) {
        None | Some(Value::Null) => false,
        Some(value) => value != "" && value != "0",
    };
    let modes = modes.into_iter().filter(|(_, key)| !says || offered(*key));
    modes.map(|(mode, _)| mode).collect()
}

/// `GENERIC_ANTENNAS`, as `board_antennas` gives the board's.
fn generic_antennas() -> impl Iterator<Item = Antenna> {
    (GENERIC_ANTENNAS.into_iter()).map(|(id, name, gain, band)| Antenna {
        gain,
        band,
        ..choice(id, name)
    })
}

/// An antenna of the page's list that is no antenna.
fn choice(id: i64, name: &str) -> Antenna {
    Antenna {
        id,
        name: name.into(),
        gain: 0,
        builtin: false,
        band: 0,
    }
}

/// `getAntennas()`: the antennas of the band, "Select.." on dual-band boards and "Custom.." if there
/// is an external one.
pub fn v8_antenna_choices(board: &Board, ieee: &str) -> Result<Vec<Antenna>, String> {
    let mut antennas = board_antennas(board)?;
    let external = antennas.iter().any(|a| !a.builtin);
    let mut out = Vec::new();
    if v8_bands(board)? == (true, true) {
        let sysid = board_text(board, "board.sysid")?.to_lowercase();
        if BULLET_AC_SYSIDS.contains(&sysid.as_str()) {
            antennas.extend(generic_antennas());
        }
        let band = if ieee.to_uppercase().contains('G') {
            1
        } else {
            2
        };
        antennas.retain(|a| a.band & band != 0);
        out.push(choice(-1, "Select.."));
    }
    out.extend(antennas);
    if external {
        out.push(choice(0, "Custom.."));
    }
    Ok(out)
}

/// `_v8_antenna_by_id`, whose gain is all that is read: the gain of the antenna with that id.
fn gain_of(board: &Board, id: i64) -> Result<Option<i64>, String> {
    let mut antennas = board_antennas(board)?.into_iter().chain(generic_antennas());
    Ok(antennas.find(|a| a.id == id).map(|a| a.gain))
}

/// `_v8_antenna_id`, the antenna cfgMap's `getValue()`: the configured one, or the one whose gain
/// matches.
pub fn v8_antenna_id(cfg: &Config, board: &Board, ieee: &str) -> Result<i64, String> {
    let default = board_number(board, "radio.1.def_antenna")?;
    let default = default.filter(|&id| id != 0).unwrap_or(-1);
    let default_gain = gain_of(board, default)?;
    let set = |key| cfg.get(key).is_some_and(|value| !value.is_empty());
    let id = if set("radio.1.antenna.id") {
        cfg_number(cfg, "radio.1.antenna.id")
    } else {
        Some(default)
    };
    let Some(id) = id.filter(|&id| id != 0) else {
        return Ok(id.unwrap_or(default));
    };
    let current = gain_of(board, id)?;
    let gain = if set("radio.1.antenna.gain") {
        cfg_number(cfg, "radio.1.antenna.gain")
    } else {
        Some(default_gain.unwrap_or(0))
    };
    let mut choices = v8_antenna_choices(board, ieee)?;
    choices.sort_by_key(|a| a.gain);
    let Some(gain) = gain.filter(|&gain| current != Some(gain)) else {
        return Ok(id);
    };
    // (the first one with that gain or more; if none has it, the last one)
    let near = choices.iter().find(|a| a.gain >= gain);
    Ok(near.or(choices.last()).map_or(id, |a| a.id))
}

/// What the `ieeeMode` cfgMap writes: `auto` for the automatic widths of single-band boards, if not
/// the band and the width (20, 40 or 80).
pub fn v8_ieee_mode(st: &State, board: &Board) -> Result<String, String> {
    let width = number(st, "chanbw")?;
    let (has_a, has_g) = v8_bands(board)?;
    let dual = has_a && has_g;
    if width == 0 && !dual {
        return Ok("auto".to_owned());
    }
    let base = match (dual, has_g) {
        (true, _) => text(st, "ieee")?,
        (_, true) => "11nght",
        _ => "11acvht",
    };
    let width = match width {
        // (dual band: the widest width the list starts with)
        0 if yes(st, "ptp")? && base == "11acvht" => 80,
        0 => 40,
        20 | 80 => width,
        _ if width < 40 => 20,
        _ => 40,
    };
    Ok(format!("{base}{width}"))
}

/// `getAvailableChanbw()` of an access point: the widths of the board that have channels in the
/// country (`available` says of each if it has, or that nobody knows), at most 40 MHz in PtMP, widest
/// first.
pub fn v8_widths(
    st: &State,
    board: &Board,
    available: impl Fn(i64) -> Result<bool, String>,
) -> Result<Vec<i64>, String> {
    let mut raw = board_text(board, "radio.1.chanbw")?.replace('"', "");
    if text(st, "ieee")? == "11nght" {
        let own = board_text(board, "radio.1.chanbw_g")?;
        if !own.is_empty() {
            raw = own.to_owned();
        }
    }
    let mut widths = BTreeSet::new();
    for width in raw.split(',').filter_map(|width| py::py_int(width).ok()) {
        if width != 0 && width % 10 == 0 && available(width)? {
            widths.insert(width);
        }
    }
    if !yes(st, "ptp")? {
        widths.retain(|&w| w <= 40);
    }
    Ok(widths.into_iter().rev().collect())
}

/// The station's list: Auto (-1), the automatic widths together (0, or the only one) and the others.
pub fn v8_station_widths(
    st: &State,
    board: &Board,
    available: impl Fn(i64) -> Result<bool, String>,
) -> Result<Vec<i64>, String> {
    let widths = v8_widths(st, board, available)?;
    let auto: Vec<i64> = [20, 40, 80]
        .into_iter()
        .filter(|w| widths.contains(w))
        .collect();
    let mut out = vec![CHANBW_AUTO_AP];
    match auto[..] {
        [] => {}
        [only] => out.push(only),
        _ => out.push(CHANBW_AUTO),
    }
    out.extend(widths.into_iter().filter(|w| !auto.contains(w)));
    Ok(out)
}

/// `getAvailableFFDlRatios()`: the download/upload splits of a fixed frame.
pub fn v8_tdd_ratios(duration: i64, width: i64) -> &'static [i64] {
    match (duration, width) {
        (8000 | 10000, 10) => &[67],
        (_, 10) => &[],
        (8000 | 10000, _) => &[50, 67, 75],
        (5000, _) => &[50, 67],
        _ => &[],
    }
}

// -- airOS 6 --

/// A 5 GHz radio (`$radio["ieee_mode_a"]`): from board.info if it says, if not from the mode or the
/// frequency in use.
pub fn v6_band_a(cfg: &Config, board: &Board) -> bool {
    if let Some(flag) = board
        .get("radio.1.ieee_mode_a")
        .filter(|flag| !flag.is_null())
    {
        return flag == "1";
    }
    let ieee = cfg.get("radio.1.ieee_mode").unwrap_or_default();
    let ieee = ieee.to_lowercase();
    if ieee.starts_with("11na") || ieee == "a" {
        return true;
    }
    if ieee.starts_with("11ng") || ["b", "g"].contains(&ieee.as_str()) {
        return false;
    }
    let freq = cfg_number(cfg, "radio.1.freq").filter(|&freq| freq != 0);
    freq.unwrap_or(5000) > 4000
}

/// `_v6_country`, `cfg_get_country()`: the board's if it is fixed; 2000 + code for "licensed" ones.
pub fn v6_country(cfg: &Config, board: &Board) -> Result<i64, String> {
    let own = board_number(board, "radio.1.ccode")?.filter(|&cc| cc != 0);
    let own = own.unwrap_or(840);
    let fixed = board_number(board, "radio.1.ccode_locked")? == Some(1)
        || board_number(board, "radio.1.ccode_fixed")? == Some(1);
    let country = if fixed || !cfg.contains("radio.countrycode") {
        own
    } else {
        cfg_number(cfg, "radio.countrycode").unwrap_or(0)
    };
    let licensed = cfg_number(cfg, "radio.countrylicense").unwrap_or(0) == country;
    Ok(if licensed {
        country.saturating_add(2000)
    } else {
        country
    })
}

/// `get_timings()` of airOS 6: the ACK timeout of distance 0 and the largest one, in µs, for an
/// `ieee_mode` and a channel width. `fast_clock`: a 5 GHz radio with the clock of 2.4 GHz
/// (`fast_clock_mode()` gives it those timings).
pub fn v6_ack_timings(mode: &str, chanbw: i64, fast_clock: bool) -> (i64, i64) {
    let mode = match mode {
        "11naht40minus" | "11naht40plus" | "11naht40" if fast_clock => "11nght40",
        "1" | "a" | "11naht20" if fast_clock => "11nght20",
        _ => mode,
    };
    // The largest one at 5 MHz, at 10 MHz and at the others.
    let (slot, tops) = match mode {
        "1" | "a" | "11naht20" => (9, [1638, 819, 409]),
        "2" | "b" => (20, [744; 3]), // (long slot)
        "11nght40minus" | "11nght40plus" | "11nght40" => (9, [186; 3]),
        "3" | "gt" | "g" | "pureg" | "11nght20" => (9, [1489, 744, 372]),
        _ => (9, [204; 3]), // (HT40 at 5 GHz and the turbo modes)
    };
    let [at_5, at_10, wide] = tops;
    match chanbw {
        1..=5 => (-5 + 80 + 10, at_5),
        6..=10 => (-5 + 40 + 10, at_10),
        _ => (slot + 4 + 10, wide),
    }
}

/// `_v6_fast_clock`: its radio has the fast clock; without its capabilities, as if it had it (the
/// shorter timings: no distance the web might not allow).
pub fn v6_fast_clock(board: &Board) -> Result<bool, String> {
    let caps = board_number(board, V6_CAPS_KEY)?;
    Ok(caps.is_none_or(|caps| caps & V6_CAP_FAST_CLOCK != 0))
}

/// `_v6_full_mode`: the `radio.1.ieee_mode` that saving the page writes (11naht20, 11naht40plus…).
pub fn v6_full_mode(st: &State) -> Result<String, String> {
    let ieee = text(st, "ieee")?;
    if ieee.chars().count() != 6 {
        return Ok(ieee.to_owned());
    }
    Ok(if number(st, "chanbw")? != 40 {
        format!("{ieee}20")
    } else if text(st, "wmode6")? != "sta" {
        format!("{ieee}40{}", text(st, "ext")?)
    } else {
        format!("{ieee}40")
    })
}

/// The farthest distance airOS 6's Advanced page lets you set, in metres. Its slider goes from the
/// ACK timeout of distance 0 to the largest one (`get_timings()`, with the mode
/// `cfg_get_ieee_mode()` reads), 150 m per microsecond, or up to the board's own distance limit; it
/// saves multiples of 150 m.
pub fn v6_max_distance(st: &State, board: &Board) -> Result<i64, String> {
    let caps = board_number(board, V6_CAPS_KEY)?.unwrap_or(0);
    let mut mode = v6_full_mode(st)?;
    if board_number(board, "radio.1.ccode_fixed")? == Some(1) && caps & V6_CAP_NO_HT40 != 0 {
        // (11naht or 11nght: get_timings() gives them 204)
        mode = slice(text(st, "ieee")?, 0, 6).to_owned();
    }
    let (base, top) = v6_ack_timings(&mode, number(st, "chanbw")?, v6_fast_clock(board)?);
    let (base, mut top) = (base as f64, top as f64); // (some hundreds)
    let limit = board_number(board, "radio.1.distance_limit_km")?;
    if let Some(km) = limit.filter(|&km| km != 0) {
        top = base + quotient(2 * i128::from(km) * 1000, 300) + 0.5;
    }
    Ok(js_round((top - base).max(0.0))?.saturating_mul(LIGHT_HALF))
}
