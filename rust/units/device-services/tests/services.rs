//! What gate does not see of `airos_tui/device/services.py`, against the repository's `python3 -I`
//! (AD-37): the three functions that give, copy or change a `Config`, key by key and in order
//! (E03-REQ-20.8), on random configurations and on whole ones, the simulator's and a real antenna's
//! (E03-REQ-20.9); that these cases run every line that the recording does not (E03-REQ-20.7); the
//! constants (E03-REQ-19.4); and Python's `re.split` and `re.escape` (E03-REQ-09). And what the
//! recording holds: configurations that are plain dicts and change the answers (E03-REQ-17.9). The
//! texts in Spanish are in `spanish.rs`. Every value that a test writes is made up (INV-4).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_core_config::port::py;
use airos_tui_device_services::port;
use airos_tui_device_services::port::discovery::{LLDP_TRUE, plan_discovery};
use airos_tui_device_services::port::dmz::{DMZ_SERVICES, network_back, of_entry};
use airos_tui_device_services::port::ssh_keys::{
    MAX_SSH_KEYS, SSH_KEY_FILE_MAX, lines, plan_ssh_keys,
};
use airos_tui_device_services::port::uisp::UNMS_KEY_MIN;
use airos_tui_device_services::port::watchdog::{PWDOG_DELAY, PWDOG_FAILURES, PWDOG_SUPPORT};
use airos_tui_testing::{
    Live, Rng, Whole, beside_empty, command, every_line_runs, python, run, whole_configurations,
    with, without_python,
};
use serde_json::{Value, json};

const UNIT: &str = env!("CARGO_MANIFEST_DIR");
const WEBS: [Option<&str>; 3] = [Some("v8"), Some("v6"), None];
const DMZ: &str = "iptables.sys.dmz";

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recorded_configurations_are_dicts_and_change_the_answers"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.4: by name and in order, but for `LLDP_TRUE`, a set. A name in capitals that `__all__`
/// gains, or loses, fails here.
#[test]
fn the_constants_are_pythons() {
    let script = "from airos_tui.device import services\nsay(constants(services))\n";
    let answer = run(command(script), &[]).expect("what python3 answers");
    let rust = json!([
        ["LLDP_TRUE", LLDP_TRUE],
        ["MAX_SSH_KEYS", MAX_SSH_KEYS],
        ["PWDOG_DELAY", PWDOG_DELAY],
        ["PWDOG_FAILURES", PWDOG_FAILURES],
        ["PWDOG_SUPPORT", PWDOG_SUPPORT],
        ["SSH_KEY_FILE_MAX", SSH_KEY_FILE_MAX],
        ["UNMS_KEY_MIN", UNMS_KEY_MIN],
        ["_DMZ_SERVICES", DMZ_SERVICES],
    ]);
    assert_eq!(answer, [rust]);
}

/// Calls each case, `[function, argument…]`, and gives a configuration, or its changes, as pairs in
/// order.
const CALLS: &str = r#"
from airos_tui.device import services

def back(cfg, original, flavor):
    return pairs(services.network_back(config(cfg), config(original), flavor))

def discovery(cfg, *args):
    return list(services.plan_discovery(config(cfg), *args).items())

def keys(cfg, keys):
    return list(services.plan_ssh_keys(config(cfg), keys).items())

for name, *args in lines():
    say(attempt(lambda: globals()[name](*args)))
"#;

/// The port's answer to a case, as `CALLS` writes the Python's.
fn answer(case: &Value) -> Result<Value, String> {
    let cfg = Config::from_value(&case[1])?;
    let updates = match case[0].as_str().expect("a function") {
        "back" => {
            let new = network_back(&cfg, &Config::from_value(&case[2])?, case[3].as_str())?;
            let entries = new.keys().map(|key| (key, new.get(key)));
            return Ok(airos_tui_testing::pairs(entries));
        }
        "discovery" => {
            let flag = |i: usize| case[i].as_bool().expect("a yes or no");
            plan_discovery(&cfg, case[2].as_str(), flag(3), flag(4))?
        }
        _ => {
            let keys = case[2].as_array().expect("the keys").iter().map(dict);
            plan_ssh_keys(&cfg, &keys.collect::<Result<Vec<_>, _>>()?)?
        }
    };
    let updates = updates.iter();
    let updates = updates.map(|(key, value)| (key.as_str(), value.as_deref()));
    Ok(airos_tui_testing::pairs(updates))
}

static WHOLE: LazyLock<Vec<Whole>> = LazyLock::new(whole_configurations);

/// `cfg` with a DMZ on its WAN that keeps the device's management ports, with some old ones.
fn with_dmz(cfg: &Value, devname: &str) -> Value {
    let mut dmz = json!({"iptables.status": "enabled", "iptables.sys.status": "enabled"});
    for (key, value) in [
        ("status", "enabled"),
        ("1.devname", devname),
        ("1.status", "enabled"),
        ("1.except.status", "enabled"),
        ("1.except.1.port", "7"),
        ("1.except.9.status", "enabled"),
        ("1.except.12.port", "7"),
    ] {
        dmz[format!("{DMZ}.{key}")] = value.into();
    }
    with(cfg, dmz)
}

/// A change in each of the six services, in another key, and in none.
fn changes() -> [Value; 8] {
    [
        json!({"httpd.port": "8123"}),
        json!({"sshd.status": "disabled"}),
        json!({"telnetd.status": "enabled", "telnetd.port": "2023"}),
        json!({"snmp.status": "enabled"}),
        json!({"discovery.status": "disabled"}),
        json!({"airview.tcp_port": "18000"}),
        json!({"httpdx.port": "8123", "resolv.host.1.name": "ñandú"}),
        json!({}),
    ]
}

/// The same configuration in the other network mode, by its key alone: a DMZ stays in it.
fn other_mode(cfg: &Value) -> Value {
    let mode = if cfg["netmode"] == "bridge" {
        "router"
    } else {
        "bridge"
    };
    with(cfg, json!({ "netmode": mode }))
}

/// `network_back`: each whole configuration and each random one, with a DMZ and without, after each
/// change; and with a DMZ in the original alone, whose mode was changed.
static BACK: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    let mut back = |original: &Value, changed: &Value| {
        for change in changes() {
            for web in WEBS {
                let new = with(changed, change.clone());
                cases.push(json!(["back", new, original, web]));
            }
        }
    };
    for (cfg, ..) in WHOLE.iter() {
        let dmz = ["eth0", "ath0", "ppp+"].map(|devname| with_dmz(cfg, devname));
        back(cfg, cfg);
        for original in &dmz {
            back(original, original);
        }
        let router = with(&dmz[1], json!({"netmode": "router"}));
        back(&router, &with(cfg, json!({"netmode": "bridge"})));
    }
    let mut rng = Rng(0xb0_6601);
    for _ in 0..60 {
        let original = network(&mut rng);
        back(&original, &original);
        back(&original, &other_mode(&original));
        back(&original, &network(&mut rng));
    }
    Live::new(UNIT, CALLS, cases)
});

/// A small configuration of a router, or of a bridge, with a DMZ most times, and the services.
fn network(rng: &mut Rng) -> Value {
    let mut cfg = json!({
        "netmode": rng.pick(&["router", "router", "router", "bridge", "soho", ""]),
        "netconf.1.devname": "eth0", "netconf.1.status": "enabled", "netconf.1.ip": "192.0.2.7",
        "netconf.1.role": rng.pick(&["wan", "wan", "wan", "lan", ""]),
    });
    let on = ["enabled", "enabled", "disabled", ""];
    for service in [
        "httpd",
        "httpd.https",
        "sshd",
        "telnetd",
        "snmp",
        "discovery",
    ] {
        if rng.below(3) > 0 {
            cfg[format!("{service}.status")] = rng.pick(&on).into();
            cfg[format!("{service}.port")] = rng.pick(&["81", "2022", ""]).into();
        }
    }
    if rng.below(4) == 0 {
        let pppoe = json!({"ppp.status": "enabled", "ppp.1.devname": "eth0",
                           "ppp.1.status": "enabled"});
        cfg = with(&cfg, pppoe);
    }
    if rng.below(5) > 0 {
        cfg = with_dmz(&cfg, rng.pick(&["eth0", "eth0", "ppp+", "br0"]));
    }
    for i in 1..12 {
        if rng.below(3) == 0 {
            cfg[format!("{DMZ}.1.except.{i}.status")] = rng.pick(&on).into();
        }
    }
    cfg
}

#[test]
fn the_network_goes_back_as_pythons() {
    // (of those with a change in a service, how many have the DMZ's list written anew)
    let (mut anew, mut same) = (0, 0);
    for (case, answer) in BACK.same(answer) {
        assert_eq!(answer[0], "ok", "{case}");
        let list = |cfg: &Value| {
            let entries = cfg.as_array().expect("pairs").iter();
            let mine =
                |pair: &&Value| of_entry(pair[0].as_str().unwrap(), &format!("{DMZ}.1.except"));
            entries.filter(mine).cloned().collect::<Vec<_>>()
        };
        let original = case[2].as_object().unwrap().iter();
        let original: Value = original.map(|(key, value)| json!([key, value])).collect();
        if list(&answer[1]) == list(&original) {
            same += 1;
        } else {
            anew += 1;
        }
    }
    assert!(anew > 500 && same > 500, "{anew} anew, {same} the same");
}

/// `plan_discovery`: discovery and CDP on and off, on both webs and with none, with a DMZ and without.
static DISCOVERY: LazyLock<Live> = LazyLock::new(|| {
    let mut cfgs = Vec::new();
    for (cfg, ..) in WHOLE.iter() {
        cfgs.push(cfg.clone());
        cfgs.extend(["eth0", "ath0", "ppp+"].map(|devname| with_dmz(cfg, devname)));
    }
    let mut rng = Rng(0xd15c_0001);
    cfgs.extend((0..150).map(|_| network(&mut rng)));
    let mut cases = Vec::new();
    for (cfg, web) in cfgs.iter().flat_map(|cfg| WEBS.map(|web| (cfg, web))) {
        for (discovery, cdp) in [(true, true), (true, false), (false, true), (false, false)] {
            cases.push(json!(["discovery", cfg, web, discovery, cdp]));
        }
    }
    Live::new(UNIT, CALLS, cases)
});

#[test]
fn discovery_is_planned_as_pythons() {
    let (mut deleted, mut only_two) = (0, 0);
    for (case, answer) in DISCOVERY.same(answer) {
        let changes = answer[1].as_array().expect("changes");
        // (UDP 10001 is there only with discovery on)
        let ubnt = changes.iter().any(|change| change[1] == "10001");
        assert!(!ubnt || case[3] == true, "{case}");
        deleted += usize::from(changes.iter().any(|change| change[1].is_null()));
        only_two += usize::from(changes.len() == 2);
    }
    assert!(
        deleted > 200 && only_two > 200,
        "{deleted} with a deletion, {only_two} without a DMZ"
    );
}

/// A key of SSH, as its dialog reads one.
fn key(n: usize) -> Value {
    json!({"value": format!("made-up-{n}="), "type": "ssh-rsa", "comment": format!("ñ{n}"),
           "on": true})
}

/// `plan_ssh_keys`: keys added, removed, in another order, turned off and more than ten; without type,
/// comment or `on`, or with them empty; over old ones, some numbered with gaps; and one with no
/// `value`.
static KEYS: LazyLock<Live> = LazyLock::new(|| {
    let set = |cfg: &Value, numbers: &[usize]| {
        let mut cfg = cfg.clone();
        for &n in numbers {
            for (field, value) in key(n).as_object().unwrap() {
                let (field, value) = match field.as_str() {
                    "on" => ("status", json!("enabled")),
                    field => (field, value.clone()),
                };
                cfg[format!("sshd.auth.key.{n}.{field}")] = value;
            }
        }
        cfg
    };
    let (one, two, three) = (key(1), key(2), key(3));
    let off = with(&two, json!({"on": false}));
    let bare = with(&two, json!({"type": null, "comment": null, "on": null}));
    let empty = with(&two, json!({"type": "", "comment": "", "on": 0}));
    let lists = [
        json!([]),
        json!([one]),
        json!([one, two]),
        json!([two, one]),
        json!([one, two, three]),
        json!([one, off, three]),
        json!([bare, one]),
        json!([one, empty]),
        (1..=12).map(key).collect(),
        (1..=12).rev().map(key).collect(),
        json!([one, with(&two, json!({"value": null}))]),
        json!([one, with(&two, json!({"value": ""}))]),
    ];
    let small = json!({"sshd.status": "enabled", "sshd.auth.keys": "x", "users.status": "ñ"});
    let mut cases = Vec::new();
    for cfg in WHOLE
        .iter()
        .map(|(cfg, ..)| cfg)
        .chain([&small, &json!({})])
    {
        for numbers in [&[][..], &[1], &[1, 2, 3], &[10, 2, 1], &[3, 7, 12]] {
            let cfg = set(cfg, numbers);
            cases.extend(lists.iter().map(|keys| json!(["keys", cfg, keys])));
        }
    }
    Live::new(UNIT, CALLS, cases)
});

#[test]
fn the_keys_of_ssh_are_planned_as_pythons() {
    let (mut errors, mut sorted) = (0, 0);
    for (case, answer) in KEYS.same(answer) {
        if answer[0] == "error" {
            assert_eq!(answer[1], "KeyError: 'value'", "{case}");
            errors += 1;
            continue;
        }
        let changes = answer[1].as_array().expect("changes").iter();
        let keys: Vec<&str> = changes.map(|change| change[0].as_str().unwrap()).collect();
        let at = |n| (keys.iter()).position(|key| key.starts_with(&format!("sshd.auth.key.{n}.")));
        if let (Some(tenth), Some(second)) = (at(10), at(2)) {
            assert!(tenth < second, "{keys:?}");
            sorted += 1;
        }
    }
    assert!(errors > 40 && sorted > 40, "{errors} {sorted}");
}

/// E03-REQ-20.7: the 18 lines that only these three functions reach.
#[test]
fn the_cases_run_every_line_that_the_recording_does_not() {
    every_line_runs(&[&BACK, &DISCOVERY, &KEYS], &[]);
}

/// E03-REQ-09: `re.split(r"\s*\n\s*", text)`, without the empty lines, which the Python skips.
#[test]
fn a_file_is_divided_in_lines_as_pythons_re_split() {
    let some = [
        "a", "b c", " ", "\t", "\n", "\n", "\r", "\u{b}", "\u{1c}", "\u{1f}", "\u{85}", "\u{a0}",
        "\u{2028}", "\u{3000}", "\u{200b}", "ñ",
    ];
    let mut rng = Rng(0x5911_7001);
    let mut texts = vec![String::new()];
    for _ in 0..5000 {
        let count = rng.below(9);
        texts.push((0..count).map(|_| rng.pick(&some)).collect());
    }
    let script = r#"
import re
for text in lines():
    say([line for line in re.split(r"\s*\n\s*", text) if line])
"#;
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    for (text, answer) in texts.iter().zip(python(script, &inputs)) {
        assert_eq!(json!(lines(text)), answer, "{text:?}");
    }
}

/// E03-REQ-09: `re.match(rf"^{re.escape(list)}\.\d+\.", key)`, with a digit of any script.
#[test]
fn an_entry_of_a_list_is_known_as_pythons_re_escape() {
    let list = format!("{DMZ}.1.except");
    let some = [
        "1", "12", "0", "٤", "x", ".", ".", ".", "", "port", "\n", "²", "-1",
    ];
    let mut rng = Rng(0xe5ca_9e01);
    let mut keys = vec![list.clone(), list.replace('.', "x") + ".1.port"];
    for _ in 0..5000 {
        let rest: String = (0..rng.below(6)).map(|_| rng.pick(&some)).collect();
        keys.push(rng.pick(&["", "x", "."]).to_owned() + &list + &rest);
        keys.push(format!("{list}.{rest}"));
    }
    let script = r#"
import re
for key, of in lines():
    say(bool(re.compile(rf"^{re.escape(of)}\.\d+\.").match(key)))
"#;
    let inputs: Vec<Value> = keys.iter().map(|key| json!([key, list])).collect();
    let mut entries = 0;
    for (key, answer) in keys.iter().zip(python(script, &inputs)) {
        assert_eq!(json!(of_entry(key, &list)), answer, "{key:?}");
        entries += usize::from(answer == true);
    }
    assert!((200..5000).contains(&entries), "{entries}");
}

/// E03-REQ-17.9: each export that takes a configuration was recorded with some that give another
/// answer than the empty one.
#[test]
fn the_recorded_configurations_are_dicts_and_change_the_answers() {
    let counts: BTreeMap<_, _> = beside_empty(UNIT, |name, args| {
        let flavor = |i: usize| args[i].as_str().map(str::to_owned);
        let text = |i: usize| args[i].as_str().expect("a text").to_owned();
        let none = json!({});
        let (cfg, empty) = match name {
            "discovery_settings" => (0, port::discovery_settings(none, flavor(1))),
            "dmz_mgmt_exceptions" => (0, port::dmz_mgmt_exceptions(none, flavor(1))),
            "lldp_offered" => {
                let offered = port::lldp_offered(flavor(0), text(1), none);
                (2, offered.map(Value::from))
            }
            "lldp_enabled" => (0, port::lldp_enabled(none).map(Value::from)),
            "unms_key" => (0, port::unms_key(none).map(Value::from)),
            "unms_on" => (0, port::unms_on(none).map(Value::from)),
            "watchdog_settings" => (0, port::watchdog_settings(none)),
            "snmp_settings" => (0, port::snmp_settings(none)),
            "web_settings" => (0, port::web_settings(none)),
            "ssh_settings" => (0, port::ssh_settings(none)),
            "ssh_keys" => (0, port::ssh_keys(none).map(Value::from)),
            "telnet_settings" => (0, port::telnet_settings(none)),
            "syslog_settings" => (0, port::syslog_settings(none)),
            "service_port_problem" => {
                let problem = port::service_port_problem(text(0), text(1), args[2].clone(), none);
                (3, problem.map(|problem| json!(problem)))
            }
            _ => return None,
        };
        Config::from_value(&args[cfg]).expect("a configuration");
        Some(empty)
    });
    let changed = counts.values().filter(|[_, other]| *other > 0).count();
    assert_eq!((counts.len(), changed), (14, 14), "{counts:?}");
    // (a text that Python reads as a number past 64 bits is not in them)
    let recorded = airos_tui_testing::recorded(UNIT);
    let texts = recorded.iter().filter(|case| case["fn"] == "service_port");
    let long = |text: &str| {
        text.chars()
            .filter(|&c| py::py_decimal(c).is_some())
            .count()
            > 18
    };
    assert!(texts.clone().count() > 100);
    assert!(
        !texts
            .into_iter()
            .any(|case| long(case["args"][0].as_str().unwrap()))
    );
}
