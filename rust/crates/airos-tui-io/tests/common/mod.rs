//! What the tests share: the mode of a file, the repository's Python with a Data folder, this test
//! binary run again as a process of its own, also in a network namespace, and the webs that the
//! client asks: the simulator, with its journal, one that a test writes, and TLS before either. No
//! test opens the user's Data folder: each gives its path, and a child process gets an
//! `XDG_DATA_HOME` of its own. What other crates' tests need too is `airos-tui-testing`'s.
//!
//! `airos-tui-flows`' tests include this file too: it depends on units, so it cannot be in
//! `airos-tui-testing`.
//!
//! Every address is within 127.0.0.180 to 127.0.0.199, a test binary's tests each with its own, or
//! in a namespace (INV-3); `airos-tui-flows`' are from 127.0.0.160 on.
//!
//! The helpers return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fs;
use std::io::{BufRead as _, BufReader, Lines, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Output, Stdio};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use airos_tui_io::data::DataDir;
use airos_tui_io::http::{Method, Request};
use airos_tui_sim::journal::Journal;
use airos_tui_sim::pyint::Int;
use airos_tui_sim::server::{Make, make_server};
use airos_tui_testing::Scratch;
use serde_json::Value;

pub type R<T> = Result<T, String>;

/// `what` beside an error's text.
fn told<E: std::fmt::Display>(what: impl std::fmt::Display) -> impl FnOnce(E) -> String {
    move |error| format!("{what}: {error}")
}

/// The Data folder of a process whose `XDG_DATA_HOME` is `home`.
pub fn data_dir(home: &Path) -> DataDir {
    DataDir::at(home.join("airos-tui"))
}

/// The permissions of a file or a folder.
pub fn mode(path: &Path) -> R<u32> {
    let found = fs::metadata(path).map_err(told(path.display()))?;
    Ok(found.permissions().mode() & 0o7777)
}

pub fn set_mode(path: &Path, mode: u32) -> R<()> {
    let mode = fs::Permissions::from_mode(mode);
    fs::set_permissions(path, mode).map_err(told(path.display()))
}

/// What `script` answers on the repository's modules, a JSON value a line, to `inputs`, the same
/// way. Its Data folder is in `home`.
pub fn python(script: &str, home: &Path, inputs: &[Value]) -> R<Vec<Value>> {
    let mut command = airos_tui_testing::command(script);
    command.env("XDG_DATA_HOME", home);
    airos_tui_testing::run(command, inputs)
}

/// Names the folder of a child process, so that a child's test does nothing when it is run by
/// itself (`cargo test -- --ignored`).
const CHILD: &str = "AIROS_TUI_IO_TEST_HOME";

/// Runs the ignored test `test` of this binary in a process of its own, with that umask and its
/// `XDG_DATA_HOME` at `home`.
pub fn run_child(test: &str, umask: &str, home: &Path) -> R<Output> {
    let binary = std::env::current_exe().map_err(told("this binary"))?;
    Command::new("sh")
        .args(["-c", r#"umask "$1" && shift && exec "$@""#, "sh", umask])
        .arg(binary)
        .args(["--ignored", "--exact", test])
        .env("XDG_DATA_HOME", home)
        .env(CHILD, home)
        .output()
        .map_err(told("sh"))
}

/// The child's Data folder, as the program finds it; `None` in a process that `run_child` did not
/// start.
pub fn in_child() -> R<Option<DataDir>> {
    let Some(home) = std::env::var_os(CHILD) else {
        return Ok(None);
    };
    let dir = DataDir::from_env();
    if dir.path() == data_dir(Path::new(&home)).path() {
        Ok(Some(dir))
    } else {
        Err(format!("{} is not the test's", dir.path().display()))
    }
}

/// The environment variable that tells a test it runs in its namespace: the one outside.
const OUTER: &str = "AIROS_TUI_IO_OUTER_NETNS";

/// Outside its namespace, runs the test `name` again inside one, alone, and gives true: it is done.
/// Inside, gives false once `lo` is up: there, every port of 127.0.0.0/8 is free, and nothing else
/// is reached.
pub fn outside(name: &str) -> R<bool> {
    let here = fs::read_link("/proc/self/ns/net").map_err(told("the namespace"))?;
    let Some(outer) = std::env::var_os(OUTER) else {
        let this = std::env::current_exe().map_err(told("this binary"))?;
        let mut command = Command::new("unshare");
        command.arg("-rn").arg(this);
        command.args(["--exact", name, "--nocapture"]);
        let text = output(command.env(OUTER, here))?;
        // (with a wrong name, no test runs and all is well)
        if !text.contains("1 passed") {
            return Err(format!("{name} did not run in its namespace:\n{text}"));
        }
        return Ok(true);
    };
    if here.as_os_str() == outer {
        return Err("this is no namespace of its own".into());
    }
    let links = ip("-br link")?;
    if links.lines().count() != 1 || !links.starts_with("lo ") {
        return Err(format!("the namespace has {links}"));
    }
    ip("link set lo up")?;
    Ok(false)
}

pub fn ip(args: &str) -> R<String> {
    output(Command::new("ip").args(args.split(' ')))
}

/// What a command writes on its standard output; an error with all it wrote if it fails.
fn output(command: &mut Command) -> R<String> {
    let out = command.output().map_err(told(format!("{command:?}")))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(text);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!("{command:?}: {}\n{text}{err}", out.status))
}

/// A simulator of that airOS at `ip:port`, in this process: it ends with it.
pub fn simulator(version: i64, ip: &str, port: i64, journal: Option<&Path>) -> R<SocketAddr> {
    let journal = journal.map(Journal::create).transpose();
    let simulator = make_server(Make {
        version,
        port,
        user: "ubnt",
        password: "ubnt",
        restart: 1000.0,
        test_secs: Int::Small(180),
        bind: ip,
        verbose: false,
        mode: "bridge",
        mgmt_ip: None,
        dhcp_ip: "127.0.0.77",
        discovery_port: None,
        station: false,
        announce: None,
        announce_every: 60.0,
        emergency: -1,
        fw_update: None,
        web_follow: false,
        setup_wizard: true,
        first_setup: false,
        factory_password: false,
        journal: journal.map_err(told("the journal"))?,
        control: None,
    });
    let simulator = simulator.map_err(|error| format!("{error:?}"))?;
    Ok(simulator.spawn().1)
}

/// The lines of a simulator's journal, without what C12 ignores.
pub fn journal(path: &Path) -> R<Vec<Value>> {
    let text = fs::read_to_string(path).map_err(told(path.display()))?;
    let line = |line: &str| -> R<Value> {
        let mut line: Value = serde_json::from_str(line).map_err(|error| error.to_string())?;
        let fields = line.as_object_mut().ok_or("no object")?;
        for ignored in ["seq", "t", "peer"] {
            fields.shift_remove(ignored).ok_or(ignored)?;
        }
        Ok(line)
    };
    text.lines().map(line).collect()
}

/// Takes out of an entry of the journal what each session has of its own, as `tests/compare_journals.py`
/// does.
pub fn without_session(entry: &mut Value) {
    let cookie = |cookie: &str| match cookie.split_once('=') {
        Some((name, _)) if name.starts_with("AIROS_") => format!("{name}=<session>"),
        _ => cookie.to_owned(),
    };
    for header in entry["headers"].as_array_mut().into_iter().flatten() {
        let value = header[1].as_str().unwrap_or_default();
        header[1] = match header[0].as_str() {
            Some("Cookie") => {
                let cookies: Vec<String> = value.split("; ").map(cookie).collect();
                cookies.join("; ").into()
            }
            Some("X-CSRF-ID") => "<token>".into(),
            _ => continue,
        };
    }
}

/// How long a request waits for what comes at once.
pub const PATIENT: Duration = Duration::from_secs(30);

/// A GET of `path` in the clear at that address, whose `Host` leaves out port 80.
pub fn get<'a>(at: SocketAddr, host: &'a str, path: &'a str) -> Request<'a> {
    Request {
        method: Method::Get,
        host,
        port: at.port(),
        tls: false,
        path,
        host_default_port: 80,
        headers: &[],
        body: None,
        connect_timeout: PATIENT,
        read_timeout: PATIENT,
        answer_timeout: None,
        body_limit: None,
        stream: None,
    }
}

/// What a web with TLS 1.0 alone says to any client: its ServerHello, written by hand.
pub const OLD_HELLO: &[u8] =
    b"\x16\x03\x01\x00\x2a\x02\x00\x00\x26\x03\x01--------------------------------\x00\x00\x2f\x00";

/// A web that a test writes: it gives each request the bytes of its path, closes, and keeps what it
/// was sent. A TLS client gets a plain answer, as from any web with no HTTPS, and is not kept.
pub struct Web {
    pub at: SocketAddr,
    got: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Web {
    pub fn start(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::of_requests(at, move |request| answer(path_of(request)))
    }

    /// One that looks at the whole request, not only at its path.
    pub fn of_requests(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::serve(at, b"HTTP/1.1 400 Bad Request\r\n\r\n", false, answer)
    }

    /// One that keeps each connection open after its answer.
    pub fn open(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::serve(at, b"", true, move |request| answer(path_of(request)))
    }

    /// One whose port speaks TLS 1.0, and answers also in the clear.
    pub fn old_tls(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::serve(at, OLD_HELLO, false, move |request| {
            answer(path_of(request))
        })
    }

    /// `hello` is what a TLS client gets, and `answer` takes the request.
    fn serve(
        at: &str,
        hello: &'static [u8],
        stays_open: bool,
        answer: impl Fn(&str) -> Vec<u8> + Send + 'static,
    ) -> R<Self> {
        let listener = TcpListener::bind(at).map_err(told(at))?;
        let at = listener.local_addr().map_err(told(at))?;
        let got = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&got);
        std::thread::spawn(move || {
            let mut open = Vec::new();
            for mut client in listener.incoming().flatten() {
                let asked = read_request(&mut client).unwrap_or_default();
                if asked.first() == Some(&0x16) {
                    let _ = client.write_all(hello);
                    continue;
                }
                let request = String::from_utf8_lossy(&asked).into_owned();
                // (kept before its answer: who has it finds the request)
                if let Ok(mut kept) = kept.lock() {
                    kept.push(asked);
                }
                let _ = client.write_all(&answer(&request));
                if stays_open {
                    open.push(client);
                }
            }
        });
        Ok(Self { at, got })
    }

    /// What it was sent since the last time, a connection each.
    pub fn got(&self) -> R<Vec<Vec<u8>>> {
        let mut got = self.got.lock().map_err(told("the web"))?;
        Ok(std::mem::take(&mut got))
    }
}

/// The path of a request, with its query.
pub fn path_of(request: &str) -> &str {
    request.split(' ').nth(1).unwrap_or_default()
}

/// The value of a header of a request, as this program writes its name; empty with none.
pub fn header_of<'a>(request: &'a str, name: &str) -> &'a str {
    let value = |line: &'a str| line.strip_prefix(name)?.strip_prefix(": ");
    request.lines().find_map(value).unwrap_or_default()
}

/// A whole answer, with those headers, each with its line end.
pub fn page(status: u16, headers: &str, body: impl AsRef<[u8]>) -> Vec<u8> {
    let (body, length) = (body.as_ref(), body.as_ref().len());
    let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}\r\n{headers}\r\n");
    [head.as_bytes(), body].concat()
}

/// A web that answers each connection in a thread of its own, and knows how many requests it was
/// answering at the same time. It keeps each answer until another request is there, or for a while:
/// two requests at once always meet, whatever the time that each one takes.
pub struct Crowd {
    pub at: SocketAddr,
    seen: Arc<Seen>,
}

#[derive(Default)]
struct Seen {
    now: Mutex<Requests>,
    changed: Condvar,
}

#[derive(Default)]
struct Requests {
    answering: usize,
    /// The most that it was answering at once.
    most: usize,
    /// All of them, in the order in which they came.
    came: Vec<String>,
}

impl Crowd {
    /// `keeps` says how long the answer to a request waits for another one.
    pub fn start(
        at: &str,
        keeps: impl Fn(&str) -> Duration + Send + Sync + 'static,
        answer: impl Fn(&str) -> Vec<u8> + Send + Sync + 'static,
    ) -> R<Self> {
        let listener = TcpListener::bind(at).map_err(told(at))?;
        let at = listener.local_addr().map_err(told(at))?;
        let seen = Arc::new(Seen::default());
        let (kept, ways) = (Arc::clone(&seen), Arc::new((keeps, answer)));
        std::thread::spawn(move || {
            for mut client in listener.incoming().flatten() {
                let (seen, ways) = (Arc::clone(&kept), Arc::clone(&ways));
                std::thread::spawn(move || {
                    let asked = read_request(&mut client).unwrap_or_default();
                    let request = String::from_utf8_lossy(&asked).into_owned();
                    let answer = (ways.1)(&request);
                    seen.wait_for_another(&request, (ways.0)(&request));
                    let _ = client.write_all(&answer);
                });
            }
        });
        Ok(Self { at, seen })
    }

    /// The most requests that it was answering at once.
    pub fn most(&self) -> usize {
        self.seen.lock().most
    }

    /// The requests that it got, in order.
    pub fn came(&self) -> Vec<String> {
        self.seen.lock().came.clone()
    }

    /// Waits until a request for that path has come.
    pub fn wait_for(&self, path: &str) -> R<()> {
        let missing = |now: &mut Requests| !now.came.iter().any(|came| path_of(came) == path);
        let changed = &self.seen.changed;
        let waited = changed.wait_timeout_while(self.seen.lock(), PATIENT, missing);
        if waited.unwrap_or_else(PoisonError::into_inner).1.timed_out() {
            return Err(format!("nobody asked for {path}"));
        }
        Ok(())
    }
}

impl Seen {
    fn lock(&self) -> std::sync::MutexGuard<'_, Requests> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_for_another(&self, request: &str, most: Duration) {
        let mut now = self.lock();
        now.answering += 1;
        now.most = now.most.max(now.answering);
        now.came.push(request.to_owned());
        let came = now.came.len();
        self.changed.notify_all();
        // (one that came before this one, and is still there, is another too)
        let alone = |now: &mut Requests| now.answering < 2 && now.came.len() == came;
        let waited = self.changed.wait_timeout_while(now, most, alone);
        // (no longer, before it is written: who has the answer may ask again at once)
        waited.unwrap_or_else(PoisonError::into_inner).0.answering -= 1;
    }
}

/// A web that gives each connection, once it has asked, these pieces, one `every` so long: without an
/// end, it never ends its answer. Each connection has a thread of its own.
pub fn little_by_little<P>(at: &str, every: Duration, pieces: P) -> R<SocketAddr>
where
    P: Iterator<Item = Vec<u8>> + Clone + Send + 'static,
{
    let listener = TcpListener::bind(at).map_err(told(at))?;
    let at = listener.local_addr().map_err(told(at))?;
    std::thread::spawn(move || {
        for mut client in listener.incoming().flatten() {
            let pieces = pieces.clone();
            std::thread::spawn(move || -> std::io::Result<()> {
                read_request(&mut client)?;
                for piece in pieces {
                    client.write_all(&piece)?;
                    std::thread::sleep(every);
                }
                Ok(())
            });
        }
    });
    Ok(at)
}

/// The bytes of one request, with its body; of anything else, what came first.
fn read_request(client: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    client.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (mut asked, mut piece) = (Vec::new(), [0; 65536]);
    loop {
        let read = client.read(&mut piece)?;
        asked.extend_from_slice(&piece[..read]);
        if read == 0 || asked.first() == Some(&0x16) {
            return Ok(asked);
        }
        let Some(end) = asked.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&asked[..end]);
        let length = head
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "));
        let length: usize = length.and_then(|length| length.parse().ok()).unwrap_or(0);
        if asked.len() >= end + 4 + length {
            return Ok(asked);
        }
    }
}

/// `tests/tls_front.py`: TLS before a plain web, with OpenSSL (AD-42).
pub struct Front {
    pub at: SocketAddr,
    child: Child,
    lines: Lines<BufReader<ChildStdout>>,
    _folder: Scratch,
}

impl Front {
    /// `name` is the test's own: its key and its certificate are made in a folder of that name.
    pub fn start(name: &str, listen: &str, to: SocketAddr, options: &[&str]) -> R<Self> {
        let folder = Scratch::new(name)?;
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/tls_front.py");
        let mut child = Command::new("python3")
            .arg("-I")
            .arg(script)
            .args(["--listen", listen, "--to", &to.to_string()])
            .arg("--folder")
            .arg(&folder.0)
            .args(options)
            .stdin(Stdio::piped()) // (it ends when this does)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(told("python3 does not start"))?;
        let lines = BufReader::new(child.stdout.take().ok_or("no output")?).lines();
        let mut front = Self {
            at: to, // (until it says its own)
            child,
            lines,
            _folder: folder,
        };
        let line = front.line()?;
        let at = line.strip_prefix("listening ").ok_or(line.clone())?;
        front.at = at.parse().map_err(told(&line))?;
        Ok(front)
    }

    /// The next line that it writes: after the first, one for each handshake.
    pub fn line(&mut self) -> R<String> {
        let line = self.lines.next().ok_or("the front ended")?;
        line.map_err(told("the front"))
    }
}

impl Drop for Front {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The entries of a `debug.log`, but for its first line, a date, and for each one's hour and how long
/// it took. An error if there is one of the tests' secrets, which all say `made-up`.
pub fn debug_entries(path: &Path) -> R<Vec<String>> {
    let text = fs::read_to_string(path).map_err(told(path.display()))?;
    if text.contains("made-up") {
        return Err(format!("a secret: {text}"));
    }
    let entry = |entry: &str| {
        let (head, rest) = entry.split_once('\n')?;
        let (head, seconds) = head.rsplit_once(" (")?;
        let (_, head) = head.split_once(' ')?;
        let size = seconds.split_once(", ").map_or("", |(_, size)| size);
        Some(format!("{head} {size}\n{rest}"))
    };
    let entries = text.split_terminator("\n\n").skip(1);
    entries
        .map(|text| entry(text).ok_or_else(|| format!("no entry: {text}")))
        .collect()
}
