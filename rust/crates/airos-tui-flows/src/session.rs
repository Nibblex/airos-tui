//! A connection to one antenna (C16): what it holds, and the password that is asked again when the
//! antenna refuses its login (AD-49).

use std::sync::Arc;

use airos_tui_core_config::port::config::Config;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_limits::port::limits::DeviceLimits;
use airos_tui_device_status::port::value::Fields;
use airos_tui_io::airos::{AirOS, Scheme};
use airos_tui_io::error::{Error, Refusal};
use airos_tui_io::recent::device_address;
use serde_json::Value;

use crate::asking::Asking;
use crate::channel::Snapshot;
use crate::prompt::{Field, Form, Kind, Prompt};
use crate::settings::Tools;

/// It belongs to the session's thread, as its limits may ask the antenna. It has its password, so it
/// has no `Debug`.
pub struct Session {
    /// The client, shared with the helper thread of a command.
    pub device: Arc<AirOS>,
    /// The last status read.
    pub status: Arc<Fields>,
    /// When it was asked, as `Clock::monotonic` gives it.
    pub when: f64,
    /// The configuration as the antenna gave it.
    pub original: Arc<Config>,
    /// Its copy, which the changes are made on.
    pub working: Config,
    /// None if the antenna did not give them.
    pub limits: Option<DeviceLimits<'static>>,
    /// airOS 8: what `/api/warnings` said as it connected, or empty.
    pub warnings: Fields,
    /// What each tool was given.
    pub tools: Tools,
}

/// How an antenna is written to come back to it, as `recent.json` has it.
pub(crate) fn address(device: &AirOS) -> String {
    let scheme = device.scheme.map_or("", Scheme::as_str);
    device_address(&device.host, scheme, device.port)
}

impl Session {
    /// What the interface gets of it.
    pub fn snapshot(&self) -> Snapshot {
        let board = self.limits.as_ref().map(|limits| &limits.board);
        let board = board.and_then(Value::as_object).cloned();
        Snapshot {
            status: Arc::clone(&self.status),
            when: self.when,
            config: Arc::clone(&self.original),
            board: Arc::new(board.unwrap_or_default()),
        }
    }

    /// One request of a command. If the antenna refuses its login, as when its password changed, the
    /// user is asked for the password; with it, the client logs in, and the request goes once more.
    /// Another refusal, a cancel and any other error end it, with their error. A password that was
    /// refused is not asked again until the next request that is. If the command is stopped while the
    /// client logs in, it ends with the refusal's error too, and nothing more is sent.
    pub fn request<T>(
        &self,
        asking: &Asking<'_>,
        request: impl Fn(&Arc<AirOS>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let refused = match request(&self.device) {
            Err(error) if is_refused(&error) => error,
            other => return other,
        };
        let Some(password) = self.ask_password(asking) else {
            return Err(refused);
        };
        let logged_in = self.device.new_password(&password);
        if asking.stopped() {
            return Err(refused);
        }
        logged_in?;
        request(&self.device)
    }

    /// A form of the password alone.
    fn ask_password(&self, prompt: &dyn Prompt) -> Option<String> {
        let target = address(&self.device);
        let label = tr(
            "Password of {user} on {target}:",
            &[
                ("user", Arg::Str(&self.device.username)),
                ("target", Arg::Str(&target)),
            ],
        );
        let form = Form {
            title: tr("Could not log in", &[]),
            text: String::new(),
            fields: vec![Field::new(label, Kind::Password(String::new()))],
            accept: tr("Accept", &[]),
            back: tr("Cancel", &[]),
            focus: 0,
            enter_accepts: true,
        };
        let values = prompt.fill(form, &mut |_| Vec::new())?;
        values.first().map(|password| password.text().to_owned())
    }
}

/// Whether the antenna refused a login, and not a request after a good one.
fn is_refused(error: &Error) -> bool {
    let refused = Refusal::Refused;
    matches!(error, Error::Auth { which, .. } if *which == refused)
}
