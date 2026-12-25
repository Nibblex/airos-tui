//! Logging in to an antenna's web, as both do it, and what it says before a login.

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_config::port::py::{self, Kind, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Map, Value};

use super::{AirOS, Call, FORM, Login, WebSession, session_lost, unless_failed};
use crate::error::{Error, Refusal};
use crate::form::urlencode;
use crate::http::Answer;
use crate::page::{BytesPattern, object_of};

/// The mark of a first boot in airOS 6's login page: as bytes for the login, and as text, where a
/// no-break space is a space too, for what the page says before it.
static FIRST_LOGIN: BytesPattern = BytesPattern::new(r"first_login\s*:\s*true");
static FIRST_LOGIN_TEXT: Pattern = Pattern::new(r"first_login\s*:\s*true");
/// The mark of the factory password there: the page asks for a new one twice.
const NEW_PASSWORD: &str = r#"name="password2""#;
static FIRMWARE: Pattern = Pattern::new(r"\Av?(\d+)");

/// What airOS 6.3's login page asks before anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstLogin {
    /// On its first boot: the country, the language of its web and its terms.
    pub first: bool,
    /// While it has the factory password: a new one.
    pub new_password: bool,
}

/// The `AuthError` of a login, with what the device said.
fn refused(message: String, detail: String) -> Error {
    let which = Refusal::Refused;
    Error::Auth {
        message,
        detail,
        which,
    }
}

/// Whether airOS 6's web took a login: it sends to another page than the login's.
fn was_taken(answer: &Answer) -> bool {
    let to = answer.header("Location").unwrap_or_default();
    matches!(answer.status, 301..=303) && !to.to_ascii_lowercase().contains("login.cgi")
}

impl AirOS {
    /// `connect`: finds its web, logs in, and learns its firmware and which web it has. It gives its
    /// status.
    pub fn connect(&mut self) -> Result<Map<String, Value>, Error> {
        self.probe()?;
        self.login()?;
        let status = self.status()?;
        self.set_firmware(&status)?;
        let api = self.state().login == Some(Login::Api);
        self.flavor = Some(if self.fw_major >= 7 || (self.fw_major == 0 && api) {
            Flavor::V8
        } else {
            Flavor::V6
        });
        let fw = [("fw", Arg::Str(&self.fw))];
        let note = match self.fw_major {
            7 => tr("airOS 7 is not tested: the airOS 8 paths are used.", &[]),
            1..=5 => tr(
                "airOS 5 or older is not tested: the airOS 6 paths are used.",
                &[],
            ),
            0 => tr("The firmware version was not recognized ({fw!r}).", &fw),
            _ => return Ok(status),
        };
        self.notes.push(note);
        Ok(status)
    }

    /// `set_firmware`: its firmware, as `status.cgi` says it.
    fn set_firmware(&mut self, status: &Map<String, Value>) -> Result<(), Error> {
        let version = match status.get("host").map(py::kind) {
            Some(Kind::Dict(host)) => host.get("fwversion").filter(|fw| py::truthy(fw)),
            _ => None,
        };
        self.fw = version.map(py::py_str).unwrap_or_default();
        let major = FIRMWARE
            .captures(&self.fw)
            .map(|found| py::py_int(&found[1]));
        let major = major
            .transpose()
            .map_err(|error| Error::from_unit(&error))?;
        self.fw_major = major.unwrap_or(0);
        Ok(())
    }

    /// `login`: airOS 8's, or airOS 6's where there is none. It waits for no turn: `request` calls it
    /// inside its own.
    pub fn login(&self) -> Result<(), Error> {
        let login = if self.login_api()? {
            Login::Api
        } else {
            self.login_cgi()?;
            Login::Cgi
        };
        self.state().login = Some(login);
        Ok(())
    }

    /// Logs in with a new password, in one turn (AD-49). It stays in the place of the other one, also
    /// when the antenna refuses it.
    pub fn new_password(&self, password: &str) -> Result<(), Error> {
        let _turn = self.turn();
        password.clone_into(&mut self.state().password);
        self.login()
    }

    /// `_login_api`: airOS 8's login; false where there is no `/api/auth`.
    fn login_api(&self) -> Result<bool, Error> {
        self.set_session(WebSession::default());
        let password = self.state().password.clone();
        let form = urlencode(&[("username", &self.username), ("password", &password)]);
        let answer = self.raw(&Call::form("/api/auth", form.as_bytes()))?;
        let Some(info) = object_of(&answer)? else {
            return Ok(false);
        };
        let said = |key: &str| info.get(key).filter(|v| py::truthy(v)).map(py::py_str);
        match answer.status {
            200 => {
                if let Some(error) = said("error") {
                    let values = [("error", Arg::Str(&error))];
                    let message = tr("The device refused access: {error}", &values);
                    return Err(refused(message, error));
                }
                let csrf = answer.header("X-CSRF-ID").filter(|csrf| !csrf.is_empty());
                let Some(csrf) = csrf else {
                    return Ok(false);
                };
                let mut state = self.state();
                state.session.csrf = Some(csrf.to_owned());
                state.login_info = info;
                Ok(true)
            }
            401 | 403 => Err(match said("error").or_else(|| said("message")) {
                Some(detail) => {
                    let values = [("detail", Arg::Str(&detail))];
                    refused(tr("Wrong user or password ({detail}).", &values), detail)
                }
                None => refused(tr("Wrong user or password.", &[]), String::new()),
            }),
            _ => Ok(false),
        }
    }

    /// `public_info`: airOS 8: what its web reads before its login, without a session: whether it
    /// waits for its first setup (`setup_steps`). None where there is no such page (airOS 6), or no
    /// answer.
    pub fn public_info(&self) -> Result<Option<Map<String, Value>>, Error> {
        let call = Call::get("/api/info/public?include_langs=true&lang=");
        let Some(answer) = unless_failed(self.raw(&call))? else {
            return Ok(None);
        };
        let info = object_of(&answer)?;
        Ok(info.filter(|_| answer.status == 200))
    }

    /// `_login_page`: airOS 6's login page, with the session cookie that it gives.
    fn login_page(&self) -> Result<Vec<u8>, Error> {
        self.set_session(WebSession::default());
        let page = self.raw(&Call::get("/login.cgi"))?;
        if self.has_session_cookie() {
            return Ok(page.body);
        }
        self.raw(&Call::get("/"))?;
        Ok(self.raw(&Call::get("/login.cgi"))?.body)
    }

    /// `v6_first_login_info`, but for its lists: whether airOS 6.3's login page asks for a first
    /// login, or for a new password. None if it asks for neither, or if it is no airOS 6.
    pub fn v6_first_login_info(&self) -> Result<Option<FirstLogin>, Error> {
        let page = unless_failed(self.login_page())?;
        let Some(page) = page.filter(|_| self.has_session_cookie()) else {
            return Ok(None);
        };
        let page = String::from_utf8_lossy(&page);
        let asked = FirstLogin {
            first: FIRST_LOGIN_TEXT.is_match(&page),
            new_password: page.contains(NEW_PASSWORD),
        };
        Ok(Some(asked).filter(|asked| asked.first || asked.new_password))
    }

    /// `_login_cgi`: airOS 6's login, a form and the cookie of its session.
    fn login_cgi(&self) -> Result<(), Error> {
        let page = self.login_page()?;
        if !self.has_session_cookie() {
            return Err(Error::AirOS(tr(
                "The device did not answer like an airOS (it gave no session cookie).",
                &[],
            )));
        }
        let password = self.state().password.clone();
        let form = urlencode(&[
            ("uri", "/index.cgi"),
            ("username", &self.username),
            ("password", &password),
        ]);
        let referer = self.base() + "/login.cgi";
        let answer = self.raw(&Call {
            headers: &[("Content-Type", FORM), ("Referer", &referer)],
            ..Call::post("/login.cgi", form.as_bytes())
        })?;
        if !was_taken(&answer) {
            let first = FIRST_LOGIN.captures(&page).is_some();
            // (6.3 lets nobody in until its factory password is changed, which is not done here)
            let new_password = String::from_utf8_lossy(&page).contains(NEW_PASSWORD);
            let message = match (first, new_password) {
                (true, true) => n_(
                    "The device is on its first boot: log in once through its web to choose the \
                     country, accept the terms and change the factory password, and connect with \
                     the new one.",
                ),
                (true, false) => n_(
                    "The device is on its first boot. Log in once through the web to choose the \
                     country and accept the terms, and try again.",
                ),
                (false, true) => n_(
                    "The device still has its factory password, and its web asks to change it \
                     before anything else: log in once through its web, choose another one and \
                     connect with it.",
                ),
                (false, false) => n_("Wrong user or password."),
            };
            return Err(refused(tr(message, &[]), String::new()));
        }
        if session_lost(&self.raw(&Call::get("/index.cgi"))?) {
            let message = tr(
                "The device did not accept the session after logging in.",
                &[],
            );
            return Err(refused(message, String::new()));
        }
        Ok(())
    }

    /// `_has_session_cookie`.
    fn has_session_cookie(&self) -> bool {
        let state = self.state();
        let mut cookies = state.session.cookies.iter();
        cookies.any(|(name, _)| name.starts_with("AIROS_"))
    }
}
