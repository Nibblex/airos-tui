//! The servers (`server.py`): `make_server`, one listener per address and port the device
//! takes (`Cluster`: 127.* only, never closed), a thread per connection, and each request in the
//! Python's order (`Handler.handle_one_request`, `_handle`): the head; a method other than GET
//! or POST gets `http.server`'s 501 page without the device's lock; else, under the lock for
//! the whole request, test mode ticks, a request while restarting or at an address the device no
//! longer has is closed with no answer and its body unread, then the body is read and the web of
//! the device's version answers. A control request (C3, `control.rs`), with `--control` only,
//! leaves that order before the lock and the tick. `-v` logs each answer as `http.server` does; the
//! journal (C2) records each request before its answer's first byte, or before its connection
//! closes without one, so whoever has seen a request's outcome finds its line.
//! Other things take the device's lock apart from a request's own: `/api/fw/download`, which
//! releases it while its download lasts and takes it again to answer, the flash timer's thread,
//! and the threads that `make_server` starts where asked: the discovery responder
//! (`discovery.rs`) and the CDP and LLDP announcements (`announce.rs`).
//!
//! Listeners open only on 127.0.0.0/8 (INV-3): an address outside it is refused, and one that
//! is not a number is never looked up. No connection goes out: the firmware's update check,
//! download and release notes are answered by the simulator itself.

use std::io::{self, BufReader, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::Duration;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use indexmap::IndexSet;

use crate::announce::Announcer;
use crate::clock;
use crate::control::{self, Stop};
use crate::device::{Device, Int, Setup, Task};
use crate::discovery::Responder;
use crate::http::{self, Answer, Head, Read0, Response, Unsent};
use crate::journal::{Cause, HttpEntry, Journal};
use crate::web6;
use crate::web8::{self, Request, Step};

/// What the requests share: the device under its lock, the journal, `-v`, the control API and the
/// listeners.
pub struct Shared {
    pub device: Mutex<Device>,
    pub journal: Option<Journal>,
    pub verbose: bool,
    /// The control API's stop; none, and there is no control API.
    control: Option<Stop>,
    /// `Cluster.servers`: every `(ip, port)` with a listener; `None` without a cluster.
    servers: Option<Mutex<IndexSet<(String, i64)>>>,
    /// `Cluster.port`: the port of an address given without one.
    port: i64,
}

impl Shared {
    /// The device, locked; a lock a panic left poisoned still holds a whole device.
    pub fn device(&self) -> MutexGuard<'_, Device> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The listeners the device has, in the order they opened.
    pub fn listeners(&self) -> Vec<(String, i64)> {
        match &self.servers {
            Some(servers) => {
                let servers = servers.lock().unwrap_or_else(PoisonError::into_inner);
                servers.iter().cloned().collect()
            }
            None => Vec::new(),
        }
    }

    /// Writes an entry in the journal, if there is one; a failure is a line on standard error.
    pub(crate) fn record(&self, write: impl FnOnce(&Journal) -> Result<(), String>) {
        if let Some(journal) = &self.journal
            && let Err(e) = write(journal)
        {
            say(&tr(
                "The journal cannot be written: {error}",
                &[("error", Arg::Str(&e))],
            ));
        }
    }
}

/// `make_server(...)`'s arguments that the command line gives.
pub struct Make<'a> {
    pub version: i64,
    pub port: i64,
    pub user: &'a str,
    pub password: &'a str,
    pub restart: f64,
    pub test_secs: Int,
    pub bind: &'a str,
    pub verbose: bool,
    pub mode: &'a str,
    pub mgmt_ip: Option<&'a str>,
    pub dhcp_ip: &'a str,
    /// The port of 127.0.0.1 where it answers discovery; none, or 0, and it does not.
    pub discovery_port: Option<i64>,
    pub station: bool,
    /// The interface it sends CDP and LLDP through; none, or an empty one, and it does not.
    pub announce: Option<&'a str>,
    pub announce_every: f64,
    pub emergency: i64,
    pub fw_update: Option<&'a str>,
    pub web_follow: bool,
    pub setup_wizard: bool,
    pub first_setup: bool,
    pub factory_password: bool,
    pub journal: Option<Journal>,
    /// What ends the simulator at the control API's `/__sim/stop`; none, and it has no control API.
    pub control: Option<Stop>,
}

/// Why `make_server` failed.
#[derive(Debug)]
pub enum MakeError {
    /// The device could not be built (Python's exception text).
    Device(String),
    /// The first listener could not open at that address.
    Listen(String, String),
    /// The discovery responder could not open at 127.0.0.1.
    Discovery(String),
    /// The announcements could not start (`AnnounceError`): `str()` of Python's `OSError`.
    Announce(String),
    /// The journal could not be emptied.
    Journal(String),
}

/// A simulator ready to serve: its first listener and what the requests share.
pub struct Simulator {
    pub shared: Arc<Shared>,
    pub address: SocketAddr,
    listener: TcpListener,
}

impl Simulator {
    /// `serve_forever()` on this thread.
    pub fn serve_forever(self) {
        serve(self.listener, &self.shared);
    }

    /// Serves on a thread of its own (the tests' in-process simulators).
    pub fn spawn(self) -> (Arc<Shared>, SocketAddr) {
        let (shared, address) = (Arc::clone(&self.shared), self.address);
        thread::spawn(move || self.serve_forever());
        (shared, address)
    }
}

/// `inet_aton`'s reading of an IPv4 address (`127.1`, `0x7f.0.0.1`), as `bind` resolves a
/// numeric host; `None` for anything else, which is never looked up.
fn inet_aton(text: &str) -> Option<Ipv4Addr> {
    let parts: Vec<u64> = text
        .split('.')
        .map(|part| {
            let (digits, radix) =
                if let Some(hex) = part.strip_prefix("0x").or(part.strip_prefix("0X")) {
                    (hex, 16)
                } else if part.len() > 1 && part.starts_with('0') {
                    (&part[1..], 8)
                } else {
                    (part, 10)
                };
            if digits.is_empty() && radix != 8 {
                return None;
            }
            if digits.is_empty() {
                return Some(0);
            }
            u64::from_str_radix(digits, radix)
                .ok()
                .filter(|_| digits.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .collect::<Option<_>>()?;
    let (head, last) = parts.split_at(parts.len().checked_sub(1)?);
    if head.len() > 3 || head.iter().any(|&p| p > 255) {
        return None;
    }
    let bits = 8 * (4 - head.len() as u32);
    if last[0] >= 1_u64 << bits {
        return None;
    }
    let value = head.iter().fold(0_u64, |acc, &p| acc << 8 | p) << bits | last[0];
    u32::try_from(value).ok().map(Ipv4Addr::from)
}

/// The address `(ip, port)`, within 127.0.0.0/8 only.
pub(crate) fn loopback(ip: &str, port: i64) -> Result<SocketAddrV4, String> {
    let port = u16::try_from(port).map_err(|_| "bind(): port must be 0-65535.".to_owned())?;
    let address = inet_aton(ip).ok_or_else(|| "[Errno -2] Name or service not known".to_owned())?;
    if address.octets()[0] != 127 {
        return Err("not within 127.0.0.0/8".to_owned());
    }
    Ok(SocketAddrV4::new(address, port))
}

/// A listener at `(ip, port)`, within 127.0.0.0/8 only.
fn listen(ip: &str, port: i64) -> Result<TcpListener, String> {
    TcpListener::bind(loopback(ip, port)?).map_err(|e| e.to_string())
}

/// `make_server` (`server.py`): the first listener, then the discovery responder, then the
/// announcements; whichever fails, the listener closes. They open first, and only once all of them
/// are open is the journal emptied and do their threads start: a simulator that cannot start leaves
/// the journal of the one that runs as it was.
pub fn make_server(make: Make<'_>) -> Result<Simulator, MakeError> {
    let mut dev = Device::new(&Setup {
        version: make.version,
        user: make.user,
        password: make.password,
        restart: make.restart,
        test_secs: make.test_secs.clone(),
        mode: make.mode,
        mgmt_ip: make.mgmt_ip,
        dhcp_ip: make.dhcp_ip,
        station: make.station,
    })
    .map_err(MakeError::Device)?;
    dev.wizard =
        make.version == 8 && (make.setup_wizard || make.first_setup || make.factory_password);
    dev.setup_pending = dev.wizard && make.first_setup;
    dev.factory_password = dev.wizard && make.factory_password && !make.first_setup;
    dev.emerg_reason = make.emergency;
    // (`flash_delay` has no flag: the tests set it through the control API)
    match make.fw_update {
        Some("offline") => dev.fw_check_error = true,
        Some(version) => dev.fw_available = Some(version.to_owned()),
        None => {}
    }
    let mgmt_ip = make.mgmt_ip.filter(|ip| !ip.is_empty());
    let host = mgmt_ip.unwrap_or(make.bind).to_owned();
    let listener = listen(&host, make.port).map_err(|e| MakeError::Listen(host.clone(), e))?;
    let address = listener
        .local_addr()
        .map_err(|e| MakeError::Listen(host.clone(), e.to_string()))?;
    dev.at = (host.clone(), make.port);
    if make.web_follow {
        for cfg in [&mut dev.running, &mut dev.saved, &mut dev.system] {
            cfg.insert("httpd.port".into(), make.port.to_string());
        }
        dev.web_follow = true;
        dev.follow = true;
    }
    let cluster = mgmt_ip.is_some() || make.web_follow;
    let servers = cluster.then(|| Mutex::new(IndexSet::from([(host, make.port)])));
    let shared = Arc::new(Shared {
        device: Mutex::new(dev),
        journal: make.journal,
        verbose: make.verbose,
        control: make.control,
        servers,
        port: make.port,
    });
    if cluster {
        let weak = Arc::downgrade(&shared);
        shared.device().on_address = Some(Box::new(move |ip, port| ensure(&weak, ip, port)));
    }
    let weak = Arc::downgrade(&shared);
    shared.device().timer = Some(Box::new(move |delay, task| timer(&weak, delay, task)));
    let responder = make
        .discovery_port
        .filter(|&port| port != 0)
        .map(|port| Responder::open("127.0.0.1", port).map_err(MakeError::Discovery))
        .transpose()?;
    let announcer = make
        .announce
        .filter(|name| !name.is_empty())
        .map(|interface| Announcer::open(interface).map_err(MakeError::Announce))
        .transpose()?;
    if let Some(journal) = &shared.journal {
        journal
            .empty()
            .map_err(|e| MakeError::Journal(e.to_string()))?;
    }
    if let Some(responder) = responder {
        responder.start(&shared).map_err(MakeError::Discovery)?;
    }
    if let Some(announcer) = announcer {
        announcer
            .start(&shared, make.announce_every)
            .map_err(MakeError::Announce)?;
    }
    Ok(Simulator {
        shared,
        address,
        listener,
    })
}

/// `threading.Timer(delay, task).start()` (a daemon): `task` runs on the device after `delay`
/// seconds, in a thread of its own, under the device's lock. A negative delay runs it at once, an
/// endless one never. Where `task` fails, its thread writes the exception to standard error (as
/// Python's `threading.excepthook` does, translated as the handlers' failures are), and the
/// device stays as it was.
fn timer(weak: &Weak<Shared>, delay: f64, task: Task) -> Result<(), String> {
    let Ok(wait) = Duration::try_from_secs_f64(delay.max(0.0)) else {
        return Ok(());
    };
    let weak = Weak::clone(weak);
    thread::Builder::new()
        .spawn(move || {
            thread::sleep(wait);
            let Some(shared) = weak.upgrade() else {
                return;
            };
            let mut dev = shared.device();
            if let Err(e) = task(&mut dev) {
                say(&tr("The timer failed: {error}", &[("error", Arg::Str(&e))]));
            }
        })
        .map(|_| ())
        .map_err(|e| format!("RuntimeError: can't start new thread ({e})"))
}

/// `time.sleep(seconds)`, or the Python's exception for a time it cannot sleep.
pub(crate) fn sleep(seconds: f64) -> Result<(), String> {
    if seconds.is_nan() {
        return Err("ValueError: Invalid value NaN (not a number)".into());
    }
    if seconds < 0.0 {
        return Err("ValueError: sleep length must be non-negative".into());
    }
    // (Python counts the time in nanoseconds of an i64)
    let wait = Duration::try_from_secs_f64(seconds)
        .ok()
        .filter(|_| seconds * 1e9 < 9.223_372_036_854_775e18)
        .ok_or_else(|| "OverflowError: timestamp out of range for C PyTime_t".to_owned())?;
    thread::sleep(wait);
    Ok(())
}

/// `Cluster.ensure(ip, port)`: a listener there if the device has none yet (127.* only).
fn ensure(weak: &Weak<Shared>, ip: &str, port: i64) -> Result<(), String> {
    let Some(shared) = weak.upgrade() else {
        return Ok(());
    };
    let port = if port == 0 { shared.port } else { port };
    if !ip.starts_with("127.") {
        return Ok(());
    }
    let Some(servers) = &shared.servers else {
        return Ok(());
    };
    let mut servers = servers.lock().unwrap_or_else(PoisonError::into_inner);
    if servers.contains(&(ip.to_owned(), port)) {
        return Ok(());
    }
    let listener = listen(ip, port).map_err(|e| format!("OSError: {e}"))?;
    let serving = Arc::clone(&shared);
    thread::Builder::new()
        .spawn(move || serve(listener, &serving))
        .map_err(|e| format!("RuntimeError: {e}"))?;
    servers.insert((ip.to_owned(), port));
    Ok(())
}

/// `serve_forever`: a thread for each connection.
fn serve(listener: TcpListener, shared: &Arc<Shared>) {
    let Ok(local) = listener.local_addr() else {
        return;
    };
    loop {
        // (the peer from here: a connection already reset no longer tells it)
        let Ok((stream, peer)) = listener.accept() else {
            continue;
        };
        let shared = Arc::clone(shared);
        let _ = thread::Builder::new().spawn(move || connection(&shared, stream, local, peer));
    }
}

/// A line on standard error (`[sim] …` and the failures), ignoring a closed one.
pub(crate) fn say(line: &str) {
    let _ = writeln!(io::stderr(), "{line}");
}

/// The line on standard error of a request, or a datagram, that could not be handled.
pub(crate) fn request_failed(peer: &str, error: &str) {
    say(&tr(
        "The request from {peer} failed: {error}",
        &[("peer", Arg::Str(peer)), ("error", Arg::Str(error))],
    ));
}

/// The path and the query of a request target, for the journal, also where Python never splits
/// it.
fn path_and_query(target: &str) -> (String, Vec<(String, String)>) {
    let (path, query) = http::urlsplit(target).unwrap_or_else(|_| {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        (path.to_owned(), query.to_owned())
    });
    (path, http::parse_qsl(&query))
}

/// What the journal and the answer need of one connection.
struct Conn<'a> {
    shared: &'a Shared,
    local: SocketAddr,
    peer: String,
    t: f64,
}

impl Conn<'_> {
    fn journal(&self, entry: HttpEntry<'_>) {
        self.shared.record(|journal| journal.http(&entry));
    }

    fn entry<'b>(
        &self,
        head: &'b Head,
        path: &'b str,
        query: &'b [(String, String)],
        status: Result<u16, Cause>,
    ) -> HttpEntry<'b> {
        HttpEntry {
            t: self.t,
            at: self.local.to_string(),
            peer: self.peer.clone(),
            method: &head.command,
            path,
            query,
            headers: &head.headers,
            form: &[],
            files: &[],
            body: None,
            declared: None,
            status,
        }
    }

    /// `log_request`: `[sim] "<request line>" <code> -`.
    fn log(&self, head: &Head, code: u16) {
        if self.shared.verbose {
            say(&format!("[sim] \"{}\" {code} -", head.requestline));
        }
    }

    /// `send_error`: logged, journaled, written.
    fn error(
        &self,
        stream: &mut TcpStream,
        head: &Head,
        code: u16,
        message: Option<&str>,
        explain: Option<&str>,
    ) {
        let (message, response) = http::send_error(
            code,
            message,
            explain,
            head,
            &clock::http_date(clock::now()),
        );
        if self.shared.verbose {
            say(&format!("[sim] code {code}, message {message}"));
        }
        self.log(head, code);
        let (path, query) = path_and_query(&head.path);
        self.journal(self.entry(head, &path, &query, Ok(code)));
        let _ = stream.write_all(&response.bytes);
    }
}

/// One connection: one request, then the connection closes (HTTP/1.0). One that breaks before its
/// head is whole gives no request: a line on standard error, and none in the journal.
fn connection(shared: &Arc<Shared>, mut stream: TcpStream, local: SocketAddr, peer: SocketAddr) {
    let peer = peer.to_string();
    let Ok(reading) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reading);
    let read = match http::read_head(&mut reader) {
        Ok(read) => read,
        Err(e) => return request_failed(&peer, &format!("OSError: {e}")),
    };
    let conn = Conn {
        shared,
        local,
        peer,
        t: clock::now(),
    };
    match read {
        Read0::Nothing => {}
        Read0::Error(head, code, message, explain) => {
            conn.error(
                &mut stream,
                &head,
                code,
                message.as_deref(),
                explain.as_deref(),
            );
        }
        Read0::Ok(head) if head.command != "GET" && head.command != "POST" => {
            let message = format!(
                "Unsupported method ({})",
                airos_tui_core_i18n::port::repr::repr(&head.command)
            );
            conn.error(&mut stream, &head, 501, Some(&message), None);
        }
        Read0::Ok(head) => match &shared.control {
            Some(stop) if control::takes(&head) => {
                control::handle(shared, stop, &head, &mut reader, &mut stream);
            }
            _ => handle(&conn, &head, &mut reader, &mut stream),
        },
    }
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);
}

/// `_handle(method)` (`server.py`), under the device's lock until the answer is written. Where it
/// returns without one, `connection` closes the connection.
fn handle(conn: &Conn<'_>, head: &Head, reader: &mut impl io::BufRead, stream: &mut TcpStream) {
    let mut dev = conn.shared.device();
    let (journal_path, journal_query) = path_and_query(&head.path);
    // every unanswered entry: the declared Content-Length (or null), no body, no form
    let unanswered = |cause| {
        conn.journal(HttpEntry {
            declared: http::content_length(head).ok().flatten(),
            ..conn.entry(head, &journal_path, &journal_query, Err(cause))
        });
    };
    // a handler's exception: its text on standard error too
    let failed = |error: &str| {
        request_failed(&conn.peer, error);
        unanswered(Cause::Failed);
    };
    if let Err(e) = dev.tick() {
        return failed(&e);
    }
    if clock::now() < dev.down_until {
        return unanswered(Cause::Restarting);
    }
    if dev.follow {
        let here = (conn.local.ip().to_string(), i64::from(conn.local.port()));
        match dev.endpoints() {
            Err(e) => return failed(&e),
            Ok(endpoints) if !endpoints.contains(&here) => return unanswered(Cause::Moved),
            Ok(_) => {}
        }
    }
    let (path, query) = match http::urlsplit(&head.path) {
        Ok((path, query)) => (path, http::parse_qsl(&query)),
        Err(e) => return failed(&e),
    };
    let mut body = None;
    let (mut form, mut files) = (Vec::new(), Vec::new());
    if head.command == "POST" {
        let length = match http::content_length(head) {
            Ok(length) => length.unwrap_or(0),
            Err(e) => return failed(&e),
        };
        let raw = match http::read_body(reader, length) {
            Ok(raw) => raw,
            Err(e) => return failed(&format!("OSError: {e}")),
        };
        (form, files) = http::parse_body(head.header("Content-Type").unwrap_or(""), &raw);
        body = Some(raw);
    }
    let sid = match http::cookie(head.header("Cookie").unwrap_or(""), &web8::cookie_name()) {
        Ok(sid) => sid,
        Err(e) => return failed(&e),
    };
    let request = Request {
        method: &head.command,
        path: &path,
        query: &query,
        form: &form,
        files: &files,
        head,
        sid: sid.as_deref(),
        local: conn.local,
    };
    let step = if dev.version == 8 {
        web8::handle(&mut dev, &request)
    } else {
        web6::handle(&mut dev, &request)
    };
    let answer: Result<Answer, String> = match step {
        Ok(Step::Answer(answer)) => Ok(answer),
        // the lock released while it waits (`dev.lock.release()`), then taken again to answer
        Ok(Step::Unlocked(seconds, then)) => {
            drop(dev);
            let slept = sleep(seconds);
            dev = conn.shared.device();
            slept.and_then(|()| then(&mut dev))
        }
        Err(e) => Err(e),
    };
    let response: Result<Response, Unsent> = answer
        .map_err(Unsent::from)
        .and_then(|answer| http::send(answer, head.http09(), &clock::http_date(clock::now())));
    match response {
        Err(Unsent { status, error }) => {
            if let Some(status) = status {
                conn.log(head, status);
            }
            failed(&error);
        }
        Ok(response) => {
            conn.log(head, response.status);
            conn.journal(HttpEntry {
                form: &form,
                files: &files,
                body: body.as_deref(),
                ..conn.entry(head, &path, &query, Ok(response.status))
            });
            let _ = stream.write_all(&response.bytes);
        }
    }
    drop(dev);
}

#[cfg(test)]
mod tests {
    use super::inet_aton;
    use std::net::Ipv4Addr;

    #[test]
    fn numeric_hosts_as_inet_aton_reads_them() {
        assert_eq!(inet_aton("127.0.0.1"), Some(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(inet_aton("127.1"), Some(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(inet_aton("127.256"), Some(Ipv4Addr::new(127, 0, 1, 0)));
        assert_eq!(inet_aton("0x7f.0.0.010"), Some(Ipv4Addr::new(127, 0, 0, 8)));
        for bad in [
            "",
            "127.0.0.1.1",
            "127.x",
            "localhost",
            "127.0.0.256",
            "127..1",
            "09.1",
        ] {
            assert_eq!(inet_aton(bad), None, "{bad}");
        }
    }
}
