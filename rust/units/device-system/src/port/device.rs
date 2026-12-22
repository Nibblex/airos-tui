//! The Device section of the System page: the device's name, as each web saves it, and, on airOS 8,
//! its switches, its language, the TDD reporting and the Management Radio. As its models read them: a
//! missing key keeps the model's default and a yes/no is `enabled`, `true` or `1`. Which rows it
//! shows depends on the board (board.info).

use airos_tui_core_config::port::config::{Config, dict, gen3, int, model_bool};
use airos_tui_core_config::port::js::js_parse_int;
use airos_tui_core_config::port::py::{self, Kind, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_core_validation::port::validation::v_hostname;
use serde_json::{Map, Value, json};

use super::text::{board_flag, js_len};

pub const DEVICE_NAME_KEY: &str = "resolv.host.1.name";
/// airOS 8: its DeviceModel's rangeLength, [1, 64].
pub const DEVICE_NAME_MAX: usize = 64;

/// A switch: its key, its label, its model's default and when its web shows it.
pub type Switch = (&'static str, &'static str, bool, Option<&'static str>);

/// The switches of its Device section.
pub const DEVICE_SWITCHES: [Switch; 5] = [
    (
        "system.external.reset",
        n_("External Reset"),
        true,
        Some("feature.ext_reset"),
    ),
    ("airview.status", n_("Airview"), true, Some("airview")),
    (
        "system.poe_passthrough",
        n_("POE Passthrough"),
        false,
        Some("feature.poe_passthrough"),
    ),
    (
        "system.autosend_crash_reports",
        n_("Auto-send Crash Reports"),
        false,
        None,
    ),
    ("system.leds.nightmode", n_("LEDs Night Mode"), false, None),
];
pub const UI_LANGUAGE_KEY: &str = "gui.language";
/// Its model's default.
pub const UI_LANGUAGE: &str = "en_US";
pub const TDD_REPORTING_KEY: &str = "radio.1.ff_cap_rep";
pub const TDD_REPORTING: [(i64, &str); 2] = [(0, n_("Default")), (1, n_("DL/UL split based"))];

pub const PROVMODE_KEY: &str = "system.airosx.prov.status";
/// Its Provmodes' DISABLED.
pub const PROVMODE_DISABLED: i64 = -1;

/// The number of a radio in a key of the board.
static RADIO_RE: Pattern = Pattern::new(r"\Aradio\.(\d+)\.");

/// The model's name (board.name), if the board has one.
fn model(board: &Map<String, Value>) -> Option<&Value> {
    board.get("board.name").filter(|name| py::truthy(name))
}

/// The device's name as the System page shows it. airOS 8 shows the model's name (board.name) when
/// the configuration has none.
pub fn device_name(cfg: &Config, flavor: Option<&str>, board: &Map<String, Value>) -> String {
    let name = cfg.get(DEVICE_NAME_KEY).unwrap_or_default();
    if name.is_empty() && flavor == Some("v8") {
        return model(board).map(py::py_str).unwrap_or_default();
    }
    name.to_owned()
}

/// What the web says of a device's name, or `None` if it takes it. airOS 8: required and 1 to 64
/// characters, any of them; airOS 6 keeps 1 to 64 printable ASCII characters.
pub fn device_name_problem(name: &str, flavor: Option<&str>) -> Option<String> {
    if flavor != Some("v8") {
        return v_hostname(name);
    }
    if py::py_strip(name).is_empty() {
        return Some(tr("The device name is required.", &[]));
    }
    (js_len(name) > DEVICE_NAME_MAX).then(|| {
        let max = [("max", Arg::Num(DEVICE_NAME_MAX.to_string()))];
        tr(
            "The device name must be between 1 and {max} characters.",
            &max,
        )
    })
}

/// The keys that saving the name writes. airOS 8 saves the model's own name as empty (the device then
/// uses its model's name) and enables the section (its network model does it on every save).
pub fn device_name_updates(name: &str, flavor: Option<&str>, board: &Map<String, Value>) -> Value {
    let own = flavor == Some("v8") && model(board).is_some_and(|model| model == name);
    let name = if own { "" } else { name };
    json!({ DEVICE_NAME_KEY: name, "resolv.host.1.status": "enabled" })
}

/// Its hasFeatureAirView: not on Gen3 boards, and only if a radio of the board is left out of the web
/// (`radio.N.web_exclude`, the 2.4 GHz one of Gen2 boards). The Python counts from 1 to the largest N
/// of the board's keys: the same radios as the keys that write their N as it does.
pub fn airview_offered(board: &Map<String, Value>) -> Result<bool, String> {
    if gen3(board)? {
        return Ok(false);
    }
    let mut offered = false;
    for (key, value) in board {
        if let Some(found) = RADIO_RE.captures(key) {
            let n = py::int_str(&found[1])?;
            let named = n != "0" && *key == format!("radio.{n}.web_exclude");
            offered |= named && py::truthy(value);
        }
    }
    Ok(offered)
}

/// The switches that its Device section shows on this board.
pub fn device_switches(board: &Map<String, Value>) -> Result<Vec<Switch>, String> {
    let mut shown = Vec::new();
    for switch in DEVICE_SWITCHES {
        let offered = match switch.3 {
            None => true,
            Some("airview") => airview_offered(board)?,
            Some(feature) => board_flag(board, feature)?,
        };
        if offered {
            shown.push(switch);
        }
    }
    Ok(shown)
}

/// Whether one of `DEVICE_SWITCHES` is on, by its key.
pub fn switch_on(cfg: &Config, key: &str) -> Result<bool, String> {
    let switch = DEVICE_SWITCHES.iter().find(|switch| switch.0 == key);
    let default = switch.ok_or("StopIteration: ")?.2;
    Ok(model_bool(cfg, key, default))
}

/// The language of its web.
pub fn ui_language(cfg: &Config) -> &str {
    let language = cfg.get(UI_LANGUAGE_KEY);
    language
        .filter(|lang| !lang.is_empty())
        .unwrap_or(UI_LANGUAGE)
}

/// A language as its web's list names it (its code, if not in the list).
pub fn language_name(code: &str, languages: &[Value]) -> Result<String, String> {
    for language in languages {
        let language = dict(language)?;
        if language.get("code").is_some_and(|other| other == code) {
            let name = language.get("lang").filter(|name| py::truthy(name));
            return Ok(name.map_or_else(|| code.to_owned(), py::py_str));
        }
    }
    Ok(code.to_owned())
}

/// Whether a status says `key`.
fn says(st: &Map<String, Value>, key: &str) -> bool {
    st.get(key).is_some_and(py::truthy)
}

/// Its "Fixed TDD Framing Capacity Reporting" row: an access point, not a Gen3 board.
pub fn tdd_reporting_offered(
    st: &Map<String, Value>,
    board: &Map<String, Value>,
) -> Result<bool, String> {
    Ok(!gen3(board)? && says(st, "ap"))
}

/// It can only be changed in PtMP with a frame other than "Flexible (legacy)".
pub fn tdd_reporting_editable(st: &Map<String, Value>) -> bool {
    says(st, "ap") && !says(st, "ptp") && says(st, "tdd_duration")
}

/// Which of `TDD_REPORTING` it is.
pub fn tdd_reporting(cfg: &Config) -> Result<i64, String> {
    let n = js_parse_int(cfg.get(TDD_REPORTING_KEY).unwrap_or_default())?;
    Ok(n.unwrap_or(0))
}

/// Whether the board has a Management Radio: Gen2 and Gen3 ones.
pub fn management_radio_offered(board: &Map<String, Value>) -> Result<bool, String> {
    Ok(board_flag(board, "feature.g2")? || gen3(board)?)
}

/// "Management Radio on startup".
pub fn provmode_startup(cfg: &Config) -> bool {
    model_bool(cfg, PROVMODE_KEY, true)
}

/// Its provmode.status and the seconds left, from status.cgi; DISABLED when it has none.
pub fn provmode_state(status: &Map<String, Value>) -> Result<(i64, Option<i64>), String> {
    let Some(Kind::Dict(provmode)) = status.get("provmode").map(py::kind) else {
        return Ok((PROVMODE_DISABLED, None));
    };
    let number = |key: &str| provmode.get(key).map_or(Ok(None), int);
    let state = number("status")?.unwrap_or(PROVMODE_DISABLED);
    Ok((state, number("timeout")?))
}

/// Its isManagementRadioUp: anything but DISABLED (its button then says "Disable").
pub fn management_radio_up(status: &Map<String, Value>) -> Result<bool, String> {
    Ok(provmode_state(status)?.0 != PROVMODE_DISABLED)
}
