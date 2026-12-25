//! The active search (`active_scan` in `airos_tui/device/discovery.py`; AD-41): the antennas that do
//! not announce themselves, by their web, address by address, with no user, password or cookie. It
//! tells airOS by what its web answers before any login: airOS 8 at `/api/info/public`, airOS 6 by
//! the session cookie that it hands out. What an answer says is `device-discovery`'s.
//!
//! Its new connections leave one after another, 40 a second at most: a router on the way may drop
//! what goes beyond a few at once (seen: 9 antennas behind one, and 2 to 6 found in bursts).

use std::collections::HashSet;
use std::net::{Ipv4Addr, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_device_client::port::client::setup_steps;
use airos_tui_device_client::port::json::decode;
use airos_tui_device_discovery::port::device::active_entry;
use airos_tui_device_discovery::port::plans::{
    Interface, airos6_mac, https_port, ip_key, parse_arp,
};
use serde_json::{Value, json};

use crate::address::{Scheme, unless, url};
use crate::clock::{Clock, Stop};
use crate::error::{Error, Transport};
use crate::exchange;
use crate::found::Found;
use crate::http::{self, Answer, BodyLimit, Failure, Method, Request};

/// `ACTIVE_PORTS`: an antenna's web over HTTPS, and over HTTP (airOS 6, or one that sends to HTTPS).
pub const ACTIVE_PORTS: [u16; 2] = [443, 80];
/// `ACTIVE_WORKERS`: the most addresses asked at the same time.
pub const WORKERS: usize = 64;
/// The seconds between two new connections: `1 / ACTIVE_RATE`.
pub const GAP: f64 = 1.0 / 40.0;
/// `CONNECT_SECONDS`: a first packet that is lost goes again after 1 s, and that one arrives.
pub const CONNECT: Duration = Duration::from_millis(1500);
/// `READ_SECONDS`: the first HTTPS answer of an antenna can take some seconds.
pub const READ: Duration = Duration::from_secs(8);
/// `ANSWER_SECONDS`: for a whole answer since its connection opened, as a web that sends it little by
/// little would never use up the time of a read.
pub const ANSWER: Duration = Duration::from_secs(15);
/// The most bytes of a body that it reads.
const BODY: usize = 65536;
/// `ARP_TABLE`.
const ARP_TABLE: &str = "/proc/net/arp";
/// How often who waits for the workers looks at the stop flag.
const STEP: Duration = Duration::from_millis(50);

/// The addresses that answered with a TLS that this version does not support, and where no port gave
/// an antenna so far (AD-39). Its clones share them.
#[derive(Clone, Debug, Default)]
pub struct OldTls(Arc<Mutex<HashSet<String>>>);

impl OldTls {
    pub fn new() -> Self {
        Self::default()
    }

    /// In the order of the lists.
    pub fn addresses(&self) -> Vec<String> {
        let mut addresses: Vec<String> = self.lock().iter().cloned().collect();
        addresses.sort_by_cached_key(|ip| ip_key(ip));
        addresses
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// How a search asks, and where it leaves what it finds.
pub struct Search {
    /// The web's ports, in the order in which each address is asked.
    pub ports: Vec<u16>,
    /// This computer's, as `local_ipv4` gives them.
    pub ifaces: Vec<Interface>,
    /// The program's name and version (AD-7).
    pub user_agent: String,
    pub clock: Arc<dyn Clock>,
    /// Each antenna as soon as it is found, by its address.
    pub found: Found,
    pub old_tls: OldTls,
    pub stop: Stop,
}

/// Asks each of those addresses for its web, and once more, at the end, those that did not answer,
/// if the search was not stopped. Once `stop` is set it ends at once, and leaves behind what the
/// network holds.
///
/// `progress` is the Python's: at the start of each round and after each address, it is told how
/// many of the round's addresses were asked, of how many, and whether it is the second round. This
/// thread calls it.
pub fn scan(
    search: Search,
    addresses: Vec<String>,
    mut progress: impl FnMut(usize, usize, bool),
) -> Result<(), Error> {
    let scan = Arc::new(Scan {
        search,
        turn: Mutex::new(f64::NEG_INFINITY),
    });
    let mut retry = round(&scan, addresses, false, &mut progress)?;
    if !retry.is_empty() && !scan.search.stop.is_set() {
        retry.sort_by_cached_key(|ip| ip_key(ip));
        round(&scan, retry, true, &mut progress)?;
    }
    Ok(())
}

/// `round_of`: asks `todo`, `WORKERS` addresses at a time, and gives those to ask again. It tells
/// `progress` how it goes, with `again` in the second round. A panic of a worker goes on in this
/// thread.
fn round(
    scan: &Arc<Scan>,
    todo: Vec<String>,
    again: bool,
    progress: &mut dyn FnMut(usize, usize, bool),
) -> Result<Vec<String>, Error> {
    let (total, mut retry) = (todo.len(), Vec::new());
    progress(0, total, again);
    let mut left = total;
    let workers = left.min(WORKERS);
    let queue = Arc::new(Mutex::new(todo.into_iter()));
    let (ended, ends) = channel();
    for _ in 0..workers {
        let (scan, queue, ended) = (Arc::clone(scan), Arc::clone(&queue), ended.clone());
        let next = move || queue.lock().unwrap_or_else(PoisonError::into_inner).next();
        let work = move || {
            while !scan.search.stop.is_set()
                && let Some(ip) = next()
            {
                let end = catch_unwind(AssertUnwindSafe(|| scan.address(&ip)));
                if ended.send((ip, end)).is_err() {
                    break;
                }
            }
        };
        let thread = thread::Builder::new().name("active".to_owned());
        thread.spawn(work).map_err(|e| Error::from_io(&e))?;
    }
    drop(ended);
    while left > 0 && !scan.search.stop.is_set() {
        match ends.recv_timeout(STEP) {
            Ok((ip, Ok(end))) => {
                if !end? {
                    retry.push(ip);
                }
                left -= 1;
                progress(total - left, total, again);
            }
            Ok((_, Err(panic))) => resume_unwind(panic),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break, // (they were stopped)
        }
    }
    Ok(retry)
}

/// What the port of an address is (AD-41): the Python's five states, and `Tls`.
enum Port {
    /// A web: an antenna's, or another.
    Web(Web),
    /// It refuses the connection.
    Closed,
    /// Something that speaks no HTTP.
    Open,
    /// There is no route to the address.
    Absent,
    /// No answer in time, or the search was stopped.
    Silent,
    /// A TLS that this version does not support (AD-39).
    Tls,
}

/// What a web is, from what it answers before any login. `airos` is empty for one that is no
/// antenna's, with its status and where it sends.
struct Web {
    scheme: Scheme,
    port: u16,
    airos: &'static str,
    model: String,
    mac: String,
    first_setup: bool,
    factory_password: bool,
    status: u16,
    location: String,
}

impl Web {
    /// `_identify`'s dict, of the web at `ip`.
    fn to_value(&self, ip: &str) -> Value {
        let port = unless(self.scheme.port(), self.port);
        json!({
            "url": url(self.scheme, ip, port), "scheme": self.scheme.as_str(), "port": self.port,
            "airos": self.airos, "model": self.model, "mac": self.mac,
            "first_setup": self.first_setup, "factory_password": self.factory_password,
            "status": self.status, "location": self.location,
        })
    }
}

/// A search under way.
struct Scan {
    search: Search,
    /// When the next connection may leave.
    turn: Mutex<f64>,
}

impl Scan {
    /// `_Pacer.wait`: waits for the turn of one new connection; false if the search was stopped. The
    /// lock is held meanwhile, so each turn comes `GAP` after the last one.
    fn turn(&self) -> bool {
        let Search { clock, stop, .. } = &self.search;
        let mut next = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        let delay = *next - clock.monotonic();
        if delay > 0.0 && clock.sleep(delay, stop) {
            return false;
        }
        *next = clock.monotonic() + GAP;
        !stop.is_set()
    }

    /// `_probe_host`: asks an address port by port, up to its antenna, which goes to what was found.
    /// It gives whether that is final: not when a port did not answer.
    fn address(&self, ip: &str) -> Result<bool, Error> {
        let Search { found, old_tls, .. } = &self.search;
        let mut is_final = true;
        for &port in &self.search.ports {
            if self.search.stop.is_set() {
                break;
            }
            match self.port(ip, port) {
                Port::Web(web) if !web.airos.is_empty() => {
                    let iface = self.iface_of(ip);
                    let mac = if iface.is_empty() {
                        String::new()
                    } else {
                        arp_mac(ip)
                    };
                    let entry = active_entry(ip, &iface, &web.to_value(ip), &mac);
                    found.put(ip, entry.map_err(|error| Error::from_unit(&error))?);
                    old_tls.lock().remove(ip);
                    return Ok(true);
                }
                Port::Web(_) | Port::Closed | Port::Open => {}
                Port::Tls => {
                    old_tls.lock().insert(ip.to_owned());
                }
                Port::Silent => is_final = false,
                Port::Absent => return Ok(false),
            }
        }
        Ok(is_final)
    }

    /// The first of this computer's networks that holds the address, by its interface's name; empty
    /// if none does, as for 127.*.
    fn iface_of(&self, ip: &str) -> String {
        let Ok(ip) = ip.parse::<Ipv4Addr>() else {
            return String::new();
        };
        let holds = |i: &&Interface| {
            let net = i.network().filter(|net| net.prefix() < 31);
            net.is_some_and(|net| net.contains(ip))
        };
        let mine = self.search.ifaces.iter().find(holds);
        mine.map(|i| i.name.clone()).unwrap_or_default()
    }

    /// `_probe_port`. Its first connection, which tells whether somebody listens, carries the first
    /// request. After a TLS that is not supported the port is not asked in the clear: one that
    /// answers there too is no web over HTTP (AD-39).
    fn port(&self, ip: &str, port: u16) -> Port {
        if !self.turn() {
            return Port::Silent;
        }
        let mut stream = match http::connect(ip, port, CONNECT) {
            Ok(stream) => Some(stream),
            Err(failure) => {
                return match failure.error {
                    Transport::Refused => Port::Closed,
                    Transport::Unreachable => Port::Absent,
                    _ => Port::Silent,
                };
            }
        };
        let mut schemes = [Scheme::Http, Scheme::Https];
        if port.to_string().ends_with("443") {
            schemes.reverse(); // (443, 8443…)
        }
        for scheme in schemes {
            let web = match self.identify(ip, port, scheme, stream.take()) {
                Ok(web) => web,
                // (slow, or lost on the way: the second round asks again, not the other protocol)
                Err(Transport::Timeout) => return Port::Silent,
                Err(Transport::UnsupportedTls) => return Port::Tls,
                Err(_) => continue, // (it may speak the other one)
            };
            let elsewhere = web.own_https(ip).filter(|_| web.airos.is_empty());
            let Some(to) = elsewhere else {
                return Port::Web(web);
            };
            // (its HTTP only sends to its HTTPS, as airOS 8's: asked there once)
            return match self.identify(ip, to, Scheme::Https, None) {
                Ok(web) => Port::Web(web),
                Err(Transport::Timeout) => Port::Silent,
                Err(Transport::UnsupportedTls) => Port::Tls,
                Err(_) => Port::Web(web),
            };
        }
        Port::Open
    }

    /// `_identify`: what the web at `ip:port` is, or why it does not speak that protocol.
    fn identify(
        &self,
        ip: &str,
        port: u16,
        scheme: Scheme,
        stream: Option<TcpStream>,
    ) -> Result<Web, Transport> {
        let mut web = Web {
            scheme,
            port,
            airos: "",
            model: String::new(),
            mac: String::new(),
            first_setup: false,
            factory_password: false,
            status: 0,
            location: String::new(),
        };
        let answer = self.get(ip, port, scheme, "/api/info/public", stream)?;
        // (a JSON nested past what the decoder takes is of no antenna, and ends no search)
        let info = if answer.status == 200 {
            decode(&answer.body).ok().flatten()
        } else {
            None
        };
        let info = info.as_ref();
        if let Some(Kind::Dict(public)) = info.map(py::kind)
            && let Some(model) = public.get("product_name")
        {
            web.airos = "8";
            web.model = if py::truthy(model) {
                py::py_str(model)
            } else {
                String::new()
            };
            (web.first_setup, web.factory_password) = setup_steps(info);
            return Ok(web);
        }
        let mut mac = web.sent(&answer);
        if mac.is_none() && web.own_https(ip).is_none() {
            // (that page is airOS 8's; airOS 6 tells on its main one)
            mac = web.sent(&self.get(ip, port, scheme, "/", None)?);
        }
        if let Some(mac) = mac {
            web = Web {
                airos: "6",
                mac,
                status: 0,
                location: String::new(),
                ..web
            };
        }
        Ok(web)
    }

    /// `_get`: one GET without credentials, on the connection given or on a new one at its turn, and
    /// in the debug log with what came of it. A search that is stopped meanwhile gets no answer.
    fn get(
        &self,
        ip: &str,
        port: u16,
        scheme: Scheme,
        path: &str,
        stream: Option<TcpStream>,
    ) -> Result<Answer, Transport> {
        if stream.is_none() && !self.turn() {
            return Err(Transport::Timeout);
        }
        let headers = [
            ("User-Agent", self.search.user_agent.as_str()),
            ("Accept", "*/*"),
            ("Connection", "close"),
        ];
        let headers = headers.map(|(name, value)| (name.to_owned(), value.to_owned()));
        // (with its port always, as the Python writes it)
        let address = url(scheme, ip, Some(port)) + path;
        let request = Request {
            method: Method::Get,
            host: ip,
            port,
            tls: scheme == Scheme::Https,
            path,
            // (over HTTPS too: the Python asks with `HTTPConnection`)
            host_default_port: Scheme::Http.port(),
            headers: &headers,
            body: None,
            connect_timeout: CONNECT,
            read_timeout: READ,
            answer_timeout: Some(ANSWER),
            body_limit: Some(BodyLimit::Cut(BODY)),
            stream,
        };
        let answer = exchange::send(request, &address, |failure| Some(told(failure)));
        answer.map_err(|failure| failure.error)
    }
}

impl Web {
    /// Takes the status of an answer and where it sends, and gives the MAC of airOS 6, if the answer
    /// is its (empty when it does not say it).
    fn sent(&mut self, answer: &Answer) -> Option<String> {
        self.status = answer.status;
        answer
            .header("Location")
            .unwrap_or_default()
            .clone_into(&mut self.location);
        let cookies: Vec<&str> = answer.all("Set-Cookie").collect();
        airos6_mac(&cookies, &self.location)
    }

    /// The port of the HTTPS of this same address, if all that it does is to send there.
    fn own_https(&self, ip: &str) -> Option<u16> {
        let port = https_port(ip, self.status.into(), &self.location)?;
        u16::try_from(port).ok()
    }
}

/// The MAC that ARP has for an address that has just answered; empty if it has none.
fn arp_mac(ip: &str) -> String {
    let table = std::fs::read(ARP_TABLE).unwrap_or_default();
    let found = parse_arp(&table).shift_remove(ip);
    found.map(|(mac, _)| mac).unwrap_or_default()
}

/// A failure as the debug log tells it: in the Python's words, its class and its text, when there was
/// no answer or it was refused (over HTTPS, the Python's text of no answer is its `_ssl`'s); any
/// other, with the reason that `http` gives.
fn told(failure: &Failure) -> String {
    match failure.error {
        Transport::Timeout => "TimeoutError: timed out".to_owned(),
        Transport::Refused => "ConnectionRefusedError: [Errno 111] Connection refused".to_owned(),
        _ => failure.reason.clone(),
    }
}
