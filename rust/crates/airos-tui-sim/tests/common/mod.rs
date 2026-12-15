//! What the in-process simulator tests share: starting one on 127.0.0.160 to 127.0.0.199 (INV-3;
//! no Python suite uses them), in-process or through the command line, raw HTTP exchanges with
//! it, its sessions, multipart bodies, the journal's lines, a scratch folder, the repository's
//! `python3 -I` for the comparisons with the Python simulator, and a generator of cases. The
//! helpers return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use airos_tui_sim::device::Int;
use airos_tui_sim::server::{Make, Shared, make_server};
use serde_json::Value;

pub const PORT: i64 = 18761;

pub type R<T> = Result<T, String>;

/// `make_server`'s arguments as the command line's defaults give them, at `bind`, restarting
/// in 0.4 s.
pub fn make(bind: &str) -> Make<'_> {
    Make {
        version: 8,
        port: PORT,
        user: "ubnt",
        password: "ubnt",
        restart: 0.4,
        test_secs: Int::Small(180),
        bind,
        verbose: false,
        mode: "bridge",
        mgmt_ip: None,
        dhcp_ip: "127.0.0.77",
        station: false,
        emergency: -1,
        fw_update: None,
        web_follow: false,
        setup_wizard: true,
        first_setup: false,
        factory_password: false,
        journal: None,
    }
}

pub fn start(make: Make<'_>) -> R<(Arc<Shared>, SocketAddr)> {
    let simulator = make_server(make).map_err(|e| format!("{e:?}"))?;
    Ok(simulator.spawn())
}

/// The bytes a request gets, or what reading them failed with (a reset, when the server
/// closed with the request's body unread).
pub fn exchange(at: &str, raw: &[u8]) -> R<Vec<u8>> {
    let mut stream = TcpStream::connect(at).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    stream.write_all(raw).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    stream.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Whether a request to `at` gets no answer (the device restarting).
pub fn silent(at: &str) -> bool {
    exchange(at, b"GET / HTTP/1.1\r\n\r\n").map_or(true, |bytes| bytes.is_empty())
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

/// The journal's lines once it has `n`: an unanswered request's line is written after the
/// close that the client sees.
pub fn wait_lines(path: &std::path::Path, n: usize) -> R<Vec<Value>> {
    for _ in 0..100 {
        let lines = read_lines(path)?;
        if lines.len() >= n {
            return Ok(lines);
        }
        sleep(Duration::from_millis(20));
    }
    read_lines(path)
}

pub fn read_lines(path: &std::path::Path) -> R<Vec<Value>> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    text.lines()
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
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
    for _ in 0..200 {
        if request(&at, "GET", "/", "", None).is_ok_and(|r| r.status == 200) {
            return Ok(at);
        }
        sleep(Duration::from_millis(25));
    }
    Err(format!("no simulator answers at {at}"))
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
