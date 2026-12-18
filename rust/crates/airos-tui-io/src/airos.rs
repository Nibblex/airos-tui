//! The client of an antenna's web (C9): `AirOS` of `airos_tui/device/client.py`, with its address,
//! its session and where its web answers. Logging in and each page's requests come with the epics
//! that need them (E03 to E08).

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::client::bracket_ipv6;
use airos_tui_device_client::port::url::urlsplit;

use crate::debug::{self, Exchange, Outcome};
use crate::error::{Error, Transport};
use crate::http::{self, Answer, Failure, Method, Request, Source, set_header};

/// How long a request waits, unless it says otherwise: to connect, and for each read.
pub const TIMEOUT: Duration = Duration::from_secs(12);
/// The type of a form.
pub const FORM: &str = "application/x-www-form-urlencoded";
/// The device puts the support file together first.
pub const SUPPORT_TIMEOUT: Duration = Duration::from_secs(120);
/// A firmware file is some megabytes, and it is checked.
pub const FW_UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// How long each protocol has to answer in `probe`.
const PROBE_TIMEOUT: Duration = Duration::from_secs(6);

/// The protocol of a web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Http,
    Https,
}

impl Scheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }

    /// Its usual port, which an address leaves out.
    pub fn port(self) -> u16 {
        match self {
            Self::Http => 80,
            Self::Https => 443,
        }
    }
}

/// What the device knows its user by. Both are secret, so it has no `Debug`.
#[derive(Clone, Default)]
pub struct Session {
    /// In the order they go, each name once.
    pub cookies: Vec<(String, String)>,
    pub csrf: Option<String>,
}

impl Session {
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
}

/// An airOS 8 or airOS 6 antenna. Its password is secret, so it has no `Debug`.
pub struct AirOS {
    pub username: String,
    pub password: String,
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
    user_agent: String,
    timeout: Duration,
    /// The port of the address, if it has one.
    typed_port: Option<u16>,
    probed: bool,
    /// Its own lock, held only to read it or to write it: a speed test's pings go from another
    /// thread, while a request waits for its answer.
    session: Mutex<Session>,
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
            password: password.to_owned(),
            host,
            scheme,
            port: typed_port.unwrap_or(scheme.unwrap_or(Scheme::Http).port()),
            notes: Vec::new(),
            http_fallback: false,
            user_agent: user_agent.to_owned(),
            timeout,
            typed_port,
            probed: false,
            session: Mutex::default(),
        })
    }

    /// Its web's address: `scheme://host[:port]`. Before its protocol is known it says `http`, as
    /// the Python's `_url` does in the debug log.
    pub fn base(&self) -> String {
        let scheme = self.scheme.unwrap_or(Scheme::Http);
        let port = match self.port {
            port if port == scheme.port() => String::new(),
            port => format!(":{port}"),
        };
        format!("{}://{}{port}", scheme.as_str(), self.bracketed_host())
    }

    fn bracketed_host(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        }
    }

    pub fn session(&self) -> Session {
        self.lock().clone()
    }

    pub fn set_session(&self, session: Session) {
        *self.lock() = session;
    }

    /// What the session is now. Nothing panics while it is held, so it is always whole.
    fn lock(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `_raw`: one request, in the debug log with what came of it.
    pub fn raw(&self, call: &Call<'_>) -> Result<Answer, Error> {
        if !http::valid_host(&self.host) {
            return Err(self.invalid_address()); // (the Python does not log it either)
        }
        let headers = self.headers(call);
        let timeout = call.timeout.unwrap_or(self.timeout);
        let scheme = self.scheme.unwrap_or(Scheme::Http);
        let started = Instant::now();
        let answer = http::request(Request {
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
            body_limit: None,
            stream: None,
        });
        let seconds = started.elapsed().as_secs_f64();
        let answer = answer.map_err(|failure| self.told(failure));
        let error = match &answer {
            Err(bug @ Error::Bug { .. }) => return Err(bug.clone()), // (nothing was sent)
            Err(error) => error.to_string(),
            Ok(_) => String::new(),
        };
        if debug::debugging() {
            debug::request(&Exchange {
                method: call.method.as_str(),
                url: &(self.base() + call.path),
                headers: &headers,
                body: call.body.unwrap_or_default(),
                seconds,
                outcome: match &answer {
                    Ok(answer) => Outcome::Answer {
                        status: answer.status,
                        headers: &answer.headers,
                        data: &answer.body,
                        size: None,
                    },
                    Err(_) => Outcome::Failed(&error),
                },
            });
        }
        let answer = answer?;
        if call.auth {
            self.lock().keep(&answer);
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
            let session = self.lock();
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
    fn told(&self, failure: Failure) -> Error {
        let host = ("host", Arg::Str(&self.host));
        let reason = Arg::Str(&failure.reason);
        let message = match (&failure.error, failure.source) {
            (_, Source::Caller) => {
                return Error::Bug {
                    class: "ValueError".to_owned(),
                    message: failure.reason,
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
            error: failure.error,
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
        let url = format!("http://{}", self.bracketed_host());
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
