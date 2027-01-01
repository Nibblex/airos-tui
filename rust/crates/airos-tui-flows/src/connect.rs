//! Connecting (C16, INV-1): the requests of `connect_screen` and `_run` of `airos_tui/cli.py`, and then
//! those of `App.load` and `App.run`, in their order, with what they ask and tell on the way.
//!
//! The client takes no `Stop`: what the user stops ends after its call under way, whatever it gave.

use std::sync::Arc;

use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_config::port::py::{self, Kind as PyKind};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::client::setup_steps;
use airos_tui_device_status::port::value::{Fields, some, strip};
use airos_tui_io::airos::{AirOS, Scheme, TIMEOUT, unless_failed};
use airos_tui_io::error::Error;
use airos_tui_io::recent::remember_device;
use serde_json::Value;

use crate::asking::{Asking, Left};
use crate::channel::{Connect, Connected, What};
use crate::live::is_refused;
use crate::look::{has_airview, is_ap};
use crate::notices;
use crate::prompt::{Decided, Decision, Field, Form, Kind, Notice, Progress, Prompt};
use crate::session::{Session, address};
use crate::settings::Tools;

impl Session {
    /// Connects, and gives the session; or none, if the user cancelled, stopped it or was told why:
    /// nothing is left to say then (C16's `NotConnected`). An error is still to be told: the status or
    /// the configuration failed after the login, or a slip of the program.
    pub fn connect(to: &Connect, asking: &Asking<'_>) -> Result<Option<Self>, Error> {
        match connected(to, asking) {
            Ok(session) => Ok(Some(session)),
            Err(Left::NotConnected) => Ok(None),
            Err(Left::Failed(error)) => Err(error),
        }
    }
}

fn connected(to: &Connect, asking: &Asking<'_>) -> Result<Session, Left> {
    let (device, status) = logged_in(to, asking)?;
    remember_device(&to.data, &address(&device), &device.username);
    asking.send(What::Connected(shown(&device, &status)));
    asking.going()?;

    let mut session = loaded(Arc::new(device), asking)?;
    asking.send(What::Snapshot(session.snapshot()));
    asking.going()?;
    let before = Arc::clone(&session.status);
    notices::tell(&mut session, &to.data, asking)?;
    if !Arc::ptr_eq(&session.status, &before) {
        asking.send(What::Snapshot(session.snapshot()));
        asking.going()?;
    }
    Ok(session)
}

/// Who logs in: what is known, and what the form starts with.
struct Login {
    user: String,
    /// Whether that user was given or tried, and not only suggested.
    known: bool,
    password: Option<String>,
    /// Why the last one was refused.
    reason: Option<String>,
}

/// Its web found and its login done, asking until the antenna takes one: the client, with its first
/// status. Each try starts from the beginning, with a client of its own.
fn logged_in(to: &Connect, asking: &Asking<'_>) -> Result<(AirOS, Fields), Left> {
    let given = to.user.as_deref().filter(|user| !user.is_empty());
    let mut login = Login {
        user: given.unwrap_or(&to.suggested).to_owned(),
        known: given.is_some(),
        password: to.password.clone(),
        reason: None,
    };
    let mut over_http = false;
    loop {
        let mut device = found(to, &mut over_http, asking)?;
        let (user, password) = match &login.password {
            Some(password) if login.known => (login.user, password.clone()),
            _ => ask_login(&to.target, login, asking)?,
        };
        device.set_user(&user, &password);
        progress(
            tr("Logging in as {user}…", &[("user", Arg::Str(&user))]),
            asking,
        )?;
        let status = device.connect();
        // (before its stop is looked at: who gave the password hears it also if the user left meanwhile)
        let refused = status.as_ref().is_err_and(is_refused);
        if refused && to.password.as_ref() == Some(&password) {
            asking.send(What::Refused);
        }
        asking.going()?;
        let reason = match status {
            Err(error @ Error::Auth { .. }) => error.to_string(),
            status => return Ok((device, told(status, asking)?)),
        };
        login = Login {
            user,
            known: true,
            password: None,
            reason: Some(reason),
        };
    }
}

/// Where its web answers, as its web does before any user or password; `over_http` is whether the user
/// already took HTTP. An antenna that waits for its first setup is told, and ends it.
fn found(to: &Connect, over_http: &mut bool, asking: &Asking<'_>) -> Result<AirOS, Left> {
    let target = [("target", Arg::Str(&to.target))];
    let scheme = to.scheme.map(Scheme::as_str);
    let device = AirOS::new(&to.target, "", "", &to.user_agent, scheme, TIMEOUT);
    let mut device = told(device, asking)?;
    progress(tr("Connecting to {target}…", &target), asking)?;
    told(device.probe(), asking)?;
    if device.http_fallback && !*over_http {
        ask_http(&to.target, asking)?;
        *over_http = true;
    }
    let info = told(device.public_info(), asking)?;
    // (with none, it is no airOS 8: airOS 6's login page says it)
    let waits = match info.map(Value::Object) {
        None => told(device.v6_first_login_info(), asking)?.is_some(),
        info => {
            let (first, new_password) = setup_steps(info.as_ref());
            first || new_password
        }
    };
    if waits {
        asking.tell(Notice {
            title: tr("Please Set Up Your Device", &[]),
            text: tr(
                "{target} waits for its first setup. This version cannot do it yet: use its web, or \
                 airos-tui 2.x.",
                &target,
            ),
        });
        return Err(Left::NotConnected);
    }
    Ok(device)
}

/// What a call of the client gave before the session, unless the user stopped it meanwhile. An error
/// is told, and ends it; a slip of the program goes up.
fn told<T>(given: Result<T, Error>, asking: &Asking<'_>) -> Result<T, Left> {
    asking.going()?;
    given.map_err(|error| match error {
        Error::Bug { .. } => Left::Failed(error),
        error => {
            asking.tell(Notice {
                title: tr("Connection error", &[]),
                text: error.to_string(),
            });
            Left::NotConnected
        }
    })
}

/// Shows what comes next, unless the user stops it, or did.
fn progress(doing: String, asking: &Asking<'_>) -> Result<(), Left> {
    let going = asking.progress(Progress {
        doing,
        done: None,
        stoppable: true,
    });
    if going {
        Ok(())
    } else {
        Err(Left::NotConnected)
    }
}

/// Before any password: whether it may go unencrypted. Anything but a yes ends it.
fn ask_http(target: &str, asking: &Asking<'_>) -> Result<(), Left> {
    let decided = asking.decide(
        Decision {
            title: tr("Unencrypted connection", &[]),
            text: tr(
                "HTTPS does not answer at {target}, but its web does over HTTP, unencrypted: your \
                 user and password would travel in clear, and anyone on the way could read \
                 them.\n\nConnect over HTTP anyway?\n\n(With http:// before the address, or --http, \
                 this is not asked.)",
                &[("target", Arg::Str(target))],
            ),
            warns: true,
            warnings: Vec::new(),
            buttons: vec![tr("Connect over HTTP", &[]), tr("Do not connect", &[])],
            focus: 1,
            limit: None,
        },
        None,
    );
    if decided == Decided::Button(0) {
        Ok(())
    } else {
        Err(Left::NotConnected)
    }
}

/// The user and the password, in one form.
fn ask_login(target: &str, login: Login, asking: &Asking<'_>) -> Result<(String, String), Left> {
    let help = tr(
        "The password is asked on screen or taken from AIROS_PASSWORD.",
        &[],
    );
    let user = Field::new(tr("User", &[]), Kind::Text(login.user))
        .with_help(&help)
        .with_check(|user| user.is_empty().then(|| tr("User is required", &[])));
    let password = Kind::Password(login.password.unwrap_or_default());
    let password = Field::new(tr("Password", &[]), password)
        .with_help(help)
        .with_reason(login.reason);
    let form = Form {
        title: tr("Connect to {target}", &[("target", Arg::Str(target))]),
        text: String::new(),
        fields: vec![user, password],
        accept: tr("Connect", &[]),
        back: tr("Back", &[]),
        focus: usize::from(login.known),
        enter_accepts: true,
    };
    let values = asking.fill(form, &mut |_| Vec::new());
    match values.as_deref() {
        Some([user, password]) => Ok((user.text().to_owned(), password.text().to_owned())),
        _ => Err(Left::NotConnected),
    }
}

/// `App.title`, `AirOS.base` and `_is_ap`: what the bar shows of it, its user, and what says which
/// sections it has. A `host` that is no object is as none, and so is a `devmodel` that is no text, where
/// the Python ends with an error (`docs/design.md`). With a `wireless` that is no object, which is what a
/// reading of it tells, it is no access point.
fn shown(device: &AirOS, status: &Fields) -> Connected {
    let none = Fields::new();
    let host = match status.get("host").map(py::kind) {
        Some(PyKind::Dict(host)) => host,
        _ => &none,
    };
    let name = some(host, "hostname").map(py::py_str);
    let model = some(host, "devmodel").and_then(|model| strip(model).ok());
    Connected {
        name: name.unwrap_or_else(|| device.host.clone()),
        model: model.unwrap_or_default().to_owned(),
        firmware: device.fw.clone(),
        address: device.base(),
        user: device.username.clone(),
        flavor: device.flavor.unwrap_or(Flavor::V8),
        is_ap: is_ap(status).unwrap_or(false),
        airview: device.given_board().as_ref().map(has_airview),
    }
}

/// `App.load`: its status, its configuration and its limits. The first two have to answer; it goes on
/// with no limits.
fn loaded(device: Arc<AirOS>, asking: &Asking<'_>) -> Result<Session, Left> {
    let reading = tr("Reading the device's status and configuration…", &[]);
    progress(reading, asking)?;
    let when = asking.clock().monotonic();
    let status = device.status();
    asking.going()?;
    let status = Arc::new(status?);
    let text = device.get_config();
    asking.going()?;
    let original = Config::new(&text?, device.flavor.unwrap_or(Flavor::V8));
    let limits = device.device_limits();
    asking.going()?;
    Ok(Session {
        status,
        when,
        working: original.copy(),
        original: Arc::new(original),
        limits: unless_failed(limits)?,
        warnings: Fields::new(),
        tools: Tools::default(),
        asks_first: false,
        device,
    })
}
