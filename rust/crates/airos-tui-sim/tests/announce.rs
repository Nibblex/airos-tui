//! The CDP and LLDP announcements (E01-REQ-35 to 35.5, 36): the frames are the Python simulator's,
//! their period, none while the device restarts, the command line's errors, and the Python
//! `airos-tui --discover` finding the simulator by them.
//!
//! INV-3: nothing is announced outside a network namespace. A test that announces runs itself
//! again, alone, inside `unshare -rn` (`outside`); there it checks that the namespace is another
//! one and has only `lo`, then makes its own veth pair, `v0` and `v1`: the simulator announces on
//! `v1`, and a Python listener on `v0` gives each frame with the kernel's time.
//!
//! No assertion depends on how fast the machine is: a frame is waited for as long as it takes,
//! and only its absence has a time, a minimum one.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, UdpSocket};
use std::path::PathBuf;
use std::process::{Child, Command, Output};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::server::Make;
use common::*;
use serde_json::{Value, json};

/// The environment variable that tells a test it runs in its namespace: the one outside.
const OUTER: &str = "AIROS_TUI_SIM_OUTER_NETNS";
/// The simulator's address: each namespace has its own 127.0.0.0/8.
const BIND: &str = "127.0.0.160";
/// The web's port for the command lines that end with an error.
const WEB: i64 = PORT + 5;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// What a command writes on its standard output; an error with all it wrote if it fails.
fn output(command: &mut Command) -> R<String> {
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    written(command, &out)
}

/// What a command that has ended wrote, as `output` gives it.
fn written(command: &Command, out: &Output) -> R<String> {
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(text);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!("{command:?}: {}\n{text}{err}", out.status))
}

fn ip(args: &str) -> R<String> {
    output(Command::new("ip").args(args.split(' ')))
}

/// The names of the namespace's interfaces, sorted.
fn links() -> R<Vec<String>> {
    let text = ip("-br link")?;
    let name = |line: &str| line.split([' ', '@']).next().map(str::to_owned);
    let mut names: Vec<String> = text.lines().filter_map(name).collect();
    names.sort();
    Ok(names)
}

/// Outside its namespace, runs the test `name` again inside one, and gives true: it is done.
/// Inside, gives false once the namespace is ready.
fn outside(name: &str) -> R<bool> {
    let here = std::fs::read_link("/proc/self/ns/net").map_err(|e| e.to_string())?;
    let Some(outer) = std::env::var_os(OUTER) else {
        let this = std::env::current_exe().map_err(|e| e.to_string())?;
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
    let links_are = |names: &[&str]| match links()? {
        found if found == names => Ok(()),
        found => Err(format!("the namespace has {found:?}")),
    };
    links_are(&["lo"])?;
    ip("link set lo up")?;
    ip("link add v0 type veth peer name v1")?;
    ip("link set v0 up")?;
    ip("link set v1 up")?;
    links_are(&["lo", "v0", "v1"])?;
    Ok(false)
}

/// The device's frames that arrive at `v0`, each with the time the kernel took it.
struct Listener {
    child: Child,
    frames: Receiver<(f64, String)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// (35: `SO_TIMESTAMPNS`, a `struct timespec` with each frame.)
const LISTENER: &str = r#"
import socket, struct
s = socket.socket(socket.AF_PACKET, socket.SOCK_RAW, socket.htons(3))
s.bind(("v0", 0))
s.setsockopt(socket.SOL_SOCKET, 35, 1)
print("0 ready", flush=True)
while True:
    data, extra, _, _ = s.recvmsg(65536, 256)
    if data[6:12].hex() == "68d79a98fbff":
        seconds, nanoseconds = struct.unpack("@ll", extra[0][2])
        print(seconds + nanoseconds / 1e9, data.hex(), flush=True)
"#;

impl Listener {
    fn start() -> R<Listener> {
        let mut child = python_process(LISTENER, &[])?;
        let lines = BufReader::new(child.stdout.take().ok_or("no output")?).lines();
        let (sender, frames) = channel();
        spawn(move || {
            for line in lines.map_while(Result::ok) {
                if let Some((time, frame)) = line.split_once(' ')
                    && let Ok(time) = time.parse()
                    && sender.send((time, frame.to_owned())).is_err()
                {
                    return;
                }
            }
        });
        let listener = Listener { child, frames };
        match listener.next()? {
            (_, ready) if ready == "ready" => Ok(listener),
            (_, frame) => Err(format!("a frame before it was ready: {frame}")),
        }
    }

    /// The next frame, however long it takes (a minute: none will come).
    fn next(&self) -> R<(f64, String)> {
        let frame = self.frames.recv_timeout(ms(60_000));
        frame.map_err(|e| format!("no frame: {e}"))
    }

    /// The next frame with this host name.
    fn next_of(&self, name: &str) -> R<(f64, String)> {
        loop {
            let frame = self.next()?;
            if frame.1.contains(&hex(name.as_bytes())) {
                return Ok(frame);
            }
        }
    }

    /// The frames that arrive in `wait`.
    fn during(&self, wait: Duration) -> Vec<(f64, String)> {
        sleep(wait);
        self.frames.try_iter().collect()
    }
}

/// `make_server(announce="v1", announce_every=every)`.
fn announcing(every: f64) -> Make<'static> {
    Make {
        announce: Some("v1"),
        announce_every: every,
        ..make(BIND)
    }
}

const ANNOUNCEMENTS: &str = "[frame.hex() for frame in d.announcements()]";

#[test]
fn every_devices_frames_are_the_pythons() -> R<()> {
    let devices = telling_devices(600)?;
    let configurations: Vec<_> = devices.iter().map(|d| (d.version, &d.running)).collect();
    let theirs = python_devices(ANNOUNCEMENTS, &configurations)?;
    assert_eq!(theirs.len(), devices.len());
    let mut seen = [0; 4]; // none, one, two, an error
    for (dev, theirs) in devices.iter().zip(theirs) {
        let ours = outcome(dev.announcements(), |frames| {
            json!(frames.iter().map(|f| hex(f)).collect::<Vec<_>>())
        });
        seen[ours.as_array().map_or(3, Vec::len)] += 1;
        assert_eq!(ours, theirs, "{} {:?}", dev.version, dev.running);
    }
    assert!(seen.iter().all(|&n| n > 20), "{seen:?}");
    Ok(())
}

/// A change to the configuration in use: each key with its value, or without it.
type Change<'a> = &'a [(&'a str, Option<&'a str>)];

/// Announces as `version`, and makes the changes one by one. After each, the frames must be
/// three rounds of the Python's, or none where the Python has none or fails; gives how many
/// frames each round has. Each change gives the device a name, which tells its frames.
fn rounds(version: i64, changes: &[Change<'_>]) -> R<Vec<usize>> {
    let listener = Listener::start()?;
    let (shared, _) = start(Make {
        version,
        ..announcing(0.1)
    })?;
    let mut counts = Vec::new();
    for (n, change) in changes.iter().enumerate() {
        let name = format!("change-{n}");
        let running = {
            let running = &mut shared.device().running;
            for &(key, value) in *change {
                match value {
                    Some(value) => running.insert(key.to_owned(), value.to_owned()),
                    None => running.shift_remove(key),
                };
            }
            running.insert("resolv.host.1.name".into(), name.clone());
            running.clone()
        };
        let theirs = python_devices(ANNOUNCEMENTS, &[(version, &running)])?.remove(0);
        let round: Vec<String> = serde_json::from_value(theirs).unwrap_or_default();
        if round.is_empty() {
            let frames = listener.during(ms(1000));
            assert!(!frames.iter().any(|f| f.1.contains(&hex(name.as_bytes()))));
        } else {
            let mut frames = vec![listener.next_of(&name)?.1];
            while frames.len() < 3 * round.len() {
                frames.push(listener.next()?.1);
            }
            let expected: Vec<&String> = round.iter().cycle().take(frames.len()).collect();
            assert_eq!(frames.iter().collect::<Vec<_>>(), expected, "change {n}");
        }
        counts.push(round.len());
    }
    // (a promiscuous channel would count here)
    let v1: Value = serde_json::from_str(&ip("-j -d link show v1")?).map_err(|e| e.to_string())?;
    assert_eq!(v1[0]["promiscuity"], 0);
    Ok(counts)
}

#[test]
fn airos_8_sends_the_pythons_frames_as_its_configuration_says() -> R<()> {
    if outside("airos_8_sends_the_pythons_frames_as_its_configuration_says")? {
        return Ok(());
    }
    let counts = rounds(
        8,
        &[
            &[], // as it starts: LLDP
            &[("discovery.cdp.status", Some("enabled"))],
            &[("discovery.lldp.status", Some("disabled"))],
            &[("discovery.cdp.status", Some("disabled"))],
            &[("discovery.lldp.status", Some("On"))],
            &[("netconf.3.ip", Some("999.1.1.1"))], // (no frame can be made)
            &[
                ("netconf.3.ip", Some("127.0.0.160")),
                ("discovery.lldp.status", None),
                ("discovery.cdp.status", Some("enabled")),
            ],
        ],
    )?;
    assert_eq!(counts, [1, 2, 1, 0, 1, 0, 2]);
    Ok(())
}

#[test]
fn airos_6_sends_cdp_only() -> R<()> {
    if outside("airos_6_sends_cdp_only")? {
        return Ok(());
    }
    let counts = rounds(
        6,
        &[
            &[("discovery.cdp.status", Some("disabled"))],
            &[
                ("discovery.cdp.status", Some("enabled")),
                ("discovery.lldp.status", Some("enabled")),
            ],
        ],
    )?;
    assert_eq!(counts, [0, 1]);
    Ok(())
}

#[test]
fn a_round_at_once_then_one_per_period() -> R<()> {
    if outside("a_round_at_once_then_one_per_period")? {
        return Ok(());
    }
    let listener = Listener::start()?;
    // a period that does not end here; then those Python's sleep refuses, which end its thread
    for every in [1000.0, -0.1, f64::NAN, f64::INFINITY] {
        let (shared, _) = start(Make {
            port: 0,
            ..announcing(every)
        })?;
        listener.next()?;
        let more = listener.during(ms(700));
        assert!(more.is_empty(), "--announce-every {every}: {more:?}");
        drop(shared);
    }
    start(Make {
        port: 0,
        ..announcing(0.2)
    })?;
    let first = listener.next()?.0;
    for n in 1..=6 {
        // (a hundredth of a second for a clock that is being set)
        let after = listener.next()?.0 - first;
        assert!(after >= 0.2 * f64::from(n) - 0.01, "round {n}: {after} s");
    }
    Ok(())
}

/// Not a check: the simulator that the test below runs as a process.
#[test]
fn a_simulator_of_its_own() {
    simulator_of_its_own();
}

/// E01-REQ-66: a round that cannot be made says that an announcement failed, in the language in
/// use, and the next ones come; so does a period that cannot be slept, which ends them.
#[test]
fn a_failed_announcement_says_so() -> R<()> {
    if outside("a_failed_announcement_says_so")? {
        return Ok(());
    }
    let listener = Listener::start()?;
    let at = format!("{BIND}:{PORT}");
    for (lang, message) in [("en", "An announcement failed"), ("es", "Falló un anuncio")] {
        let start = |every: &str| {
            let flags = ["--bind", BIND, "--lang", lang, "--announce", "v1"];
            Process::start(
                &at,
                &[&flags[..], &["--announce-every", every]].concat(),
                &[],
            )
        };
        let mut process = start("0.1")?;
        let said = process.said()?;
        let running = |keys: Value| {
            let body = json!({"cfg": {"running": keys}}).to_string();
            state_text(&at, Some(&body))
        };
        running(json!({"netconf.3.ip": "999.1.1.1"}))?;
        for _ in 0..3 {
            let line = format!("{message}: ValueError: bytes must be in range(0, 256)");
            assert_eq!(said.line()?, Some(line));
        }
        let name = format!("mended-{lang}");
        running(json!({"netconf.3.ip": BIND, "resolv.host.1.name": name}))?;
        listener.next_of(&name)?;
        drop(process);

        let mut process = start("nan")?;
        let said = process.said()?;
        let line = format!("{message}: ValueError: Invalid value NaN (not a number)");
        assert_eq!(said.line()?, Some(line));
        drop(process.stdin.take());
        assert_eq!(said.line()?, None); // (once: no round came after it)
    }
    Ok(())
}

#[test]
fn no_frame_while_it_restarts() -> R<()> {
    if outside("no_frame_while_it_restarts")? {
        return Ok(());
    }
    let listener = Listener::start()?;
    let (shared, address) = start(Make {
        restart: 1000.0,
        ..announcing(0.05)
    })?;
    let at = address.to_string();
    listener.next()?;
    let session = login(&at)?;
    let form = writecfg_form(&at, &session, &[("resolv.host.1.name", "Changed")], false)?;
    request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    let applied = clock::now();
    let mut frames = listener.during(ms(1000));
    frames.retain(|(t, _)| *t > applied);
    // (a frame made before the change may go out after it)
    assert!(frames.len() <= 1, "{frames:?}");
    let changed = hex(b"Changed");
    assert!(frames.iter().all(|(_, frame)| !frame.contains(&changed)));
    let up = clock::now();
    shared.device().down_until = up;
    let (t, frame) = listener.next()?;
    assert!(t >= up && frame.contains(&changed), "{t} {up} {frame}");
    Ok(())
}

#[test]
fn the_first_round_after_its_interface_comes_up_is_whole() -> R<()> {
    if outside("the_first_round_after_its_interface_comes_up_is_whole")? {
        return Ok(());
    }
    let listener = Listener::start()?;
    let (shared, _) = start(announcing(0.1))?;
    let cdp = ("discovery.cdp.status".to_owned(), "enabled".to_owned());
    shared.device().running.extend([cdp]);
    for _ in 0..3 {
        ip("link set v1 down")?;
        listener.during(ms(500));
        // no round starts while the device is locked, and the one before is over
        let dev = shared.device();
        sleep(ms(300));
        ip("link set v1 up")?;
        drop(dev);
        let (_, frame) = listener.next()?;
        assert!(frame.starts_with("01000ccccccc"), "not CDP: {frame}");
    }
    Ok(())
}

/// A line that tells what a test left out, straight to standard error: the harness hides what a
/// test that passes prints.
fn left_out(what: &str) -> R<()> {
    writeln!(std::io::stderr(), "LEFT OUT: {what} (CAP_NET_RAW)").map_err(|e| e.to_string())
}

/// The exit code of the Python's command line and the last line it writes on its standard error,
/// within a minute, or its process is killed. Unless `isolated` (in a namespace of its own), it
/// gives `None`, with nothing started, where the interpreter itself may open raw sockets: a
/// `python3` with `cap_net_raw` as a file capability has it though this test does not (INV-3).
fn python_ends(args: &[&str], isolated: bool) -> R<Option<(u8, String)>> {
    let script = r#"
import contextlib, io, json
args, isolated = json.loads(sys.argv[2])
with open("/proc/self/status") as status:
    effective = next(line.split()[1] for line in status if line.startswith("CapEff:"))
if int(effective, 16) >> 13 & 1 and not isolated:
    print("null")
    sys.exit()
from airos_simulator import cli
sys.argv[0] = "airos-tui-simulator"
code, err = 0, io.StringIO()
try:
    with contextlib.redirect_stderr(err):
        cli.main(args)
except SystemExit as e:
    code = e.code
print(json.dumps([code, err.getvalue().splitlines()[-1]]))
"#;
    let mut child = python_process(script, &[&json!([args, isolated]).to_string()])?;
    for _ in 0..600 {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        sleep(ms(100));
    }
    let _ = child.kill(); // (nothing, once it has ended)
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("the Python's {args:?}: {}", out.status));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

/// `--announce interface` ends with argparse's usage and this error, in both languages, as the
/// Python's, and leaves nothing listening. The caller has made sure that this process cannot
/// announce there, or that it is `isolated` in a namespace of its own.
fn refuses(interface: &str, error: &str, isolated: bool) -> R<()> {
    let expected = [
        (
            "en",
            format!("--announce needs root or CAP_NET_RAW ({error})"),
        ),
        (
            "es",
            format!("--announce necesita root o CAP_NET_RAW ({error})"),
        ),
    ];
    let port = WEB.to_string();
    for (lang, message) in expected {
        let common = ["--lang", lang, "--port", &port];
        let announce = ["--mgmt-ip", "127.0.0.168", "--announce", interface];
        let args = [&common[..], &announce].concat();
        let (code, err) = ended(&args);
        let (usage, last) = err.trim_end().rsplit_once('\n').ok_or("no usage")?;
        assert_eq!(code, 2);
        assert_eq!(last, format!("airos-tui-simulator: error: {message}"));
        match python_ends(&args, isolated)? {
            Some(theirs) => assert_eq!(theirs, (code, last.to_owned())),
            None => left_out(&format!(
                "the Python's --announce {interface} --lang {lang}"
            ))?,
        }
        let (_, other) = ended(&[&common[..], &["--mgmt-ip", "10.0.0.1"]].concat());
        assert_eq!(other.trim_end().rsplit_once('\n').map(|o| o.0), Some(usage));
        assert!(TcpStream::connect(format!("127.0.0.168:{port}")).is_err());
    }
    Ok(())
}

/// Whether this process may open raw sockets: `CAP_NET_RAW` (13) among its effective
/// capabilities.
fn may_announce() -> R<bool> {
    let status = std::fs::read_to_string("/proc/self/status").map_err(|e| e.to_string())?;
    let effective = status.lines().find_map(|l| l.strip_prefix("CapEff:"));
    let effective = u64::from_str_radix(effective.ok_or("no CapEff")?.trim(), 16);
    Ok(effective.map_err(|e| e.to_string())? >> 13 & 1 == 1)
}

#[test]
fn without_the_privilege_the_command_line_says_so() -> R<()> {
    if may_announce()? {
        return left_out("without_the_privilege_the_command_line_says_so");
    }
    // a missing interface too: the Python opens its socket first
    for interface in ["lo", "nothing0"] {
        refuses(interface, "[Errno 1] Operation not permitted", false)?;
    }
    // the responder comes before the announcements
    let held = UdpSocket::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = held.local_addr().map_err(|e| e.to_string())?.port();
    let (port, web) = (port.to_string(), WEB.to_string());
    let common = ["--lang", "en", "--bind", "127.0.0.169", "--port", &web];
    let args = [&common[..], &["--announce", "lo", "--discovery", &port]].concat();
    let line = format!("Cannot listen at 127.0.0.1:{port}: Address already in use (os error 98)\n");
    assert_eq!(ended(&args), (1, line));
    Ok(())
}

#[test]
fn a_missing_interface_is_an_error_of_the_command_line() -> R<()> {
    if outside("a_missing_interface_is_an_error_of_the_command_line")? {
        return Ok(());
    }
    refuses("nothing0", "[Errno 19] No such device", true)
}

/// `airos-tui --discover --target 127.0.0.1 --listen 3 --json`: the devices it lists. (Without a
/// target its query is a broadcast, which never reaches 127.0.0.1, whichever the simulator.) It
/// ends with 1 when it finds nothing, and lists `[]`: that is no failure, and gives none.
fn discover(data: &str) -> R<Vec<Value>> {
    let program = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../airos_tui");
    let mut command = Command::new("python3");
    command.arg(program).env("XDG_DATA_HOME", data);
    command.args([
        "--discover",
        "--target",
        "127.0.0.1",
        "--listen",
        "3",
        "--json",
    ]);
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if out.status.code() == Some(1) && out.stdout.trim_ascii() == b"[]" {
        return Ok(Vec::new());
    }
    let text = written(&command, &out)?;
    serde_json::from_str(&text).map_err(|e| format!("{e}: {text}"))
}

#[test]
fn airos_tui_finds_it_by_discovery_lldp_and_cdp() -> R<()> {
    if outside("airos_tui_finds_it_by_discovery_lldp_and_cdp")? {
        return Ok(());
    }
    let dir = scratch("discover")?;
    let data = dir.to_str().ok_or("no path")?;
    let at = command_line(
        "127.0.0.61",
        &[
            "--mgmt-ip",
            "127.0.0.61",
            "--discovery",
            "10001",
            "--announce",
            "v1",
            "--announce-every",
            "0.5",
        ],
    )?;
    // (a busy machine may take longer than the 3 s that it listens: it looks again)
    let finds = |protocols: Value| -> R<()> {
        let mut last = Vec::new();
        for _ in 0..10 {
            last = discover(data)?;
            assert!(last.len() <= 1, "{last:?}");
            if last.len() == 1 && last[0]["protocols"] == protocols {
                assert_eq!(last[0]["ip"], "127.0.0.61");
                return Ok(());
            }
        }
        Err(format!("not found by {protocols}: {last:?}"))
    };
    finds(json!(["ubnt", "lldp"]))?;
    let session = login(&at)?;
    let form = writecfg_form(&at, &session, &[("discovery.cdp.status", "enabled")], false)?;
    request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    finds(json!(["ubnt", "cdp", "lldp"]))?;
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())
}
