//! The Location of the System page (airOS 8, boards without GPS). The device keeps the height in
//! meters; its web shows it in feet in two countries.

use airos_tui_core_config::port::config::Config;
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value};

use super::text::{board_flag, item, or_none, text};

/// A field: its name, its key, its label, its range and what its web says out of it.
pub struct Field {
    pub name: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub low: i64,
    pub high: i64,
    message: &'static str,
}

pub const LOCATION_FIELDS: [Field; 3] = [
    Field {
        name: "lat",
        key: "system.latitude",
        label: n_("Latitude"),
        low: -90,
        high: 90,
        message: n_("Latitude must be between {low} and {high}"),
    },
    Field {
        name: "lon",
        key: "system.longitude",
        label: n_("Longitude"),
        low: -180,
        high: 180,
        message: n_("Longitude must be between {low} and {high}"),
    },
    Field {
        name: "height",
        key: "system.height",
        label: n_("Device Height"),
        low: 0,
        high: 10000,
        message: n_("Device Height must be between {low} and {high}"),
    },
];
/// Its isNumber, whole (without `1,000`, which it takes and then cannot compare).
static NUMBER_RE: Pattern = Pattern::new(r"\A-?[0-9]+(?:\.[0-9]+)?\z");
pub const FEET_PER_METER: f64 = 3.2808399;

/// Whether its web offers the Location.
pub fn location_offered(board: &Map<String, Value>) -> Result<bool, String> {
    Ok(!board_flag(board, "feature.gps")?)
}

/// Each field's value, by its name.
pub fn location(cfg: &Config) -> Map<String, Value> {
    let value = |field: &Field| cfg.get(field.key).unwrap_or_default().into();
    let fields = LOCATION_FIELDS.iter();
    fields
        .map(|field| (field.name.to_owned(), value(field)))
        .collect()
}

/// The number of a text that `NUMBER_RE` takes once stripped.
fn number(text: &str) -> Option<f64> {
    let text = py::py_strip(text);
    NUMBER_RE.is_match(text).then(|| py::py_float(text))?
}

/// Its range for a field (meters for the height); an empty one is fine: they are optional.
pub fn location_problem(field: &str, value: &Value) -> Result<Option<String>, String> {
    let text = py::py_str(value);
    if py::py_strip(&text).is_empty() {
        return Ok(None);
    }
    let field = LOCATION_FIELDS.iter().find(|other| other.name == field);
    let field = field.ok_or("StopIteration: ")?;
    let range = field.low as f64..=field.high as f64;
    if number(&text).is_some_and(|n| range.contains(&n)) {
        return Ok(None);
    }
    let ends = [
        ("low", Arg::Num(field.low.to_string())),
        ("high", Arg::Num(field.high.to_string())),
    ];
    Ok(Some(tr(field.message, &ends)))
}

/// The keys that its web saves for the Location (null: delete).
pub fn plan_location(loc: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let fields = LOCATION_FIELDS.iter().map(|field| {
        let value = text(item(loc, field.name)?, "strip")?;
        let value = or_none(&py::py_strip(value).into());
        Ok((field.key.to_owned(), value))
    });
    fields.collect()
}

/// Its web shows the height in feet in the United States and the United Kingdom.
pub fn imperial(country: Option<i64>) -> bool {
    matches!(country, Some(840 | 826))
}

/// The height as its field shows it: meters, or whole feet.
pub fn height_shown(meters: &str, feet: bool) -> Result<String, String> {
    if !feet || number(meters).is_none() {
        return Ok(meters.to_owned());
    }
    // (`float()` takes the text as it is, and U+001C to U+001F, which `strip()` takes off, are no
    // white space for it)
    let height = py::py_float(meters).ok_or_else(|| {
        format!(
            "ValueError: could not convert string to float: {}",
            repr(meters)
        )
    })?;
    let shown = (height * FEET_PER_METER + 0.5).floor();
    Ok(py::whole_str(py::finite(shown)?))
}

/// What it keeps of what is typed: meters (from feet, with one decimal).
pub fn height_saved(text: &str, feet: bool) -> String {
    match number(text).filter(|_| feet) {
        Some(height) => format!("{:.1}", height / FEET_PER_METER),
        None => py::py_strip(text).to_owned(),
    }
}
