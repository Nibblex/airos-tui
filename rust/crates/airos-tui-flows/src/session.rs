//! A connection to one antenna (C16): what it holds, and the password that is asked again when the
//! antenna refuses its login (AD-49).

use std::cell::Cell;
use std::sync::Arc;

use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_limits::port::limits::DeviceLimits;
use airos_tui_device_status::port::value::Fields;
use airos_tui_io::airos::{AirOS, Scheme};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::recent::{device_address, remember_device};
use serde_json::Value;

use crate::asking::Asking;
use crate::channel::{Snapshot, What};
use crate::live::is_refused;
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
    /// Whether Status starts with a request, as it could not show the last one that it read.
    pub asks_first: bool,
}

/// How an antenna is written to come back to it, as `recent.json` has it.
pub(crate) fn address(device: &AirOS) -> String {
    let scheme = device.scheme.map_or("", Scheme::as_str);
    device_address(&device.host, scheme, device.port)
}

impl Session {
    /// Puts its antenna first in `recent.json`, with its user, and keeps the others that are there by
    /// then: as connecting, and as it is left.
    pub fn remember(&self, data: &DataDir) {
        remember_device(data, &address(&self.device), &self.device.username);
    }

    /// What the interface gets of it.
    pub fn snapshot(&self) -> Snapshot {
        let board = self.limits.as_ref().map(|limits| &limits.board);
        let board = board.and_then(Value::as_object).cloned();
        Snapshot {
            status: Arc::clone(&self.status),
            when: self.when,
            config: Arc::clone(&self.original),
            board: Arc::new(board.unwrap_or_default()),
            flavor: self.device.flavor.unwrap_or(Flavor::V8),
            full_version: self.device.full_version(),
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

    /// `request`, and when it was sent: after a password asked again, when it went once more.
    pub(crate) fn timed<T>(
        &self,
        asking: &Asking<'_>,
        request: impl Fn(&Arc<AirOS>) -> Result<T, Error>,
    ) -> (f64, Result<T, Error>) {
        let when = Cell::new(0.0);
        let got = self.request(asking, |device| {
            when.set(asking.clock().monotonic());
            request(device)
        });
        (when.get(), got)
    }

    /// Runs a command that reads the status, through the `Reads` that it gets. As the command ends,
    /// also with an error, the session takes the last status that answered and that no unit refused,
    /// and says it.
    pub(crate) fn reading<T>(
        &mut self,
        asking: &Asking<'_>,
        command: impl FnOnce(&mut Reads<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut reads = Reads {
            session: self,
            asking,
            last: None,
            before: None,
        };
        let ended = command(&mut reads);
        if let Some((status, when)) = reads.last {
            (self.status, self.when) = (status, when);
            asking.send(What::Snapshot(self.snapshot()));
        }
        ended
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

/// What a unit refused of what was read: a slip, its `ValueError` too.
pub(crate) fn slip(text: &str) -> Error {
    match text.split_once(": ") {
        Some((class @ "ValueError", message)) => Error::Bug {
            class: class.to_owned(),
            message: message.to_owned(),
        },
        _ => Error::from_unit(text),
    }
}

/// What a command reads an antenna through. It keeps the last status apart: the `Session` changes only
/// as the command ends (AD-53).
pub(crate) struct Reads<'a> {
    pub session: &'a Session,
    pub asking: &'a Asking<'a>,
    /// The last status that answered, and when it was asked.
    last: Option<(Arc<Fields>, f64)>,
    /// The one before it.
    before: Option<(Arc<Fields>, f64)>,
}

impl Reads<'_> {
    /// `status.cgi`, and when it was asked.
    pub fn status(&mut self) -> (f64, Result<Arc<Fields>, Error>) {
        let (when, got) = self.ask(|device| device.status());
        let got = got.map(Arc::new);
        if let Ok(status) = &got {
            self.before = self.last.replace((Arc::clone(status), when));
        }
        (when, got)
    }

    /// What a unit makes of the last status. One that it refuses is not kept: the session goes on with
    /// the one before. Its `ValueError` is a slip too, as for `_do`: here it is no text for the user
    /// (E03-REQ-122.14).
    pub fn made<T>(&mut self, of_it: Result<T, String>) -> Result<T, Error> {
        of_it.map_err(|text| {
            self.last = self.before.take();
            slip(&text)
        })
    }

    /// Any other request, and when it was asked.
    pub fn ask<T>(
        &self,
        request: impl Fn(&Arc<AirOS>) -> Result<T, Error>,
    ) -> (f64, Result<T, Error>) {
        self.session.timed(self.asking, request)
    }
}
