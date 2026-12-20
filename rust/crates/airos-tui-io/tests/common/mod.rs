//! What the tests share: a scratch folder, the mode of a file, the repository's Python, this test
//! binary run again as a process of its own, also in a network namespace, and the webs that the
//! client asks: the simulator, one that a test writes, and TLS before either. No test opens the
//! user's Data folder: each gives its path, and a child process gets an `XDG_DATA_HOME` of its own.
//!
//! Every address is within 127.0.0.180 to 127.0.0.199, a test binary's tests each with its own, or
//! in a namespace (INV-3).
//!
//! The helpers return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fs;
use std::io::{BufRead as _, BufReader, Lines, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use airos_tui_io::data::DataDir;
use airos_tui_sim::journal::Journal;
use airos_tui_sim::pyint::Int;
use airos_tui_sim::server::{Make, make_server};
use serde_json::Value;

pub type R<T> = Result<T, String>;

/// `what` beside an error's text.
fn told<E: std::fmt::Display>(what: impl std::fmt::Display) -> impl FnOnce(E) -> String {
    move |error| format!("{what}: {error}")
}

/// An empty folder, removed at the end.
pub struct Scratch(PathBuf);

impl Scratch {
    /// `name` is the test's: each has a folder of its own.
    pub fn new(name: &str) -> R<Self> {
        let folder = format!("airos-tui-io-{}-{name}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
        fs::create_dir_all(&path).map_err(told(path.display()))?;
        Ok(Self(path))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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

/// Puts the repository first on `sys.path` (`-I` leaves out both the current folder and
/// `PYTHONPATH`), and gives every script what it reads and writes its lines with.
const PRELUDE: &str = "
import json, sys
sys.path.insert(0, sys.argv[1])
def lines():
    return map(json.loads, sys.stdin)
def say(x):
    print(json.dumps(x))
";

/// What `script` answers on the repository's modules, a JSON value a line, to `inputs`, the same
/// way. Its Data folder is in `home`. No stored file stands in for it: without `python3`, a test
/// fails.
pub fn python(script: &str, home: &Path, inputs: &[Value]) -> R<Vec<Value>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut child = Command::new("python3")
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(root)
        .env("XDG_DATA_HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(told("python3 does not start"))?;
    let input: String = inputs.iter().map(|v| format!("{v}\n")).collect();
    let mut stdin = child.stdin.take().ok_or("no standard input")?;
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output().map_err(told("python3"))?;
    let sent = writer.join().map_err(|_| "the writer panicked")?;
    if !output.status.success() {
        return Err(format!("python3 ended with {}", output.status));
    }
    sent.map_err(told("python3 did not read it all"))?;
    let output = String::from_utf8(output.stdout).map_err(told("python3"))?;
    let answers = output
        .lines()
        .map(|line| serde_json::from_str(line).map_err(told(line)));
    answers.collect()
}

/// Says that a test leaves out that part because of the Python that it found. Where the whole proof is
/// asked for, as in CI (`AIROS_WHOLE_PROOF`), it is an error (E02-REQ-67).
pub fn left_out(part: &str) -> R<()> {
    let said = format!("left out, for what this python3 is: {part}");
    if std::env::var_os("AIROS_WHOLE_PROOF").is_some() {
        return Err(said);
    }
    // (not with `eprintln!`, which cargo hides in a test that passes)
    let _ = writeln!(std::io::stderr(), "{said}");
    Ok(())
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
        Self::serve(at, b"HTTP/1.1 400 Bad Request\r\n\r\n", false, answer)
    }

    /// One that keeps each connection open after its answer.
    pub fn open(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::serve(at, b"", true, answer)
    }

    /// One whose port speaks TLS 1.0, and answers also in the clear.
    pub fn old_tls(at: &str, answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> R<Self> {
        Self::serve(at, OLD_HELLO, false, answer)
    }

    /// `hello` is what a TLS client gets.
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
                let line = String::from_utf8_lossy(&asked).into_owned();
                // (kept before its answer: who has it finds the request)
                if let Ok(mut kept) = kept.lock() {
                    kept.push(asked);
                }
                let path = line.split(' ').nth(1).unwrap_or_default();
                let _ = client.write_all(&answer(path));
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
