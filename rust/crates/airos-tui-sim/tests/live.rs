//! airOS 8's live and network pages in-process, on 127.0.0.192 to 127.0.0.199 (story 1.8's
//! matrix): the tools (ping, traceroute, the IP scan and discovery, which send nothing), the
//! speed test, airView's frames, the site survey and the station kick, the firewall, port
//! forwarding and DHCP listings, PPPoE, the country and UISP. Each is compared with the Python
//! simulator's own functions through `python3 -I` on the same configuration; ping, traceroute,
//! the speed test and the listings also on many generated cases.
//!
//! No request needs to arrive soon: a restart, a scan, a kick, a speed test or an airView period
//! ends when the test moves the device's own times.

mod common;

use airos_tui_sim::clock;
use airos_tui_sim::device::{Device, Int, Setup};
use airos_tui_sim::server::Shared;
use airos_tui_sim::tools::Speedtest;
use airos_tui_sim_data::port::py::{self, DEFAULT_SEPARATORS};
use common::*;
use serde_json::{Value, json};

/// `json.dumps(value)` (or the error, which no answer equals).
fn dumps(value: &Value) -> String {
    py::dumps(value, DEFAULT_SEPARATORS).unwrap_or_else(|e| e)
}

fn device(mode: &str) -> R<Device> {
    Device::new(&Setup {
        version: 8,
        user: "ubnt",
        password: "ubnt",
        restart: 8.0,
        test_secs: Int::Small(180),
        mode,
        mgmt_ip: None,
        dhcp_ip: "127.0.0.77",
        station: false,
    })
}

/// Whether a request gets no answer: the connection closes with nothing written.
fn unanswered(at: &str, method: &str, path: &str, body: &str, session: &Session) -> bool {
    let Session(sid, csrf) = session;
    let raw = format!(
        "{method} {path} HTTP/1.1\r\nCookie: AIROS_68D79A98FBFF={sid}\r\nX-CSRF-ID: {csrf}\r\n\
         Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    exchange(at, raw.as_bytes()).map_or(true, |bytes| bytes.is_empty())
}

fn status_of(at: &str, session: &Session) -> R<Value> {
    request(at, "GET", "/status.cgi", "", Some(session))?.json()
}

/// `writecfg.cgi` with the changes saved, then the restart ended.
fn save(shared: &Shared, at: &str, session: &Session, changes: &[(&str, &str)]) -> R<()> {
    let form = writecfg_form(at, session, changes, false)?;
    let reply = request(at, "POST", "/writecfg.cgi", &form, Some(session))?;
    assert_eq!(reply.status, 200, "{}", reply.body);
    restarted(shared, at, 1.0)
}

/// What `request` gives, and whether `until`, a time that it has set, is `seconds` after it.
fn sets<T>(
    request: impl Fn() -> R<T>,
    until: impl Fn() -> Option<f64>,
    seconds: f64,
) -> R<(T, bool)> {
    let before = clock::now();
    let reply = request()?;
    let times = before + seconds..=clock::now() + seconds;
    Ok((reply, until().is_some_and(|until| times.contains(&until))))
}

/// A time that does not come while a test runs.
fn later() -> f64 {
    clock::now() + RESTART
}

// -- the tools ---------------------------------------------------------------------------------

const TOOLS: &str = r#"
import json
from airos_simulator.device import Device
d = None
for line in sys.stdin:
    kind, args = json.loads(line)
    if kind == "new":
        d = Device(8, "ubnt", "ubnt", 8.0, 180, *args)
        continue
    try:
        if kind == "ping":
            out = d.ping_answer(*args)
        elif kind == "trace":
            out = d.trace_hop(*args)
        else:
            out = d.discovered()
            for found in out:
                found["uptime"] = 0
    except Exception as e:
        out = {"error": type(e).__name__}
    print(json.dumps(out))
"#;

/// Matrix rows E01-REQ-32.7 and 32.12: `unshare -rn` runs this one with only `lo` up.
#[test]
fn the_tools_answer_as_the_pythons_and_send_nothing() -> R<()> {
    let (shared, address) = start(make("127.0.0.192"))?;
    let at = address.to_string();
    let session = login(&at)?;
    let ips = [
        "192.168.1.1",
        "192.168.1.1",
        "192.168.1.1",
        "192.168.1.1",
        "192.168.1.1",
        "192.0.2.1",
        " gateway.lan\t",
    ];
    let mut pings = Vec::new();
    for ip in ips {
        let form = format!("ip_addr={}", quote(ip));
        let reply = request(&at, "POST", "/pingtest_action.cgi", &form, Some(&session))?;
        assert_eq!(reply.header("Content-Type"), Some("text/plain"));
        pings.push(reply.body);
    }
    assert_eq!(
        pings,
        [
            "0|192.168.1.1|0.69|64",
            "0|192.168.1.1|0.76|64",
            "0|192.168.1.1|0.83|64",
            "0|192.168.1.1|0.9|64",
            "0|192.168.1.1|0.62|64",
            "-4|",
            "-1|"
        ]
    );
    let mut hops = Vec::new();
    for hop in 1..=4 {
        let form = format!("target=+8.8.8.8+&hop={hop}&resolve=yes");
        let reply = request(&at, "POST", "/api/traceroute", &form, Some(&session))?;
        assert_eq!(reply.header("Content-Type"), Some("application/json"));
        hops.push(reply.json()?);
    }
    assert_eq!(hops[0]["hostname"], "gateway.lan");
    assert_eq!(
        dumps(&hops[1]),
        r#"{"hop": 2, "timeout": true, "target_ip": "8.8.8.8"}"#
    );
    assert_eq!(hops[2]["rtts"][1], "*");
    assert_eq!(
        dumps(&hops[3]),
        r#"{"hop": 4, "ip": "8.8.8.8", "hostname": "dns.google", "timeout": false, "rtts": [14.3, 14.41, 14.35], "last_hop": true, "target_ip": "8.8.8.8"}"#
    );
    // an address no table names (E01-REQ-32.12): the provider's path, then no one
    for hop in [1, 2, 30] {
        let form = format!("target=192.0.2.1&hop={hop}&resolve=yes");
        hops.push(request(&at, "POST", "/api/traceroute", &form, Some(&session))?.json()?);
    }
    // a hop that is not an int: the Python's ValueError, no answer
    assert!(unanswered(
        &at,
        "POST",
        "/api/traceroute",
        "target=8.8.8.8&hop=x",
        &session
    ));
    let scan = request(&at, "GET", "/ipscan.cgi", "", Some(&session))?;
    assert_eq!(
        (scan.body.as_str(), scan.header("Content-Type")),
        ("192.168.1.1\n192.168.1.21\n", Some("text/plain"))
    );
    let form = "discover=y&duration=5";
    let found = request(&at, "POST", "/discovery.cgi", form, Some(&session))?.json()?;
    let mut devices = found["devices"].clone();
    assert!(devices[0]["uptime"].as_i64().unwrap() >= 7200);
    for found in devices.as_array_mut().unwrap() {
        found["uptime"] = json!(0);
    }
    let nobody = request(&at, "POST", "/discovery.cgi", "", Some(&session))?;
    assert_eq!(nobody.body, r#"{"devices": []}"#);

    let mut input = String::from("[\"new\", []]\n");
    for ip in ips {
        input.push_str(&format!("{}\n", json!(["ping", [ip.trim()]])));
    }
    for hop in 1..=4 {
        input.push_str(&format!("{}\n", json!(["trace", ["8.8.8.8", hop, true]])));
    }
    for hop in [1, 2, 30] {
        input.push_str(&format!("{}\n", json!(["trace", ["192.0.2.1", hop, true]])));
    }
    input.push_str("[\"discovered\", []]\n");
    let output = python(TOOLS, &input)?;
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 15);
    for (ours, theirs) in pings.iter().zip(&lines[..7]) {
        assert_eq!(dumps(&json!(ours)), *theirs);
    }
    for (ours, theirs) in hops.iter().zip(&lines[7..14]) {
        assert_eq!(dumps(ours), *theirs);
    }
    assert_eq!(dumps(&devices), lines[14]);

    // with a session only, and the tools by POST only
    assert_eq!(request(&at, "GET", "/ipscan.cgi", "", None)?.status, 403);
    for path in ["/pingtest_action.cgi", "/api/traceroute", "/discovery.cgi"] {
        assert_eq!(request(&at, "GET", path, "", Some(&session))?.status, 404);
    }
    let mut events = vec!["ping:192.168.1.1"; 5];
    events.extend(["ping:192.0.2.1", "ping:gateway.lan"]);
    events.extend(["trace:8.8.8.8"; 4]);
    events.extend(["trace:192.0.2.1"; 3]);
    events.push("trace:8.8.8.8");
    events.extend(["discovery:5", "discovery:None"]);
    assert_eq!(shared.device().events, events);
    Ok(())
}

#[test]
fn ping_and_traceroute_answer_as_the_pythons_functions() -> R<()> {
    let ips = [
        "192.168.1.1",
        "192.168.1.21",
        "192.168.1.20",
        "0.0.0.0",
        "8.8.8.8",
        "1.1.1.1",
        "100.64.0.1",
        "192.0.2.1",
        "fe80::1",
        "FE80::A",
        "abc",
        "gateway.lan",
        "1.2.3.4.5",
        "",
        "\u{663}",
        "10.0.0.1 ",
        ":",
    ];
    let targets = [
        "8.8.8.8",
        "dns.google",
        "one.one.one.one",
        "core.isp.example.net",
        "client-north-01.lan",
        "gateway.lan",
        "192.168.1.1",
        "192.168.1.21",
        "192.168.1.20",
        "0.0.0.0",
        "100.64.0.1",
        "10.0.0.1",
        "1.2.3",
        "999.999.999.999",
        "1234.1.1.1",
        "\u{663}.1.1.1",
        "localhost",
        "",
    ];
    let hops = [
        "-1",
        "0",
        "1",
        "2",
        "3",
        "4",
        "5",
        "29",
        "30",
        "31",
        "100000000000000000000",
        "-100000000000000000000",
    ];
    let mut input = String::new();
    let mut ours = Vec::new();
    for mode in ["bridge", "router"] {
        input.push_str(&format!("{}\n", json!(["new", [mode]])));
        let mut dev = device(mode)?;
        for ip in ips.iter().chain(&ips).chain(&ips) {
            input.push_str(&format!("{}\n", json!(["ping", [ip]])));
            ours.push(json!(dev.ping_answer(ip)));
        }
        for target in targets {
            for hop in hops {
                for resolve in [true, false] {
                    input.push_str(&format!(
                        "[\"trace\", [{}, {hop}, {resolve}]]\n",
                        json!(target)
                    ));
                    ours.push(dev.trace_hop(target, &Int::parse(hop)?, resolve));
                }
            }
        }
        input.push_str("[\"discovered\", []]\n");
        let mut found = Value::Array(dev.discovered()?);
        for item in found.as_array_mut().unwrap() {
            item["uptime"] = json!(0);
        }
        ours.push(found);
    }
    let output = python(TOOLS, &input)?;
    assert_eq!(output.lines().count(), ours.len());
    for (ours, theirs) in ours.iter().zip(output.lines()) {
        assert_eq!(dumps(ours), theirs);
    }
    Ok(())
}

// -- the speed test ----------------------------------------------------------------------------

const SPEEDTESTS: &str = r#"
import json, types
import airos_simulator.device as D
d = D.Device(8, "ubnt", "ubnt", 8.0, 180)
for line in sys.stdin:
    asked, start, now, speedup, duration, direction = json.loads(line)
    D.time = types.SimpleNamespace(time=lambda: now)
    d.speedtest = {"ticket": 7, "start": start, "duration": duration, "direction": direction}
    d.speedtest_speedup = speedup
    try:
        out = d.speedtest_status(asked)
    except Exception as e:
        out = {"error": type(e).__name__}
    print(json.dumps(out))
"#;

#[test]
fn the_speed_test_status_as_the_pythons_function() -> R<()> {
    let durations = [
        "30",
        "2",
        "0",
        "-5",
        "1",
        "100000000000000000000",
        "-100000000000000000000",
        &format!("-{}", "9".repeat(400)),
    ];
    let elapsed = [
        0.0,
        0.3,
        0.303_030_303_030_303,
        1.0,
        1.7,
        2.0,
        2.5,
        5.5,
        // (where CPython 3.12's compensated `sum` changes an average: 26, 58 and 150 figures)
        7.7,
        17.4,
        29.99,
        30.0,
        45.0,
        100.0,
    ];
    let start = 1_765_000_000.123;
    let mut dev = device("bridge")?;
    let (mut input, mut ours) = (String::new(), Vec::new());
    for duration in durations {
        for seconds in elapsed {
            for speedup in [1.0, 3.0, 0.0] {
                for direction in ["dx", "rx", "tx"] {
                    let now: f64 = start + seconds;
                    let asked = if seconds == 1.0 { 8 } else { 7 };
                    input.push_str(&format!(
                        "[{asked}, {}, {}, {}, {duration}, {}]\n",
                        json!(start),
                        json!(now),
                        json!(speedup),
                        json!(direction)
                    ));
                    dev.speedtest = Some(Speedtest {
                        ticket: 7,
                        start,
                        duration: Int::parse(duration)?,
                        direction: direction.to_owned(),
                    });
                    dev.speedtest_speedup = speedup;
                    ours.push(outcome(dev.speedtest_status_at(asked, now), |v| v));
                }
            }
        }
    }
    let output = python(SPEEDTESTS, &input)?;
    assert_eq!(output.lines().count(), ours.len());
    for (ours, theirs) in ours.iter().zip(output.lines()) {
        assert_eq!(dumps(ours), theirs);
    }
    Ok(())
}

#[test]
fn the_speed_test_answers_as_the_pythons() -> R<()> {
    let (shared, address) = start(make("127.0.0.193"))?;
    let at = address.to_string();
    let session = login(&at)?;
    let get = |query: &str| {
        let path = format!("/sptest_action.cgi?{query}");
        request(&at, "GET", &path, "", Some(&session))
    };
    let success = r#"{"status": 0, "message": "Success."}"#;
    let peer = "target=192.168.1.21&port=80";
    let reply = get(&format!(
        "action=remote&ticket=7&{peer}&login=ubnt&passwd=ubnt"
    ))?;
    assert_eq!(reply.body, success);
    let reply = get("action=remote&ticket=7&target=192.168.1.22&port=80&login=ubnt&passwd=ubnt")?;
    assert_eq!(
        reply.body,
        r#"{"status": 1, "message": "Unable to connect to remote device"}"#
    );
    let reply = get(&format!(
        "action=remote&ticket=7&{peer}&login=ubnt&passwd=x"
    ))?;
    assert_eq!(
        reply.body,
        r#"{"status": 1, "message": "Invalid credentials"}"#
    );
    for bad in [
        "action=status&ticket=x",
        "action=status&ticket=1000",
        "action=status",
        "action=status&ticket=-1",
        "action=status&ticket=%20",
    ] {
        let reply = get(bad)?;
        assert_eq!(
            (
                reply.status,
                reply.body.as_str(),
                reply.header("Content-Type")
            ),
            (
                400,
                r#"{"error": "Invalid \"ticket\" parameter"}"#,
                Some("application/json")
            ),
            "{bad}"
        );
    }
    // `²` passes `isdigit` and then `int()` raises: no answer
    let path = "/sptest_action.cgi?action=status&ticket=%C2%B2";
    assert!(unanswered(&at, "GET", path, "", &session));
    assert_eq!(
        get("action=start&ticket=7&duration=1000&direction=rx")?.body,
        success
    );
    assert_eq!(
        get("action=status&ticket=8")?.body,
        r#"{"ticket": 8, "state": 0}"#
    );
    let running = get("action=status&ticket=007")?.json()?;
    assert_eq!(running["state"], 5);
    assert_eq!(running["rx_speed"][0], json!(0.0));
    assert_eq!(dumps(&running["tx_speed"]), "[]");
    assert_eq!(dumps(&running["avg_tx"]), "0");
    assert!(running["duration"].as_f64().unwrap() < f64::from(MARGIN));
    // a shorter one, started long ago: over
    assert_eq!(
        get("action=start&ticket=7&duration=2&direction=rx")?.body,
        success
    );
    if let Some(test) = &mut shared.device().speedtest {
        test.start -= 1000.0;
    }
    let over = get("action=status&ticket=7")?;
    let theirs = python(SPEEDTESTS, "[7, 0.0, 1000.0, 1.0, 2, \"rx\"]\n")?;
    assert_eq!(over.body, theirs.trim_end());
    assert!(over.body.contains("\"state\": 9, \"duration\": 2, "));
    assert_eq!(get("action=stop&ticket=7")?.body, r#"{"status": 0}"#);
    assert_eq!(
        get("action=status&ticket=7")?.body,
        r#"{"ticket": 7, "state": 0}"#
    );
    let path = "/sptest_action.cgi?action=start&ticket=7&duration=x";
    assert!(unanswered(&at, "GET", path, "", &session));
    assert_eq!(
        get("action=nothing&ticket=1")?.body,
        r#"{"status": 1, "message": "Unknown action"}"#
    );
    let path = "/sptest_action.cgi?action=stop&ticket=1";
    let reply = request(&at, "POST", path, "", Some(&session))?;
    assert_eq!(reply.body, r#"{"status": 0}"#);
    assert_eq!(
        get("ticket=1")?.body,
        r#"{"status": 1, "message": "Unknown action"}"#
    );
    let mut events = vec!["sptest:remote"; 3];
    events.extend(["sptest:status"; 6]);
    events.extend([
        "sptest:start",
        "sptest:status",
        "sptest:status",
        "sptest:start",
        "sptest:status",
    ]);
    events.extend(["sptest:stop", "sptest:status", "sptest:start"]);
    events.extend(["sptest:nothing", "sptest:stop", "sptest:None"]);
    assert_eq!(shared.device().events, events);
    Ok(())
}

// -- airView -----------------------------------------------------------------------------------

const AIRVIEW: &str = r#"
import json
from airos_simulator.data import airview_payload
for line in sys.stdin:
    print(json.dumps(airview_payload(*json.loads(line))))
"#;

/// Not a check: the simulator that the next test runs as a process.
#[test]
fn a_simulator_of_its_own() {
    simulator_of_its_own();
}

/// Matrix rows E01-REQ-32.8, 32.9 and 28, through the command line's `--airview-period`; the
/// control API moves the time of the last read.
#[test]
fn airview_reads_a_new_frame_each_period_and_repeats_it_meanwhile() -> R<()> {
    let frames = python(
        AIRVIEW,
        "[1, 5745, 20]\n[2, 5745, 20]\n[3, 5745, 20]\n[4, 5745, 20]\n",
    )?;
    let frames: Vec<&str> = frames.lines().collect();
    let ip = "127.0.0.194";
    let flags = ["--bind", ip, "--restart", "0", "--airview-period", "1000"];
    let process = Process::start(&format!("{ip}:{PORT}"), &flags, &[])?;
    let at = process.at.as_str();
    let session = login(at)?;
    let read = || request(at, "GET", "/airviewdata.cgi", "", Some(&session));
    let last_read = |seconds_ago: f64| -> R<()> {
        let body = json!({"set": {"airview_at": clock::now() - seconds_ago}});
        state_text(at, Some(&body.to_string())).map(|_| ())
    };
    last_read(1000.0)?;
    let first = read()?;
    let again = read()?;
    assert_eq!(
        first.header("Content-Type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(first.body, frames[0]);
    assert_eq!(again.bytes, first.bytes, "within the period: the same read");
    last_read(1000.0 - f64::from(MARGIN))?;
    assert_eq!(read()?.body, frames[0], "still within the period");
    last_read(1000.0)?;
    assert_eq!(read()?.body, frames[1]);
    last_read(1e6)?;
    assert_eq!(read()?.body, frames[2], "one step per read, however long");

    // the management radio has it: an empty body
    let provmode = |action: &str| {
        let form = format!("action={action}");
        request(at, "POST", "/api/provmode", &form, Some(&session))
    };
    last_read(1000.0)?;
    assert_eq!(provmode("start")?.body, r#"{"ok": true}"#);
    let empty = read()?;
    assert_eq!(
        (empty.body.as_str(), empty.header("Content-Type")),
        ("", Some("application/json; charset=utf-8"))
    );
    assert_eq!(provmode("stop")?.body, r#"{"ok": true}"#);
    assert_eq!(read()?.body, frames[3]);

    // airView off: the last read again, however long
    let form = writecfg_form(at, &session, &[("airview.status", "disabled")], false)?;
    let saved = request(at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    assert_eq!(saved.status, 200, "{}", saved.body);
    last_read(1e6)?;
    assert_eq!(read()?.body, frames[3]);
    assert_eq!(status_of(at, &session)?["services"]["airview"], 0);
    Ok(())
}

const AIRVIEW_CHANNELS: &str = r#"
import json
from airos_simulator.device import Device
d = Device(8, "ubnt", "ubnt", 8.0, 180)
d.airview_period = float("inf")
for line in sys.stdin:
    for key, value in zip(("radio.1.freq", "radio.1.chanbw"), json.loads(line)):
        d.running[key] = value
    d.airview_cache = None
    try:
        print(d.airview_data().decode())
    except Exception as e:
        print(json.dumps({"error": type(e).__name__}))
"#;

/// Its channel and width as `int()` reads them: the defaults, a bad one, and ints past `i64`.
#[test]
fn airview_reads_its_channel_as_the_pythons() -> R<()> {
    let huge = format!("1{}", "0".repeat(400));
    let cases = [
        ("", ""),
        ("5180", "40"),
        ("0", "80"),
        ("5745", "0"),
        ("x", "20"),
        ("5745", "20 MHz"),
        ("100000000000000000000", "20"),
        ("-100000000000000000000", "20"),
        ("5745", "100000000000000000000"),
        ("5745", "-100000000000000000000"),
        (&huge, "20"),
        ("5745", &huge),
    ];
    let mut dev = device("bridge")?;
    dev.airview_period = f64::INFINITY;
    let (mut input, mut ours) = (String::new(), Vec::new());
    for (freq, width) in cases {
        input.push_str(&format!("{}\n", json!([freq, width])));
        dev.running.insert("radio.1.freq".into(), freq.into());
        dev.running.insert("radio.1.chanbw".into(), width.into());
        dev.airview_cache = None;
        ours.push(match dev.airview_data() {
            Ok(bytes) => String::from_utf8(bytes).unwrap(),
            Err(e) => dumps(&json!({"error": e.split(':').next().unwrap()})),
        });
    }
    let output = python(AIRVIEW_CHANNELS, &input)?;
    assert_eq!(output.lines().count(), ours.len());
    for ((ours, theirs), case) in ours.iter().zip(output.lines()).zip(cases) {
        assert_eq!(ours, theirs, "{case:?}");
    }
    assert_eq!(dev.airview_frame, 0);
    Ok(())
}

// -- the site survey and the station kick ------------------------------------------------------

#[test]
fn the_survey_scans_then_completes_and_a_kicked_station_comes_back() -> R<()> {
    let (shared, address) = start(make("127.0.0.195"))?;
    let at = address.to_string();
    let session = login(&at)?;
    let script = "import json\nfrom airos_simulator.data import SURVEY_APS\n\
                  print(json.dumps(SURVEY_APS[:1]))\nprint(json.dumps(SURVEY_APS))\n";
    let aps = python(script, "")?;
    let aps: Vec<&str> = aps.lines().collect();
    let scanning = format!(r#"{{"scan_status": "scanning", "scan_data": {}}}"#, aps[0]);
    let completed = format!(r#"{{"scan_status": "completed", "scan_data": {}}}"#, aps[1]);
    let survey = |update: &str| {
        let path = format!("/survey.json.cgi?update={update}");
        request(&at, "GET", &path, "", Some(&session))
    };
    let scan = || shared.device().survey_until;
    let (first, a_second) = sets(|| survey(""), scan, 1.0)?;
    assert!(a_second, "{:?}", scan());
    assert_eq!(first.body, scanning);
    shared.device().survey_until = Some(later());
    assert_eq!(survey("last")?.body, scanning);
    shared.device().survey_until = Some(clock::now());
    assert_eq!(survey("last")?.body, completed);
    let reply = request(
        &at,
        "POST",
        "/survey.json.cgi?update=last",
        "",
        Some(&session),
    )?;
    assert_eq!(reply.body, completed);
    assert_eq!(survey("")?.body, scanning, "a new scan");

    let kick = |form: &str| request(&at, "POST", "/stakick.cgi", form, Some(&session));
    let invalid = r#"{"ok": false, "error": "Invalid request"}"#;
    for form in [
        "staid=68:D7:9A:11:22:33",
        "staif=ath0",
        "staif=ath0&staid=",
        "staif=ath1&staid=68:D7:9A:11:22:33",
    ] {
        assert_eq!(kick(form)?.body, invalid, "{form}");
    }
    let station = || -> R<i64> {
        let status = status_of(&at, &session)?;
        let count = status["wireless"]["count"].as_i64().unwrap();
        assert_eq!(
            status["wireless"]["sta"].as_array().unwrap().len() as i64,
            count
        );
        Ok(count)
    };
    const MAC: &str = "68:D7:9A:11:22:33";
    let away = || shared.device().kicked_until.get(MAC).copied();
    let back = |time: f64| shared.device().kicked_until.insert(MAC.to_owned(), time);
    assert_eq!(station()?, 1);
    for form in [
        "staif=ath0&staid=68:d7:9a:11:22:33",
        "staif=ath0&staid=ff:ff:ff:ff:ff:ff",
    ] {
        let (kicked, for_3_s) = sets(|| kick(form), away, 3.0)?;
        assert!(for_3_s, "{:?}", away());
        assert_eq!(kicked.body, r#"{"ok": true}"#);
        back(later());
        assert_eq!(station()?, 0);
        back(clock::now());
        assert_eq!(station()?, 1, "back once its time comes");
    }
    assert_eq!(kick("staif=ath0&staid=AA:BB")?.body, r#"{"ok": true}"#);
    assert_eq!(station()?, 1);
    assert_eq!(
        request(&at, "GET", "/stakick.cgi", "", Some(&session))?.status,
        404
    );
    let dev = shared.device();
    assert_eq!(
        dev.events,
        [
            "kick:68:D7:9A:11:22:33",
            "kick:FF:FF:FF:FF:FF:FF",
            "kick:AA:BB"
        ]
    );
    assert_eq!(dev.kicked_until.keys().collect::<Vec<_>>(), [MAC]);
    Ok(())
}

// -- the listings ------------------------------------------------------------------------------

const LISTINGS: &str = r#"
import json
from airos_simulator.device import Device
base = {m: dict(Device(8, "ubnt", "ubnt", 8.0, 180, m).running) for m in ("bridge", "router")}
d = Device(8, "ubnt", "ubnt", 8.0, 180)
def call(f):
    try:
        return f()
    except Exception as e:
        return {"error": type(e).__name__}
for line in sys.stdin:
    mode, lang, changes = json.loads(line)
    d.running, d.ui_lang = dict(base[mode]), lang
    for k, v in changes:
        if v is None:
            d.running.pop(k, None)
        else:
            d.running[k] = v
    print(json.dumps([call(d.firewall_listing), call(d.portfw_listing), call(d.leases)]))
"#;

type Changes = Vec<(String, Option<String>)>;

fn changes(pairs: &[(&str, &str)]) -> Changes {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v != "<del>").then(|| (*v).to_owned())))
        .collect()
}

/// Router mode with a firewall, port forwarding and DHCP, as the main page lists them.
const ROUTER_RULES: &[(&str, &str)] = &[
    ("iptables.sys.fw.status", "enabled"),
    (
        "iptables.1.cmd",
        "-A FIREWALL -i eth0 --protocol tcp --dport 22 -j DROP",
    ),
    ("iptables.1.status", "enabled"),
    (
        "iptables.2.cmd",
        "-A FIREWALL ! --src 10.0.0.0/8 --dst 192.168.1.5/32 --protocol udp --sport 1000:2000 \
         --dport ! 53 -j ACCEPT",
    ),
    (
        "iptables.3.cmd",
        "-A FIREWALL --protocol 1 -o ath0 -j REJECT",
    ),
    ("iptables.3.status", "disabled"),
    (
        "iptables.4.cmd",
        "-A FIREWALL -m ipp2p --protocol tcp -j DROP",
    ),
    ("iptables.5.cmd", "-A FIREWALL6 --protocol tcp -j DROP"),
    (
        "iptables.10.cmd",
        "-A FIREWALL --protocol 17 --src !10.1.1.1 -j DROP",
    ),
    (
        "iptables.6.cmd",
        "-A FIREWALL --protocol icmp -i ppp+ -j ACCEPT",
    ),
    (
        "iptables.7.cmd",
        "-A FIREWALL --protocol ip --dst 0.0.0.0/0",
    ),
    ("iptables.sys.portfw.status", "enabled"),
    ("iptables.sys.portfw.1.host", "192.168.1.50"),
    ("iptables.sys.portfw.1.port", "8080"),
    ("iptables.sys.portfw.1.dport", "80"),
    ("iptables.sys.portfw.1.proto", "tcp"),
    ("iptables.sys.portfw.1.devname", "eth0"),
    ("iptables.sys.portfw.2.host", "192.168.1.60"),
    ("iptables.sys.portfw.2.dport", "1000:2000"),
    ("iptables.sys.portfw.2.proto", "udp"),
    ("iptables.sys.portfw.2.src", "203.0.113.0/24"),
    ("iptables.sys.portfw.2.dst", "100.64.10.20"),
    ("iptables.sys.portfw.2.devname", "eth0"),
    ("iptables.sys.portfw.3.host", "192.168.1.70"),
    ("iptables.sys.portfw.3.status", "disabled"),
    ("iptables.sys.portfw.10.host", "192.168.1.80"),
    ("iptables.sys.portfw.10.port", ""),
    ("iptables.sys.portfw.4.host", ""),
    ("iptables.sys.portfw.4.port", "22"),
];

/// Bridge mode with ebtables' firewall, IPv6's on too.
const BRIDGE_RULES: &[(&str, &str)] = &[
    ("ebtables.sys.fw.status", "enabled"),
    ("ebtables.sys.fw6.status", "enabled"),
    (
        "ebtables.1.cmd",
        "-A FIREWALL -p 0x0800 -i eth0 --ip-src ! 10.0.0.1 --ip-protocol 6 --ip-dport 22 -j DROP",
    ),
    (
        "ebtables.2.cmd",
        "-A FIREWALL -p 0x86dd --ip6-dst 2001:db8::1 --ip6-protocol 58 -j ACCEPT",
    ),
    ("ebtables.3.cmd", "-A FIREWALL -p 0x0800 -m p2p -j DROP"),
    ("ebtables.4.cmd", "-A FIREWALL -p 0x0800 --p2p x"),
    ("ebtables.5.cmd", "-A FIREWALL6 -p 0x86dd -j DROP"),
    ("ebtables.6.cmd", "-A FIREWALL -p 0x8100 -o ath0"),
    (
        "ebtables.7.cmd",
        "-A FIREWALL -p 0x9999 --ip-sport 1:2 ! --ip-dport 5 --ip6-src x",
    ),
    ("ebtables.8.cmd", "-A FIREWALL -i eth0"),
    ("ebtables.9.cmd", "-A FIREWALL -p 0x0806 -j ACCEPT"),
    ("ebtables.9.status", "disabled"),
];

fn crafted() -> Vec<(&'static str, &'static str, Changes)> {
    let with = |base: &[(&str, &str)], more: &[(&str, &str)]| {
        let mut out = changes(base);
        out.extend(changes(more));
        out
    };
    vec![
        ("router", "en", changes(ROUTER_RULES)),
        ("router", "es", changes(&[])),
        ("router", "fr", changes(&[])),
        (
            "router",
            "en",
            with(ROUTER_RULES, &[("iptables.8.cmd", "-A FIREWALL -j DROP")]),
        ),
        (
            "router",
            "en",
            changes(&[
                ("iptables.sys.fw.status", "enabled"),
                ("iptables.01.cmd", "x"),
            ]),
        ),
        (
            "router",
            "en",
            changes(&[
                ("iptables.sys.fw.status", "enabled"),
                ("iptables.01.cmd", "-j DROP"),
                ("iptables.1.cmd", "--protocol 6 -j DROP"),
                ("iptables.\u{663}.cmd", "x"),
                ("iptables.3.cmd", "--protocol tcp\u{1c}--dport\u{a0}80"),
            ]),
        ),
        (
            "router",
            "en",
            with(ROUTER_RULES, &[("netconf.3.ip", "<del>")]),
        ),
        (
            "router",
            "en",
            with(ROUTER_RULES, &[("netconf.3.role", "<del>")]),
        ),
        (
            "router",
            "en",
            with(ROUTER_RULES, &[("iptables.sys.fw.status", "disabled")]),
        ),
        ("router", "en", changes(&[("dhcpd.status", "disabled")])),
        ("router", "en", changes(&[("dhcpd.1.start", "<del>")])),
        ("router", "en", changes(&[("dhcpd.1.start", "10.0.0.5")])),
        ("router", "en", changes(&[("dhcpd.1.start", "abc")])),
        ("router", "en", changes(&[("dhcpd.1.status", "disabled")])),
        ("router", "en", changes(&[("netmode", "soho")])),
        ("router", "en", changes(&[("netmode", "")])),
        ("bridge", "en", changes(BRIDGE_RULES)),
        (
            "bridge",
            "en",
            with(BRIDGE_RULES, &[("ebtables.sys.fw.status", "disabled")]),
        ),
        ("bridge", "en", changes(&[])),
        (
            "bridge",
            "en",
            changes(&[("netmode", "<del>"), ("dhcpd.1.devname", "br0")]),
        ),
        (
            "bridge",
            "es",
            changes(&[("iptables.sys.portfw.status", "enabled")]),
        ),
    ]
}

const TOKENS: [&str; 49] = [
    "-A",
    "FIREWALL",
    "FIREWALL6",
    "-p",
    "0x0800",
    "0x86dd",
    "0x8100",
    "0x0806",
    "0x1234",
    "!",
    "!",
    "-i",
    "eth0",
    "-o",
    "ath0",
    "--ip-src",
    "--ip-dst",
    "--ip6-src",
    "--ip6-dst",
    "--ip-protocol",
    "--ip6-protocol",
    "6",
    "17",
    "1",
    "58",
    "--ip-sport",
    "--ip-dport",
    "--ip6-dport",
    "--protocol",
    "--protocol",
    "tcp",
    "udp",
    "ip",
    "icmp",
    "--src",
    "--dst",
    "--sport",
    "--dport",
    "1000:2000",
    "53",
    "10.0.0.1/32",
    "!10.0.0.0/8",
    "-j",
    "ACCEPT",
    "DROP",
    "p2p",
    "ipp2p",
    "-m",
    "x",
];
const SEPARATORS: [&str; 9] = [
    " ", " ", " ", "  ", "\t", "\u{1c}", "\u{a0}", "\u{3000}", "\n",
];
const NUMBERS: [&str; 7] = ["1", "2", "3", "10", "01", "\u{663}", "0"];

fn pick<'a>(rng: &mut Rng, items: &[&'a str]) -> &'a str {
    items[rng.next(items.len())]
}

/// A configuration of random rules, port forwarding entries and DHCP settings.
fn generated(rng: &mut Rng) -> (&'static str, &'static str, Changes) {
    let mode = pick(rng, &["bridge", "router", "router"]);
    let lang = pick(rng, &["en", "es", "fr"]);
    let state = ["enabled", "enabled", "disabled", "<del>"];
    let mut out = Vec::new();
    for key in [
        "ebtables.sys.fw.status",
        "ebtables.sys.fw6.status",
        "iptables.sys.fw.status",
        "iptables.sys.portfw.status",
        "dhcpd.status",
        "dhcpd.1.status",
    ] {
        out.push((key.to_owned(), pick(rng, &state).to_owned()));
    }
    for _ in 0..rng.next(6) {
        let table = pick(rng, &["ebtables", "iptables"]);
        let n = pick(rng, &NUMBERS);
        let mut cmd = String::new();
        for _ in 0..rng.next(13) {
            cmd.push_str(pick(rng, &TOKENS));
            cmd.push_str(pick(rng, &SEPARATORS));
        }
        out.push((format!("{table}.{n}.cmd"), cmd));
        if rng.next(3) == 0 {
            out.push((format!("{table}.{n}.status"), pick(rng, &state).to_owned()));
        }
    }
    for _ in 0..rng.next(4) {
        let n = pick(rng, &["1", "2", "10", "02"]);
        let p = format!("iptables.sys.portfw.{n}.");
        let fields: [(&str, &[&str]); 8] = [
            ("host", &["<del>", "", "192.168.1.50", "10.0.0.9/32"]),
            ("proto", &["<del>", "", "tcp", "udp", "icmp"]),
            ("port", &["<del>", "", "8080", "1:2"]),
            ("dport", &["<del>", "", "80", "1000:2000"]),
            ("src", &["<del>", "", "0.0.0.0/0", "10.0.0.0/8", "!1.2.3.4"]),
            ("dst", &["<del>", "", "1.1.1.1/32"]),
            ("devname", &["<del>", "", "eth0"]),
            ("status", &["<del>", "enabled", "disabled"]),
        ];
        for (name, values) in fields {
            if name == "host" || rng.next(2) == 0 {
                out.push((format!("{p}{name}"), pick(rng, values).to_owned()));
            }
        }
    }
    let tweaks: [(&str, &[&str]); 5] = [
        ("netconf.3.ip", &["<del>", "", "192.168.7.1"]),
        ("netconf.3.role", &["<del>", "lan", "wan"]),
        ("netconf.1.role", &["lan", "wan"]),
        ("dhcpd.1.start", &["<del>", "", "10.1.2.3", "abc"]),
        ("netmode", &["<del>", "", "bridge", "router", "soho"]),
    ];
    for (key, values) in tweaks {
        if rng.next(4) == 0 {
            out.push((key.to_owned(), pick(rng, values).to_owned()));
        }
    }
    let out = out
        .into_iter()
        .map(|(k, v)| (k, (v != "<del>").then_some(v)))
        .collect();
    (mode, lang, out)
}

/// Matrix row E01-REQ-32.10, in-process: the listings of each configuration, byte for byte.
#[test]
fn the_listings_are_the_pythons_byte_for_byte() -> R<()> {
    let mut cases = crafted();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..600 {
        cases.push(generated(&mut rng));
    }
    let bases = [
        ("bridge", device("bridge")?.running),
        ("router", device("router")?.running),
    ];
    let mut dev = device("bridge")?;
    let (mut input, mut ours) = (String::new(), Vec::new());
    for (mode, lang, changes) in &cases {
        let pairs: Vec<Value> = changes.iter().map(|(k, v)| json!([k, v])).collect();
        input.push_str(&format!("{}\n", json!([mode, lang, pairs])));
        dev.running = bases.iter().find(|(m, _)| m == mode).unwrap().1.clone();
        dev.ui_lang = (*lang).to_owned();
        for (key, value) in changes {
            match value {
                Some(value) => {
                    dev.running.insert(key.clone(), value.clone());
                }
                None => {
                    dev.running.shift_remove(key);
                }
            }
        }
        ours.push(json!([
            outcome(dev.firewall_listing(), |text| json!(text)),
            outcome(dev.portfw_listing(), |text| json!(text)),
            dev.leases()
        ]));
    }
    let output = python(LISTINGS, &input)?;
    assert_eq!(output.lines().count(), ours.len());
    let mut errors = 0;
    for ((ours, theirs), case) in ours.iter().zip(output.lines()).zip(&cases) {
        assert_eq!(dumps(ours), theirs, "{case:?}");
        errors += usize::from(ours[0].get("error").is_some());
    }
    // (the generated rules reach both of the Python's raises, and lists too)
    assert!((50..cases.len() - 50).contains(&errors), "{errors}");
    Ok(())
}

const CONFIG_LISTINGS: &str = r#"
import json
from airos_simulator.cfgfile import parse_cfg
from airos_simulator.device import Device
d = Device(8, "ubnt", "ubnt", 8.0, 180)
d.running = parse_cfg(json.loads(sys.stdin.read()))
print(json.dumps(d.firewall_listing()))
print(json.dumps(d.portfw_listing()))
print(json.dumps(d.leases()))
"#;

/// Matrix row E01-REQ-32.10 over HTTP: router mode, then bridge mode with ebtables.
#[test]
fn the_listings_over_http_and_a_rule_the_python_cannot_list() -> R<()> {
    let mut m = make("127.0.0.196");
    m.mode = "router";
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let get = |path: &str| request(&at, "GET", path, "", Some(&session));
    let compare = || -> R<()> {
        let config = get("/getcfg.cgi")?.body;
        let output = python(CONFIG_LISTINGS, &json!(config).to_string())?;
        let lines: Vec<&str> = output.lines().collect();
        for (path, line) in [
            ("/api/firewall/user-rules", lines[0]),
            ("/api/firewall/port-forward", lines[1]),
        ] {
            let reply = get(path)?;
            assert_eq!(
                reply.header("Content-Type"),
                Some("text/plain; charset=utf-8")
            );
            assert_eq!(dumps(&json!(reply.body)), line, "{path}");
        }
        let leases = get("/api/dhcp-server/leases")?;
        assert_eq!(leases.header("Content-Type"), Some("application/json"));
        assert_eq!(leases.body, lines[2]);
        Ok(())
    };
    let off = get("/api/firewall/port-forward")?.body;
    assert_eq!(
        off,
        "Port forwarding is disabled, unable to show the port forwarding rules."
    );
    save(&shared, &at, &session, ROUTER_RULES)?;
    compare()?;
    assert!(get("/api/firewall/user-rules")?.body.contains("\n    0     0 DROP       tcp  --  eth0   *       0.0.0.0/0            0.0.0.0/0            tcp dpt:22\n"));
    assert!(get("/api/dhcp-server/leases")?.body.contains(
        "\"aaData\": [[\"00:15:6D:11:22:33\", \"192.168.1.98\", 3561, \"laptop-north\"]"
    ));

    // a router rule without --protocol: the Python's TypeError, no answer
    save(
        &shared,
        &at,
        &session,
        &[("iptables.20.cmd", "-A FIREWALL -j DROP")],
    )?;
    assert!(unanswered(
        &at,
        "GET",
        "/api/firewall/user-rules",
        "",
        &session
    ));
    assert_eq!(get("/api/firewall/port-forward")?.status, 200);

    let mut bridge = vec![("netmode", "bridge"), ("iptables.20.status", "disabled")];
    bridge.extend(BRIDGE_RULES);
    save(&shared, &at, &session, &bridge)?;
    compare()?;
    let rules = get("/api/firewall/user-rules")?.body;
    assert!(rules.starts_with(
        "Bridge table: filter\n\nBridge chain: FIREWALL, entries: 7, policy: RETURN\n\
         -p IPv6 -j FIREWALL6, pcnt = 0 -- bcnt = 0\n"
    ));
    assert_eq!(get("/api/dhcp-server/leases")?.body, r#"{"ok": true}"#);
    Ok(())
}

// -- PPPoE -------------------------------------------------------------------------------------

#[test]
fn pppoe_info_and_its_restart() -> R<()> {
    let mut m = make("127.0.0.197");
    m.mode = "router";
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let info = || request(&at, "GET", "/api/pppoe/info", "", Some(&session));
    assert_eq!(info()?.body, r#"{"error": "PPPoE is not enabled."}"#);
    let mut ppp = vec![
        ("ppp.status", "enabled"),
        ("ppp.1.status", "enabled"),
        ("ppp.1.devname", "eth0"),
        ("ppp.1.name", "customer"),
        ("ppp.1.password", "wrong"),
    ];
    save(&shared, &at, &session, &ppp)?;
    assert_eq!(info()?.body, r#"{"error": "Not connected"}"#);
    ppp.push(("ppp.1.password", "secret"));
    // it connects a second after the restart
    let connects = || Some(shared.device().ppp_up_at);
    let applied = || save(&shared, &at, &session, &ppp);
    let ((), a_second_later) = sets(applied, connects, RESTART + 1.0)?;
    assert!(a_second_later, "{:?}", connects());
    assert_eq!(info()?.body, r#"{"error": "Not connected"}"#);
    let session_of = |duration: i64| {
        dumps(
            &json!({"interfaces": [{"device": "ppp0", "name": "customer",
                                      "iplocal": "100.64.10.20", "ipremote": "100.64.0.1",
                                      "dns1": "100.64.0.53", "dns2": "100.64.0.54",
                                      "duration": duration, "in_bytes": 10677,
                                      "in_packets": 173, "out_bytes": 15628,
                                      "out_packets": 115}]}),
        )
    };
    let connected = || -> R<()> {
        shared.device().ppp_up_at = clock::now() - 100.0;
        let up = info()?;
        let duration = up.json()?["interfaces"][0]["duration"].as_i64().unwrap();
        let times = 100..100 + i64::from(MARGIN);
        assert!(times.contains(&duration), "{}", up.body);
        assert_eq!(up.body, session_of(duration));
        Ok(())
    };
    connected()?;
    let restart = || request(&at, "POST", "/api/pppoe/restart", "", Some(&session));
    let (restarting, a_second) = sets(restart, connects, 1.0)?;
    assert!(a_second, "{:?}", connects());
    assert_eq!(restarting.body, r#"{"ok": true}"#);
    shared.device().ppp_up_at = later();
    assert_eq!(info()?.body, r#"{"error": "Not connected"}"#);
    connected()?;
    let reply = request(&at, "GET", "/api/pppoe/restart", "", Some(&session))?;
    assert_eq!(reply.status, 404);
    assert_eq!(shared.device().events, ["saved", "saved", "pppoe-restart"]);
    Ok(())
}

// -- the country and UISP ----------------------------------------------------------------------

const REGDOMAINS: &str = r#"
import json
from airos_simulator.data import regdomain_v8
for line in sys.stdin:
    print(json.dumps({"data": regdomain_v8(json.loads(line))}))
"#;

/// Matrix row E01-REQ-32.11.
#[test]
fn the_country_and_uisp_as_the_pythons() -> R<()> {
    let (shared, address) = start(make("127.0.0.198"))?;
    let at = address.to_string();
    let session = login(&at)?;
    let get = |path: &str| request(&at, "GET", path, "", Some(&session));
    let post = |path: &str, form: &str| request(&at, "POST", path, form, Some(&session));
    let asked = [
        "840",
        "484",
        "724",
        "abc",
        "99999999999999999999",
        "0",
        " 840 ",
    ];
    let mut input: String = asked.iter().map(|cc| format!("{}\n", json!(cc))).collect();
    input.push_str("\"724\"\n");
    let output = python(REGDOMAINS, &input)?;
    let lines: Vec<&str> = output.lines().collect();
    for (cc, line) in asked.iter().zip(&lines) {
        let reply = get(&format!("/api/regdomain?cc={}", quote(cc)))?;
        assert_eq!(reply.body, *line, "{cc}");
    }
    assert_eq!(get("/api/regdomain")?.body, lines[1], "its own country");
    assert_eq!(get("/api/regdomain?cc=")?.body, lines[1]);

    let invalid = r#"{"error": "Invalid country code"}"#;
    for form in [
        "ccode=999",
        "",
        "ccode=",
        "ccode=abc",
        "ccode=99999999999999999999",
    ] {
        assert_eq!(
            post("/api/regdomain/country", form)?.body,
            invalid,
            "{form}"
        );
    }
    assert_eq!(
        post("/api/regdomain/country", "ccode=724")?.body,
        r#"{"ok": true}"#
    );
    restarted(&shared, &at, 1.0)?;
    let config = get("/getcfg.cgi")?.body;
    assert!(config.contains("\nradio.countrycode=724\n"));
    assert!(config.contains("\nradio.1.countrycode=724\n"));
    assert_eq!(get("/api/regdomain")?.body, lines[7]);

    let enable = |key: &str| post("/api/unms/enable", &format!("unms_key={}", quote(key)));
    assert_eq!(enable("")?.body, r#"{"ok": false, "error": "Invalid key"}"#);
    let uisp = "wss://uisp.example.com:443+abc+allowSelfSignedCertificate";
    assert_eq!(enable(uisp)?.body, r#"{"ok": true}"#);
    assert_eq!(
        dumps(&status_of(&at, &session)?["unms"]),
        r#"{"status": 2, "timestamp": "2026-11-08 10:00:00"}"#
    );
    let config = get("/getcfg.cgi")?.body;
    assert!(config.contains(&format!("\nunms.status=enabled\nunms.uri={uisp}\n")));
    assert_eq!(
        enable("wss://elsewhere.example:443+k")?.body,
        r#"{"ok": true}"#
    );
    assert_eq!(
        dumps(&status_of(&at, &session)?["unms"]),
        r#"{"status": 1}"#
    );
    assert_eq!(post("/api/unms/disable", "")?.body, r#"{"ok": true}"#);
    assert_eq!(
        dumps(&status_of(&at, &session)?["unms"]),
        r#"{"status": 0}"#
    );
    let config = get("/getcfg.cgi")?.body;
    assert!(config.contains("\nunms.status=disabled\nunms.uri=wss://elsewhere.example:443+k\n"));
    for path in [
        "/api/unms/enable",
        "/api/unms/disable",
        "/api/regdomain/country",
    ] {
        assert_eq!(get(path)?.status, 404, "{path}");
    }
    let dev = shared.device();
    assert_eq!(
        dev.events,
        ["country", "unms-enabled", "unms-enabled", "unms-disabled"]
    );
    for c in [&dev.saved, &dev.system, &dev.running] {
        assert_eq!(c["unms.status"], "disabled");
        assert_eq!(c["radio.countrycode"], "724");
    }
    Ok(())
}
