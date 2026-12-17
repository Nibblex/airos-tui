//! What gate does not see of `airos_tui/core/config.py`, against the repository's `python3 -I`
//! (AD-37): `Config`, `_find`, `_merge`, the patterns, the Data folder's path, the list of
//! `V8_OFF_BY_DEFAULT`, and the ints beyond `i64`, which the recording leaves out. And what the
//! recording holds: plain dicts, each of which `Config::from_value` reads (AD-36). The texts use
//! only characters that Unicode 15 (CI's Python 3.12) already had.

mod common;

use std::path::PathBuf;
use std::process::Command;

use airos_tui_core_config::port;
use airos_tui_core_config::port::config::{self, Config, Flavor, Updates};
use airos_tui_core_config::port::py::Pattern;
use common::{Rng, attempted, python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["what_is_no_configuration_is_refused"];
    common::without_python("no_live_test_here_passes_without_python", &offline);
}

/// A key as a file could have it, and what surrounds it there.
fn key(rng: &mut Rng) -> String {
    let name = rng.pick(&[
        "a",
        "b",
        "radio",
        "users",
        "ñ",
        "x+",
        "#c",
        "😀",
        "",
        "netconf.1",
    ]);
    let index = rng.pick(&["", ".1", ".2", ".10", ".٣", ".x", ".01", ".1.2"]);
    let tail = rng.pick(&["", "", ".status", ".password", ".devname", "."]);
    format!("{name}{index}{tail}")
}

fn value(rng: &mut Rng) -> &'static str {
    rng.pick(&[
        "1", "2", "", " ", "x=y", "enabled", "ñandú", "#", " 1 ", "'\"\\", "\u{1f}", "=", "1",
    ])
}

/// A file of those keys, which repeat: comments, blank lines, lines with no `=` or no key, and
/// every end of line.
fn file(rng: &mut Rng, keys: &[String]) -> String {
    let spaces = [
        "", "", "", " ", "\t", "\u{1c}", "\u{1f}", "\u{a0}", "\u{3000}", "\u{200b}", "\u{b}",
    ];
    let line = |rng: &mut Rng| {
        let line = match rng.below(12) {
            0 => format!("#{}={}", keys[0], value(rng)),
            1 => keys[0].clone(),
            2 => String::new(),
            3 => format!("={}", value(rng)),
            _ => {
                let key = &keys[rng.below(keys.len())];
                format!("{key}{}={}", rng.pick(&spaces), value(rng))
            }
        };
        let ends = [
            "\n", "\n", "\n", "\r\n", "\r", "\n\n", "\u{85}", "\u{2028}", "",
        ];
        format!("{}{line}{}", rng.pick(&spaces), rng.pick(&ends))
    };
    (0..rng.below(12)).map(|_| line(rng)).collect()
}

/// `flavor` is what the program gives the Python's: a device's, or nothing.
const FLAVORS: [(Option<&str>, Flavor); 3] = [
    (Some("v8"), Flavor::V8),
    (None, Flavor::V8),
    (Some("v6"), Flavor::V6),
];

#[test]
fn a_repeated_key_has_the_value_its_web_reads() {
    let cases: Vec<Value> = FLAVORS
        .iter()
        .map(|(flavor, _)| json!(["a=1\nb=2\na=3\n", flavor]))
        .collect();
    let script = r#"
from airos_tui.core.config import Config
for text, flavor in lines():
    cfg = Config(text, flavor)
    say([cfg.get("a"), list(cfg.repeated.items()), cfg.text()])
"#;
    for ((_, flavor), answer) in FLAVORS.iter().zip(python(script, &cases)) {
        let cfg = Config::new("a=1\nb=2\na=3\n", *flavor);
        let a = if *flavor == Flavor::V6 { "1" } else { "3" };
        let repeated: Vec<_> = cfg.repeated.iter().collect();
        let expected = json!([a, [["a", ["1", "3"]]], format!("a={a}\nb=2\n")]);
        assert_eq!(
            json!([cfg.get("a"), repeated, cfg.text(None)]),
            expected,
            "{flavor:?}"
        );
        assert_eq!(answer, expected, "{flavor:?}");
    }
}

/// Everything that tells one `Config` from another, its orders included.
fn shown(cfg: &Config) -> Value {
    let entries: Vec<_> = cfg.keys().map(|key| (key, cfg.get(key))).collect();
    let repeated: Vec<_> = cfg.repeated.iter().collect();
    json!([
        entries,
        repeated,
        cfg.len(),
        cfg.text(None),
        cfg.text(Some(&config::V8_STRIP_RE))
    ])
}

/// Two files, then changes of the first one: `[key, value]` sets it, `[key]` deletes it, and a dict
/// goes through `_merge`.
const CONFIGS: &str = r#"
from airos_tui.core.config import Config, _merge, V8_STRIP_RE
def shown(cfg):
    return [[[k, cfg.get(k)] for k in cfg.keys()], [[k, v] for k, v in cfg.repeated.items()],
            len(cfg), cfg.text(), cfg.text(skip=V8_STRIP_RE)]
for text, other, flavor, changes in lines():
    cfg, other = Config(text, flavor), Config(other, flavor)
    copy, out = cfg.copy(), [shown(cfg), cfg.diff(other), other.diff(cfg)]
    for change in changes:
        if isinstance(change, dict):
            assert _merge(copy, change) is copy
        elif len(change) == 2:
            copy.set(*change)
        else:
            copy.delete(*change)
        out.append([change[0] in copy if isinstance(change, list) else None, shown(copy)])
    say([*out, cfg.diff(copy), cfg.diff(cfg), shown(cfg)])
"#;

fn change(rng: &mut Rng, keys: &[String]) -> Value {
    let key = |rng: &mut Rng| &keys[rng.below(keys.len())];
    match rng.below(3) {
        0 => json!([key(rng), value(rng)]),
        1 => json!([key(rng)]),
        _ => {
            let mut updates = serde_json::Map::new();
            for _ in 0..rng.below(5) {
                let value = [None, Some(value(rng))][rng.below(2)];
                updates.insert(key(rng).clone(), json!(value));
            }
            Value::Object(updates)
        }
    }
}

#[test]
fn a_configuration_is_read_and_changed_as_python_does() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let mut cases = Vec::new();
    for fixed in [
        "",
        "\n",
        "a",
        "=",
        "=x\na=1\n=y\na=2",
        "a=1\na=2\n=x",
        "#a=1\na=2\na=3",
        " a =1\na=1",
        "a=1\r\na=1\r\n",
        "a=\nb==\na=",
        "\u{feff}a=1\na=2",
        "users.1.password=-\nx=1\n",
    ] {
        cases.push(json!([
            fixed,
            "a=1\nñ=2",
            "v6",
            [["a", "9"], ["a"], ["a", "1"]]
        ]));
        cases.push(json!([fixed, "", "v8", [["a"], {"a": "5", "x": null}]]));
    }
    for i in 0..1500 {
        let keys: Vec<String> = (0..4).map(|_| key(&mut rng)).collect();
        let (text, flavor) = (file(&mut rng, &keys), FLAVORS[i % 3].0);
        // (the other one, half the times, close to it)
        let other = if i % 2 == 0 {
            format!("{text}\n{}", file(&mut rng, &keys))
        } else {
            file(&mut rng, &keys)
        };
        let changes: Vec<Value> = (0..rng.below(5)).map(|_| change(&mut rng, &keys)).collect();
        cases.push(json!([text, other, flavor, changes]));
    }
    let mut repeated = 0;
    for (case, answer) in cases.iter().zip(python(CONFIGS, &cases)) {
        let text = |i: usize| case[i].as_str().unwrap_or_default();
        let flavor = if text(2) == "v6" {
            Flavor::V6
        } else {
            Flavor::V8
        };
        let (cfg, other) = (Config::new(text(0), flavor), Config::new(text(1), flavor));
        repeated += cfg.repeated.len();
        let mut copy = cfg.copy();
        let mut out = vec![
            shown(&cfg),
            json!(cfg.diff(&other)),
            json!(other.diff(&cfg)),
        ];
        for change in case[3].as_array().expect("a list") {
            let key = change[0].as_str();
            match change {
                Value::Object(updates) => {
                    let value = |v: &Value| v.as_str().map(str::to_owned);
                    let updates = updates.iter().map(|(k, v)| (k.clone(), value(v)));
                    config::merge(&mut copy, &updates.collect::<Updates>());
                }
                _ => match change[1].as_str() {
                    Some(value) => copy.set(key.expect("a key"), value),
                    None => copy.delete(key.expect("a key")),
                },
            }
            out.push(json!([key.map(|key| copy.contains(key)), shown(&copy)]));
        }
        assert_eq!(cfg.is_empty(), cfg.keys().next().is_none());
        out.extend([json!(cfg.diff(&copy)), json!(cfg.diff(&cfg)), shown(&cfg)]);
        assert_eq!(json!(out), answer, "{case}");
    }
    assert!(
        repeated > 500,
        "{repeated} repeated keys: the files hardly vary"
    );
}

#[test]
fn find_is_pythons() {
    let script = r#"
from airos_tui.core.config import Config, _find
for text, prefix, match in lines():
    say(attempt(lambda: _find(Config(text), prefix, **match)))
"#;
    let mut rng = Rng(99);
    let mut cases = vec![
        json!(["p.2.k=v\np.1.k=v\np.10.k=w", "p", {"k": "v"}]),
        json!(["p.2.k=v\np.1.k=w", "p", {}]),
        json!(["p.1.k=v\np.1.j=x\np.2.k=v\np.2.j=y", "p", {"k": "v", "j": "y"}]),
        json!([format!("p.{}.k=v", "1".repeat(4301)), "p", {"k": "v"}]),
        json!([format!("p.{}.k=v", "1".repeat(4301)), "q", {"k": "v"}]),
    ];
    for _ in 0..1500 {
        let prefix = rng.pick(&["p", "ñ", "p.1.q", "x+", ""]);
        let line = |rng: &mut Rng| {
            let index = rng.pick(&["1", "2", "3", "10", "02", "٣", "-1", "", "1x", "²"]);
            let other = rng.pick(&["", "", "", "p", "x"]);
            let (key, value) = (rng.pick(&["k", "j", "k.l"]), rng.pick(&["v", "w", ""]));
            format!("{prefix}{other}.{index}.{key}={value}\n")
        };
        let text: String = (0..rng.below(8)).map(|_| line(&mut rng)).collect();
        let mut wanted = serde_json::Map::new();
        for _ in 0..rng.below(3) {
            let value = rng.pick(&["v", "v", "w", ""]);
            wanted.insert(rng.pick(&["k", "j"]).to_owned(), json!(value));
        }
        cases.push(json!([text, prefix, wanted]));
    }
    let mut found = 0;
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let cfg = Config::new(case[0].as_str().expect("a text"), Flavor::V8);
        let wanted: Vec<(&str, &str)> = (case[2].as_object().expect("a dict").iter())
            .map(|(k, v)| (k.as_str(), v.as_str().expect("a text")))
            .collect();
        let rust = config::find(&cfg, case[1].as_str().expect("a text"), &wanted);
        found += usize::from(matches!(rust, Ok(Some(_))));
        assert_eq!(rust.map(|n| json!(n)), attempted(&answer), "{case}");
    }
    assert!(
        (300..1200).contains(&found),
        "{found} found: the cases hardly vary"
    );
}

#[test]
fn the_patterns_match_what_pythons_do() {
    let patterns: [&Pattern; 10] = [
        &config::WEB_IPV4_RE,
        &config::PROTECTED_RE,
        &config::V8_STRIP_RE,
        &config::NET_RE,
        &config::WIFI_RE,
        &config::IPV4_KEY_RE,
        &config::NETMASK_KEY_RE,
        &config::ROUTE_MASK_RE,
        &config::KEY_NAME_RE,
        &config::INT_RE,
    ];
    // (each as the program uses it)
    let script = r#"
import airos_tui.core.config as C
for text in lines():
    say([bool(used(text)) for used in (
        C.WEB_IPV4_RE.fullmatch, C.PROTECTED_RE.match, C.V8_STRIP_RE.match, C.NET_RE.match,
        C.WIFI_RE.match, C.IPV4_KEY_RE.match, C.NETMASK_KEY_RE.match, C.ROUTE_MASK_RE.match,
        C.KEY_NAME_RE.match, C.INT_RE.fullmatch)])
"#;
    let keys = [
        "users.N.password",
        "mac-telnetd.users.N.password",
        "system.cfg.version",
        "system.cfg.editor.webui",
        "netconf.N.ip",
        "netconf.N.netmask",
        "route.N.gateway",
        "route.N.netmask",
        "route6.N.netmask",
        "resolv.nameserver.N.ip",
        "dhcpc.N.fallback",
        "dhcpc.N.fallback_netmask",
        "dhcpd.N.start",
        "dhcpd.N.end",
        "dhcpd.N.netmask",
        "ppp.N.fallback",
        "ppp.N.fallback_netmask",
        "bridge.N.port",
        "vlan.N.id",
        "netmode",
        "httpd.port",
        "radio.N.freq",
        "wireless.N.ssid",
        "aaa.N.x",
        "wpasupplicant.N.x",
        "N",
        "-N",
        "N.N.N.N",
        "0.0.0.0",
        "255.255.255.255",
        "256.1.1.1",
        "01.2.3.4",
        "1.2.3",
        "a-b_c.d",
        "AZ.ZA",
        "ZA.AZ",
    ];
    let indices = [
        "1", "20", "199", "200", "249", "250", "260", "٣", "", "x", "1 ", "²",
    ];
    let ends = ["", "\n", "\n\n", " ", "x", ".", "\u{85}"];
    let mut texts = Vec::new();
    for key in keys {
        for index in indices {
            for end in ends {
                let key = key.replace('N', index);
                texts.extend([json!(format!("{key}{end}"))]);
            }
            let key = key.replace('N', index);
            texts.extend([
                json!(format!(" {key}")),
                json!(format!("x{key}")),
                json!(format!("\n{key}")),
            ]);
            texts.push(json!(key.replace('.', "_")));
        }
    }
    let mut matched = [0; 10];
    for (text, answer) in texts.iter().zip(python(script, &texts)) {
        let rust = patterns.map(|pattern| pattern.is_match(text.as_str().expect("a text")));
        for (count, hit) in matched.iter_mut().zip(rust) {
            *count += usize::from(hit);
        }
        assert_eq!(json!(rust), answer, "{text}");
    }
    assert!(
        matched.iter().all(|&count| count > 0),
        "a pattern matches nothing: {matched:?}"
    );
}

#[test]
fn the_statuses_off_by_default_are_pythons() {
    let script = "from airos_tui.core.config import V8_OFF_BY_DEFAULT\nfor _ in lines():\n    \
                  say(sorted(V8_OFF_BY_DEFAULT))";
    let mut rust = config::V8_OFF_BY_DEFAULT;
    rust.sort_unstable();
    assert_eq!(json!(rust.as_slice()), python(script, &[json!(null)])[0]);
}

/// E02-REQ-13: the recording of each function that takes a `Config`.
#[test]
fn a_recorded_configuration_is_a_dict_that_from_value_reads() {
    let recording = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("cases.jsonl");
    let recording = std::fs::read_to_string(recording).expect("the recording");
    assert!(!recording.contains(r#""$object""#), "an object, not a dict");
    let mut configs = Vec::new();
    let mut functions = std::collections::BTreeSet::new();
    for line in recording.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let function = case["fn"].as_str().expect("a name").to_owned();
        if [
            "_on",
            "_indices",
            "_next_index",
            "_has",
            "_v8_on",
            "_cfg_def",
            "_model_bool",
        ]
        .contains(&function.as_str())
        {
            configs.push(case["args"][0].clone());
            functions.insert(function);
        }
    }
    assert_eq!(
        (functions.len(), configs.len() >= 7 * 100),
        (7, true),
        "{}",
        configs.len()
    );
    let script = r#"
from airos_tui.core.config import Config
for d in lines():
    cfg = Config()
    cfg._d = d
    say([[k, cfg.get(k)] for k in cfg.keys()])
"#;
    for (recorded, answer) in configs.iter().zip(python(script, &configs)) {
        let cfg = Config::from_value(recorded).expect("a configuration");
        let entries: Vec<_> = cfg.keys().map(|key| (key, cfg.get(key))).collect();
        assert_eq!(json!(entries), answer, "{recorded}");
        assert!(cfg.repeated.is_empty());
    }
}

#[test]
fn what_is_no_configuration_is_refused() {
    let whole = json!({"$object": "Config", "attrs": {"_d": {"a": "1"}, "repeated": {}}});
    for (value, error) in [
        (
            whole,
            "TypeError: a configuration holds texts, and attrs is dict",
        ),
        (
            json!({"a": 1}),
            "TypeError: a configuration holds texts, and a is int",
        ),
        (
            json!([["a", "1"]]),
            "AttributeError: 'list' object has no attribute 'get'",
        ),
        (
            json!(null),
            "AttributeError: 'NoneType' object has no attribute 'get'",
        ),
    ] {
        assert_eq!(
            Config::from_value(&value).map(|_| ()),
            Err(error.to_owned()),
            "{value}"
        );
    }
    // A dict that would read as a marker, as the bridge writes it.
    let cfg = Config::from_value(&json!({"$object": {"$int": "5"}})).expect("a dict");
    assert_eq!(cfg.get("$int"), Some("5"));
}

/// A folder under the system's temporary one, deleted when dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Set in the process that `the_data_folder_is_pythons` starts.
const CHILD: &str = "AIROS_TUI_CORE_CONFIG_DATA_DIR_CHILD";

/// E02-REQ-18. The environment is the process's: `std::env::set_var` is `unsafe`.
#[test]
fn the_data_folder_is_pythons() {
    if std::env::var_os(CHILD).is_some() {
        println!("<{}>", config::data_dir().display());
        return;
    }
    let folder = std::env::temp_dir().join(format!("airos-tui-core-config-{}", std::process::id()));
    let folder = Scratch(folder);
    std::fs::create_dir_all(&folder.0).expect("a folder");
    let inside = |name: &str| folder.0.join(name).display().to_string();
    let (data, home) = (inside("data"), inside("home"));
    let script = "from airos_tui.core.config import DATA_DIR\nsay(DATA_DIR)";
    for (xdg, home) in [
        (Some(data.as_str()), Some(home.as_str())),
        (Some(&format!("{data}/")), Some(&home)),
        (Some("a relative one"), Some(&home)),
        (Some(""), Some(&home)),
        (None, Some(&home)),
        (None, Some(&format!("{home}/"))),
        (None, Some("")),
        (None, Some("/")),
        (None, None),
    ] {
        let within = |mut command: Command| {
            for (name, value) in [("XDG_DATA_HOME", xdg), ("HOME", home)] {
                match value {
                    Some(value) => command.env(name, value),
                    None => command.env_remove(name),
                };
            }
            command
        };
        let mut child = Command::new(std::env::current_exe().expect("this binary's path"));
        child
            .args(["--exact", "the_data_folder_is_pythons", "--nocapture"])
            .env(CHILD, "1");
        let output = within(child).output().expect("this binary starts");
        let output = String::from_utf8(output.stdout).expect("UTF-8");
        let answer = common::run(within(common::command(script)), &[]);
        let python = answer[0].as_str().expect("a path");
        assert!(
            output.contains(&format!("<{python}>")),
            "{xdg:?} {home:?}: {python}, not {output}"
        );
    }
    let made = std::fs::read_dir(&folder.0).expect("the folder").count();
    assert_eq!(made, 0, "files in the Data folder's place");
}

/// Two known differences that the maintainer accepted (`docs/design.md`). The number of a key: one
/// beyond `i64`, or the next one, is an error, and the Python goes on with it.
#[test]
fn an_index_beyond_i64_is_an_error() {
    let long = "1".repeat(4301);
    // (an index as the key has it, and as the Python gives it)
    let cases = [
        ("9223372036854775807", "9223372036854775807"),
        ("9223372036854775808", "9223372036854775808"),
        ("0099999999999999999999", "99999999999999999999"),
        ("٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩", "99999999999999999999"),
        (&long, ""),
    ];
    let script = r#"
import airos_tui.core.config as C
for n in lines():
    cfg = {f"p.{n}.k": "y", "p.5.k": "x"}
    say([attempt(lambda: str(f())) for f in (
        lambda: C._indices(cfg, "p"), lambda: C._find(cfg, "p", k="y"),
        lambda: C._next_index(cfg, "p"))])
"#;
    let inputs = cases.map(|(n, _)| json!(n));
    for ((n, whole), answer) in cases.into_iter().zip(python(script, &inputs)) {
        let cfg = json!({(format!("p.{n}.k")): "y", "p.5.k": "x"});
        let cfg = Config::from_value(&cfg).expect("a configuration");
        let rust = [
            config::indices(&cfg, "p").map(|found| json!(format!("{found:?}"))),
            config::find(&cfg, "p", &[("k", "y")]).map(|n| json!(n.map(|n| n.to_string()))),
            config::next_index(&cfg, "p").map(|n| json!(n.to_string())),
        ];
        let python = [0, 1, 2].map(|i| attempted(&answer[i]));
        let error = |n: &str| {
            let message = format!("The number in p.{n} is too big for this version.");
            Err(format!("ValueError: {message}"))
        };
        if n == long {
            assert!(python[1].is_err());
            assert_eq!(rust, python);
            continue;
        }
        assert_eq!(python[0], Ok(json!(format!("[5, {whole}]"))), "{n}");
        // (it looks for the key with the number as `str()` writes it)
        if n == whole {
            assert_eq!(python[1], Ok(json!(whole)), "the Python finds {n}");
        }
        if n == "9223372036854775807" {
            assert_eq!(rust[..2], python[..2]);
            assert_eq!(rust[2], error("9223372036854775808"));
        } else {
            assert_eq!(rust, [error(n), error(n), error(n)]);
        }
    }
}

/// The other one, a value: an int beyond `i64` is its nearest end. Whether there is one, and any
/// range check of it, is as in the Python.
#[test]
fn an_int_beyond_i64_is_its_nearest_end() {
    let wholes = [
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
        "100000000000000000000",
        "99999999999999999999",
        "-100000000000000000000",
        "+0099999999999999999999999",
        "10000000000000000000000000000.0",
        "1000000000000000000000000000001",
        "9007199254740993",
        "9007199254740992",
        "1e30",
        "0xffffffffffffffff",
        "0x8000000000000000",
        "0x10000000000000000",
        "0x1fffffffffffff",
        "0x20000000000001",
        "-0xffffffffffffffffff",
        "0x0",
        "-0",
        "00",
        "0x",
        "123456789012345678901234567890:2",
        "1:0xfffffffffffffffffffff",
    ];
    let mut texts = wholes.map(String::from).to_vec();
    texts.extend([
        "1".repeat(400),
        format!("1{}", "0".repeat(22)),
        format!("1{}", "0".repeat(23)),
        "1".repeat(4301),
        format!("0x{}", "f".repeat(255)),
        format!("0x{}", "f".repeat(256)),
        format!("0x1{}", "0".repeat(255)),
        format!("0x{}", "f".repeat(400)),
        format!("0x000{}", "8".repeat(301)),
        format!("0xfffffffffffff7{}", "f".repeat(242)),
        format!("0xfffffffffffff8{}", "0".repeat(242)),
    ]);
    let script = r#"
import airos_tui.core.config as C
def near(x):
    if isinstance(x, list):
        return [near(n) for n in x]
    return max(-2 ** 63, min(x, 2 ** 63 - 1)) if isinstance(x, int) else x
for text in lines():
    say([attempt(lambda: near(f())) for f in (
        lambda: C._int(text), lambda: C._freqs(f"1,{text}"), lambda: C.js_parse_int(text),
        lambda: C.js_int_like(text), lambda: C.port_kind(text),
        lambda: repr(C.js_number(text)))])
"#;
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    for (text, answer) in texts.iter().zip(python(script, &inputs)) {
        let t = || text.clone();
        let rust = [
            port::_int(json!(text)),
            port::_freqs(Some(format!("1,{text}"))).map(Value::from),
            port::js_parse_int(json!(text)).map(Value::from),
            port::js_int_like(t()).map(Value::from),
            port::port_kind(json!(text)).map(Value::from),
            port::js_number(t()).map(|x| json!(port::py::float_repr(x))),
        ];
        let answers = answer.as_array().expect("a list");
        assert_eq!(answers.len(), rust.len());
        for (i, (rust, python)) in rust.into_iter().zip(answers).enumerate() {
            assert_eq!(rust, attempted(python), "function {i} of {text}");
        }
    }
}

/// The same for what takes a float; its text has every digit.
#[test]
fn a_float_beyond_i64_is_its_nearest_end() {
    let floats = [
        1e15,
        9.3e18,
        9_223_372_036_854_775_808.0,
        1e19,
        -1e19,
        1e300,
        -9.3e18,
        -1e15,
    ];
    let script = r#"
import airos_tui.core.config as C
for x in lines():
    near = max(-2 ** 63, min(int(x), 2 ** 63 - 1))
    assert near == max(-2 ** 63, min(C.js_round(x), 2 ** 63 - 1)) == max(
        -2 ** 63, min(C._int(x), 2 ** 63 - 1))
    say([near, C._fmt_countdown(near), C.js_to_fixed(x, 2), C.js_str(x)])
"#;
    let inputs: Vec<Value> = floats.iter().map(|x| json!(x)).collect();
    for (x, answer) in floats.iter().zip(python(script, &inputs)) {
        assert_eq!(
            port::js_round(*x),
            Ok(answer[0].as_i64().expect("an int")),
            "{x:e}"
        );
        assert_eq!(port::_int(json!(x)).as_ref(), Ok(&answer[0]), "{x:e}");
        let texts = [
            port::_fmt_countdown(json!(x)),
            port::js_to_fixed(*x, 2),
            port::js_str(json!(x)),
        ];
        for (i, text) in texts.into_iter().enumerate() {
            assert_eq!(text.map(Value::from).as_ref(), Ok(&answer[i + 1]), "{x:e}");
        }
    }
}

/// What the domain does not give them: no number, no end, and a negative that rounds to zero.
#[test]
fn odd_floats_are_rounded_as_python_does() {
    let script = r#"
import airos_tui.core.config as C
for text in lines():
    x = float(text)
    say([attempt(lambda: C.js_round(x)), attempt(lambda: C.js_to_fixed(x, 2))])
"#;
    let texts = [
        "nan", "inf", "-inf", "-0.0", "-0.001", "-0.004", "-0.005", "-0.5", "-0.6",
    ];
    for (text, answer) in texts.iter().zip(python(script, &texts.map(Value::from))) {
        let x: f64 = text.parse().expect("a float");
        let rust = port::js_round(x).map(Value::from);
        assert_eq!(rust, attempted(&answer[0]), "js_round({text})");
        let rust = port::js_to_fixed(x, 2).map(Value::from);
        assert_eq!(rust, attempted(&answer[1]), "js_to_fixed({text}, 2)");
    }
}
