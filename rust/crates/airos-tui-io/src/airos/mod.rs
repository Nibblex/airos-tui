//! The client of an antenna's web (C9): `AirOS` of `airos_tui/device/client.py`, with its address,
//! its web session, where its web answers and one request with that session. Each group of pages has
//! a file of its own, with one `impl AirOS` (AD-46): `login`, `read` and `tools`; the others come
//! with the epics that need them (E04 to E08).
//!
//! It has two locks (AD-49). `turn` lets one request at a time go to the antenna, with the login that
//! it may need. `state` has what changes once connected, and is held only to read it or to write it,
//! never while a request waits. A thread that panics with either leaves it whole, so both recover.

pub mod login;
pub mod read;
mod tools;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::client::bracket_ipv6;
use airos_tui_device_client::port::url::urlsplit;
use serde_json::{Map, Value};

use crate::address::{unless, url};
use crate::error::{Error, Refusal, Transport};
use crate::http::{self, Answer, BodyLimit, Failure, Method, Request, Source, set_header};
use crate::{exchange, idna};

pub use crate::address::Scheme;

/// How long a request waits, unless it says otherwise: to connect, and for each read.
pub const TIMEOUT: Duration = Duration::from_secs(12);
/// The type of a form.
pub const FORM: &str = "application/x-www-form-urlencoded";
/// The device puts the support file together first.
pub const SUPPORT_TIMEOUT: Duration = Duration::from_secs(120);
/// A firmware file is some megabytes, and it is checked.
pub const FW_UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// The ports where `reachable` looks for a web, unless its caller knows its port.
pub const WEB_PORTS: [u16; 2] = [443, 80];
/// How long each protocol has to answer in `probe`.
const PROBE_TIMEOUT: Duration = Duration::from_secs(6);
/// How long `reachable` waits for each address of each port.
const REACH_TIMEOUT: Duration = Duration::from_secs(2);
/// The largest answer that is read (AD-61).
const LARGEST: usize = 16 * 1024 * 1024;

/// What the device knows its user by. Both are secret, so it has no `Debug`.
#[derive(Clone, Default)]
pub struct WebSession {
    /// In the order they go, each name once.
    pub cookies: Vec<(String, String)>,
    pub csrf: Option<String>,
}

impl WebSession {
    /// Keeps the cookies of an answer, and forgets those that it deletes.
    fn keep(&mut self, answer: &Answer) {
        for cookie in answer.all("Set-Cookie") {
            let pair = cookie.split_once(';').map_or(cookie, |(pair, _)| pair);
            let Some((name, value)) = pair.split_once('=') else {
                continue;
            };
            let (name, value) = (py::py_strip(name), py::py_strip(value));
            if value.is_empty() || value.eq_ignore_ascii_case("deleted") {
                self.cookies.retain(|(kept, _)| kept != name);
            } else if let Some((_, old)) = self.cookies.iter_mut().find(|(kept, _)| kept == name) {
                value.clone_into(old);
            } else {
                self.cookies.push((name.to_owned(), value.to_owned()));
            }
        }
    }
}

/// One request of `AirOS::raw`. Its body may hold a password, so it has no `Debug`.
#[derive(Clone, Copy)]
pub struct Call<'a> {
    pub method: Method,
    pub path: &'a str,
    pub body: Option<&'a [u8]>,
    /// Its own headers: one that the client sends too replaces its value.
    pub headers: &'a [(&'a str, &'a str)],
    /// Instead of the client's.
    pub timeout: Option<Duration>,
    /// Whether it goes with the session. Without it, its answer's cookies are not kept either:
    /// what answers may be another device.
    pub auth: bool,
}

impl<'a> Call<'a> {
    pub fn get(path: &'a str) -> Self {
        Self {
            method: Method::Get,
            path,
            body: None,
            headers: &[],
            timeout: None,
            auth: true,
        }
    }

    pub fn post(path: &'a str, body: &'a [u8]) -> Self {
        Self {
            method: Method::Post,
            body: Some(body),
            ..Self::get(path)
        }
    }

    /// A POST of a form, which `urlencode` wrote.
    pub fn form(path: &'a str, body: &'a [u8]) -> Self {
        Self {
            headers: &[("Content-Type", FORM)],
            ..Self::post(path, body)
        }
    }
}

/// Which of both logins an antenna took.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Login {
    /// airOS 8's, `/api/auth`.
    Api,
    /// airOS 6's, `/login.cgi`.
    Cgi,
}

/// What changes once connected. Its session and its password are secret, so it has no `Debug`.
#[derive(Default)]
struct State {
    session: WebSession,
    password: String,
    /// What airOS 8 answered to the login: its board, its country's channels, its version…
    login_info: Map<String, Value>,
    login: Option<Login>,
    backup_loaded: bool,
}

/// An airOS 8 or airOS 6 antenna. Its password is secret, so it has no `Debug`.
pub struct AirOS {
    pub username: String,
    /// A name or an address, with no brackets.
    pub host: String,
    /// `None` until `probe` finds it, if the address does not say it.
    pub scheme: Option<Scheme>,
    pub port: u16,
    /// What to tell the user, in their language.
    pub notes: Vec<String>,
    /// HTTPS did not answer and its web does over HTTP, without sending to HTTPS: the user and
    /// password would go unencrypted. Known after `probe`, before anything is sent.
    pub http_fallback: bool,
    /// Which web it has, and so which paths its configuration has. Known once connected, as its
    /// firmware.
    pub flavor: Option<Flavor>,
    /// Its firmware, as its status says it (`v8.7.19`), or empty.
    pub fw: String,
    /// The first number of its firmware (8), or 0.
    pub fw_major: i64,
    user_agent: String,
    timeout: Duration,
    /// The port of the address, if it has one.
    typed_port: Option<u16>,
    probed: bool,
    /// One request at a time: a speed test's pings go from another thread, and a login there must not
    /// change the session under a request here.
    turn: Mutex<()>,
    state: Mutex<State>,
}

impl AirOS {
    /// The antenna at `target`: a host, with its port and its protocol if they are given.
    /// `user_agent` is the program's name and version (AD-7).
    pub fn new(
        target: &str,
        username: &str,
        password: &str,
        user_agent: &str,
        scheme: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, Error> {
        let typed = [("target", Arg::Str(target))];
        let invalid = || Error::AirOS(tr("Invalid address: {target!r}", &typed));
        let address = bracket_ipv6(py::py_strip(target));
        let (url, given) = if address.contains("://") {
            let url = urlsplit(&address).map_err(|_| invalid())?;
            let given = Some(url.scheme.clone());
            (url, given)
        } else {
            let url = urlsplit(&format!("//{address}")).map_err(|_| invalid())?;
            (url, scheme.map(str::to_owned))
        };
        let scheme = match given.as_deref() {
            None => None,
            Some("http") => Some(Scheme::Http),
            Some("https") => Some(Scheme::Https),
            Some(other) => {
                return Err(Error::AirOS(tr(
                    "Unsupported scheme: {scheme} (use http or https)",
                    &[("scheme", Arg::Str(other))],
                )));
            }
        };
        let host = url.hostname().ok_or_else(invalid)?;
        let port = url.port();
        let port = port.map_err(|_| Error::AirOS(tr("Invalid port in {target!r}", &typed)))?;
        // (0 is no port: as with none)
        let typed_port = port.and_then(|port| u16::try_from(port).ok());
        let typed_port = typed_port.filter(|&port| port != 0);
        Ok(Self {
            username: username.to_owned(),
            host,
            scheme,
            port: typed_port.unwrap_or(scheme.unwrap_or(Scheme::Http).port()),
            notes: Vec::new(),
            http_fallback: false,
            flavor: None,
            fw: String::new(),
            fw_major: 0,
            user_agent: user_agent.to_owned(),
            timeout,
            typed_port,
            probed: false,
            turn: Mutex::default(),
            state: Mutex::new(State {
                password: password.to_owned(),
                ..State::default()
            }),
        })
    }

    /// Another user and password, for who asks for them after `probe` and before `connect`.
    pub fn set_user(&mut self, username: &str, password: &str) {
        username.clone_into(&mut self.username);
        password.clone_into(&mut self.state().password);
    }

    /// Its web's address: `scheme://host[:port]`. Before its protocol is known it says `http`, as
    /// the Python's `_url` does in the debug log.
    pub fn base(&self) -> String {
        let scheme = self.scheme.unwrap_or(Scheme::Http);
        url(scheme, &self.host, unless(scheme.port(), self.port))
    }

    /// Whether it is connected to an airOS 8.
    fn is_v8(&self) -> bool {
        self.flavor == Some(Flavor::V8)
    }

    pub fn session(&self) -> WebSession {
        self.state().session.clone()
    }

    pub fn set_session(&self, session: WebSession) {
        self.state().session = session;
    }

    /// airOS 8: whether a configuration backup that was uploaded waits to be applied or discarded, as
    /// the last `get_config` said it.
    pub fn backup_loaded(&self) -> bool {
        self.state().backup_loaded
    }

    /// What it knows now. Nothing panics while it is held, so it is always whole.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for its turn, which lasts until this is dropped. It is not reentrant.
    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `_req`: one request with the session, in its turn. If the session was lost, it logs in again,
    /// once.
    pub fn request(&self, call: &Call<'_>) -> Result<Answer, Error> {
        let _turn = self.turn();
        let answer = self.raw(call)?;
        if !session_lost(&answer) {
            return Ok(answer);
        }
        self.login()?;
        let answer = self.raw(call)?;
        if !session_lost(&answer) {
            return Ok(answer);
        }
        Err(Error::Auth {
            message: tr("The device rejected the request (read-only user?).", &[]),
            detail: String::new(),
            which: Refusal::Rejected,
        })
    }

    /// `_raw`: one request, in the debug log with what came of it. It waits for no turn, and does not
    /// log in.
    pub fn raw(&self, call: &Call<'_>) -> Result<Answer, Error> {
        if !http::valid_host(&self.host) {
            return Err(self.invalid_address()); // (the Python does not log it either)
        }
        let headers = self.headers(call);
        let timeout = call.timeout.unwrap_or(self.timeout);
        let scheme = self.scheme.unwrap_or(Scheme::Http);
        let request = Request {
            method: call.method,
            host: &self.host,
            port: self.port,
            tls: scheme == Scheme::Https,
            path: call.path,
            host_default_port: scheme.port(),
            headers: &headers,
            body: call.body,
            connect_timeout: timeout,
            read_timeout: timeout,
            answer_timeout: None,
            body_limit: Some(BodyLimit::Fail(LARGEST)),
            stream: None,
        };
        let url = self.base() + call.path;
        let answer = exchange::send(request, &url, |failure| match self.told(failure) {
            Error::Bug { .. } => None, // (nothing was sent)
            error => Some(error.to_string()),
        });
        let answer = answer.map_err(|failure| self.told(&failure))?;
        if call.auth {
            self.state().session.keep(&answer);
        }
        Ok(answer)
    }

    /// The headers of a request, in the Python's order.
    fn headers(&self, call: &Call<'_>) -> Vec<(String, String)> {
        let mut headers = Vec::new();
        let mut set = |name, value: &str| set_header(&mut headers, name, value);
        set("User-Agent", &self.user_agent);
        set("Accept", "*/*");
        set("Connection", "close");
        if call.method == Method::Post {
            let base = self.base();
            set("Origin", &base);
            set("Referer", &format!("{base}/"));
        }
        if call.auth {
            let session = &self.state().session;
            let cookies = session.cookies.iter().map(|(k, v)| format!("{k}={v}"));
            let cookies: Vec<String> = cookies.collect();
            if !cookies.is_empty() {
                set("Cookie", &cookies.join("; "));
            }
            if let Some(csrf) = session.csrf.as_deref().filter(|csrf| !csrf.is_empty()) {
                set("X-CSRF-ID", csrf);
            }
        }
        for (name, value) in call.headers {
            set(name, value);
        }
        headers
    }

    /// A failure in the Python's words, but for a TLS that this version does not support (AD-39).
    fn told(&self, failure: &Failure) -> Error {
        let host = ("host", Arg::Str(&self.host));
        let reason = Arg::Str(&failure.reason);
        let message = match (&failure.error, failure.source) {
            (_, Source::Caller) => {
                return Error::Bug {
                    class: "ValueError".to_owned(),
                    message: failure.reason.clone(),
                };
            }
            (Transport::InvalidAddress(_), _) => return self.invalid_address(),
            (Transport::UnsupportedTls, _) => return self.unsupported_tls(),
            (Transport::Timeout, _) => tr("{host} did not answer in time.", &[host]),
            (Transport::BadAnswer(_), _) => tr(
                "{host} cut the connection or answered badly ({error}).",
                &[host, ("error", reason)],
            ),
            (_, Source::Tls) => tr(
                "TLS error with {host}: {reason}",
                &[host, ("reason", reason)],
            ),
            (_, Source::Wire) => tr(
                "Could not connect to {host}:{port} ({reason}).",
                &[
                    host,
                    ("port", Arg::Num(self.port.to_string())),
                    ("reason", reason),
                ],
            ),
        };
        Error::Io {
            message,
            error: failure.error.clone(),
        }
    }

    fn invalid_address(&self) -> Error {
        let target = ("target", Arg::Str(&self.host));
        Error::Io {
            message: tr("Invalid address: {target!r}", &[target]),
            error: Transport::InvalidAddress(self.host.clone()),
        }
    }

    /// Which protocol and port its web answers on, without logging in (only `GET /`): HTTPS first,
    /// unless the address says one. After an error it can be asked again: the protocol and the port
    /// are those of the address, where the Python keeps the last ones that it tried, and would then
    /// ask HTTP alone and not say that HTTPS does not answer.
    pub fn probe(&mut self) -> Result<(), Error> {
        if !self.probed {
            let typed = (self.scheme, self.port);
            if let Err(error) = self.detect_scheme() {
                (self.scheme, self.port) = typed;
                return Err(error);
            }
            self.probed = true;
        }
        Ok(())
    }

    /// `_detect_scheme`, and what AD-39 adds to it: a web whose TLS this program does not support
    /// is told so, unless it answers over HTTP too, on another port.
    fn detect_scheme(&mut self) -> Result<(), Error> {
        let mut errors = Vec::new();
        // (the port of the HTTPS that answers with such a TLS)
        let mut unsupported = None;
        let both = [Scheme::Https, Scheme::Http];
        let schemes = self.scheme.map_or(both.to_vec(), |scheme| vec![scheme]);
        for scheme in schemes {
            self.scheme = Some(scheme);
            self.port = self.typed_port.unwrap_or(scheme.port());
            let answer = self.raw(&Call {
                timeout: Some(PROBE_TIMEOUT),
                ..Call::get("/")
            });
            let answer = match answer {
                Ok(answer) => answer,
                Err(bug @ Error::Bug { .. }) => return Err(bug),
                Err(error) => {
                    if matches!(&error, Error::Io { error, .. } if *error == Transport::UnsupportedTls)
                    {
                        unsupported = Some(self.port);
                    }
                    errors.push(format!("{}: {error}", scheme.as_str().to_uppercase()));
                    continue;
                }
            };
            if scheme == Scheme::Http {
                if unsupported == Some(self.port) {
                    break; // (a TLS port that says in the clear that it wants TLS)
                }
                if let Some(port) = https_port(answer.header("Location").unwrap_or_default()) {
                    if unsupported == Some(port) {
                        break;
                    }
                    (self.scheme, self.port) = (Some(Scheme::Https), port);
                    self.notes
                        .push(tr("The device requires HTTPS; HTTPS is used.", &[]));
                } else if !errors.is_empty() {
                    self.http_fallback = true;
                }
            }
            return Ok(());
        }
        if unsupported.is_some() {
            return Err(self.unsupported_tls());
        }
        let intro = tr("Could not connect to the device:", &[]);
        Err(Error::AirOS(format!("{intro}\n  {}", errors.join("\n  "))))
    }

    /// AD-39's text, which offers its address over HTTP, without the port that was typed.
    fn unsupported_tls(&self) -> Error {
        let url = url(Scheme::Http, &self.host, None);
        Error::Io {
            message: tr(
                "{host} answers over HTTPS with a TLS that this version does not support. Turn on \
                 its web over HTTP and connect to {url}, or use airos-tui 2.x (the Python \
                 version, on PyPI).",
                &[("host", Arg::Str(&self.host)), ("url", Arg::Str(&url))],
            ),
            error: Transport::UnsupportedTls,
        }
    }
}

/// The port of the HTTPS that a redirect sends to, if it sends to one: its usual one when the
/// address is no URL.
fn https_port(location: &str) -> Option<u16> {
    let start = location.as_bytes().get(..8)?;
    if !start.eq_ignore_ascii_case(b"https://") {
        return None;
    }
    let port = urlsplit(location).and_then(|url| url.port()).ok().flatten();
    let port = port.and_then(|port| u16::try_from(port).ok());
    let port = port.filter(|&port| port != 0);
    Some(port.unwrap_or(Scheme::Https.port()))
}

/// `reachable`: whether this computer connects to the web of `host`, at one of those ports
/// (`WEB_PORTS`), with no request.
pub fn reachable(host: &str, ports: &[u16]) -> bool {
    let Some(name) = idna::encode(host) else {
        return false;
    };
    let connects = |&port: &u16| http::connect(&name, port, REACH_TIMEOUT).is_ok();
    ports.iter().any(connects)
}

/// `_session_lost`: whether an answer is that of a web that does not know the session.
fn session_lost(answer: &Answer) -> bool {
    match answer.status {
        401 | 403 => true,
        301 | 302 | 303 | 307 => {
            let to = answer.header("Location").unwrap_or_default();
            let to = to.to_ascii_lowercase();
            ["login.cgi", "cookiechecker", "nocookies"]
                .iter()
                .any(|page| to.contains(page))
        }
        _ => false,
    }
}

/// What was asked, or none at any error that the Python has as an `AirOSError`. A bug goes up: it is no
/// answer of the antenna's.
pub fn unless_failed<T>(asked: Result<T, Error>) -> Result<Option<T>, Error> {
    match asked {
        Ok(found) => Ok(Some(found)),
        Err(bug @ Error::Bug { .. }) => Err(bug),
        Err(_) => Ok(None),
    }
}

/// The error of a page that did not answer what it should: `body` is what it said.
fn answered(path: &str, answer: &Answer, body: &str) -> Error {
    let values = [
        ("path", Arg::Str(path)),
        ("status", Arg::Num(answer.status.to_string())),
        ("body", Arg::Str(body)),
    ];
    Error::AirOS(tr("{path} answered HTTP {status}: {body}", &values))
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::panic::resume_unwind;
    use std::thread;

    use super::*;

    /// E03-REQ-36: here, as both locks are the client's own.
    #[test]
    fn each_lock_recovers() {
        let web = TcpListener::bind("127.0.0.199:0").unwrap();
        let target = format!("http://{}", web.local_addr().unwrap());
        thread::spawn(move || {
            for mut client in web.incoming().flatten() {
                let _ = client.read(&mut [0; 4096]);
                let _ = client.write_all(b"HTTP/1.1 200 OK\r\nSet-Cookie: a=1\r\n\r\nok");
            }
        });
        let timeout = Duration::from_secs(30);
        let dev = AirOS::new(&target, "u", "p", "airos-tui/0", None, timeout).unwrap();
        thread::scope(|scope| {
            // (a panic that says nothing)
            let turn = scope.spawn(|| {
                let _turn = dev.turn();
                resume_unwind(Box::new(()))
            });
            let _: Result<(), _> = turn.join();
            let state = scope.spawn(|| {
                let _state = dev.state();
                resume_unwind(Box::new(()))
            });
            let _: Result<(), _> = state.join();
        });
        assert!(dev.turn.is_poisoned() && dev.state.is_poisoned());
        for _ in 0..2 {
            assert_eq!(dev.request(&Call::get("/")).unwrap().body, b"ok");
        }
        assert_eq!(dev.session().cookies, [("a".to_owned(), "1".to_owned())]);
    }
}
