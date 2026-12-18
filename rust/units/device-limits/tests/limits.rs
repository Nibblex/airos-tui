//! What gate does not see of `airos_tui/device/limits.py`, against the repository's `python3 -I`
//! (AD-37): `DeviceLimits`, which takes a callback, on airOS 8 and 6 with the simulator's channels
//! (E02-REQ-15); `check_config` and `new_problems` given limits (E02-REQ-15.1); channels that
//! cannot be read (E02-REQ-15.2); `Channel`'s parsers; and the known difference of a number past
//! 64 bits. And what the recording holds (E02-REQ-13). Every value is made up (INV-4).

mod common;

use std::cell::RefCell;

use airos_tui_core_config::port::config::Config;
use airos_tui_core_config::port::py;
use airos_tui_core_validation::port::validation::{Level, Problem};
use airos_tui_device_limits::port;
use airos_tui_device_limits::port::limits::{
    self, DeviceLimits, FCC_V6, FCC_V8, GENERIC_TX_RANGE, LICENSED_CC, PowerLimit, SYSTEM_PORTS,
    V6_CAPS_KEY, check_config, fmt_g, new_problems,
};
use airos_tui_device_limits::port::regdomain::{Channel, parse_regdomain_v6, parse_regdomain_v8};
use common::{Rng, python};
use serde_json::{Map, Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recording_is_of_dicts_and_no_limits"];
    common::without_python("no_live_test_here_passes_without_python", &offline);
}

/// What the Python's `attempt` writes of a result.
fn attempt(result: Result<Value, String>) -> Value {
    result.map_or_else(|e| json!(["error", e]), |v| json!(["ok", v]))
}

fn problems(found: Vec<Problem>) -> Value {
    let level = |level| {
        if level == Level::Error {
            "error"
        } else {
            "warning"
        }
    };
    let found = found
        .into_iter()
        .map(|p| json!([level(p.level), p.key, p.msg]));
    Value::Array(found.collect())
}

fn power(limit: Option<PowerLimit>) -> Value {
    limit.map_or(Value::Null, |p| {
        json!({"min": p.min, "hw_max": p.hw_max, "max": p.max, "legal": p.legal, "note": p.note,
               "low": p.low})
    })
}

/// A channel as the Python's script writes it: its EIRP as `repr()`, which JSON may not hold.
fn channel(c: &Channel) -> Value {
    let eirp = py::float_repr(c.eirp);
    json!([
        c.band, c.bw, c.control, c.center, eirp, c.dfs, c.obey_ok, c.ext
    ])
}

/// The Python's helpers: a `Config` of a dict, the channels' table and the callback that reads
/// it as `AirOS.regdomain` reads an antenna's answer.
const PRELUDE: &str = r#"
from airos_simulator.data import BOARD, regdomain_v8, regdomain_v6
from airos_tui.core.config import Config
from airos_tui.core.errors import AirOSError, AuthError
from airos_tui.device.limits import (DeviceLimits, check_config, new_problems, parse_regdomain_v6,
                                     parse_regdomain_v8)

def config(d):
    c = Config()
    for k, v in d.items():
        c.set(k, v)
    return c

def channel(c):
    return [c.band, c.bw, c.control, c.center, repr(c.eirp), c.dfs, c.obey_ok, c.ext]

# 2.4 GHz channels, which the simulator has none of, made up as its lines are
G8 = ["2412 2412   1 G 20 36.0   1  1  1", "2437 2437   6 G 20 30.0   1  1  1",
      "2442 2452   7 G 40 30.0   2  1  1", "2462 2462  11 G 20 36.0 129  1  1"]
G6 = ["2412 1 G 20 36.0 1 1 1", "2437 6 G 20 30.0 9 1 0", "2462 11 G 40 30.0 3 1 1"]
TABLE = {}
for cc in (484, 840, 724, 511, 764, 124, 630, 2124, 84, 0):
    sim = cc if cc in (484, 840, 724) else 484 if cc in (511, 764) else 0
    extra = cc in (840, 124, 630, 2124, 84)
    TABLE[f"v8/{cc}"] = regdomain_v8(sim) + (G8 if extra else [])
    for bw in (5, 10, 20, 30, 40, 80):
        TABLE[f"v6/{cc}/{bw}"] = regdomain_v6(bw, sim) + (G6 if extra else [])

def fetcher(flavor, calls):
    def fetch(cc, bw):
        calls.append([cc, bw])
        if flavor == "v8":
            return parse_regdomain_v8(TABLE.get(f"v8/{cc}", [])) or None
        info = TABLE.get(f"v6/{cc}/{bw}", [])
        chans = parse_regdomain_v6(info)
        named = any(isinstance(x, str) and x.strip() for x in info)
        return chans if chans or named else None
    return fetch
"#;

/// The simulator's boards and the channels' table, as the prelude makes them.
fn table() -> (Map<String, Value>, Value) {
    let script =
        format!("{PRELUDE}say({{'table': TABLE, 'boards': {{'v8': BOARD[8], 'v6': BOARD[6]}}}})");
    let answer = common::run(common::command(&script), &[]);
    let table = answer[0]["table"].as_object().expect("the table").clone();
    (table, answer[0]["boards"].clone())
}

/// The Rust's callback over the same table: `AirOS.regdomain`'s reading of an answer.
fn fetch<'a>(
    table: &'a Map<String, Value>,
    flavor: &'a str,
    calls: &'a RefCell<Vec<Value>>,
) -> impl FnMut(i64, i64) -> Result<Option<Vec<Channel>>, String> + 'a {
    move |cc, bw| {
        calls.borrow_mut().push(json!([cc, bw]));
        let empty = json!([]);
        if flavor == "v8" {
            let lines = table.get(&format!("v8/{cc}")).unwrap_or(&empty);
            let found = parse_regdomain_v8(lines)?;
            return Ok(Some(found).filter(|found| !found.is_empty()));
        }
        let info = table.get(&format!("v6/{cc}/{bw}")).unwrap_or(&empty);
        let found = parse_regdomain_v6(info);
        let lines = info.as_array().expect("lines");
        let named = lines
            .iter()
            .any(|x| x.as_str().is_some_and(|x| !x.trim().is_empty()));
        Ok(Some(found).filter(|found| !found.is_empty() || named))
    }
}

/// A board: the simulator's, changed here and there.
fn board(rng: &mut Rng, boards: &Value, flavor: &str) -> Value {
    let mut board = boards[if flavor == "v6" { "v6" } else { "v8" }].clone();
    let map = board.as_object_mut().expect("a board");
    let mut set = |rng: &mut Rng, key: &str, of: &[&str]| {
        if rng.below(3) == 0 {
            match rng.pick(of) {
                "-" => map.shift_remove(key),
                value => map.insert(key.to_owned(), json!(value)),
            };
        }
    };
    set(rng, "radio.1.txpower.max", &["-", "0", "26", "30", "x"]);
    set(rng, "radio.1.txpower.min", &["-", "5", "-10", "", "28"]);
    set(
        rng,
        "radio.1.chanbw",
        &["-", "10,20,40", "\"20,40\"", "", "20, 40 ,x"],
    );
    set(rng, "radio.1.ccode", &["-", "840", "124", "", "x", "2124"]);
    set(rng, "radio.1.def_antenna", &["-", "1", "2", "3", "0", ""]);
    set(rng, "board.fcc_unii_activated", &["1", "0", "-"]);
    set(rng, "radio.1.antenna.1.builtin", &["0", "1", "-"]);
    if rng.below(3) == 0 {
        for (n, gain) in [("2", "13"), ("3", "23")] {
            let at = |field: &str| format!("radio.1.antenna.{n}.{field}");
            map.insert(at("id"), json!(n));
            map.insert(at("gain"), json!(gain));
            map.insert(at("builtin"), json!(rng.pick(&["0", "1"])));
            map.insert(at("name"), json!("Externa ñ"));
        }
    }
    board
}

/// A configuration of the keys that the limits read.
fn config(rng: &mut Rng, flavor: &str) -> Value {
    let prefix = if flavor == "v6" {
        "wireless.1.scan_list"
    } else {
        "radio.1.scan_list"
    };
    let (status, channels) = (format!("{prefix}.status"), format!("{prefix}.channels"));
    let keys: [(&str, &[&str]); 21] = [
        ("radio.1.mode", &["master", "managed", "Master", ""]),
        (
            "radio.1.freq",
            &[
                "5180", "5200", "5745", "5825", "5500", "2412", "2437", "5300", "0", "x",
            ],
        ),
        (
            "radio.1.center.1.freq",
            &["5190", "5210", "5180", "5755", "2452", "0", ""],
        ),
        (
            "radio.1.chanbw",
            &["20", "40", "80", "10", "30", "0", "", "x"],
        ),
        (
            "radio.1.ieee_mode",
            &[
                "11acvht80",
                "11naht40plus",
                "11nahtt20",
                "11nghtt20",
                "auto",
                "a",
                "b",
                "",
            ],
        ),
        (
            "radio.1.countrycode",
            &[
                "484", "840", "724", "511", "764", "124", "630", "2124", "84", "0", "", "999",
            ],
        ),
        ("radio.countrycode", &["484", "840", "0", ""]),
        ("radio.1.reg_obey", &["enabled", "enabled", "disabled", ""]),
        ("radio.1.obey", &["enabled", "disabled", ""]),
        (
            "radio.1.antenna.gain",
            &["16", "6", "9", "13", "0", "-1", "", "x", "30"],
        ),
        ("radio.1.antenna.id", &["1", "2", "3", "-1", "0", ""]),
        ("radio.1.cable.loss", &["0", "2", "5", "", "x"]),
        (&status, &["enabled", "enabled", "disabled"]),
        (
            &channels,
            &[
                "5180,5200",
                "5745, 5765,5300",
                "2412,2437,2400",
                "",
                "x,5180",
            ],
        ),
        (
            "radio.1.txpower",
            &[
                "20", "26", "-4", "-5", "0", "5", "27", "30", "40", "41", "-11", "x", "",
            ],
        ),
        ("httpd.port", &["80", "443", "8080", "50841"]),
        ("httpd.https.port", &["443", "80", "53762"]),
        ("sshd.port", &["22", "80", "61780"]),
        ("sshd.status", &["enabled", "disabled"]),
        ("telnetd.port", &["23", "22"]),
        ("netconf.1.ip", &["10.3.0.0"]),
    ];
    let mut cfg = Map::new();
    for (key, values) in keys {
        if rng.below(10) < 7 {
            cfg.insert(key.to_owned(), json!(rng.pick(values)));
        }
    }
    if cfg.contains_key("netconf.1.ip") {
        let more = [
            ("netmode", "bridge"),
            ("netconf.1.devname", "br0"),
            ("netconf.1.netmask", "255.255.255.0"),
        ];
        cfg.extend(more.map(|(k, v)| (k.to_owned(), json!(v))));
    }
    Value::Object(cfg)
}

/// The cases that reach each answer surely, as `[flavor, board, configuration, candidate]`: a
/// legal limit, one under the device's minimum, a power out of the hardware's range, a licensed
/// country, the 2.4 GHz FCC rule, the obey switch off, a center that does not fit, a frequency
/// list, no channels at a width, channels not known, two services on one port and a port of the
/// device's own.
fn targeted(boards: &Value) -> Vec<Value> {
    let ap = json!({"radio.1.mode": "master", "radio.1.freq": "5180", "radio.1.chanbw": "20",
                    "radio.1.countrycode": "484", "radio.1.reg_obey": "enabled"});
    let with = |base: &Value, more: Value| {
        let mut cfg = base.clone();
        cfg.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        cfg
    };
    let low = with(&boards["v8"], json!({"radio.1.txpower.min": "5"}));
    let cases = [
        (
            "v8",
            boards["v8"].clone(),
            with(&ap, json!({"radio.1.txpower": "20"})),
        ),
        (
            "v8",
            low.clone(),
            with(
                &ap,
                json!({"radio.1.antenna.gain": "30", "radio.1.txpower": "5"}),
            ),
        ),
        (
            "v6",
            with(&boards["v6"], json!({"radio.1.txpower.min": "5"})),
            with(
                &ap,
                json!({"radio.1.antenna.gain": "30", "radio.1.txpower": "5"}),
            ),
        ),
        (
            "v6",
            boards["v6"].clone(),
            with(&ap, json!({"radio.1.txpower": "40"})),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(
                &ap,
                json!({"radio.1.countrycode": "511", "httpd.port": "80", "sshd.port": "80"}),
            ),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(
                &ap,
                json!({"radio.1.countrycode": "840", "radio.1.ieee_mode": "11nghtt20",
                                                     "radio.1.freq": "2412", "radio.1.antenna.gain": "9",
                                                     "sshd.port": "50841"}),
            ),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(&ap, json!({"radio.1.reg_obey": "disabled"})),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(
                &ap,
                json!({"radio.1.chanbw": "40", "radio.1.center.1.freq": "5210"}),
            ),
        ),
        (
            "v8",
            boards["v8"].clone(),
            json!({"radio.1.mode": "managed", "radio.1.scan_list.status": "enabled",
                                            "radio.1.scan_list.channels": "5180,5200,5300"}),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(
                &ap,
                json!({"radio.1.countrycode": "724", "radio.1.chanbw": "30"}),
            ),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(&ap, json!({"radio.1.countrycode": "999"})),
        ),
        (
            "v8",
            boards["v8"].clone(),
            with(&ap, json!({"radio.1.freq": "5300"})),
        ),
        (
            "v6",
            boards["v6"].clone(),
            with(
                &ap,
                json!({"radio.1.countrycode": "124", "radio.1.freq": "5745"}),
            ),
        ),
        (
            "x",
            boards["v6"].clone(),
            with(
                &ap,
                json!({"radio.1.ieee_mode": "11nghtt20", "radio.1.freq": "2412",
                                                     "radio.1.countrycode": "840"}),
            ),
        ),
    ];
    let cases = cases
        .into_iter()
        .map(|(flavor, board, cfg)| json!([flavor, board, cfg, cfg]));
    cases.collect()
}

/// E02-REQ-15 and 15.1: each method of `DeviceLimits`, and `check_config` and `new_problems` with
/// it, on both versions, as access points and stations, with the simulator's channels.
#[test]
fn device_limits_are_pythons() {
    let script = format!(
        "{PRELUDE}{}",
        r#"
for flavor, board, cfg, cand in lines():
    calls = []
    lim = DeviceLimits(flavor, board, fetcher(flavor, calls))
    c = config(cfg)
    say([attempt(lim.tx_range), attempt(lim.supported_bw), attempt(lambda: lim.antenna_gain(c)),
         attempt(lambda: lim.cable_loss(c)), attempt(lambda: lim.country(c)),
         attempt(lambda: lim.bandwidth(c)), lim.scan_prefix, attempt(lambda: lim.power_limit(c)),
         attempt(lambda: lim.freq_problems(c)), attempt(lambda: lim.freq_hint(c)),
         attempt(lambda: check_config(c, lim)),
         attempt(lambda: new_problems(c, config(cand), lim)), calls])
"#
    );
    let (table, boards) = table();
    let mut rng = Rng(0x11_5eed);
    let mut cases = targeted(&boards);
    for _ in 0..2500 {
        let flavor = rng.pick(&["v8", "v8", "v6", "v6", "x"]);
        let base = config(&mut rng, flavor);
        let mut cand = base.clone();
        if let Value::Object(more) = config(&mut rng, flavor) {
            cand.as_object_mut()
                .expect("a dict")
                .extend(more.into_iter().take(3));
        }
        cases.push(json!([
            flavor,
            board(&mut rng, &boards, flavor),
            base,
            cand
        ]));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (case, answer) in cases.iter().zip(python(&script, &cases)) {
        let flavor = case[0].as_str().unwrap();
        let calls = RefCell::new(Vec::new());
        let mut lim = DeviceLimits::new(flavor, case[1].clone(), fetch(&table, flavor, &calls));
        let cfg = Config::from_value(&case[2]).unwrap();
        let cand = Config::from_value(&case[3]).unwrap();
        let rust = json!([
            attempt(lim.tx_range().map(|r| json!(r.map(|(lo, hi)| [lo, hi])))),
            attempt(lim.supported_bw().map(|bws| json!(bws))),
            attempt(
                lim.antenna_gain(&cfg)
                    .map(|(gain, source)| json!([gain, source]))
            ),
            attempt(lim.cable_loss(&cfg).map(Value::from)),
            attempt(lim.country(&cfg).map(Value::from)),
            attempt(Ok(Value::from(lim.bandwidth(&cfg)))),
            lim.scan_prefix(),
            attempt(lim.power_limit(&cfg).map(power)),
            attempt(lim.freq_problems(&cfg).map(problems)),
            attempt(lim.freq_hint(&cfg).map(Value::from)),
            attempt(check_config(&cfg, Some(&mut lim)).map(problems)),
            attempt(new_problems(&cfg, &cand, Some(&mut lim)).map(problems)),
            calls.borrow().clone(),
        ]);
        assert_eq!(rust, answer, "{case}");
        // (what the cases reach: each note, formula and problem, by its first words)
        let texts = answer.to_string();
        for mark in [
            "the EIRP calculation is disabled",
            "\\\"Licensed\\\" country",
            "on this channel the web applies no legal limit",
            "has no 30 MHz channels for this device",
            "I could not read the channels",
            "2.4 GHz FCC rule",
            "dBm on your frequency list",
            "dBm on 5180 MHz",
            "the most permissive channel",
            "the minimum of the device",
            "the center frequency should be",
            "is not among the frequencies",
            "Some frequencies of the list",
            "This device has no",
            "exceeds the legal limit",
            "The legal limit is below the minimum",
            "This device supports",
            "use the same port",
            "is used by the device itself",
            "KeyError: 'x'",
            "Frequencies the web offers",
            "\"low\":true",
        ] {
            if texts.contains(mark) {
                seen.insert(mark);
            }
        }
    }
    assert_eq!(seen.len(), 22, "the cases reach only {seen:?}");
}

/// E02-REQ-15.2: a callback that raises `AirOSError` or `AuthError` is asked once, and the
/// country's channels are not known; another error goes up, and the next call asks again.
#[test]
fn channels_not_known_are_pythons() {
    let script = format!(
        "{PRELUDE}{}",
        r#"
for flavor, board, cfg, kind in lines():
    calls = []
    def fetch(cc, bw):
        calls.append([cc, bw])
        if kind == "AirOSError":
            raise AirOSError("no answer")
        if kind == "AuthError":
            raise AuthError("refused", "made-up")
        raise ValueError("made-up")
    lim = DeviceLimits(flavor, board, fetch)
    c = config(cfg)
    say([attempt(lambda: lim.power_limit(c)), attempt(lambda: lim.freq_problems(c)),
         attempt(lambda: lim.freq_hint(c)), attempt(lambda: check_config(c, lim)), calls])
"#
    );
    let (_, boards) = table();
    let mut rng = Rng(0x0dd_ca11);
    let mut cases = Vec::new();
    for kind in ["AirOSError", "AuthError", "ValueError"] {
        for _ in 0..60 {
            let flavor = rng.pick(&["v8", "v6"]);
            let case = json!([
                flavor,
                board(&mut rng, &boards, flavor),
                config(&mut rng, flavor),
                kind
            ]);
            cases.push(case);
        }
    }
    let mut once = 0;
    for (case, answer) in cases.iter().zip(python(&script, &cases)) {
        let (flavor, kind) = (case[0].as_str().unwrap(), case[3].as_str().unwrap());
        let calls = RefCell::new(Vec::new());
        let error = match kind {
            "ValueError" => "ValueError: made-up".to_owned(),
            "AuthError" => "airos_tui.core.errors.AuthError: refused".to_owned(),
            _ => format!("airos_tui.core.errors.{kind}: no answer"),
        };
        let fetch = |cc: i64, bw: i64| {
            calls.borrow_mut().push(json!([cc, bw]));
            Err(error.clone())
        };
        let mut lim = DeviceLimits::new(flavor, case[1].clone(), fetch);
        let cfg = Config::from_value(&case[2]).unwrap();
        let rust = json!([
            attempt(lim.power_limit(&cfg).map(power)),
            attempt(lim.freq_problems(&cfg).map(problems)),
            attempt(lim.freq_hint(&cfg).map(Value::from)),
            attempt(check_config(&cfg, Some(&mut lim)).map(problems)),
            calls.borrow().clone(),
        ]);
        assert_eq!(rust, answer, "{case}");
        once += usize::from(kind != "ValueError" && rust[4].as_array().unwrap().len() == 1);
    }
    assert!(once > 100, "{once} cases asked once");
}

/// `check_config` and `new_problems` as the bridge gives them: a `limits` that is falsy is none,
/// and anything else is Python's `AttributeError` at the method that it lacks.
#[test]
fn the_exports_limits_are_pythons() {
    let script = format!(
        "{PRELUDE}{}",
        r#"
for cfg, limits in lines():
    say([attempt(lambda: check_config(config(cfg), limits)),
         attempt(lambda: new_problems(config(cfg), config({}), limits))])
"#
    );
    let mut cases = Vec::new();
    // (a power of more than 4,300 digits: `int()`'s error comes before the limits')
    let long = "1".repeat(4301);
    for cfg in [
        json!({"radio.1.txpower": "x", "sshd.port": "80", "httpd.port": "80"}),
        json!({}),
        json!({ "radio.1.txpower": long }),
    ] {
        for limits in [
            json!(null),
            json!(0),
            json!(""),
            json!({}),
            json!([]),
            json!(1),
            json!("x"),
            json!({"a": 1}),
            json!([0]),
            json!(true),
            json!(1.5),
        ] {
            cases.push(json!([cfg, limits]));
        }
    }
    for (case, answer) in cases.iter().zip(python(&script, &cases)) {
        let limits = Some(case[1].clone());
        let checked = port::check_config(case[0].clone(), limits.clone()).map(Value::from);
        let new = port::new_problems(case[0].clone(), json!({}), limits).map(Value::from);
        let rust = json!([attempt(checked), attempt(new)]);
        assert_eq!(untuple(rust), answer, "{case}");
    }
    assert!(cases.len() == 33);
}

/// The bridge's value with each `$tuple` as the list that JSON writes of Python's tuple.
fn untuple(v: Value) -> Value {
    match v {
        Value::Array(items) => Value::Array(items.into_iter().map(untuple).collect()),
        Value::Object(mut map) if map.len() == 1 && map.contains_key("$tuple") => {
            untuple(map.remove("$tuple").unwrap_or_default())
        }
        Value::Object(map) => {
            Value::Object(map.into_iter().map(|(k, v)| (k, untuple(v))).collect())
        }
        other => other,
    }
}

/// `Channel`'s two parsers, which only `AirOS.regdomain` calls: objects, lines and broken items.
#[test]
fn regdomain_parsers_are_pythons() {
    let script = r#"
import math
from airos_tui.device.limits import parse_regdomain_v6, parse_regdomain_v8
def dec(v):
    if isinstance(v, list):
        return [dec(x) for x in v]
    if isinstance(v, dict):
        if list(v) == ["$num"]:
            return {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf, "-0": -0.0}[v["$num"]]
        if list(v) == ["$int"]:
            return int(v["$int"])
        return {k: dec(x) for k, x in v.items()}
    return v
def channel(c):
    return [c.band, c.bw, c.control, c.center, repr(c.eirp), c.dfs, c.obey_ok, c.ext]
for data in lines():
    data = dec(data)
    say([attempt(lambda: [channel(c) for c in parse_regdomain_v8(data)]),
         attempt(lambda: [channel(c) for c in parse_regdomain_v6(data)])])
"#;
    let mut rng = Rng(0x2e9d_0a17);
    let values = [
        json!(5180),
        json!(0),
        json!(-5),
        json!(2412),
        json!(60000),
        json!(5180.7),
        json!(1.5),
        json!("5180"),
        json!(" 20 "),
        json!("x"),
        json!(""),
        json!("٣٠"),
        json!("30.5"),
        json!("inf"),
        json!("nan"),
        json!("1e3"),
        json!("1_0"),
        json!(null),
        json!(true),
        json!(false),
        json!([]),
        json!({}),
        json!({"$num": "NaN"}),
        json!({"$num": "Infinity"}),
        json!({"$num": "-0"}),
        json!(-2412),
    ];
    let words = [
        "5180", "5190", "36", "A", "a", "g", "ad", "20", "40", "30.0", "29.5", "1", "128", "129",
        "9", "0", "-1", "x", "٣", "1_0", "nan", "inf", "05180", "\u{1c}",
    ];
    // (an EIRP of 10**20, which `float()` rounds once, and of 10**400, past a float)
    let huge = |zeros: usize| json!({ "$int": format!("1{}", "0".repeat(zeros)) });
    let mut cases = vec![
        json!(null),
        json!("5180 5180 36 A 20 30.0"),
        json!({}),
        json!(5),
        json!([{"control": 5180, "bw": 20, "maxEirp": huge(20)}]),
        json!([{"control": 5180, "bw": 20, "maxEirp": huge(400)}, "5180 5180 36 A 20 30.0"]),
    ];
    for _ in 0..3000 {
        let mut items = Vec::new();
        for _ in 0..rng.below(5) {
            let item = match rng.below(3) {
                0 => {
                    let mut item = Map::new();
                    let usual = [json!(5180), json!(20), json!("5745"), json!(30.0), json!(1)];
                    for key in ["control", "center", "bw", "maxEirp", "dfs"] {
                        if rng.below(8) > 0 {
                            let odd = values[rng.below(values.len())].clone();
                            let value = if rng.below(3) > 0 {
                                usual[rng.below(5)].clone()
                            } else {
                                odd
                            };
                            item.insert(key.to_owned(), value);
                        }
                    }
                    Value::Object(item)
                }
                1 => {
                    // (most of them in the columns' order, one column odd at times)
                    let columns: [&[&str]; 9] = [
                        &["5180", "2412", "5745"],
                        &["5180", "5190", "2452"],
                        &["36", "1"],
                        &["A", "g", "ad", "n"],
                        &["20", "40", "10"],
                        &["30.0", "36", "29.5"],
                        &["1", "9", "129", "3"],
                        &["1", "0"],
                        &["1", "0", "-1"],
                    ];
                    let count = 4 + rng.below(6);
                    let line: Vec<&str> = (0..count)
                        .map(|i| match rng.below(8) {
                            0 => rng.pick(&words),
                            _ => rng.pick(columns[i]),
                        })
                        .collect();
                    json!(line.join(rng.pick(&[" ", "  ", "\t"])))
                }
                _ => values[rng.below(values.len())].clone(),
            };
            items.push(item);
        }
        cases.push(json!(items));
    }
    let mut found = 0;
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let channels = |found: Vec<Channel>| json!(found.iter().map(channel).collect::<Vec<_>>());
        let v8 = parse_regdomain_v8(case).map(channels);
        let v6 = channels(parse_regdomain_v6(case));
        found +=
            v6.as_array().unwrap().len() + v8.as_ref().map_or(0, |v| v.as_array().unwrap().len());
        assert_eq!(json!([attempt(v8), attempt(Ok(v6))]), answer, "{case}");
    }
    assert!(found > 1500, "{found} channels");
}

/// The constants that the port declares again, against `limits.py`'s: `FCC_COUNTRIES` as its two
/// sets.
#[test]
fn the_constants_are_pythons() {
    let script = r#"
from airos_tui.device import limits as L
say([list(L.GENERIC_TX_RANGE), sorted(L.FCC_COUNTRIES), sorted(L.FCC_COUNTRIES["v8"]),
     sorted(L.FCC_COUNTRIES["v6"]), L.LICENSED_CC, L.V6_CAPS_KEY, sorted(L.SYSTEM_PORTS.items())])
"#;
    let answer = common::run(common::command(script), &[]);
    let sorted = |of: &[i64]| {
        let mut of = of.to_vec();
        of.sort_unstable();
        of
    };
    let mut ports = SYSTEM_PORTS.to_vec();
    ports.sort_unstable();
    let rust = json!([
        [GENERIC_TX_RANGE.0, GENERIC_TX_RANGE.1],
        ["v6", "v8"],
        sorted(&FCC_V8),
        sorted(&FCC_V6),
        LICENSED_CC,
        V6_CAPS_KEY,
        ports,
    ]);
    assert_eq!(rust, answer[0]);
}

/// `f"{x:g}"`, which `power_limit`'s texts write its EIRP and its limit with.
#[test]
fn fmt_g_is_pythons() {
    let script = r#"
import struct
for bits in lines():
    say(format(struct.unpack("<d", struct.pack("<Q", bits))[0], "g"))
"#;
    let mut floats = vec![
        0.0,
        -0.0,
        1.0,
        30.0,
        36.0,
        23.5,
        -4.0,
        17.25,
        1e-4,
        9.99999e-5,
        0.0001234565,
        123456.0,
        999999.0,
        999999.5,
        1e6,
        1234567.0,
        1e16,
        1e21,
        5e-324,
        f64::MAX,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.5,
        2.5,
        1.0000005,
        12.34565,
        -1e-5,
        100000.0,
    ];
    let mut rng = Rng(0x9f0a7);
    for _ in 0..4000 {
        let x = f64::from_bits(rng.next());
        let near = (rng.below(2_000_000) as f64 - 1e6) / [1.0, 2.0, 8.0, 1e3][rng.below(4)];
        floats.extend([x, near]);
    }
    let bits: Vec<Value> = floats.iter().map(|x| json!(x.to_bits())).collect();
    for (x, answer) in floats.iter().zip(python(script, &bits)) {
        assert_eq!(json!(fmt_g(*x)), answer, "{x:e}");
    }
}

/// The known difference (`docs/design.md`): a channel's number past 64 bits is its nearest end,
/// where the Python keeps every digit.
#[test]
fn a_channels_number_past_64_bits_is_its_nearest_end() {
    let script = r#"
from airos_tui.device.limits import parse_regdomain_v6, parse_regdomain_v8
for data in lines():
    data = [{k: int(v[5:]) if isinstance(v, str) and v.startswith("$int:") else v
             for k, v in x.items()} if isinstance(x, dict) else x for x in data]
    say([[str(c.control), str(c.bw)] for c in parse_regdomain_v8(data) + parse_regdomain_v6(data)])
"#;
    let digits = "123456789012345678901234567890";
    let cases = [
        json!([format!("{digits} 5180 36 A 20 30.0 1")]),
        json!([format!("5180 5180 36 A {digits} 30.0")]),
        json!([{"control": format!("$int:-{digits}"), "bw": 20, "maxEirp": 30}]),
    ];
    let rust_cases = [
        json!([format!("{digits} 5180 36 A 20 30.0 1")]),
        json!([format!("5180 5180 36 A {digits} 30.0")]),
        json!([{"control": {"$int": format!("-{digits}")}, "bw": 20, "maxEirp": 30}]),
    ];
    let answers = python(script, &cases);
    let nearest = |text: &str| py::saturated(text).to_string();
    for (case, answer) in rust_cases.iter().zip(answers) {
        let mut rust = parse_regdomain_v8(case).unwrap();
        rust.extend(parse_regdomain_v6(case));
        let python: Vec<Vec<String>> = serde_json::from_value(answer).unwrap();
        assert!(
            python
                .iter()
                .flatten()
                .any(|n| n.trim_start_matches('-') == digits)
        );
        let ends: Vec<Vec<String>> = python
            .iter()
            .map(|c| c.iter().map(|n| nearest(n)).collect())
            .collect();
        let rust: Vec<Vec<String>> = rust
            .iter()
            .map(|c| vec![c.control.to_string(), c.bw.to_string()])
            .collect();
        assert_eq!(rust, ends, "{case}");
    }
}

/// E02-REQ-13 and 13.1: the recording holds configurations as plain dicts, never a
/// `{"$object": …}`, and gives `check_config` and `new_problems` no limits. (`device-client`'s
/// test reads its own.)
#[test]
fn the_recording_is_of_dicts_and_no_limits() {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
    let mut given = 0;
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let args = case["args"].as_array().unwrap();
        match case["fn"].as_str().unwrap() {
            "check_config" | "new_problems" => {
                assert_eq!(args.last(), Some(&Value::Null), "{line}");
                for cfg in &args[..args.len() - 1] {
                    Config::from_value(cfg).expect("a configuration");
                }
                given += 1;
            }
            "v6_active_antenna" => {
                Config::from_value(&args[0]).expect("a configuration");
            }
            _ => {}
        }
    }
    assert_eq!(given, 800);
    // (the helpers that only this unit has, beside what the recording reaches)
    assert_eq!(
        limits::sample(&[], -1),
        Err("IndexError: list index out of range".to_owned())
    );
}
