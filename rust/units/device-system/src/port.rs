//! The Rust port of `airos_tui/device/system.py`.
//!
//! This file holds only the 44 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The Device section and the Management Radio are in
//! `port/device.rs`, the date settings in `port/time.rs` with Python's dates in `port/date.rs`, the
//! maintenance's names and backups in `port/maintenance.rs`, the rules of the passwords in
//! `port/passwords.rs`, the accounts in `port/accounts.rs` and the Location in `port/location.rs`;
//! `port/text.rs` has what they share. The 25 public constants, which do not cross the bridge,
//! `tests/system.rs` compares with the Python's.
//!
//! A configuration, a board, a status and the page's forms cross as plain dicts (AD-36).

#![forbid(unsafe_code)]

pub mod accounts;
pub mod date;
pub mod device;
pub mod location;
pub mod maintenance;
pub mod passwords;
pub mod text;
pub mod time;

use airos_tui_core_config::port::config::{Config, dict};
use serde_json::{Value, json};

/// Port of `device_name` (`airos_tui/device/system.py`).
pub fn device_name(cfg: Value, flavor: Option<String>, board: Value) -> Result<String, String> {
    let cfg = Config::from_value(&cfg)?;
    Ok(device::device_name(&cfg, flavor.as_deref(), dict(&board)?))
}

/// Port of `device_name_problem` (`airos_tui/device/system.py`).
pub fn device_name_problem(name: String, flavor: Option<String>) -> Result<Option<String>, String> {
    Ok(device::device_name_problem(&name, flavor.as_deref()))
}

/// Port of `device_name_updates` (`airos_tui/device/system.py`).
pub fn device_name_updates(
    name: String,
    flavor: Option<String>,
    board: Value,
) -> Result<Value, String> {
    let board = dict(&board)?;
    Ok(device::device_name_updates(&name, flavor.as_deref(), board))
}

/// Port of `time_zones` (`airos_tui/device/system.py`), a tuple of tuples of the bridge.
pub fn time_zones(board: Value) -> Result<Value, String> {
    let zones = time::time_zones(dict(&board)?)?.into_iter();
    let zones: Vec<Value> = zones.map(|zone| json!({ "$tuple": zone })).collect();
    Ok(json!({ "$tuple": zones }))
}

/// Port of `zone_label` (`airos_tui/device/system.py`).
pub fn zone_label(zone: String, board: Value) -> Result<String, String> {
    Ok(time::zone_label(&zone, dict(&board)?)?.to_owned())
}

/// Port of `zone_short` (`airos_tui/device/system.py`).
pub fn zone_short(zone: String, board: Value) -> Result<String, String> {
    Ok(time::zone_short(&zone, dict(&board)?)?.to_owned())
}

/// Port of `date_settings` (`airos_tui/device/system.py`).
pub fn date_settings(cfg: Value) -> Result<Value, String> {
    Ok(time::date_settings(&Config::from_value(&cfg)?))
}

/// Port of `startup_date` (`airos_tui/device/system.py`), a date of the bridge.
pub fn startup_date(text: String) -> Result<Option<Value>, String> {
    let date = time::startup_date(&text);
    Ok(date.map(|date| json!({ "$date": date.iso() })))
}

/// Port of `date_problem` (`airos_tui/device/system.py`).
pub fn date_problem(field: String, value: Value) -> Result<Option<String>, String> {
    Ok(time::date_problem(&field, &value))
}

/// Port of `plan_date` (`airos_tui/device/system.py`).
pub fn plan_date(ds: Value) -> Result<Value, String> {
    time::plan_date(dict(&ds)?)
}

/// Port of `reset_wait` (`airos_tui/device/system.py`).
pub fn reset_wait(board: Value) -> Result<i64, String> {
    maintenance::reset_wait(dict(&board)?)
}

/// Port of `support_filename` (`airos_tui/device/system.py`).
pub fn support_filename(full_version: String, board: Value) -> Result<String, String> {
    maintenance::support_filename(&full_version, dict(&board)?)
}

/// Port of `backup_filename` (`airos_tui/device/system.py`).
pub fn backup_filename(full_version: String, board: Value) -> Result<String, String> {
    maintenance::backup_filename(&full_version, dict(&board)?)
}

/// Port of `backup_config_part` (`airos_tui/device/system.py`).
pub fn backup_config_part(text: String) -> Result<Option<String>, String> {
    Ok(maintenance::backup_config_part(&text))
}

/// Port of `backup_kind` (`airos_tui/device/system.py`).
pub fn backup_kind(text: String) -> Result<Option<String>, String> {
    Ok(maintenance::backup_kind(&text).map(str::to_owned))
}

/// Port of `password_problem` (`airos_tui/device/system.py`).
///
/// `current` defaults to `""` in the source.
///
/// `longest` defaults to `PASSWORD_MAX` in the source.
pub fn password_problem(
    new: String,
    current: String,
    longest: Option<i64>,
) -> Result<Option<String>, String> {
    let longest = longest.unwrap_or(passwords::PASSWORD_MAX);
    Ok(passwords::password_problem(&new, &current, longest))
}

/// Port of `airview_offered` (`airos_tui/device/system.py`).
pub fn airview_offered(board: Value) -> Result<bool, String> {
    device::airview_offered(dict(&board)?)
}

/// Port of `device_switches` (`airos_tui/device/system.py`), a list of tuples of the bridge.
pub fn device_switches(board: Value) -> Result<Vec<Value>, String> {
    let shown = device::device_switches(dict(&board)?)?.into_iter();
    let shown = shown.map(|(key, label, default, _)| json!({ "$tuple": [key, label, default] }));
    Ok(shown.collect())
}

/// Port of `switch_on` (`airos_tui/device/system.py`).
pub fn switch_on(cfg: Value, key: String) -> Result<bool, String> {
    device::switch_on(&Config::from_value(&cfg)?, &key)
}

/// Port of `ui_language` (`airos_tui/device/system.py`).
pub fn ui_language(cfg: Value) -> Result<String, String> {
    Ok(device::ui_language(&Config::from_value(&cfg)?).to_owned())
}

/// Port of `language_name` (`airos_tui/device/system.py`).
pub fn language_name(code: String, languages: Vec<Value>) -> Result<String, String> {
    device::language_name(&code, &languages)
}

/// Port of `tdd_reporting_offered` (`airos_tui/device/system.py`).
pub fn tdd_reporting_offered(st: Value, board: Value) -> Result<bool, String> {
    device::tdd_reporting_offered(dict(&st)?, dict(&board)?)
}

/// Port of `tdd_reporting_editable` (`airos_tui/device/system.py`).
pub fn tdd_reporting_editable(st: Value) -> Result<bool, String> {
    Ok(device::tdd_reporting_editable(dict(&st)?))
}

/// Port of `tdd_reporting` (`airos_tui/device/system.py`).
pub fn tdd_reporting(cfg: Value) -> Result<i64, String> {
    device::tdd_reporting(&Config::from_value(&cfg)?)
}

/// Port of `management_radio_offered` (`airos_tui/device/system.py`).
pub fn management_radio_offered(board: Value) -> Result<bool, String> {
    device::management_radio_offered(dict(&board)?)
}

/// Port of `provmode_startup` (`airos_tui/device/system.py`).
pub fn provmode_startup(cfg: Value) -> Result<bool, String> {
    Ok(device::provmode_startup(&Config::from_value(&cfg)?))
}

/// Port of `provmode_state` (`airos_tui/device/system.py`), a tuple of the bridge.
pub fn provmode_state(status: Value) -> Result<Value, String> {
    let (state, left) = device::provmode_state(dict(&status)?)?;
    Ok(json!({ "$tuple": [state, left] }))
}

/// Port of `management_radio_up` (`airos_tui/device/system.py`).
pub fn management_radio_up(status: Value) -> Result<bool, String> {
    device::management_radio_up(dict(&status)?)
}

/// Port of `accounts` (`airos_tui/device/system.py`).
pub fn accounts(cfg: Value) -> Result<Value, String> {
    Ok(accounts::accounts(&Config::from_value(&cfg)?))
}

/// Port of `v6_password_verdict` (`airos_tui/device/system.py`).
pub fn v6_password_verdict(password: String, username: String) -> Result<String, String> {
    Ok(passwords::v6_password_verdict(&password, &username).to_owned())
}

/// Port of `v6_password_problem` (`airos_tui/device/system.py`).
pub fn v6_password_problem(new: String, username: String) -> Result<Option<String>, String> {
    Ok(passwords::v6_password_problem(&new, &username))
}

/// Port of `v6_username_problem` (`airos_tui/device/system.py`).
pub fn v6_username_problem(name: String) -> Result<Option<String>, String> {
    Ok(accounts::v6_username_problem(&name))
}

/// Port of `setup_username_problem` (`airos_tui/device/system.py`).
pub fn setup_username_problem(name: String) -> Result<Option<String>, String> {
    Ok(accounts::setup_username_problem(&name))
}

/// Port of `admin_name_problem` (`airos_tui/device/system.py`).
pub fn admin_name_problem(name: String, acc: Value) -> Result<Option<String>, String> {
    accounts::admin_name_problem(&name, dict(&acc)?)
}

/// Port of `ro_name_problem` (`airos_tui/device/system.py`).
pub fn ro_name_problem(name: String, acc: Value) -> Result<Option<String>, String> {
    accounts::ro_name_problem(&name, dict(&acc)?)
}

/// Port of `plan_accounts` (`airos_tui/device/system.py`).
pub fn plan_accounts(acc: Value) -> Result<Value, String> {
    accounts::plan_accounts(dict(&acc)?)
}

/// Port of `ro_password_problem` (`airos_tui/device/system.py`).
pub fn ro_password_problem(new: String) -> Result<Option<String>, String> {
    Ok(passwords::ro_password_problem(&new))
}

/// Port of `location_offered` (`airos_tui/device/system.py`).
pub fn location_offered(board: Value) -> Result<bool, String> {
    location::location_offered(dict(&board)?)
}

/// Port of `location` (`airos_tui/device/system.py`).
pub fn location(cfg: Value) -> Result<Value, String> {
    Ok(location::location(&Config::from_value(&cfg)?).into())
}

/// Port of `location_problem` (`airos_tui/device/system.py`).
pub fn location_problem(field: String, value: Value) -> Result<Option<String>, String> {
    location::location_problem(&field, &value)
}

/// Port of `plan_location` (`airos_tui/device/system.py`).
pub fn plan_location(loc: Value) -> Result<Value, String> {
    Ok(location::plan_location(dict(&loc)?)?.into())
}

/// Port of `imperial` (`airos_tui/device/system.py`).
pub fn imperial(country: Option<i64>) -> Result<bool, String> {
    Ok(location::imperial(country))
}

/// Port of `height_shown` (`airos_tui/device/system.py`).
pub fn height_shown(meters: String, feet: bool) -> Result<String, String> {
    location::height_shown(&meters, feet)
}

/// Port of `height_saved` (`airos_tui/device/system.py`).
pub fn height_saved(text: String, feet: bool) -> Result<String, String> {
    Ok(location::height_saved(&text, feet))
}
