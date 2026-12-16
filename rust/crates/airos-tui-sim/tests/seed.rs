//! `--seed` (C5; E01-REQ-39 to 39.5): the Python and the Rust simulators, each started from its
//! command line, draw the same session ids and tokens from the same seed, in the same order; and
//! other ones at each run without it.
//!
//! And what the recording in `rust/app-cases/` cannot compare: the keys whose values the clock
//! decides, which its wildcards hide with their values (E01-REQ-41.2), the local time in two zones
//! among them (E01-REQ-57.1), and how fast the byte counters grow (E01-REQ-57.2).

mod common;

use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::server::Make;
use common::*;
use jiff::civil::DateTime;
use serde_json::Value;

/// This suite's port, on addresses that the crate's other suites use with theirs.
const SEED_PORT: i64 = PORT + 8;

/// `random.Random(1).getrandbits(128)`, six times, as CPython 3.15.3 draws it.
const SEED_1: [&str; 6] = [
    "cd613e30d8f16adf91b7584a2265b1f5",
    "1e2feb89414c343c1027c4d1c386bbc4",
    "78e510617311d8a3c2ce6f447ed4d57b",
    "35bf992dc9e9c616612e7696a6cecc1b",
    "e4b06ce60741c7a87ce42c8218072e8c",
    "9b810e766ec9d28663ca828dd5f4b3b2",
];

/// A Python simulator's process, killed at the end of its test, however it ends.
struct Python(Child);

impl Drop for Python {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `ip:SEED_PORT` once something listens there. Nothing is sent: on airOS 6 any request would
/// draw a session.
fn listening(ip: &str) -> R<String> {
    let at = format!("{ip}:{SEED_PORT}");
    for _ in 0..1200 {
        if TcpStream::connect(&at).is_ok() {
            return Ok(at);
        }
        sleep(Duration::from_millis(25));
    }
    Err(format!("no simulator listens at {at}"))
}

/// `python3 airos_simulator/__main__.py --mgmt-ip IP --port SEED_PORT FLAGS`, with these variables
/// in its environment.
fn python_simulator(ip: &str, flags: &[&str], env: &[(&str, &str)]) -> R<(Python, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let child = Command::new("python3")
        .arg(root.join("airos_simulator/__main__.py"))
        .args(["--mgmt-ip", ip, "--port", &SEED_PORT.to_string()])
        .args(flags)
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null()) // (it logs each connection that sends nothing)
        .spawn()
        .map_err(|e| format!("python3 could not start: {e}"))?;
    let process = Python(child);
    Ok((process, listening(ip)?))
}

/// The same command line through `cli::run`, on a thread that serves until the process ends.
fn rust_simulator(ip: &str, flags: &[&str]) -> R<String> {
    let port = SEED_PORT.to_string();
    let args: Vec<String> = ["--mgmt-ip", ip, "--port", &port]
        .iter()
        .chain(flags)
        .map(|a| (*a).to_owned())
        .collect();
    std::thread::spawn(move || {
        let env = |name: &str| (name == "AIROS_LANG").then(|| "en".to_owned());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        airos_tui_sim::cli::run("airos-tui-simulator", &args, &env, &mut out, &mut err)
    });
    listening(ip)
}

/// airOS 8: the id and the CSRF token of three logins, a refused one before each.
fn logins(at: &str) -> R<Vec<String>> {
    let mut drawn = Vec::new();
    for _ in 0..3 {
        let refused = request(at, "POST", "/api/auth", "username=ubnt&password=x", None)?;
        if refused.status != 403 {
            return Err(format!("a wrong password got {}", refused.status));
        }
        let Session(sid, csrf) = login(at)?;
        drawn.extend([sid, csrf]);
    }
    Ok(drawn)
}

/// airOS 6: the id and the form token of three sessions, each opened by a request with no cookie
/// and then logged in.
fn sessions6(at: &str) -> R<Vec<String>> {
    let mut drawn = Vec::new();
    for path in ["/status.cgi", "/login.cgi", "/poll.cgi"] {
        let first = request(at, "GET", path, "", None)?;
        let cookie = first.header("Set-Cookie").ok_or("no Set-Cookie")?;
        let sid = cookie.split(['=', ';']).nth(1).ok_or("no session")?;
        let session = Session(sid.to_owned(), String::new());
        let form = "username=ubnt&password=ubnt";
        let login = request(at, "POST", "/login.cgi", form, Some(&session))?;
        if login.status != 302 {
            return Err(format!("the login got {}", login.status));
        }
        let page = request(at, "GET", "/reboot.cgi", "", Some(&session))?.body;
        let token = page.split('"').nth(7).ok_or("no token")?.to_owned();
        drawn.extend([session.0, token]);
    }
    Ok(drawn)
}

type Drawn = fn(&str) -> R<Vec<String>>;

/// What `drawn` reads from the Python simulator at `python` and from the Rust one at `rust`,
/// both started with `flags`.
fn both(python: &str, rust: &str, flags: &[&str], drawn: Drawn) -> R<(Vec<String>, Vec<String>)> {
    let ours = drawn(&rust_simulator(rust, flags)?)?;
    let (_process, at) = python_simulator(python, flags, &[])?;
    Ok((drawn(&at)?, ours))
}

#[test]
fn airos_8_logins_draw_the_seeds_ids_and_tokens() -> R<()> {
    let flags = ["--airos", "8", "--seed", "1"];
    let (python, rust) = both("127.0.0.160", "127.0.0.161", &flags, logins)?;
    assert_eq!(python, SEED_1);
    assert_eq!(rust, SEED_1);
    Ok(())
}

#[test]
fn airos_6_sessions_draw_the_seeds_ids_and_tokens() -> R<()> {
    let flags = ["--airos", "6", "--seed", "1"];
    let (python, rust) = both("127.0.0.162", "127.0.0.163", &flags, sessions6)?;
    assert_eq!(python, SEED_1);
    assert_eq!(rust, SEED_1);
    Ok(())
}

#[test]
fn without_the_flag_each_run_draws_others() -> R<()> {
    let runs: [(&str, Drawn, [&str; 4]); 2] = [
        (
            "8",
            logins,
            ["127.0.0.164", "127.0.0.165", "127.0.0.166", "127.0.0.167"],
        ),
        (
            "6",
            sessions6,
            ["127.0.0.168", "127.0.0.169", "127.0.0.170", "127.0.0.171"],
        ),
    ];
    for (version, drawn, [python, rust, python_again, rust_again]) in runs {
        let flags = ["--airos", version];
        let (a, b) = both(python, rust, &flags, drawn)?;
        let (c, d) = both(python_again, rust_again, &flags, drawn)?;
        let mut all = [a, b, c, d].concat();
        for id in &all {
            let hex = id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
            assert!(id.len() == 32 && hex, "{id}");
        }
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 24, "airOS {version}: a repeated id or token");
    }
    Ok(())
}

#[test]
fn any_integer_seed_draws_as_python() -> R<()> {
    let seeds = [
        ("0", "127.0.0.172", "127.0.0.173"),
        ("-5", "127.0.0.174", "127.0.0.175"),
        ("1099511627776", "127.0.0.176", "127.0.0.177"), // (2**40: two words of key)
    ];
    let mut firsts = Vec::new();
    for (seed, python, rust) in seeds {
        let (python, rust) = both(python, rust, &["--seed", seed], logins)?;
        assert_eq!(rust, python, "--seed {seed}");
        firsts.push(rust[0].clone());
    }
    assert_eq!(
        firsts,
        [
            "e3e70682c2094cac629f6fbed82c07cd",
            "5bc8fbbcbde5c0994164d8399f767c45",
            "10cf6bf8aba98cab5a6cd3101a881d81"
        ]
    );
    Ok(())
}

/// A seed past 64 bits, of either sign, draws as the largest `i64`: there the ids are not the
/// Python's, a known difference, but they are the same at each run.
#[test]
fn a_seed_past_64_bits_draws_as_the_largest_integer() -> R<()> {
    let largest = i64::MAX.to_string();
    let mut drawn = Vec::new();
    for (seed, ip) in [
        (largest.as_str(), "127.0.0.180"),
        ("99999999999999999999", "127.0.0.181"),
        ("-99999999999999999999", "127.0.0.182"),
    ] {
        drawn.push(logins(&rust_simulator(ip, &["--seed", seed])?)?);
    }
    assert_eq!(drawn[0][0], "21f7a760a19a35cba81394c8510fa39f");
    assert_eq!(drawn[1], drawn[0]);
    assert_eq!(drawn[2], drawn[0]);
    Ok(())
}

/// Not a check: the simulator that the next test runs as a process, whose `TZ` is its own.
#[test]
fn a_simulator_of_its_own() {
    simulator_of_its_own();
}

/// `/status.cgi` and `/test_mode.cgi` of an airOS 8 that tests a configuration with NTP on.
fn testing(at: &str) -> R<[Value; 2]> {
    let session = login(at)?;
    let form = writecfg_form(at, &session, &[("ntpclient.status", "enabled")], true)?;
    let written = request(at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    if written.json()?["ok"] != true {
        return Err(written.body);
    }
    let get = |path| request(at, "GET", path, "", Some(&session))?.json();
    Ok([get("/status.cgi")?, get("/test_mode.cgi")?])
}

/// The seconds between two values of `key`, or `None` if either is not of its type and format.
fn apart(key: &str, a: &Value, b: &Value) -> Option<i64> {
    const LOCAL: &str = "%Y-%m-%d %H:%M:%S";
    if matches!(key, "time" | "last_sync") {
        let read = |value: &Value| {
            let time = DateTime::strptime(LOCAL, value.as_str()?).ok()?;
            (value.as_str()? == time.strftime(LOCAL).to_string()).then_some(time)
        };
        return Some(read(a)?.duration_since(read(b)?).as_secs().abs());
    }
    // (an integer that is not negative: neither a float nor a text)
    let (a, b) = (a.as_u64()?, b.as_u64()?);
    let gap = i64::try_from(a.abs_diff(b)).ok()?;
    Some(match key {
        "rx_bytes" => gap / 250_000,
        "tx_bytes" => gap / 500_000,
        // milliseconds that wrap around at 32 bits
        "timestamp" if a.max(b) >> 32 == 0 => gap.min((1 << 32) - gap) / 1000,
        "timestamp" => return None,
        _ => gap,
    })
}

/// The Python's `testing` and the Rust's, both with the local time of `zone`, must be equal but for
/// the clock's values, and those less than `MARGIN` apart; gives the Python's local time.
fn clocks(zone: &str) -> R<Value> {
    const IP: &str = "127.0.0.178";
    // (one after the other at the same address, which the status tells; a test that cannot end)
    let flags = ["--restart", "0", "--test-time", "86400"];
    let env = [("TZ", zone)];
    let (python, at) = {
        let (_process, at) = python_simulator(IP, &flags, &env)?;
        (testing(&at)?, at)
    };
    let rust = {
        let flags = [&["--mgmt-ip", IP], &flags[..]].concat();
        let process = Process::start(&at, &flags, &env)?;
        testing(&process.at)?
    };
    let time = python[0]["host"]["time"].clone();
    let clock: [&[&str]; 2] = [
        &[
            "/host/uptime",
            "/host/time",
            "/host/timestamp",
            "/ntpclient/last_sync",
            "/wireless/sta/0/stats/rx_bytes",
            "/wireless/sta/0/stats/tx_bytes",
            "/interfaces/1/status/rx_bytes", // (ath0)
            "/interfaces/1/status/tx_bytes",
        ],
        &["/time_left"],
    ];
    for ((python, mut rust), pointers) in python.into_iter().zip(rust).zip(clock) {
        for pointer in pointers {
            let theirs = python
                .pointer(pointer)
                .ok_or(format!("Python: {pointer}"))?;
            let ours = rust.pointer_mut(pointer);
            let ours = ours.ok_or(format!("no {pointer} in the Rust's"))?;
            let key = pointer.rsplit('/').next().unwrap_or_default();
            assert!(
                apart(key, theirs, ours).is_some_and(|seconds| seconds <= i64::from(MARGIN)),
                "{zone}, {pointer}: {ours}, and the Python's {theirs}"
            );
            *ours = theirs.clone();
        }
        // everything else is equal, the order of the keys included
        assert_eq!(rust.to_string(), python.to_string());
    }
    Ok(time)
}

#[test]
fn the_values_of_the_clock_have_the_pythons_keys_types_and_places() -> R<()> {
    let west = clocks("America/Argentina/Buenos_Aires")?;
    let east = clocks("Asia/Tokyo")?;
    // (12 hours apart: without its zones, a machine would compare UTC twice)
    let between = apart("time", &west, &east).ok_or("no local time")?;
    let noon = 12 * 3600;
    assert!(
        (noon..=noon + i64::from(MARGIN)).contains(&between),
        "{west} and {east}"
    );
    Ok(())
}

#[test]
fn the_byte_counters_grow_at_the_pythons_rates() -> R<()> {
    /// The status of a device that started 1,000 seconds ago.
    const STATUS: &str = r#"
import json, time
from airos_simulator.device import Device
d = Device(8, "ubnt", "ubnt", 0.0, 180)
d.boot = time.time() - 1000
print(json.dumps(d.status()))
"#;
    let python: Value =
        serde_json::from_str(&python(STATUS, "")?).map_err(|e| format!("the Python's: {e}"))?;
    let (shared, at) = start(Make {
        port: SEED_PORT,
        ..make("127.0.0.179")
    })?;
    let at = at.to_string();
    let session = login(&at)?;
    shared.device().boot = clock::now() - 1000.0;
    let rust = request(&at, "GET", "/status.cgi", "", Some(&session))?.json()?;
    for pointer in [
        "/wireless/sta/0/stats/rx_bytes",
        "/wireless/sta/0/stats/tx_bytes",
        "/interfaces/1/status/rx_bytes", // (ath0)
        "/interfaces/1/status/tx_bytes",
    ] {
        // in bytes a second of the same answer's uptime, however late it comes
        let rate = |status: &Value| -> R<f64> {
            let up = status["host"]["uptime"].as_i64().ok_or("no uptime")? - 3 * 86400;
            assert!(up >= 1000, "up for {up} s");
            let bytes = status.pointer(pointer).and_then(Value::as_i64);
            Ok(bytes.ok_or(format!("no {pointer}"))? as f64 / up as f64)
        };
        let (ours, theirs) = (rate(&rust)?, rate(&python)?);
        assert!(
            (ours / theirs - 1.0).abs() < 0.01,
            "{pointer}: {ours} bytes/s, and the Python's {theirs}"
        );
    }
    Ok(())
}
