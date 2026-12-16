//! What the in-process simulator tests share: starting one on 127.0.0.160 to 127.0.0.199 (INV-3;
//! no Python suite uses them), in-process, through the command line or as a process of its own, raw
//! HTTP exchanges with it, its sessions, its restarts, multipart bodies, the journal's lines, a
//! scratch folder, the repository's `python3 -I` for the comparisons with the Python simulator, and
//! a generator of cases. The helpers return errors rather than panic: clippy.toml lets only the
//! tests themselves unwrap.
//!
//! No test needs a request to arrive soon (E01-REQ-61): a restart takes `RESTART` seconds, which a
//! test ends by moving the device's own times (`restarted`), and a value of the clock may be
//! `MARGIN` seconds away. `AIROS_SIM_TEST_LATE=5.5 cargo test -p airos-tui-sim -- --test-threads=24`
//! shows it: each request waits that many seconds before it goes.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::{sleep, spawn};
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::config::Cfg;
use airos_tui_sim::device::{Device, Setup};
use airos_tui_sim::pyint::Int;
use airos_tui_sim::server::{Make, make_server};
use airos_tui_sim::shared::Shared;
use serde_json::{Map, Value, json};

pub const PORT: i64 = 18761;

/// The seconds that a restart takes: no test waits for one to end.
pub const RESTART: f64 = 1000.0;

/// The seconds that a value of the clock may be away from the one expected.
pub const MARGIN: i32 = 300;

pub type R<T> = Result<T, String>;

/// `make_server`'s arguments as the command line's defaults give them, at `bind`, but for its
/// restart.
pub fn make(bind: &str) -> Make<'_> {
    Make {
        version: 8,
        port: PORT,
        user: "ubnt",
        password: "ubnt",
        restart: RESTART,
        test_secs: Int::Small(180),
        bind,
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
        journal: None,
        control: None,
    }
}

pub fn start(make: Make<'_>) -> R<(Arc<Shared>, SocketAddr)> {
    let simulator = make_server(make).map_err(|e| format!("{e:?}"))?;
    Ok(simulator.spawn())
}

/// How long each request waits before it goes: `AIROS_SIM_TEST_LATE`'s seconds, if it is set.
pub fn lateness() -> R<Option<Duration>> {
    let Ok(text) = std::env::var("AIROS_SIM_TEST_LATE") else {
        return Ok(None);
    };
    let seconds = text.parse().ok();
    let wait = seconds.and_then(|seconds| Duration::try_from_secs_f64(seconds).ok());
    wait.map(Some)
        .ok_or_else(|| format!("AIROS_SIM_TEST_LATE={text}: no seconds"))
}

fn late() -> R<()> {
    if let Some(wait) = lateness()? {
        sleep(wait);
    }
    Ok(())
}

/// The bytes a request gets, or what reading them failed with (a reset, when the server
/// closed with the request's body unread).
pub fn exchange(at: &str, raw: &[u8]) -> R<Vec<u8>> {
    late()?;
    let mut stream = TcpStream::connect(at).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    stream.write_all(raw).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    stream.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// A request's answer, read by its `Content-Length` and not to the end of the connection: as soon
/// as a client can have it. `exchange` has it once the server has closed, which is later.
pub fn answered(at: &str, raw: &[u8]) -> R<Reply> {
    late()?;
    let mut stream = TcpStream::connect(at).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    stream.write_all(raw).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        let read = reader.read_until(b'\n', &mut bytes);
        if read.map_err(|e| e.to_string())? == 0 {
            return Err("the answer ends in its head".into());
        }
    }
    let length = parse(&bytes)?
        .header("Content-Length")
        .and_then(|length| length.parse().ok())
        .ok_or("no Content-Length")?;
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    bytes.extend(body);
    parse(&bytes)
}

/// Whether a request to `at` gets no answer (the device restarting).
pub fn silent(at: &str) -> bool {
    exchange(at, b"GET / HTTP/1.1\r\n\r\n").map_or(true, |bytes| bytes.is_empty())
}

/// Ends the restart that a request has begun, once it is seen to be one of `factor * RESTART`
/// seconds in which nothing is answered at `at`.
pub fn restarted(shared: &Shared, at: &str, factor: f64) -> R<()> {
    let (whole, left) = (factor * RESTART, shared.device().down_until - clock::now());
    if !(whole - f64::from(MARGIN)..=whole).contains(&left) {
        return Err(format!("a restart with {left} s left, not {whole}"));
    }
    if !silent(at) {
        return Err(format!("{at} answers while the device restarts"));
    }
    shared.device().down_until = 0.0;
    Ok(())
}

pub struct Reply {
    pub status_line: String,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub bytes: Vec<u8>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn json(&self) -> R<Value> {
        serde_json::from_str(&self.body).map_err(|e| format!("{e}: {}", self.body))
    }
}

pub fn parse(bytes: &[u8]) -> R<Reply> {
    let end = bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("no head")?;
    let head = String::from_utf8(bytes[..end].to_vec()).map_err(|e| e.to_string())?;
    let body = bytes[end + 4..].to_vec();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("no status line")?.to_owned();
    let status = status_line
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or("no status")?;
    let headers = lines
        .map(|l| {
            l.split_once(": ")
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
        })
        .collect::<Option<_>>()
        .ok_or("a bad header")?;
    Ok(Reply {
        status_line,
        status,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
        bytes: body,
    })
}

/// A session: its cookie and its CSRF token.
pub struct Session(pub String, pub String);

/// A request with a body of its own type (`ctype`), and the session's cookie and token.
pub fn send(
    at: &str,
    method: &str,
    path: &str,
    body: &[u8],
    ctype: &str,
    session: Option<&Session>,
) -> R<Reply> {
    let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {at}\r\n");
    if let Some(Session(sid, csrf)) = session {
        raw.push_str(&format!(
            "Cookie: AIROS_68D79A98FBFF={sid}; ok=1\r\nX-CSRF-ID: {csrf}\r\n"
        ));
    }
    if method == "POST" {
        raw.push_str(&format!("Content-Type: {ctype}\r\n"));
        raw.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    raw.push_str("\r\n");
    let mut raw = raw.into_bytes();
    raw.extend(body);
    parse(&exchange(at, &raw)?)
}

/// A request with a form's body (`application/x-www-form-urlencoded`).
pub fn request(
    at: &str,
    method: &str,
    path: &str,
    body: &str,
    session: Option<&Session>,
) -> R<Reply> {
    let ctype = "application/x-www-form-urlencoded";
    send(at, method, path, body.as_bytes(), ctype, session)
}

/// A `multipart/form-data` POST with one file, as airos-tui's client uploads it.
pub fn upload(at: &str, path: &str, field: &str, data: &[u8], session: &Session) -> R<Reply> {
    let boundary = "----airos-tui-sim-test";
    let mut body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"; \
         filename=\"upload.bin\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    )
    .into_bytes();
    body.extend(data);
    body.extend(format!("\r\n--{boundary}--\r\n").into_bytes());
    let ctype = format!("multipart/form-data; boundary={boundary}");
    send(at, "POST", path, &body, &ctype, Some(session))
}

/// `/api/auth` with a form; the session it opens.
pub fn login_with(at: &str, form: &str) -> R<Session> {
    let reply = request(at, "POST", "/api/auth", form, None)?;
    if reply.status != 200 {
        return Err(reply.body);
    }
    let cookie = reply
        .headers
        .iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with("AIROS_"))
        .map(|(_, v)| v.clone())
        .ok_or_else(|| format!("no session cookie: {}", reply.body))?;
    let sid = cookie
        .split(['=', ';'])
        .nth(1)
        .ok_or("no session")?
        .to_owned();
    let csrf = reply.header("X-CSRF-ID").ok_or("no X-CSRF-ID")?.to_owned();
    Ok(Session(sid, csrf))
}

pub fn login(at: &str) -> R<Session> {
    login_with(at, "username=ubnt&password=ubnt")
}

pub fn quote(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The configuration `getcfg.cgi` gives, with `changes` made, as `writecfg.cgi`'s form.
pub fn writecfg_form(
    at: &str,
    session: &Session,
    changes: &[(&str, &str)],
    test: bool,
) -> R<String> {
    let current = request(at, "GET", "/getcfg.cgi", "", Some(session))?.body;
    let mut lines: Vec<String> = current.lines().map(str::to_owned).collect();
    for (key, value) in changes {
        lines.retain(|l| !l.starts_with(&format!("{key}=")));
        lines.push(format!("{key}={value}"));
    }
    let mut form = format!("cfgData={}", quote(&(lines.join("\n") + "\n")));
    if test {
        form.push_str("&testmode=yes");
    }
    Ok(form)
}

/// The journal's lines once it has `n`. A client that has seen its request's outcome finds its
/// line; the wait is for what has none to see, such as a datagram with no reply.
pub fn wait_lines(path: &Path, n: usize) -> R<Vec<Value>> {
    for _ in 0..1500 {
        let lines = read_lines(path)?;
        if lines.len() >= n {
            return Ok(lines);
        }
        sleep(Duration::from_millis(20));
    }
    read_lines(path)
}

pub fn read_lines(path: &Path) -> R<Vec<Value>> {
    json_lines(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
}

fn json_lines(text: &str) -> R<Vec<Value>> {
    text.lines()
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{e}: {l:?}")))
        .collect()
}

/// What a journal gains, from the moment this is made: only the new bytes are read each time.
pub struct Tail(File);

impl Tail {
    pub fn new(path: &Path) -> R<Tail> {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
        Ok(Tail(file))
    }

    /// The lines written since the last call, each of them whole.
    pub fn new_lines(&mut self) -> R<Vec<Value>> {
        let mut text = String::new();
        self.0
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        if !text.is_empty() && !text.ends_with('\n') {
            return Err(format!("a line cut short: {text:?}"));
        }
        json_lines(&text)
    }
}

/// A folder of this test's own under the system's temporary one.
pub fn scratch(name: &str) -> R<PathBuf> {
    let dir = std::env::temp_dir().join(format!("airos-tui-sim-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Puts the repository first on `sys.path`: `-I` leaves out both the current folder and
/// `PYTHONPATH`.
const PRELUDE: &str = "import sys\nsys.path.insert(0, sys.argv[1])\n";

/// `python3 -I -c script <repository root> args…`, its standard input and output on pipes.
pub fn python_process(script: &str, args: &[&str]) -> R<Child> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    Command::new("python3")
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(&root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("python3 could not start: {e}"))
}

/// What `python3 -I -c script <repository root>` writes on its standard output, given `input`.
pub fn python(script: &str, input: &str) -> R<String> {
    let mut child = python_process(script, &[])?;
    let mut stdin = child.stdin.take().ok_or("python3 has no standard input")?;
    let input = input.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|e| format!("python3: {e}"))?;
    let written = writer
        .join()
        .map_err(|_| "the thread that writes to python3 panicked")?;
    written.map_err(|e| format!("python3's standard input: {e}"))?;
    if !output.status.success() {
        return Err(format!("python3 ended with {}", output.status));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("python3's output: {e}"))
}

/// `airos-tui-simulator --bind BIND --port PORT --restart 0.3 FLAGS` through `cli::run`, on a
/// thread of its own (it serves until the process ends); its address once it answers.
pub fn command_line(bind: &str, flags: &[&str]) -> R<String> {
    let port = PORT.to_string();
    let mut args: Vec<String> = ["--bind", bind, "--port", &port, "--restart", "0.3"]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    args.extend(flags.iter().map(|f| (*f).to_owned()));
    std::thread::spawn(move || {
        let env = |name: &str| (name == "AIROS_LANG").then(|| "en".to_owned());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        airos_tui_sim::cli::run("airos-tui-simulator", &args, &env, &mut out, &mut err)
    });
    let at = format!("{bind}:{PORT}");
    for _ in 0..1200 {
        if request(&at, "GET", "/", "", None).is_ok_and(|r| r.status == 200) {
            return Ok(at);
        }
        sleep(Duration::from_millis(25));
    }
    Err(format!("no simulator answers at {at}"))
}

/// The state that the control API gives, after the change of `body` if there is one: its text, as
/// a JSON reader that is not Python's takes no bare float.
pub fn state_text(at: &str, body: Option<&str>) -> R<String> {
    let method = if body.is_some() { "POST" } else { "GET" };
    let reply = request(at, method, "/__sim/state", body.unwrap_or_default(), None)?;
    match reply.status {
        200 => Ok(reply.body),
        status => Err(format!("{status}: {}", reply.body)),
    }
}

/// The environment variable that makes `simulator_of_its_own` one: its command line, an argument
/// per line.
const COMMAND_LINE: &str = "AIROS_TUI_SIM_COMMAND_LINE";

/// The simulator that a `Process` runs: the whole of the test `a_simulator_of_its_own`, which each
/// suite with a `Process` has.
pub fn simulator_of_its_own() {
    let Ok(args) = std::env::var(COMMAND_LINE) else {
        return;
    };
    let args: Vec<String> = args.split('\n').map(str::to_owned).collect();
    let env = |name: &str| (name == "AIROS_LANG").then(|| "en".to_owned());
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let code = airos_tui_sim::cli::run("airos-tui-simulator", &args, &env, &mut out, &mut err);
    std::process::exit(code.into());
}

/// A simulator's process, killed at the end of its test, however it ends.
pub struct Process {
    pub child: Child,
    pub stdin: Option<ChildStdin>,
    pub at: String,
}

/// What a `Process` writes on its standard error.
pub struct Said(Receiver<String>);

impl Said {
    /// The next line, however long it takes (a minute: none will come); `None` once it has ended.
    pub fn line(&self) -> R<Option<String>> {
        match self.0.recv_timeout(Duration::from_secs(60)) {
            Ok(line) => Ok(Some(line)),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => Err("it says nothing more, and goes on".into()),
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Process {
    /// `airos-tui-simulator --control --port PORT FLAGS`, with these variables in its environment,
    /// once it answers at `at`, an address with that port.
    pub fn start(at: &str, flags: &[&str], env: &[(&str, &str)]) -> R<Process> {
        let (_, port) = at.rsplit_once(':').ok_or("no port")?;
        let args = [&["--control", "--port", port], flags].concat();
        let this = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = Command::new(this)
            .args(["--exact", "a_simulator_of_its_own", "--nocapture"])
            .env(COMMAND_LINE, args.join("\n"))
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let stdin = child.stdin.take();
        let at = at.to_owned();
        let mut process = Process { child, stdin, at };
        for _ in 0..1200 {
            if state_text(&process.at, None).is_ok() {
                return Ok(process);
            }
            if let Ok(Some(status)) = process.child.try_wait() {
                return Err(format!("it ended with {status}"));
            }
            sleep(Duration::from_millis(25));
        }
        Err(format!("no simulator answers at {}", process.at))
    }

    /// The lines of its standard error, as it writes them, and their end when it ends. It takes the
    /// standard error, so `ended` fails after it.
    pub fn said(&mut self) -> R<Said> {
        let err = self.child.stderr.take().ok_or("no standard error")?;
        let (sender, lines) = channel();
        spawn(move || {
            let lines = BufReader::new(err).lines().map_while(Result::ok);
            for line in lines {
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        Ok(Said(lines))
    }

    /// Its exit code, once it has ended by itself, and its standard error.
    pub fn ended(mut self) -> R<(Option<i32>, String)> {
        for _ in 0..1200 {
            let status = self.child.try_wait().map_err(|e| e.to_string())?;
            if let Some(status) = status {
                let mut text = String::new();
                let mut err = self.child.stderr.take().ok_or("no standard error")?;
                err.read_to_string(&mut text).map_err(|e| e.to_string())?;
                return Ok((status.code(), text));
            }
            sleep(Duration::from_millis(25));
        }
        Err("it goes on".to_owned())
    }
}

/// The exit code and the standard error of a command line that does not start the simulator.
pub fn ended(args: &[&str]) -> (u8, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = airos_tui_sim::cli::run("airos-tui-simulator", &args, &|_| None, &mut out, &mut err);
    (code, String::from_utf8_lossy(&err).into_owned())
}

/// Devices with the configurations that decide what they tell their network (discovery, CDP and
/// LLDP): each version as a bridge, a router and a station as they start, then `count` with
/// some of those keys changed, to values that fail too.
pub fn telling_devices(count: usize) -> R<Vec<Device>> {
    const ROLES: &[&str] = &["lan", "wan", "mlan", ""];
    const IPS: &[&str] = &[
        "10.0.0.1",
        "",
        "0.0.0.0",
        "999.1.1.1",
        "1.2.3",
        "1.2.3.4.5",
        "a.b.c.d",
        "-1.0.0.1",
        " 7.\u{661}.0.0_1",
        "99999999999999999999.0.0.1",
    ];
    const ON: &[&str] = &["enabled", "disabled", "", "Enabled"];
    const DEVICES: &[&str] = &["eth0", "ath0", "br0", "ppp+", ""];
    let long = |n: usize| "ñ".repeat(n);
    let texts = [
        String::new(),
        "Torre Ñ 9".into(),
        long(200),
        long(20_000),
        long(40_000),
    ];
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let keys: &[(&str, &[&str])] = &[
        ("netmode", &["bridge", "router", "soho", "", "x"]),
        ("netconf.1.role", ROLES),
        ("netconf.2.role", ROLES),
        ("netconf.3.role", ROLES),
        ("netconf.1.ip", IPS),
        ("netconf.2.ip", IPS),
        ("netconf.3.ip", IPS),
        ("netconf.2.status", ON),
        ("netconf.3.status", ON),
        ("dhcpc.status", ON),
        ("dhcpc.1.status", ON),
        ("dhcpc.1.devname", DEVICES),
        ("iptables.sys.mgmt.status", ON),
        ("iptables.sys.mgmt.1.status", ON),
        ("iptables.sys.mgmt.1.devname", DEVICES),
        ("resolv.host.1.name", &texts),
        ("wireless.1.ssid", &texts),
        ("radio.1.mode", &["master", "Master", "managed", ""]),
        ("discovery.cdp.status", ON),
        ("discovery.cdp.status", &["enabled"]),
        ("discovery.lldp.status", ON),
        (
            "discovery.lldp.status",
            &["On", "1", "TRUE", "active", "Enable", "yes", "off"],
        ),
    ];
    let device = |version, mode, station| {
        Device::new(&Setup {
            version,
            user: "ubnt",
            password: "ubnt",
            restart: 8.0,
            test_secs: Int::Small(180),
            mode,
            mgmt_ip: None,
            dhcp_ip: "127.0.0.77",
            station,
        })
    };
    let kinds = [
        ("bridge", false),
        ("router", false),
        ("bridge", true),
        ("router", true),
    ];
    let mut devices = Vec::new();
    for version in [8, 6] {
        for (mode, station) in kinds {
            devices.push(device(version, mode, station)?);
        }
    }
    let mut rng = Rng(0x10);
    for _ in 0..count {
        let (mode, station) = kinds[rng.next(kinds.len())];
        let mut dev = device([8, 8, 6][rng.next(3)], mode, station)?;
        for _ in 0..1 + rng.next(6) {
            let (key, values) = keys[rng.next(keys.len())];
            match rng.next(values.len() + 1) {
                0 => dev.running.shift_remove(key),
                n => dev.running.insert(key.to_owned(), values[n - 1].to_owned()),
            };
        }
        devices.push(dev);
    }
    Ok(devices)
}

/// What the Python's device, with the configuration in use and the version of each of
/// `devices`, gives for `expression` (of `d`): its value, or `{"error": <exception class>}`.
pub fn python_devices(expression: &str, devices: &[(i64, &Cfg)]) -> R<Vec<Value>> {
    let script = format!(
        r#"
import json
from airos_simulator.device import Device
for line in sys.stdin:
    version, running = json.loads(line)
    d = Device(version, "ubnt", "ubnt", 8.0, 180)
    d.running = running
    try:
        out = {expression}
    except Exception as e:
        module = type(e).__module__
        out = {{"error": ("" if module == "builtins" else module + ".") + type(e).__name__}}
    print(json.dumps(out))
"#
    );
    let input: String = devices
        .iter()
        .map(|(version, running)| {
            let running: Map<String, Value> = running
                .iter()
                .map(|(key, value)| (key.clone(), json!(value)))
                .collect();
            format!("{}\n", json!([version, running]))
        })
        .collect();
    python(&script, &input)?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|e| e.to_string()))
        .collect()
}

/// A result as `python_devices` gives it.
pub fn outcome<T>(result: Result<T, String>, ok: impl FnOnce(T) -> Value) -> Value {
    match result {
        Ok(value) => ok(value),
        Err(e) => json!({"error": e.split(':').next().unwrap_or("")}),
    }
}

/// `data.hex()`.
pub fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// A xorshift generator: the differential tests' cases, the same at every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }
}
