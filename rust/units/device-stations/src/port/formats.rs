//! The formats of the web's stations table.

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::js::{js_round, js_to_fixed};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::formats::whole;
use airos_tui_device_status::port::num::{fixed, over};
use airos_tui_device_status::port::value::Fields;
use serde_json::Value;

/// The web's `formatBPS`: bps, kbps (1 decimal) or Mbps (2 decimals).
pub fn fmt_bps(bps: Option<f64>) -> Result<String, String> {
    let Some(bps) = bps else {
        return Ok("-".to_owned());
    };
    let whole = js_round(bps)?;
    if whole < 1000 {
        Ok(format!("{whole} bps"))
    } else if js_round(bps / 1000.0)? < 1000 {
        Ok(format!("{} kbps", js_to_fixed(bps / 1000.0, 1)?))
    } else {
        Ok(format!("{} Mbps", js_to_fixed(bps / 1e6, 2)?))
    }
}

/// The web's `getElapsedTime`: HH:MM:SS, with the days before.
pub fn fmt_elapsed(seconds: &Value) -> Result<String, String> {
    let s = int(seconds)?.unwrap_or(0);
    let (days, rest) = (s.div_euclid(86400), s.rem_euclid(86400));
    let (hours, minutes, seconds) = (rest / 3600, rest / 60 % 60, rest % 60);
    let time = format!("{hours:02}:{minutes:02}:{seconds:02}");
    Ok(match days {
        0 => time,
        1 => format!("{days} {} {time}", tr("day", &[])),
        _ => format!("{days} {} {time}", tr("days", &[])),
    })
}

/// The web's "Link Potential": the mean of the average link scores, or n/a.
pub fn link_potential(sta: &Fields) -> Result<String, String> {
    let [down, up] = ["dl_avg_linkscore", "ul_avg_linkscore"].map(|key| whole(sta, key));
    let mean = over(i128::from(down?) + i128::from(up?), 2);
    let text = js_to_fixed(mean, 1)?;
    Ok(match text.parse::<f64>() {
        Ok(0.0) => "n/a".to_owned(),
        Ok(mean) if mean > 100.0 => "100%".to_owned(),
        _ => format!("{text}%"),
    })
}

/// `_mbps`.
pub fn mbps(kbps: &Value) -> Result<String, String> {
    let kbps = int(kbps)?;
    Ok(kbps.map_or("-".to_owned(), |kbps| {
        format!("{} Mbps", fixed(over(kbps.into(), 1000), 2))
    }))
}

/// The share of the time on the air that an end uses, which comes in tenths.
pub fn airtime(end: &Fields) -> Result<String, String> {
    let usage = over(whole(end, "usage")?.into(), 10);
    Ok(format!("{} %", fixed(usage, 1)))
}
