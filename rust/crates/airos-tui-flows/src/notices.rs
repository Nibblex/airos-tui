//! What an antenna has to say once connected (C16's `notices`), as `App.load` and `App.run` of
//! `airos_tui/screens/app.py` tell it, in their order and with their texts. This version offers none of
//! the Python's buttons, so what it said of them is another sentence, and no answer sends anything.
//!
//! `failed` and `panicked` are the notices of what goes wrong, here and in the interface.

use std::sync::Arc;

use airos_tui_core_config::port::config::{Flavor, PROTECTED_RE, dict, int};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_firmware::port::firmware::{fw_uploaded_text, fw_version};
use airos_tui_device_status::port::status::short_status;
use airos_tui_device_status::port::value::{get, part, some, text};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::{Error, of_unit};
use airos_tui_io::panic::{ERROR_FILE, report_bug, written};
use serde_json::Value;

use crate::asking::{Asking, Left};
use crate::prompt::{Notice, Prompt};
use crate::session::Session;

/// How many repeated keys are listed.
const REPEATED_MAX: usize = 8;

/// Tells them, one after another. `data` is where the report of a slip of the program goes.
pub(crate) fn tell(session: &mut Session, data: &DataDir, asking: &Asking<'_>) -> Result<(), Left> {
    let told = |notice: Result<Option<Notice>, Error>| tell_one(notice, data, asking);
    told(Ok(repeated_keys(session)))?;
    told(Ok(client_notes(&session.device.notes)))?;
    let test = test_going_on(session, asking);
    told(test)?;
    told(Ok(backup_waiting(session)))?;
    // (airOS 8: what its web reads as it starts, and not before the backup was seen)
    if session.device.flavor == Some(Flavor::V8) {
        let warnings = session.device.warnings();
        asking.going()?;
        session.warnings = warnings?;
        told(emergency(session.warnings.get("emergReasonCode")))?;
        told(firmware_waiting(session))?;
    }
    Ok(())
}

/// `_do`, for a notice: it, or what went wrong in its place; and it goes on, unless it was stopped.
fn tell_one(
    notice: Result<Option<Notice>, Error>,
    data: &DataDir,
    asking: &Asking<'_>,
) -> Result<(), Left> {
    asking.going()?;
    let notice = notice.unwrap_or_else(|error| Some(failed(&error, data)));
    if let Some(notice) = notice {
        asking.tell(notice);
    }
    asking.going()
}

/// The three titles of `_do`. The report of a slip of the program is written: once, so it is asked once
/// for each error.
pub fn failed(error: &Error, data: &DataDir) -> Notice {
    let title = match error {
        Error::Bug { .. } => return unexpected(data, report_bug(data, error)),
        Error::Auth { .. } => tr("Access denied", &[]),
        _ => tr("Error", &[]),
    };
    let text = error.to_string();
    Notice { title, text }
}

/// That of a panic, whose report `airos-tui-io`'s hook has already written, if it could.
pub fn panicked(data: &DataDir) -> Notice {
    unexpected(data, written())
}

/// `_error_report`'s, with "-" in the place of a report that could not be written.
fn unexpected(data: &DataDir, written: bool) -> Notice {
    let path = data.path().join(ERROR_FILE).display().to_string();
    let path = if written { &path } else { "-" };
    Notice {
        title: tr("Unexpected error", &[]),
        text: tr(
            "Something went wrong in this program. The details are in {path}.",
            &[("path", Arg::Str(path))],
        ),
    }
}

/// `_warn_repeated`: the keys that its configuration repeats with other values. Neither its web nor this
/// program can tell which one it applies. Of a protected key, how many values it has, and never which.
fn repeated_keys(session: &Session) -> Option<Notice> {
    let (config, repeated) = (&session.original, &session.original.repeated);
    if repeated.is_empty() {
        return None;
    }
    let line = |(key, values): (&String, &Vec<String>)| {
        let values = if PROTECTED_RE.is_match(key) {
            let count = [("count", Arg::Num(values.len().to_string()))];
            tr("{count} values", &count)
        } else {
            let value = [("value", Arg::Str(config.get(key).unwrap_or_default()))];
            let shown = tr("(shown: {value})", &value);
            format!("{}   {shown}", values.join(" | "))
        };
        format!("  {key}: {values}")
    };
    let mut lines: Vec<String> = repeated.iter().take(REPEATED_MAX).map(line).collect();
    if repeated.len() > REPEATED_MAX {
        lines.push("  …".to_owned());
    }
    Some(Notice {
        title: tr("Repeated keys", &[]),
        text: tr(
            "The device's configuration repeats keys with different values:\n\n{keys}\n\nIts web shows \
             one of them, as this program does, but the device may be using another: it applies one \
             according to the order of the lines, and it reorders them itself when it applies the \
             configuration. Applying any change keeps only the value shown.",
            &[("keys", Arg::Str(&lines.join("\n")))],
        ),
    })
}

/// What the client has to say of how it connected.
fn client_notes(notes: &[String]) -> Option<Notice> {
    (!notes.is_empty()).then(|| Notice {
        title: tr("Notice", &[]),
        text: notes.join("\n"),
    })
}

/// `pending_test`, as it starts: a test that goes on, with the status that it has now, which stays in
/// the session.
fn test_going_on(session: &mut Session, asking: &Asking<'_>) -> Result<Option<Notice>, Error> {
    let info = session.device.test_mode_info()?;
    let Some(info) = info.filter(|info| info.active && !asking.stopped()) else {
        return Ok(None);
    };
    let when = asking.clock().monotonic();
    let status = Arc::new(session.device.status()?);
    (session.status, session.when) = (Arc::clone(&status), when);
    let mut parts = vec![
        tr("This device has changes ACTIVE IN TEST MODE.", &[]),
        of_unit(short_status(&status))?,
    ];
    if let Some(left) = info.time_left.filter(|&left| left != 0) {
        let left = [("seconds", Arg::Num(left.to_string()))];
        parts.push(tr("Time left: up to {seconds} s.", &left));
    }
    parts.push(tr(
        "This version cannot keep or revert it yet: if nobody keeps it in its web, the antenna goes \
         back by itself when the time is over.",
        &[],
    ));
    Ok(Some(Notice {
        title: tr("Test mode", &[]),
        text: parts.join("\n\n"),
    }))
}

/// What this version says in place of the buttons of a backup and of a firmware.
fn use_its_web() -> String {
    tr(
        "This version cannot apply or discard it yet: use its web.",
        &[],
    )
}

/// `uploaded_backup`: airOS 8: one uploaded and not applied yet.
fn backup_waiting(session: &Session) -> Option<Notice> {
    let uploaded = || tr("Configuration backup file uploaded.", &[]);
    session.device.backup_loaded().then(|| Notice {
        title: tr("Configuration", &[]),
        text: [uploaded(), use_its_web()].join("\n\n"),
    })
}

/// `emergency_notice`: a reboot by the ping watchdog, a failure of its flash memory or an unexpected
/// reboot (2 and 3), by the code that `/api/warnings` gives.
fn emergency(code: Option<&Value>) -> Result<Option<Notice>, Error> {
    let code = of_unit(code.map_or(Ok(None), int))?;
    let Some(code) = code.filter(|&code| code >= 0) else {
        return Ok(None);
    };
    let (title, mut parts) = match code {
        2 | 3 => (
            tr("Crash Log Report", &[]),
            vec![
                tr("Unexpected reboot detected.", &[]),
                tr(
                    "Device crashes can be caused by unstable power. Please check PoE adapter, \
                     ethernet cable and connectors.",
                    &[],
                ),
                tr(
                    "Its web also offers to send a report to Ubiquiti (from the browser); airos-tui \
                     does not send it.",
                    &[],
                ),
            ],
        ),
        1 => (
            tr("Warning", &[]),
            vec![tr("Flash memory failure detected.", &[])],
        ),
        _ => (
            tr("Warning", &[]),
            vec![tr("Device was rebooted by Ping Watchdog.", &[])],
        ),
    };
    parts.push(tr(
        "Its web shows it each time until it is dismissed there, and so does this program.",
        &[],
    ));
    let text = parts.join("\n\n");
    Ok(Some(Notice { title, text }))
}

/// `firmware_startup` and `firmware_uploaded`: a firmware uploaded and not written yet.
fn firmware_waiting(session: &Session) -> Result<Option<Notice>, Error> {
    let firmware = session.warnings.get("firmware").map(dict);
    let Some(firmware) = firmware.and_then(Result::ok) else {
        return Ok(None);
    };
    if some(firmware, "uploaded").is_none() {
        return Ok(None);
    }
    let of_status = |name: &str| of_unit(part(&session.status, name));
    let version = text(of_status("host")?, "fwversion");
    let width = of_unit(int(get(of_status("wireless")?, "chanbw")))?;
    let uploaded = fw_uploaded_text(
        &text(firmware, "version"),
        some(firmware, "isThirdParty").is_some(),
        &fw_version(&session.device.full_version(), &version),
        width,
    );
    Ok(Some(Notice {
        title: tr("Firmware Update", &[]),
        text: [of_unit(uploaded)?, use_its_web()].join("\n\n"),
    }))
}
