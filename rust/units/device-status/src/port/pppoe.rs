//! What the device answers of its PPPoE session.

use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};

use super::value::{Fields, get, item, some, strip};

/// What the device says when there is no session, in small letters, and what the program says of it.
pub const PPPOE_ERRORS: [(&str, &str); 2] = [
    (
        "pppoe is not enabled.",
        n_(concat!(
            "PPPoE is not enabled on the device. If you have just set it ",
            "up, apply the changes first."
        )),
    ),
    (
        "not connected",
        n_(concat!(
            "No connection: the device could not open the PPPoE session.\n\n",
            "Check the user, the password and the service name, and that the WAN ",
            "is connected to the modem or to the provider's network."
        )),
    ),
];

pub fn format_pppoe(info: &Fields) -> Result<String, String> {
    if some(info, "local").is_some() {
        let error = py::py_str(item(info, "error")?);
        let error = [("error", Arg::Str(&error))];
        return Ok(tr("Could not query the PPPoE status:\n{error}", &error));
    }
    if let Some(error) = some(info, "error") {
        let error = strip(error)?;
        let known = error.to_lowercase();
        let known = PPPOE_ERRORS.iter().find(|(says, _)| *says == known);
        return Ok(match known {
            Some((_, message)) => tr(message, &[]),
            None => tr("The device answers: {error}", &[("error", Arg::Str(error))]),
        });
    }
    let connected = tr("connected", &[]).into();
    let rows = [
        (n_("Status"), &connected),
        (n_("User"), get(info, "name")),
        (n_("Assigned IP"), get(info, "iplocal")),
        (n_("Server (remote)"), get(info, "ipremote")),
        (n_("Primary DNS"), get(info, "dns1")),
        (n_("Secondary DNS"), get(info, "dns2")),
        (n_("Connected for"), get(info, "duration")),
    ];
    let rows = rows.iter().filter(|(_, value)| py::truthy(value));
    let lines = rows.map(|(label, value)| format!("{:<20}{}", tr(label, &[]), py::py_str(value)));
    Ok(lines.collect::<Vec<_>>().join("\n"))
}

/// One line for the test mode decision.
pub fn pppoe_line(info: &Fields) -> Result<String, String> {
    let Some(error) = some(info, "error") else {
        let ip = py::py_str(get(info, "iplocal"));
        return Ok(tr("PPPoE: connected, IP {ip}.", &[("ip", Arg::Str(&ip))]));
    };
    if some(info, "local").is_some() {
        return Ok(tr("PPPoE: I could not query the session status.", &[]));
    }
    let error = strip(error)?;
    Ok(match error.to_lowercase().as_str() {
        "not connected" => {
            let message = n_(concat!(
                "⚠ PPPoE: NOT CONNECTED. Check the user, password and service before ",
                "keeping the changes."
            ));
            tr(message, &[])
        }
        "pppoe is not enabled." => tr("⚠ PPPoE: the device says it is not enabled.", &[]),
        _ => {
            let error = [("error", Arg::Str(error))];
            tr("⚠ PPPoE: the device answers \"{error}\".", &error)
        }
    })
}
