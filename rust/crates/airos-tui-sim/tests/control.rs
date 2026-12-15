//! The control API (C3; E01-REQ-43 to 43.5, 37, 44) and the passwords that simulators share
//! (E01-REQ-28): every field written and read back, as the Python's attribute is in JSON; a change's
//! parts in their order, and nothing of a wrong one made; the calls, against the Python's methods;
//! and what a control request leaves alone: the test mode, the journal, the log.
//!
//! What ends the process is checked on a process: the test `a_simulator_of_its_own` is one, when
//! another test runs it with its command line.

mod common;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::sleep;
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::control::Stop;
use airos_tui_sim::journal::Journal;
use airos_tui_sim::server::{Make, Shared};
use common::*;
use serde_json::{Value, json};

/// This suite's port, on addresses that the crate's other suites use with theirs.
const CONTROL_PORT: i64 = PORT + 9;

fn no_stop() -> Option<Stop> {
    Some(Box::new(|| ()))
}

/// A simulator of this process with the control API.
fn controlled(version: i64, bind: &str) -> R<(Arc<Shared>, String)> {
    let (shared, at) = start(Make {
        version,
        port: CONTROL_PORT,
        control: no_stop(),
        ..make(bind)
    })?;
    Ok((shared, at.to_string()))
}

/// A control request: its status and its JSON.
fn ask(at: &str, method: &str, path: &str, body: &str) -> R<(u16, Value)> {
    let reply = request(at, method, &format!("/__sim/{path}"), body, None)?;
    let json = reply.json()?;
    assert_eq!(reply.header("Content-Type"), Some("application/json"));
    Ok((reply.status, json))
}

fn done((status, value): (u16, Value)) -> R<Value> {
    match status {
        200 => Ok(value),
        _ => Err(format!("{status}: {value}")),
    }
}

fn state(at: &str) -> R<Value> {
    done(ask(at, "GET", "state", "")?)
}

fn change(at: &str, body: &Value) -> R<Value> {
    done(ask(at, "POST", "state", &body.to_string())?)
}

fn call(at: &str, name: &str, args: &Value) -> R<Value> {
    let body = json!({"name": name, "args": args}).to_string();
    let answer = done(ask(at, "POST", "call", &body)?)?;
    let only = answer.as_object().is_some_and(|map| map.len() == 1);
    answer
        .get("result")
        .filter(|_| only)
        .cloned()
        .ok_or_else(|| format!("no result: {answer}"))
}

/// A state without the time it was read at.
fn still(mut state: Value) -> Value {
    if let Some(fields) = state.as_object_mut() {
        fields.shift_remove("now");
    }
    state
}

/// C3's writable fields, each with values for an airOS 8 device.
fn writable() -> Vec<(&'static str, Vec<Value>)> {
    let cfg = json!({"z": "1", "a": "ñ \"x\"\n", "$int": "5", "": ""});
    let time = || vec![json!(1765000000.25), json!(0.0), json!(null)];
    let on = || vec![json!(true), json!(false)];
    let text = || vec![json!("a ñ 🙂"), json!("")];
    let float = || vec![json!(2.5), json!(0.0), json!(1e6)];
    let int = || vec![json!(3), json!(-1), json!(0)];
    let or_null = |mut values: Vec<Value>| {
        values.push(json!(null));
        values
    };
    vec![
        ("user", text()),
        ("password", or_null(text())),
        ("pw_hash", text()),
        ("restart", float()),
        ("test_secs", int()),
        ("ip_follow", on()),
        ("follow", on()),
        ("web_follow", on()),
        ("dhcp_ip", text()),
        (
            "running",
            vec![cfg.clone(), json!({"$int": "5"}), json!({})],
        ),
        ("saved", vec![cfg.clone()]),
        ("system", vec![cfg.clone()]),
        ("modified", on()),
        (
            "sessions",
            vec![
                json!({"b": {"csrf": "t"}, "a": {"csrf": "u"}}),
                json!({"c": {"auth": true, "token": "v"}}),
                json!({}),
            ],
        ),
        ("down_until", float()),
        ("wizard", on()),
        ("setup_pending", on()),
        ("factory_password", on()),
        (
            "setup_before_backup",
            vec![json!([true, false]), json!(null)],
        ),
        ("survey_until", time()),
        ("backup_loaded", on()),
        ("fw_version", text()),
        ("fw_pending", or_null(text())),
        ("fw_third_party", on()),
        ("fw_available", or_null(text())),
        ("fw_check_error", on()),
        ("fw_download_seconds", float()),
        ("fw_download_started", time()),
        ("flash_delay", float()),
        ("emerg_reason", int()),
        ("provmode_until", time()),
        ("pings", int()),
        (
            "speedtest",
            vec![
                json!({"ticket": 7, "start": 1765000000.5, "duration": 10, "direction": "dx"}),
                json!(null),
            ],
        ),
        ("speedtest_speedup", float()),
        ("airview_period", float()),
        ("airview_frame", int()),
        ("airview_at", float()),
        ("on_vlan", on()),
        ("radio_caps", int()),
        ("unms_state", int()),
        (
            "kicked_until",
            vec![json!({"68:D7:9A:11:22:33": 1765000000.5}), json!({})],
        ),
        ("test_until", time()),
        ("boot", float()),
        ("events", vec![json!(["reboot", "a ñ"]), json!([])]),
        ("ui_lang", text()),
        ("ppp_up_at", float()),
        ("prev_running", or_null(vec![cfg])),
        ("running_cfg_at", float()),
    ]
}

#[test]
fn every_field_is_the_pythons_attribute_in_json() -> R<()> {
    const DEVICES: &str = r#"
import json
from airos_simulator.device import Device
from airos_simulator.data import BOARD
for line in sys.stdin:
    version, at, names = json.loads(line)
    d = Device(version, "ubnt", "ubnt", 0.4, 180)
    d.at = tuple(at)
    d.wizard = version == 8                       # (as make_server leaves it)
    print(json.dumps({**{name: getattr(d, name) for name in names}, "board": BOARD[version]}))
"#;
    for (version, bind) in [(8, "127.0.0.160"), (6, "127.0.0.161")] {
        let (_, at) = controlled(version, bind)?;
        let before = clock::now();
        let mut ours = state(&at)?;
        let fields = ours.as_object().ok_or("no state")?;
        let found: Vec<&str> = fields.keys().map(String::as_str).collect();
        let writable = writable();
        let named = writable.iter().map(|(name, _)| *name);
        let named = ["version", "at", "now"].into_iter().chain(named);
        assert_eq!(found, named.chain(["board"]).collect::<Vec<_>>());
        let now = ours["now"].as_f64().ok_or("no now")?;
        assert!(before <= now && now <= clock::now());

        let own = |name: &&str| !matches!(*name, "now" | "board");
        let names: Vec<&str> = found.into_iter().filter(own).collect();
        let line = json!([version, [bind, CONTROL_PORT], names]).to_string();
        let mut theirs: Value =
            serde_json::from_str(&python(DEVICES, &line)?).map_err(|e| e.to_string())?;
        for side in [&mut ours, &mut theirs] {
            for clocked in ["boot", "airview_at", "ppp_up_at"] {
                assert!(side[clocked].is_f64(), "{clocked}");
                side[clocked] = json!(0.0);
            }
        }
        assert_eq!(still(ours), theirs);
    }
    Ok(())
}

#[test]
fn each_field_takes_its_values_and_no_other_field_changes() -> R<()> {
    let (_, at) = controlled(8, "127.0.0.162")?;
    let mut expected = still(state(&at)?);
    for (name, values) in writable() {
        for value in values {
            expected[name] = value.clone();
            let after = change(&at, &json!({"set": {name: value}}))?;
            assert_eq!(still(after), expected, "{name}");
        }
    }
    assert_eq!(still(state(&at)?), expected);
    // the order of a configuration is the request's
    change(
        &at,
        &json!({"set": {"saved": {"z": "1", "a": "2", "m": "3"}}}),
    )?;
    let keys = |state: &Value| -> Option<Vec<String>> {
        Some(state["saved"].as_object()?.keys().cloned().collect())
    };
    assert_eq!(keys(&state(&at)?).ok_or("no saved")?, ["z", "a", "m"]);
    let after = change(
        &at,
        &json!({"cfg": {"saved": {"z": null, "a": "4", "b": "5"}}}),
    )?;
    assert_eq!(keys(&after).ok_or("no saved")?, ["a", "m", "b"]);
    assert_eq!(after["saved"], json!({"a": "4", "m": "3", "b": "5"}));
    // a float field takes an integer, as the Python's attributes do
    let after = change(&at, &json!({"set": {"airview_period": 0, "test_until": 5}}))?;
    assert_eq!(after["airview_period"], json!(0.0));
    assert_eq!(after["test_until"], json!(5.0));
    Ok(())
}

#[test]
fn a_change_makes_its_parts_in_their_order() -> R<()> {
    let (_, at) = controlled(8, "127.0.0.163")?;
    // (written in another order: the contract's counts)
    let after = change(
        &at,
        &json!({
            "events": {"append": ["c", "d"]},
            "sessions": {"delete": ["x", "nobody"]},
            "set": {"system": {"set": "1"}, "events": ["a", "b"],
                    "sessions": {"x": {"csrf": "1"}, "y": {"csrf": "2"}}},
            "cfg": {"running": {"one": null, "nothing": null, "three": "3"}, "system": {"cfg": "1"}},
            "replace": {"running": {"one": "1", "two": "2"}, "saved": {}},
        }),
    )?;
    assert_eq!(after["running"], json!({"two": "2", "three": "3"}));
    assert_eq!(after["saved"], json!({}));
    assert_eq!(after["system"], json!({"set": "1"}));
    assert_eq!(after["events"], json!(["a", "b", "c", "d"]));
    assert_eq!(after["sessions"], json!({"y": {"csrf": "2"}}));
    let after = change(
        &at,
        &json!({"events": {"append": ["e"], "clear": true}, "sessions": {"clear": true}}),
    )?;
    assert_eq!(after["events"], json!(["e"]));
    assert_eq!(after["sessions"], json!({}));
    assert_eq!(still(change(&at, &json!({}))?), still(after));
    Ok(())
}

#[test]
fn a_wrong_request_changes_nothing() -> R<()> {
    let (_, at) = controlled(8, "127.0.0.164")?;
    let before = still(state(&at)?);
    let good = json!({"events": {"append": ["made"]}, "set": {"user": "made"},
                      "cfg": {"running": {"made": "1"}}, "replace": {"saved": {}}});
    let mut wrong: Vec<(Value, &str)> = vec![
        (json!({"unknown": {}}), "the body: unknown \"unknown\""),
        (
            json!({"set": {"nope": 1}}),
            "unknown field \"nope\"", // (a name that C3 does not have)
        ),
        (
            json!({"set": {"airview_cache": null}}),
            "unknown field \"airview_cache\"",
        ),
        (json!({"set": {"version": 6}}), "version: it is read only"),
        (
            json!({"set": {"at": ["127.0.0.1", 1]}}),
            "at: it is read only",
        ),
        (json!({"set": {"now": 1.0}}), "now: it is read only"),
        (json!({"set": {"user": null}}), "user: a text is needed"),
        (
            json!({"set": {"password": 1}}),
            "password: a text or null is needed",
        ),
        (
            json!({"set": {"restart": "1"}}),
            "restart: a number is needed",
        ),
        (
            json!({"set": {"restart": null}}),
            "restart: a number is needed",
        ),
        (
            json!({"set": {"pings": 1.5}}),
            "pings: a 64-bit integer is needed",
        ),
        (
            json!({"set": {"pings": true}}),
            "pings: a 64-bit integer is needed",
        ),
        (
            json!({"set": {"modified": 1}}),
            "modified: a boolean is needed",
        ),
        (
            json!({"set": {"board": {"x": 1}}}),
            "board: an object (each value, a text) is needed",
        ),
        (
            json!({"set": {"setup_before_backup": [true]}}),
            "setup_before_backup: a list of two booleans or null is needed",
        ),
        (
            json!({"set": {"speedtest": {"ticket": 1}}}),
            "speedtest: an object with ticket, start, duration and direction or null is needed",
        ),
        (
            json!({"cfg": {"flash": {}}}),
            "unknown configuration \"flash\"",
        ),
        (
            json!({"cfg": {"system": {"a": 1}}}),
            "system: an object (each value, a text or null) is needed",
        ),
        (
            json!({"replace": {"system": {"a": null}}}),
            "system: an object (each value, a text) is needed",
        ),
        (
            json!({"events": {"remove": ["a"]}}),
            "events: unknown \"remove\"",
        ),
        (
            json!({"events": {"append": "a"}}),
            "append: a list (each item, a text) is needed",
        ),
        (
            json!({"sessions": {"clear": 1}}),
            "clear: a boolean is needed",
        ),
        (
            json!({"sim_passwords": {"h": null}}),
            "sim_passwords: an object (each value, a text) is needed",
        ),
        (json!({"set": []}), "set: an object is needed"),
    ];
    for (body, _) in &mut wrong {
        let parts = body.as_object_mut().ok_or("no parts")?;
        for (part, value) in good.as_object().ok_or("no parts")? {
            match parts.get_mut(part) {
                None => {
                    parts.insert(part.clone(), value.clone());
                }
                Some(Value::Object(mine)) => {
                    for (key, value) in value.as_object().ok_or("no part")? {
                        mine.entry(key.clone()).or_insert(value.clone());
                    }
                }
                Some(_) => {}
            }
        }
    }
    let sent: Vec<(String, &str)> = wrong.iter().map(|(b, e)| (b.to_string(), *e)).collect();
    for (body, error) in sent.iter().map(|(b, e)| (b.as_str(), *e)).chain([
        ("[]", "the body: an object is needed"),
        ("", "the body: EOF while parsing a value at line 1 column 0"),
    ]) {
        let answer = ask(&at, "POST", "state", body)?;
        assert_eq!(answer, (400, json!({"error": error})), "{body}");
        assert_eq!(still(state(&at)?), before, "{body}");
    }
    for (name, args, error) in [
        ("nope", json!([]), "unknown call \"nope\""),
        ("reboot", json!([]), "unknown call \"reboot\""), // (a method that C3 does not have)
        ("tick", json!([1]), "tick: other arguments"),
        ("tick", json!({}), "args: a list is needed"),
        ("set_password", json!([]), "set_password: other arguments"),
        ("set_password", json!([1]), "set_password: other arguments"),
        (
            "serve_discovery",
            json!(["127.0.0.164", "1"]),
            "serve_discovery: other arguments",
        ),
    ] {
        let body = json!({"name": name, "args": args}).to_string();
        let answer = ask(&at, "POST", "call", &body)?;
        assert_eq!(answer, (400, json!({"error": error})));
    }
    for (method, path) in [
        ("GET", "call"),
        ("GET", "stop"),
        ("GET", ""),
        ("POST", "nope"),
        ("POST", "state/"),
    ] {
        let error = format!("no {method} /__sim/{path}");
        let answer = ask(&at, method, path, "{}")?;
        assert_eq!(answer, (404, json!({"error": error})));
    }
    assert_eq!(still(state(&at)?), before);
    Ok(())
}

/// The answers of the Python's methods (`name`, `args`) on a device with these fields, one after
/// another; bytes as C3 writes them.
fn python_calls(version: i64, fields: &Value, calls: &[(&str, Value)]) -> R<Vec<Value>> {
    const CALLS: &str = r#"
import json
from airos_simulator.device import Device
version, fields, calls = json.load(sys.stdin)
d = Device(version, "ubnt", "ubnt", 0.4, 180)
for name, value in fields.items():
    setattr(d, name, tuple(value) if name == "at" else value)
for name, args in calls:
    result = getattr(d, name)(*args)
    print(json.dumps({"$hex": result.hex()} if isinstance(result, bytes) else result))
"#;
    python(CALLS, &json!([version, fields, calls]).to_string())?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|e| e.to_string()))
        .collect()
}

#[test]
fn the_calls_answer_as_the_pythons_methods() -> R<()> {
    // what fills each listing: the rules of a router, or of a bridge, and more than one address
    let router = json!({
        "iptables.sys.fw.status": "enabled", "iptables.1.status": "enabled",
        "iptables.1.cmd": "-A FIREWALL --protocol tcp --src 10.0.0.1/32 ! --dport 80 -j ACCEPT",
        "iptables.sys.portfw.status": "enabled", "iptables.sys.portfw.1.status": "enabled",
        "iptables.sys.portfw.1.host": "192.168.1.9", "iptables.sys.portfw.1.port": "80",
        "iptables.sys.portfw.1.dport": "8080", "iptables.sys.portfw.1.proto": "tcp",
        "netmode": "router", "dhcpd.status": "enabled", "dhcpd.1.status": "enabled",
        "dhcpd.1.devname": "eth0", "netconf.1.role": "lan", "netconf.2.role": "wan"});
    let bridge = json!({
        "ebtables.sys.fw.status": "enabled", "ebtables.sys.fw6.status": "enabled",
        "ebtables.1.status": "enabled",
        "ebtables.1.cmd": "-A FIREWALL -p 0x0800 --ip-src ! 10.0.0.1 --ip-protocol 6 -j DROP"});
    for (version, bind) in [(8, "127.0.0.165"), (6, "127.0.0.166")] {
        let (shared, at) = controlled(version, bind)?;
        for (cfg, power) in [(&router, "99"), (&bridge, "5"), (&json!({}), "20")] {
            let mut set = json!({"airview_period": 0, "airview_frame": 4, "ui_lang": "es",
                                 "ip_follow": true});
            let extra = json!({"radio.1.txpower": power});
            let now = change(
                &at,
                &json!({"set": set, "cfg": {"running": cfg, "saved": extra}}),
            )?;
            for field in ["running", "saved", "system", "at"] {
                set[field] = now[field].clone();
            }
            let calls = [
                "firewall_listing",
                "portfw_listing",
                "reachable_ips",
                "effective_power",
                "endpoints",
                "leases",
                "airview_data",
                "airview_data",
                "tick",
            ]
            .map(|name| (name, json!([])));
            let theirs = python_calls(version, &set, &calls)?;
            let read_before = now["airview_frame"].clone();
            for ((name, args), theirs) in calls.iter().zip(&theirs) {
                assert_eq!(&call(&at, name, args)?, theirs, "{version} {name}");
            }
            assert_ne!(state(&at)?["airview_frame"], read_before);
        }
        // the password, with its hash in every configuration
        let calls = [("set_password", json!(["north-tower-ñ"]))];
        assert_eq!(call(&at, calls[0].0, &calls[0].1)?, json!(null));
        assert_eq!(python_calls(version, &json!({}), &calls)?, [json!(null)]);
        let after = state(&at)?;
        assert_eq!(after["password"], json!("north-tower-ñ"));
        for cfg in ["running", "saved", "system"] {
            assert_eq!(after[cfg]["users.1.password"], after["pw_hash"]);
        }
        // what the clock changes: the method's own answer, just before or just after
        let same = |name: &str, own: &dyn Fn() -> R<Value>| -> R<()> {
            let (before, ours, after) = (own()?, call(&at, name, &json!([]))?, own()?);
            assert!(ours == before || ours == after, "{name}: {ours}");
            Ok(())
        };
        same("discovery_reply", &|| {
            Ok(json!({"$hex": hex(&shared.device().discovery_reply()?)}))
        })?;
        same("backup_file", &|| Ok(json!(shared.device().backup_file()?)))?;
        let status = call(&at, "status", &json!([]))?;
        let own = shared.device().status()?;
        for part in ["wireless", "host"] {
            let keys = |status: &Value| -> Option<Vec<String>> {
                Some(status[part].as_object()?.keys().cloned().collect())
            };
            assert_eq!(keys(&status).ok_or("no status")?, keys(&own).unwrap());
        }
        assert_eq!(status["host"]["hostname"], own["host"]["hostname"]);
        // a method that raises
        change(&at, &json!({"cfg": {"running": {"radio.1.txpower": "x"}}}))?;
        let body = json!({"name": "effective_power"}).to_string();
        let (status, answer) = ask(&at, "POST", "call", &body)?;
        assert_eq!(status, 500);
        let error = "ValueError: invalid literal for int() with base 10: 'x'";
        assert_eq!(answer, json!({"error": error}));
    }
    Ok(())
}

#[test]
fn serve_discovery_answers_there_too() -> R<()> {
    let bind = "127.0.0.167";
    let (shared, at) = controlled(8, bind)?;
    let listening = call(&at, "serve_discovery", &json!([bind, 0]))?;
    let port = listening[1].as_u64().ok_or("no port")? as u16;
    assert_eq!(listening[0], json!(bind));
    let client = UdpSocket::bind((bind, 0)).map_err(|e| e.to_string())?;
    client
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    client
        .send_to(&[1, 0, 0, 0], (bind, port))
        .map_err(|e| e.to_string())?;
    let mut reply = [0; 2048];
    let size = client.recv(&mut reply).map_err(|e| e.to_string())?;
    assert_eq!(size, shared.device().discovery_reply()?.len());
    // INV-3: nothing outside 127.0.0.0/8; and a port already taken
    for (bind, port) in [("0.0.0.0", 0), ("10.0.0.1", 0), (bind, port)] {
        let body = json!({"name": "serve_discovery", "args": [bind, port]}).to_string();
        assert_eq!(ask(&at, "POST", "call", &body)?.0, 500, "{bind}:{port}");
    }
    Ok(())
}

#[test]
fn a_control_request_leaves_the_test_mode_and_waits_for_the_lock() -> R<()> {
    let (shared, at) = controlled(8, "127.0.0.168")?;
    // over, and nothing has ticked it
    change(
        &at,
        &json!({"set": {"test_until": 1.0}, "cfg": {"running": {"a": "test"}}}),
    )?;
    let now = state(&at)?;
    assert_eq!(
        (&now["test_until"], &now["events"], &now["running"]["a"]),
        (&json!(1.0), &json!([]), &json!("test"))
    );
    assert_eq!(call(&at, "effective_power", &json!([]))?, json!(20));
    assert_eq!(state(&at)?["test_until"], json!(1.0));
    // the call that ticks it does: the device restarts, and the control API still answers
    change(&at, &json!({"set": {"restart": 3600}}))?;
    assert_eq!(call(&at, "tick", &json!([]))?, json!(null));
    let now = state(&at)?;
    assert_eq!(
        (&now["test_until"], &now["events"], &now["running"]["a"]),
        (&json!(null), &json!(["test-expired"]), &json!(null))
    );
    assert!(silent(&at));
    assert_eq!(
        change(&at, &json!({"set": {"down_until": 0}}))?["down_until"],
        json!(0.0)
    );
    assert!(!silent(&at));

    let held = shared.device();
    let mut stream = TcpStream::connect(&at).map_err(|e| e.to_string())?;
    stream
        .write_all(b"GET /__sim/state HTTP/1.1\r\n\r\n")
        .map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|e| e.to_string())?;
    assert!(
        stream.read(&mut [0; 1]).is_err(),
        "answered without the lock"
    );
    drop(held);
    stream.set_read_timeout(None).map_err(|e| e.to_string())?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).map_err(|e| e.to_string())?;
    assert_eq!(parse(&answer)?.status, 200);
    Ok(())
}

#[test]
fn the_board_is_each_devices_own() -> R<()> {
    let (_, at) = controlled(8, "127.0.0.169")?;
    let (_, other) = controlled(8, "127.0.0.170")?;
    let before = state(&at)?["board"].clone();
    let written = json!({"radio.1.ieee_modes": "15", "board.name": "Other", "new": "1"});
    let after = change(&at, &json!({"set": {"board": written}}))?["board"].clone();
    let mut expected = before.clone();
    for (key, value) in written.as_object().ok_or("no board")? {
        expected[key] = value.clone();
    }
    assert_eq!(after, expected);
    let order = |board: &Value| -> Option<Vec<String>> {
        Some(board.as_object()?.keys().cloned().collect())
    };
    let mut keys = order(&before).ok_or("no board")?;
    keys.push("new".to_owned());
    assert_eq!(order(&after).ok_or("no board")?, keys);
    assert_eq!(state(&other)?["board"], before);
    let info = request(&at, "GET", "/api/info/public", "", None)?.json()?;
    assert_eq!(info["product_name"], json!("Other"));
    let form = "username=ubnt&password=ubnt";
    let login = request(&at, "POST", "/api/auth", form, None)?.json()?;
    let lines = login["boardinfo"].as_str().ok_or("no boardinfo")?;
    assert!(lines.contains("radio.1.ieee_modes=15\n") && lines.ends_with("new=1\n"));
    // a dual-band board in "auto": the country sets its mode
    change(
        &at,
        &json!({"cfg": {"system": {"radio.1.ieee_mode": "auto"}}}),
    )?;
    let session = common::login(&at)?;
    let path = "/api/regdomain/country";
    request(&at, "POST", path, "ccode=840", Some(&session))?;
    let now = state(&at)?;
    assert_eq!(
        (
            &now["saved"]["radio.1.ieee_mode"],
            &now["saved"]["radio.countrycode"]
        ),
        (&json!("11acvht80"), &json!("840"))
    );
    Ok(())
}

#[test]
fn control_requests_are_not_journaled_and_without_the_flag_it_is_a_path_as_any_other() -> R<()> {
    let dir = scratch("control")?;
    let journal = |name: &str| Journal::create(&dir.join(name)).map_err(|e| e.to_string());
    let (_, at) = start(Make {
        port: CONTROL_PORT,
        control: no_stop(),
        journal: Some(journal("with")?),
        ..make("127.0.0.171")
    })?;
    let at = at.to_string();
    state(&at)?;
    change(&at, &json!({"events": {"append": ["x"]}}))?;
    call(&at, "tick", &json!([]))?;
    assert_eq!(ask(&at, "GET", "nope", "")?.0, 404);
    request(&at, "GET", "/", "", None)?;
    state(&at)?;
    request(&at, "GET", "/poll.cgi", "", None)?; // (its line comes after any of the others')
    let lines = wait_lines(&dir.join("with"), 2)?;
    let paths: Vec<&Value> = lines.iter().map(|line| &line["path"]).collect();
    assert_eq!(paths, [&json!("/"), &json!("/poll.cgi")]);

    let (_, at) = start(Make {
        port: CONTROL_PORT,
        journal: Some(journal("without")?),
        ..make("127.0.0.172")
    })?;
    let at = at.to_string();
    let reply = request(&at, "GET", "/__sim/state", "", None)?;
    let unknown = request(&at, "GET", "/unknown", "", None)?;
    assert_eq!((reply.status, &reply.body), (403, &unknown.body));
    let session = login(&at)?;
    for path in ["/__sim/state", "/__sim/stop", "/unknown"] {
        let reply = request(&at, "POST", path, "", Some(&session))?;
        assert_eq!((reply.status, reply.body.as_str()), (404, "not found"));
    }
    let lines = wait_lines(&dir.join("without"), 6)?;
    let paths: Vec<&Value> = lines.iter().map(|line| &line["path"]).collect();
    assert_eq!(paths[0], &json!("/__sim/state"));
    assert_eq!(
        (paths[3], paths[4]),
        (&json!("/__sim/state"), &json!("/__sim/stop"))
    );
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())
}

#[test]
fn it_answers_where_the_device_no_longer_is_and_at_each_of_its_addresses() -> R<()> {
    let (old, new) = ("127.0.0.173", "127.0.0.174");
    let stops = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&stops);
    let (_, first) = start(Make {
        port: CONTROL_PORT,
        mgmt_ip: Some(old),
        control: Some(Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        })),
        restart: 0.0,
        ..make("127.0.0.1")
    })?;
    let first = first.to_string();
    // its saved address is another one: the test mode over, it goes there
    let mlan = state(&first)?["running"]
        .as_object()
        .and_then(|cfg| cfg.iter().find(|(_, v)| *v == old).map(|(k, _)| k.clone()))
        .ok_or("no address")?;
    change(
        &first,
        &json!({"set": {"test_until": 1}, "cfg": {"saved": {mlan: new}}}),
    )?;
    call(&first, "tick", &json!([]))?;
    let second = format!("{new}:{CONTROL_PORT}");
    assert!(silent(&first) && !silent(&second));
    let ips = json!([new]);
    assert_eq!(call(&first, "reachable_ips", &json!([]))?, ips);
    assert_eq!(call(&second, "reachable_ips", &json!([]))?, ips);
    // the stop answers first
    assert_eq!(done(ask(&first, "POST", "stop", "")?)?, json!({"ok": true}));
    for _ in 0..1000 {
        if stops.load(Ordering::SeqCst) == 1 {
            return Ok(());
        }
        sleep(Duration::from_millis(5));
    }
    Err("it did not stop".to_owned())
}

// -- on processes ----------------------------------------------------------------------------

/// The environment variable that makes `a_simulator_of_its_own` one: its command line, an argument
/// per line.
const COMMAND_LINE: &str = "AIROS_TUI_SIM_COMMAND_LINE";

/// Not a check: the simulator that the tests below run as a process.
#[test]
fn a_simulator_of_its_own() {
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
struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    at: String,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Process {
    /// `airos-tui-simulator --control --bind IP --port CONTROL_PORT FLAGS`, once it answers.
    fn start(ip: &str, flags: &[&str]) -> R<Process> {
        let port = CONTROL_PORT.to_string();
        let mut args = vec!["--control", "--bind", ip, "--port", &port, "--restart", "0"];
        args.extend(flags);
        let this = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = Command::new(this)
            .args(["--exact", "a_simulator_of_its_own", "--nocapture"])
            .env(COMMAND_LINE, args.join("\n"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let stdin = child.stdin.take();
        let at = format!("{ip}:{CONTROL_PORT}");
        let mut process = Process { child, stdin, at };
        for _ in 0..1200 {
            if state(&process.at).is_ok() {
                return Ok(process);
            }
            if let Ok(Some(status)) = process.child.try_wait() {
                return Err(format!("it ended with {status}"));
            }
            sleep(Duration::from_millis(25));
        }
        Err(format!("no simulator answers at {}", process.at))
    }

    /// Its exit code, once it has ended by itself, and its standard error.
    fn ended(mut self) -> R<(Option<i32>, String)> {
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

#[test]
fn it_ends_when_asked_to_and_when_its_standard_input_does() -> R<()> {
    let ip = "127.0.0.175";
    for stop in [true, false] {
        let mut process = Process::start(ip, &["-v"])?;
        request(&process.at, "GET", "/poll.cgi", "", None)?;
        change(&process.at, &json!({"events": {"clear": true}}))?;
        if stop {
            assert_eq!(
                ask(&process.at, "POST", "stop", "")?,
                (200, json!({"ok": true}))
            );
        } else {
            drop(process.stdin.take());
        }
        // its log has the web's request, and none of the control API's
        let (code, log) = process.ended()?;
        assert_eq!(code, Some(0));
        assert_eq!(log, "[sim] \"GET /poll.cgi HTTP/1.1\" 200 -\n");
        let free = TcpListener::bind((ip, CONTROL_PORT as u16));
        assert!(free.is_ok(), "{free:?}");
    }
    Ok(())
}

/// Applies on the device at `at` a backup whose administrator's password hash is `hash`.
fn apply_backup(at: &str, session: &Session, hash: &str) -> R<Value> {
    let backup: String = state(at)?["system"]
        .as_object()
        .ok_or("no configuration")?
        .iter()
        .map(|(k, v)| match (k.as_str(), v.as_str()) {
            ("users.1.password", _) => format!("{k}={hash}\n"),
            (_, v) => format!("{k}={}\n", v.unwrap_or_default()),
        })
        .collect();
    upload(at, "/cfgupl.cgi", "cfgfile", backup.as_bytes(), session)?;
    let now = state(at)?;
    if now["backup_loaded"] != json!(true) {
        return Err(format!("the backup was not loaded: {}", now["events"]));
    }
    request(at, "POST", "/apply.cgi", "", Some(session))?;
    state(at)
}

fn lines(path: &Path) -> R<Vec<String>> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(text.lines().map(str::to_owned).collect())
}

#[test]
fn simulators_share_the_passwords_behind_their_hashes() -> R<()> {
    let dir = scratch("passwords")?;
    let path = dir.join("passwords");
    let file = path.to_str().ok_or("no path")?;
    let shared = ["--sim-passwords", file];
    std::fs::write(&path, "").map_err(|e| e.to_string())?; // (whoever runs the tests makes it)

    // one that makes three hashes, and is gone when they are needed
    let mut gone = Process::start(
        "127.0.0.176",
        &["--sim-passwords", file, "--password", "Torre\tñ 9"],
    )?;
    let mode = std::fs::metadata(&path).map_err(|e| e.to_string())?;
    assert_eq!(mode.permissions().mode() & 0o777, 0o600);
    let first = state(&gone.at)?["pw_hash"].clone();
    let first = first.as_str().ok_or("no hash")?;
    call(&gone.at, "set_password", &json!(["second"]))?;
    let second = state(&gone.at)?["pw_hash"].clone();
    let second = second.as_str().ok_or("no hash")?;
    call(&gone.at, "set_password", &json!(["a line\nbreak"]))?; // (which does not fit in a line)
    drop(gone.stdin.take());
    gone.ended()?;
    assert_eq!(
        lines(&path)?,
        [format!("{first}\tTorre\tñ 9"), format!("{second}\tsecond")]
    );

    let process = Process::start("127.0.0.177", &shared)?;
    let at = &process.at;
    let after = apply_backup(at, &login(at)?, first)?;
    assert_eq!(after["password"], json!("Torre\tñ 9"));
    let session = login_with(
        at,
        &format!("username=ubnt&password={}", quote("Torre\tñ 9")),
    )?;
    // a hash that no simulator made: nobody can log in
    let after = apply_backup(at, &session, "$1$x$y")?;
    assert_eq!(after["password"], json!(null));
    assert!(login(at).is_err());
    assert!(login_with(at, "username=ubnt").is_ok()); // (as the Python: None equals None)
    // the control API's pairs, here and in the file
    let pairs = json!({"$1$a$b": "given", "$1$c$d": "a line\nbreak"});
    change(at, &json!({"sim_passwords": pairs}))?;
    assert!(lines(&path)?.contains(&"$1$a$b\tgiven".to_owned()));
    let session = login_with(at, "username=ubnt")?;
    let after = apply_backup(at, &session, "$1$c$d")?;
    assert_eq!(after["password"], json!("a line\nbreak"));

    // without the file, only its own
    let alone = Process::start("127.0.0.178", &[])?;
    let after = apply_backup(&alone.at, &login(&alone.at)?, second)?;
    assert_eq!(after["password"], json!(null));

    // a file that is not there: it does not start, nor makes it
    let missing = dir.join("missing");
    let file = missing.to_str().ok_or("no path")?;
    let (code, error) = ended(&["--lang", "en", "--sim-passwords", file]);
    let said = format!(
        "airos-tui-simulator: error: --sim-passwords: Could not save {file}: No such file or \
         directory (os error 2)"
    );
    assert_eq!(
        (code, error.lines().last().unwrap_or_default()),
        (2, said.as_str())
    );
    assert!(!missing.exists());
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())
}
