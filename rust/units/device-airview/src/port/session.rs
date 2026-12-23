//! airView's state in the status, its messages, and its dialog's loop over a device, which asks
//! nothing here: it says when it wants the status, takes what somebody read, and gives its interval.

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_system::port::device::{management_radio_up, provmode_state};
use serde_json::{Map, Value};

use super::data::{AirviewData, NOISE_NAMES, Read};
use super::num::int_to_float;
use super::views::{
    INSTANT_GLYPH, LocalTime, PROB_GLYPHS, PROB_TICKS, legend, noise_lines, power_legend,
    waterfall_lines, waveform_lines,
};

/// Its runInterval, in seconds: 800 ms, and 400 ms if nothing was new.
pub const AIRVIEW_READ: f64 = 0.8;
pub const AIRVIEW_IDLE: f64 = 0.4;
/// Its statusReloadInterval, in seconds (whether it is enabled…).
pub const AIRVIEW_STATUS_EVERY: f64 = 1.0;
/// Its services.airview: 0 off, 2 running (3: the management radio has it, as a real 8.7.14 says).
pub const AIRVIEW_RUNNING: i64 = 2;
pub const AIRVIEW_VIEWS: [&str; 4] = ["waveform", "waterfall", "noise60", "noise3600"];

/// Its services.airview (0 off, 2 running), as a number (NaN if it is not one).
pub fn airview_state(status: &Map<String, Value>) -> Result<f64, String> {
    let Some(Kind::Dict(services)) = status.get("services").map(py::kind) else {
        return Ok(0.0);
    };
    let Some(state) = services.get("airview") else {
        return Ok(0.0);
    };
    Ok(match py::kind(state) {
        Kind::Bool(on) => f64::from(u8::from(on)),
        Kind::Int(digits) => int_to_float(&digits)?,
        Kind::Float(x) => x,
        Kind::Str(text) => py::py_float(text).unwrap_or(f64::NAN),
        Kind::None | Kind::List(_) | Kind::Dict(_) => f64::NAN,
    })
}

/// Its isEnabledAirview.
pub fn airview_enabled(status: &Map<String, Value>) -> Result<bool, String> {
    Ok(airview_state(status)? > 0.0)
}

/// Its isRunningAirview: only then its Tools menu opens it.
pub fn airview_running(status: &Map<String, Value>) -> Result<bool, String> {
    Ok(airview_state(status)? == AIRVIEW_RUNNING as f64)
}

/// Its secondsToHms: "1 hour, 2 minutes, 3 seconds", without the parts at 0.
pub fn seconds_to_hms(t: i64) -> String {
    let (h, rest) = (t.div_euclid(3600), t.rem_euclid(3600));
    let (m, s) = (rest / 60, rest % 60);
    let parts = [
        (h, n_("{n} hour"), n_("{n} hours")),
        (m, n_("{n} minute"), n_("{n} minutes")),
        (s, n_("{n} second"), n_("{n} seconds")),
    ];
    let shown = parts.into_iter().filter(|(n, ..)| *n > 0);
    let shown = shown.map(|(n, one, more)| {
        tr(
            if n == 1 { one } else { more },
            &[("n", Arg::Num(n.to_string()))],
        )
    });
    shown.collect::<Vec<_>>().join(", ")
}

pub fn management_radio_text(status: &Map<String, Value>) -> Result<String, String> {
    let left = seconds_to_hms(provmode_state(status)?.1.unwrap_or(0));
    let text = n_("Management radio is enabled. airView functionality will be restored in {time}.");
    Ok(tr(text, &[("time", Arg::Str(&left))]))
}

/// What its web says of an airView that is off.
fn disabled() -> String {
    tr("airView is disabled. It can be enabled in System tab.", &[])
}

/// Why its Tools menu does not open it (it shows it greyed out).
pub fn airview_off_text(status: &Map<String, Value>) -> Result<String, String> {
    if !airview_enabled(status)? {
        return Ok(disabled());
    }
    if management_radio_up(status)? {
        return management_radio_text(status);
    }
    let text = n_(concat!(
        "airView is not running on the device now (its web shows it greyed out). Try ",
        "again in a moment.",
    ));
    Ok(tr(text, &[]))
}

/// Its airView dialog's loop (its runAjax). Each step: the status, if `wants_status` says so, and
/// then a read of /airviewdata.cgi, both given to it as they came; and `interval`, how long until the
/// next one.
#[derive(Clone, Debug)]
pub struct AirviewSession {
    pub model: AirviewData,
    /// The last one read, until another one is.
    pub status: Map<String, Value>,
    /// When it last asked for it.
    status_at: Option<f64>,
    /// The message over its views.
    pub blocked: Option<String>,
    /// The last read, if it failed (over them).
    pub error: Option<String>,
    /// Its runInterval, in seconds.
    pub interval: f64,
}

impl AirviewSession {
    /// `status` may be empty: none was read.
    pub fn new(status: Map<String, Value>) -> Self {
        Self {
            model: AirviewData::default(),
            status,
            status_at: None,
            blocked: None,
            error: None,
            interval: AIRVIEW_READ,
        }
    }

    /// Whether the step that starts at `now` reads the status: if a second went by since the last one
    /// that did. `now` is in seconds, of any clock that does not go back; one for the whole step.
    pub fn wants_status(&self, now: f64) -> bool {
        self.status_at
            .is_none_or(|at| now - at >= AIRVIEW_STATUS_EVERY)
    }

    /// What the status that it wanted at `now` gave: none if it failed, and the last one stays.
    pub fn give_status(&mut self, now: f64, status: Option<Map<String, Value>>) {
        if let Some(status) = status {
            self.status = status;
        }
        self.status_at = Some(now);
    }

    /// What /airviewdata.cgi gave, or the text of its error, and what its dialog does with it. An
    /// error when the status or the read has something that the Python raises with, or announces more
    /// than the kernel gives (`AirviewData::calculate`): the session does not go on.
    pub fn give_read(&mut self, read: Result<&Value, String>) -> Result<(), String> {
        let read = match read {
            Ok(read) => read,
            // (with the management radio on: empty)
            Err(error) => {
                if management_radio_up(&self.status)? {
                    self.blocked = Some(management_radio_text(&self.status)?);
                } else {
                    self.error = Some(error);
                }
                return Ok(());
            }
        };
        let Some(read) = Read::new(read)? else {
            self.error = Some(tr("Its airView data is not what this program knows.", &[]));
            return Ok(());
        };
        self.error = None;
        // (with no status read, it is not known)
        if !self.status.is_empty() && !airview_enabled(&self.status)? {
            self.blocked = Some(disabled());
            return Ok(());
        }
        self.blocked = None;
        self.interval = if self.model.is_updated(&read) {
            self.model.add_data(read);
            self.model.calculate()?;
            AIRVIEW_READ
        } else {
            AIRVIEW_IDLE
        };
        Ok(())
    }
}

/// A view's text for `width` × `height` characters: the message over it when there is one, or the
/// view with its legend and its frequency axis. `view` is one of `AIRVIEW_VIEWS`; `now` and `local`,
/// as in `noise_lines`.
pub fn airview_text(
    session: &mut AirviewSession,
    view: &str,
    width: usize,
    height: usize,
    now: f64,
    local: LocalTime,
) -> Result<String, String> {
    if let Some(blocked) = &session.blocked {
        return Ok(blocked.clone());
    }
    let (model, mut lines) = (&mut session.model, Vec::new());
    if let Some(error) = session.error.as_ref().filter(|error| !error.is_empty()) {
        lines.push(tr("No answer: {error}", &[("error", Arg::Str(error))]));
    }
    if model.data.is_none() {
        lines.push(tr("Waiting for its first data…", &[]));
        return Ok(lines.join("\n"));
    }
    // (without its margin and " MHz")
    let w = width.saturating_sub(10).max(10);
    let rows = |head: &[String]| height.saturating_sub(head.len() + 2).max(4);
    let power = tr("Power (dBm) per MHz", &[]);
    if view == "waveform" {
        let legend = tr("Probability", &[]) + ": " + &legend(&PROB_GLYPHS, PROB_TICKS);
        let now_legend = format!("{INSTANT_GLYPH} {}", tr("the power right now", &[]));
        lines.push(tr("Waveform View", &[]) + " · " + &power);
        // (narrow: its own line, not wrapped)
        if legend.chars().count() + 3 + now_legend.chars().count() <= width {
            lines.push(legend + "   " + &now_legend);
        } else {
            lines.extend([legend, now_legend]);
        }
        lines.extend(waveform_lines(model, w, rows(&lines))?);
        return Ok(lines.join("\n"));
    }
    let (title, what) = if view == "waterfall" {
        (
            n_("Waterfall View"),
            n_(concat!("a row per new read, the newest at the ", "bottom")),
        )
    } else {
        let hours = usize::from(view == "noise3600");
        model.anze_interval = NOISE_NAMES[hours].0;
        (n_("Ambient Noise Level"), NOISE_NAMES[hours].1)
    };
    lines.push(tr(title, &[]) + " · " + &tr(what, &[]));
    lines.push(power + ": " + &power_legend());
    if view == "waterfall" {
        lines.extend(waterfall_lines(model, w, rows(&lines))?);
    } else if let Some(body) = noise_lines(model, w, rows(&lines), now, local)? {
        lines.extend(body);
    } else if !management_radio_up(&session.status)? {
        let text = n_("Gathering data... This may take up to 1 hour to populate.");
        lines.push(tr(text, &[]));
    }
    Ok(lines.join("\n"))
}
