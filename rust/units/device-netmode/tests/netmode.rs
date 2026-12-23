//! What gate does not see of `airos_tui/device/netmode.py`, against the repository's `python3 -I`
//! (AD-37): the five functions that give, copy or change a `Config`, key by key and in order
//! (E03-REQ-20), on random configurations and on whole ones, the simulator's and a real antenna's;
//! that these cases run every line that the recording does not (E03-REQ-20.2); the constants
//! (E03-REQ-19.2); and a bridge that is its own port (E03-REQ-09). And what the recording holds:
//! configurations that are plain dicts and change the answers (E03-REQ-17.5), but not the numbers
//! past 64 bits. The messages in Spanish are in `spanish.rs`. Every value that a test writes is
//! made up (INV-4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use airos_tui_core_config::port::config::{Config, Updates, dict, merge};
use airos_tui_device_netmode::port;
use airos_tui_device_netmode::port::mgmt_vlan::{
    BRIDGE_EBTABLES, DEFAULT_MTU, MGMT_VLAN_RANGE, plan_mgmt_vlan, renumber,
};
use airos_tui_device_netmode::port::netmode::{
    RECURSION_LIMIT, SIDE_TEXT, iface_side, netmode_template, restore_network, side_inside,
    switch_netmode,
};
use airos_tui_testing::{Rng, attempt, command, left_out, python, run, without_python};
use serde_json::{Map, Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = [
        "numbers_past_64_bits_are_errors_or_the_nearest",
        "the_recorded_configurations_are_dicts_and_change_the_answers",
    ];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.2: by name and in order. A name in capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import netmode
names = [n for n in netmode.__all__ if n == n.upper()]
values = [getattr(netmode, n) for n in names]
say([[n, list(v.items()) if isinstance(v, dict) else v] for n, v in zip(names, values)])
"#;
    let answer = run(command(script), &[]).expect("what python3 answers");
    let rust = json!([
        ["DEFAULT_MTU", DEFAULT_MTU],
        ["MGMT_VLAN_RANGE", MGMT_VLAN_RANGE],
        ["SIDE_TEXT", SIDE_TEXT],
        ["_BRIDGE_EBTABLES", BRIDGE_EBTABLES],
    ]);
    assert_eq!(answer, [rust]);
}

/// Takes the lines of the module to watch (`missed`), and then calls each case, `[function,
/// argument…]`, and gives a configuration as its pairs, in order. After the last one, which of
/// those lines never ran, or null where `sys.monitoring` is missing (before 3.12).
const CALLS: &str = r#"
from airos_tui.core.config import Config, _merge
from airos_tui.device import netmode

def watched(module, missed):
    if not hasattr(sys, "monitoring"):
        return None
    left, tool = set(), sys.monitoring
    for lines in missed.split(", "):
        first, _, last = lines.partition("-")
        left.update(range(int(first), int(last or first) + 1))
    def ran(code, line):
        if code.co_filename == module.__file__:
            left.discard(line)
        return tool.DISABLE
    tool.use_tool_id(tool.COVERAGE_ID, "live tests")
    tool.register_callback(tool.COVERAGE_ID, tool.events.LINE, ran)
    tool.set_events(tool.COVERAGE_ID, tool.events.LINE)
    return left

left = watched(netmode, next(lines()))

def config(entries):
    cfg = Config()
    for key, value in entries.items():
        cfg.set(key, value)
    return cfg

def pairs(cfg):
    return [[key, cfg.get(key)] for key in cfg.keys()]

def template(*args):
    return pairs(netmode.netmode_template(*args))

def switch(cfg, flavor, target, board):
    before = config(cfg)
    new = netmode.switch_netmode(before, flavor, target, board)
    return [pairs(new), pairs(netmode.restore_network(new, before, flavor))]

def restore(cfg, original, flavor):
    return pairs(netmode.restore_network(config(cfg), config(original), flavor))

def renumber(cfg, prefix):
    cfg = config(cfg)
    netmode._renumber(cfg, prefix)
    return pairs(cfg)

def mgmt_vlan(cfg, ids):
    cfg, out = config(cfg), []
    for vlan_id in ids:
        updates = netmode.plan_mgmt_vlan(cfg, vlan_id)
        out.append(list(updates.items()))
        _merge(cfg, updates)
    return [out, pairs(cfg)]

for name, *args in lines():
    say(attempt(lambda: globals()[name](*args)))
say(None if left is None else sorted(left))
"#;

fn pairs(cfg: &Config) -> Value {
    cfg.keys().map(|key| json!([key, cfg.get(key)])).collect()
}

fn items(updates: &Updates) -> Value {
    (updates.iter())
        .map(|(key, value)| json!([key, value]))
        .collect()
}

/// The port's answer to a case, as `CALLS` writes the Python's.
fn answer(case: &Value) -> Result<Value, String> {
    let cfg = |i: usize| Config::from_value(&case[i]);
    let text = |i: usize| case[i].as_str();
    let flag = |i: usize| case[i].as_bool().expect("a yes or no");
    match text(0).expect("a function") {
        "template" => {
            let target = text(2).expect("a mode");
            Ok(pairs(&netmode_template(text(1), target, flag(3), flag(4))?))
        }
        "switch" => {
            let (before, board) = (cfg(1)?, dict(&case[4])?);
            let new = switch_netmode(&before, text(2), text(3).expect("a mode"), board)?;
            let back = restore_network(&new, &before, text(2))?;
            Ok(json!([pairs(&new), pairs(&back)]))
        }
        "restore" => Ok(pairs(&restore_network(&cfg(1)?, &cfg(2)?, text(3))?)),
        "renumber" => {
            let mut cfg = cfg(1)?;
            renumber(&mut cfg, text(2).expect("a prefix"))?;
            Ok(pairs(&cfg))
        }
        "mgmt_vlan" => {
            let (mut cfg, mut out) = (cfg(1)?, Vec::new());
            for id in case[2].as_array().expect("the IDs") {
                let updates = plan_mgmt_vlan(&cfg, id.as_i64())?;
                out.push(items(&updates));
                merge(&mut cfg, &updates);
            }
            Ok(json!([out, pairs(&cfg)]))
        }
        other => panic!("{other} has no call here"),
    }
}

/// The lines of the module that the recording does not run, as `record` writes them: `60-68, 321`.
fn missed() -> Value {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("recorded-from.json")).expect("its fingerprint");
    let from: Value = serde_json::from_str(&text).expect("JSON");
    let files = from["coverage"]["files"].as_array().expect("files");
    let module = files.iter().find(|file| file["file"] == from["unit"]);
    module.expect("the module's lines")["missed"].clone()
}

/// Some cases with the Python's answers, and the lines that they left without running.
struct Live {
    cases: Vec<Value>,
    answers: Vec<Value>,
    left: Option<BTreeSet<i64>>,
}

impl Live {
    fn new(cases: Vec<Value>) -> Self {
        let inputs = [&[missed()], cases.as_slice()].concat();
        let mut answers = run(command(CALLS), &inputs).expect("what python3 answers");
        let left = answers.pop().expect("the lines that never ran");
        let left = left.as_array();
        assert_eq!(answers.len(), cases.len(), "an answer for each case");
        Self {
            left: left.map(|left| left.iter().map(|n| n.as_i64().expect("a line")).collect()),
            answers,
            cases,
        }
    }

    /// Compares each answer with the port's, and gives them back beside their cases.
    fn same(&self) -> impl Iterator<Item = (&Value, &Value)> {
        for (case, python) in self.cases.iter().zip(&self.answers) {
            // (as text: a JSON object compares its keys in any order)
            let rust = attempt(answer(case)).to_string();
            assert_eq!(rust, python.to_string(), "{case}");
        }
        self.cases.iter().zip(&self.answers)
    }
}

/// E03-REQ-20.5: whole configurations, each with its board and its web: the simulator's of both
/// webs, as bridge and as router, as access point and as station, and the real one of airOS 8,
/// anonymized, a bridge. The simulator has none of SOHO: `soho` makes it.
static WHOLE: LazyLock<Vec<(Value, Value, &str)>> = LazyLock::new(|| {
    let script = r#"
import pathlib
import airos_simulator
from airos_tui.core.config import Config
from airos_tui.device.limits import parse_kv
def entries(text):
    cfg = Config(text)
    return {key: cfg.get(key) for key in cfg.keys()}
for version, mode, station in lines():
    if version:
        device = airos_simulator.Device(version, "made-up", "made-up", 1, 60, mode=mode,
                                        station=station)
        say([entries(airos_simulator.cfg_text(device.running)), airos_simulator.BOARD[version]])
    else:
        real = pathlib.Path(sys.argv[1], "tests/fixtures/real/airos8.7.14-nanostation5ac-sta.cfg")
        say([entries(real.read_text()), parse_kv(real.with_suffix(".board.info").read_text())])
"#;
    let mut devices = vec![json!([null, null, null])];
    for version in [8, 6] {
        for mode in ["bridge", "router"] {
            devices.extend([false, true].map(|station| json!([version, mode, station])));
        }
    }
    let answers = python(script, &devices).into_iter().zip(&devices);
    let whole = answers.map(|(answer, device)| {
        let web = if device[0] == 6 { "v6" } else { "v8" };
        (answer[0].clone(), answer[1].clone(), web)
    });
    let whole: Vec<(Value, Value, &str)> = whole.collect();
    let sizes = whole
        .iter()
        .map(|(cfg, ..)| cfg.as_object().map_or(0, Map::len));
    assert!(
        sizes.min() > Some(100),
        "configurations of too few keys to be whole"
    );
    whole
});

const WEBS: [Option<&str>; 3] = [Some("v8"), Some("v6"), None];
const MODES: [&str; 3] = ["bridge", "router", "soho"];

/// A configuration that is being drawn: each key most times.
struct Draw<'a> {
    rng: &'a mut Rng,
    cfg: Vec<(String, Value)>,
}

impl Draw<'_> {
    /// `key` with one of `values`, `of_ten` times of ten.
    fn put(&mut self, of_ten: usize, key: String, values: &[&str]) {
        if self.rng.below(10) < of_ten {
            let value = self.rng.pick(values);
            self.cfg.push((key, value.into()));
        }
    }

    /// Up to `most` numbers of an entry: with gaps, out of order, and as few keys write them.
    fn numbers(&mut self, most: usize) -> Vec<&'static str> {
        let count = self.rng.below(most + 1);
        let any = [
            "1", "1", "2", "2", "3", "4", "5", "7", "12", "03", "٤", "x", "",
        ];
        (0..count).map(|_| self.rng.pick(&any)).collect()
    }

    /// The configuration, its keys sometimes in any order.
    fn done(mut self) -> Value {
        if self.rng.below(2) == 0 {
            for i in (1..self.cfg.len()).rev() {
                let j = self.rng.below(i + 1);
                self.cfg.swap(i, j);
            }
        }
        Value::Object(self.cfg.drain(..).collect())
    }
}

/// A network at random: interfaces, bridges, VLANs, aliases, routes and what follows an interface,
/// with the radio's and WPA's keys that the bridges' firewall reads.
fn network(rng: &mut Rng) -> Value {
    let on = ["enabled", "enabled", "enabled", "enabled", "disabled", ""];
    let devices = [
        "br0",
        "br0",
        "br1",
        "eth0",
        "ath0",
        "eth1",
        "eth0.7",
        "ath0.7",
        "eth0.None",
        "None.7",
        "ñ",
    ];
    let mut draw = Draw {
        rng,
        cfg: Vec::new(),
    };
    let modes = [
        "bridge", "bridge", "bridge", "Bridge", "router", "soho", "", "x",
    ];
    draw.put(8, "netmode".into(), &modes);
    draw.put(
        8,
        "radio.1.mode".into(),
        &["master", "Master", "managed", ""],
    );
    for key in [
        "wireless.1.wds.status",
        "wireless.1.macclone",
        "aaa.status",
        "aaa.1.status",
        "wpasupplicant.status",
        "wpasupplicant.device.1.status",
        "bridge.status",
        "vlan.status",
        "route.status",
        "dhcpc.status",
        "ebtables.status",
        "ebtables.sys.status",
        "ebtables.sys.arpnat.status",
        "ebtables.sys.eap.1.status",
        "ebtables.sys.vlan.4.status",
        "ebtables.sys.fw.status",
        "upnpd.status",
    ] {
        draw.put(5, key.into(), &on);
    }
    draw.put(7, "aaa.1.wpa.mode".into(), &["0", "2", "x"]);
    let proto = "wpasupplicant.profile.1.network.1.proto.1";
    draw.put(5, format!("{proto}.mode"), &["0", "1"]);
    let key = "wpasupplicant.profile.1.network.1.key_mgmt.1.name";
    draw.put(7, key.into(), &["NONE", "WPA-PSK"]);
    draw.put(7, "wireless.1.ssid".into(), &["made-up ñ", "a=b"]);
    for n in draw.numbers(5) {
        let at = |field: &str| format!("netconf.{n}.{field}");
        draw.put(9, at("devname"), &devices);
        draw.put(8, at("status"), &on);
        draw.put(7, at("role"), &["mlan", "mlan", "wan", "lan", ""]);
        draw.put(7, at("ip"), &["10.9.0.7", "0.0.0.0", ""]);
        draw.put(5, at("netmask"), &["255.255.255.0", "255.255.0.0"]);
        draw.put(5, at("mtu"), &["1500", "1400", ""]);
        draw.put(5, at("autoip.status"), &on);
        draw.put(3, at("ip6.status"), &on);
        draw.put(3, at("ip6.1.addr"), &["fd00::7"]);
        for a in ["1", "4"] {
            draw.put(3, at(&format!("alias.{a}.ip")), &["10.9.0.8", ""]);
            draw.put(3, at(&format!("alias.{a}.status")), &on);
        }
    }
    for n in draw.numbers(4) {
        draw.put(
            9,
            format!("bridge.{n}.devname"),
            &["br0", "br0", "br1", "br2"],
        );
        draw.put(5, format!("bridge.{n}.stp.status"), &on);
        for p in ["2", "1", "5"] {
            let port = format!("bridge.{n}.port.{p}");
            draw.put(7, format!("{port}.devname"), &devices[3..]);
            draw.put(3, format!("{port}.status"), &on);
        }
    }
    for n in draw.numbers(4) {
        draw.put(9, format!("vlan.{n}.devname"), &["eth0", "ath0", "None"]);
        draw.put(9, format!("vlan.{n}.id"), &["7", "7", "30", "None"]);
        draw.put(5, format!("vlan.{n}.status"), &on);
    }
    for section in [
        "route",
        "route6",
        "dhcpc",
        "dhcp6c",
        "dhcpd",
        "iptables.sys.masq",
        "iptables.sys.mgmt",
        "ip6tables.sys.mgmt",
    ] {
        for n in draw.numbers(2) {
            draw.put(9, format!("{section}.{n}.devname"), &devices);
            draw.put(7, format!("{section}.{n}.status"), &on);
        }
    }
    draw.put(3, "route.1.netmask".into(), &["0", "24"]);
    draw.put(3, "dhcpc.1.fallback".into(), &["10.9.0.9", ""]);
    draw.done()
}

/// `cfg` with some keys changed, or deleted (`null`).
fn with(cfg: &Value, changes: Value) -> Value {
    let mut cfg = cfg.as_object().expect("a configuration").clone();
    for (key, value) in changes.as_object().expect("changes") {
        if value.is_null() {
            cfg.shift_remove(key);
        } else {
            cfg.insert(key.clone(), value.clone());
        }
    }
    Value::Object(cfg)
}

/// What its web makes of a whole configuration when SOHO is chosen: one of the cases below, so
/// compared with the Python's too.
fn soho(cfg: &Value, web: &str, board: &Value) -> Value {
    let cfg = Config::from_value(cfg).unwrap();
    let new = switch_netmode(&cfg, Some(web), "soho", dict(board).unwrap()).unwrap();
    let entries = new.keys().map(|key| (key.to_owned(), json!(new.get(key))));
    Value::Object(entries.collect())
}

/// The templates, and the mode changed and put back, on whole configurations (with and without
/// `netmode`, with another one's, and as SOHO; access point and station, one port and two, both
/// webs, the three modes) and on random ones; each network put in place of another; and what is no
/// mode.
static SWITCHES: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for web in WEBS {
        for mode in MODES.into_iter().chain(["router_no_bridge", "x'", ""]) {
            for ap in [true, false] {
                cases.extend([true, false].map(|two| json!(["template", web, mode, ap, two])));
            }
        }
    }
    let boards = [
        json!({"board.phycount": "1"}),
        json!({"board.phycount": "2"}),
        json!({}),
    ];
    for (cfg, own, its_web) in WHOLE.iter() {
        let starts = [
            cfg.clone(),
            with(cfg, json!({ "netmode": null })),
            with(cfg, json!({"netmode": "soho"})),
            soho(cfg, its_web, own),
        ];
        for (cfg, web) in (starts.iter()).flat_map(|cfg| WEBS.map(|web| (cfg, web))) {
            for mode in MODES {
                for board in [own, &boards[0], &boards[1]] {
                    cases.push(json!(["switch", cfg, web, mode, board]));
                }
            }
        }
        // (over one of the same web, in another mode)
        let mut others = WHOLE.iter().filter(|(_, _, web)| web == its_web);
        let other = others.find(|(other, ..)| other["netmode"] != cfg["netmode"]);
        let (other, ..) = other.expect("another mode");
        cases.extend(WEBS.map(|web| json!(["restore", cfg, other, web])));
    }
    let mut rng = Rng(0x5317_c4ed);
    for _ in 0..1500 {
        let (cfg, other) = (network(&mut rng), network(&mut rng));
        let web = WEBS[rng.below(3)];
        let mode = rng.pick(&["bridge", "router", "router", "soho", "x"]);
        let board = &boards[rng.below(3)];
        cases.push(json!(["restore", cfg, other, web]));
        cases.push(json!(["switch", cfg, web, mode, board]));
    }
    Live::new(cases)
});

#[test]
fn the_mode_is_changed_and_put_back_as_pythons() {
    let (mut errors, mut changed) = (BTreeSet::new(), BTreeMap::new());
    for (case, answer) in SWITCHES.same() {
        if answer[0] == "error" {
            errors.insert(answer[1].as_str().unwrap());
        } else if case[0] == "switch" {
            let new = answer[1][0].to_string();
            let answers: &mut BTreeSet<String> = changed.entry(case[3].to_string()).or_default();
            answers.insert(new);
        }
    }
    assert_eq!(
        errors,
        ["KeyError: \"x'\"", "KeyError: ''", "KeyError: 'x'"].into()
    );
    let different: Vec<usize> = changed.values().map(BTreeSet::len).collect();
    assert!(
        different.len() == 3 && different.iter().all(|&n| n > 200),
        "{different:?} configurations of each mode"
    );
}

/// The management VLAN: turned on, on again with the same ID and with another one, and off, each on
/// what the one before left; on whole configurations and on random ones, some with it already.
static MGMT_VLANS: LazyLock<Live> = LazyLock::new(|| {
    let steps = [
        json!([7, 7, 30, null, null]),
        json!([null, 4094, 0]),
        json!([7, -1, 7]),
    ];
    let mut cases = Vec::new();
    for (cfg, ..) in WHOLE.iter() {
        for ids in &steps {
            cases.push(json!(["mgmt_vlan", cfg, ids]));
        }
        // (no management interface; one that is found by its name; another MTU, in the same place)
        for change in [
            json!({"netmode": "x", "radio.1.mode": "x"}),
            json!({"netconf.1.role": null, "netconf.2.role": null, "netconf.3.role": null}),
            json!({"netconf.3.alias.1.ip": "10.9.0.7", "netconf.3.mtu": "1400"}),
        ] {
            cases.push(json!(["mgmt_vlan", with(cfg, change), steps[0]]));
        }
    }
    let mut rng = Rng(0x71a2_0007);
    for _ in 0..2500 {
        let cfg = network(&mut rng);
        cases.push(json!(["mgmt_vlan", cfg, steps[rng.below(3)]]));
    }
    // One with it, right but for its aliases: on br1, on a VLAN's interface and on br0.
    let base = json!({
        "netmode": "bridge", "vlan.status": "enabled",
        "netconf.1.devname": "eth0", "netconf.1.status": "enabled",
        "netconf.2.devname": "br0", "netconf.2.status": "enabled",
        "netconf.3.devname": "eth0.7", "netconf.3.status": "enabled",
        "netconf.4.devname": "br1", "netconf.4.status": "enabled", "netconf.4.role": "mlan",
        "netconf.4.ip": "10.9.0.7", "netconf.4.netmask": "255.255.255.0",
        "netconf.4.ip6.status": "enabled",
        "bridge.1.devname": "br0", "bridge.1.port.1.devname": "eth0",
        "bridge.2.devname": "br1", "bridge.2.port.1.devname": "eth0.7",
        "vlan.1.devname": "eth0", "vlan.1.id": "7", "vlan.1.status": "enabled",
        "route.1.devname": "br1", "dhcp6c.3.devname": "br1", "route6.1.devname": "eth0",
    });
    for n in [2, 3, 4] {
        let alias = format!("netconf.{n}.alias.2.ip");
        let cfg = with(&base, json!({ alias: "10.9.0.8" }));
        cases.extend(steps.iter().map(|ids| json!(["mgmt_vlan", cfg, ids])));
    }
    Live::new(cases)
});

#[test]
fn the_management_vlan_is_planned_as_pythons() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for (case, answer) in MGMT_VLANS.same() {
        assert_eq!(answer[0], "ok", "{case}");
        for updates in answer[1][0].as_array().unwrap() {
            let updates = updates.as_array().unwrap();
            let mut count = |what, is: bool| *seen.entry(what).or_default() += usize::from(is);
            let key = |update: &Value| update[0].as_str().unwrap().to_owned();
            count("nothing to change", updates.is_empty());
            count("a deletion", updates.iter().any(|u| u[1].is_null()));
            count("an entry turned on", updates.iter().any(|u| u[1] == "br1"));
            let alias = |u: &Value| key(u).contains(".alias.");
            count(
                "an alias moved",
                updates.iter().any(|u| alias(u) && !u[1].is_null()),
            );
            count(
                "an alias deleted",
                updates.iter().any(|u| alias(u) && u[1].is_null()),
            );
            count(
                "no interface for the management",
                updates.iter().any(|u| key(u).starts_with("netconf.None.")),
            );
        }
    }
    assert!(seen.values().all(|&times| times > 20), "{seen:?}");
}

/// Entries with gaps, out of order, with none to move, with a number written in another way, and
/// keys that the pattern does not take.
static RENUMBERED: LazyLock<Live> = LazyLock::new(|| {
    let mut cases: Vec<Value> = (WHOLE.iter())
        .flat_map(|(cfg, ..)| {
            ["netconf", "bridge", "vlan", "users"].map(|prefix| json!(["renumber", cfg, prefix]))
        })
        .collect();
    let mut rng = Rng(0x2e4a_0001);
    let prefixes = ["vlan", "vlan", "vlan", "netconf", "a.b"];
    let lasts = [
        "id",
        "id",
        "devname",
        "port.3.devname",
        "",
        "x\n",
        "\n",
        "x\ny",
        "x\n\n",
        "ñ",
    ];
    for _ in 0..4000 {
        let mut cfg = Map::new();
        for i in 0..rng.below(9) {
            let numbers = [
                "1", "2", "2", "3", "5", "9", "10", "03", "٣", "", "x", "+3", "1_0", "-1",
            ];
            let start = rng.pick(&["vlan", "vlan", "vlan", "a.b", "netconf", "vlans", "axb"]);
            let key = format!("{start}.{}.{}", rng.pick(&numbers), rng.pick(&lasts));
            cfg.insert(key, i.to_string().into());
        }
        if rng.below(4) == 0 {
            cfg.insert("vlan.3".into(), "no entry".into());
        }
        cases.push(json!(["renumber", cfg, rng.pick(&prefixes)]));
    }
    Live::new(cases)
});

#[test]
fn entries_are_numbered_again_as_pythons() {
    let (mut moved, mut same) = (0, 0);
    for (case, answer) in RENUMBERED.same() {
        let before = pairs(&Config::from_value(&case[1]).unwrap());
        if answer[1] == before {
            same += 1;
        } else {
            moved += 1;
        }
    }
    assert!(moved > 1000 && same > 500, "{moved} moved, {same} not");
}

/// E03-REQ-20.2: every line of the module that the recording does not run.
#[test]
fn the_cases_run_every_line_that_gate_does_not_see() {
    let live = [&SWITCHES, &MGMT_VLANS, &RENUMBERED].map(|live| live.left.clone());
    let left = live.into_iter().reduce(|all, some| {
        let (all, some) = (all?, some?);
        Some(all.intersection(&some).copied().collect())
    });
    match left.flatten() {
        Some(left) => assert_eq!(left, BTreeSet::new(), "lines of netmode.py that never ran"),
        None => left_out("the lines that the cases run, which only Python 3.12 on can count"),
    }
}

/// E03-REQ-09: a bridge that has itself inside, at once or through others: Python's
/// `RecursionError`, by its class, as its text changes with where it is raised. And a bridge with
/// many inside, which both answer; the port up to 1,000 of them, where Python raises some before, as
/// it counts every call (`docs/design.md`).
#[test]
fn a_bridge_that_is_its_own_port_ends_as_pythons() {
    let script = r#"
from airos_tui.core.config import Config
from airos_tui.device.netmode import iface_side
say(sys.getrecursionlimit())
for entries, devname in lines():
    cfg = Config()
    for key, value in entries.items():
        cfg.set(key, value)
    kind, said = attempt(lambda: iface_side(cfg, devname))
    say([kind, said.split(":")[0]])
"#;
    // Each bridge with its ports, `br0` first.
    let bridges = |ports: &[&[&str]]| -> Value {
        let mut cfg = Map::new();
        for (b, ports) in ports.iter().enumerate() {
            cfg.insert(format!("bridge.{}.devname", b + 1), format!("br{b}").into());
            for (p, port) in ports.iter().enumerate() {
                let key = format!("bridge.{}.port.{}.devname", b + 1, p + 1);
                cfg.insert(key, (*port).into());
            }
        }
        cfg.into()
    };
    let chain = |count: usize| -> Value {
        let names: Vec<String> = (1..count).map(|b| format!("br{b}")).collect();
        let mut ports: Vec<Vec<&str>> = names.iter().map(|name| vec![name.as_str()]).collect();
        ports.push(vec!["ath0"]);
        bridges(&ports.iter().map(Vec::as_slice).collect::<Vec<_>>())
    };
    let cases = [
        (bridges(&[&["br0"]]), "br0"),
        (bridges(&[&["ath0", "br0"]]), "br0"),
        (bridges(&[&["eth0", "br1"], &["br2"], &["br0"]]), "br0"),
        (bridges(&[&["eth0"], &["br1"]]), "br0"),
        (bridges(&[&["br1", "br1"], &["ath0", "", "eth0"]]), "br0"),
        (bridges(&[&["br1", "br2"], &["br2"], &["ath0.7"]]), "br0"),
        (bridges(&[&[""]]), "br0"),
        (chain(40), "br0"),
    ];
    let inputs: Vec<Value> = cases.iter().map(|(cfg, dev)| json!([cfg, dev])).collect();
    let mut sides = Vec::new();
    let mut answers = run(command(script), &inputs).expect("what python3 answers");
    assert_eq!(answers.remove(0), RECURSION_LIMIT);
    assert_eq!(answers.len(), cases.len(), "an answer for each case");
    for ((cfg, devname), answer) in cases.iter().zip(answers) {
        let config = Config::from_value(cfg).unwrap();
        let rust = match iface_side(&config, devname) {
            Ok(side) => json!(["ok", side]),
            Err(error) => json!(["error", error.split(':').next()]),
        };
        assert_eq!(rust, answer, "{cfg}");
        sides.push(answer[1].as_str().unwrap().to_owned());
    }
    let ends = ["wired", "both", "wireless", "wired", "wireless"];
    assert_eq!(sides, [&["RecursionError"; 3], ends.as_slice()].concat());

    // The port's own limit, with that many bridges on the way.
    let two = Config::from_value(&chain(2)).unwrap();
    let on_the_way = |count| side_inside(&two, "br0", &mut vec!["br9"; count]);
    assert_eq!(on_the_way(RECURSION_LIMIT - 2), Ok("wireless"));
    let error = on_the_way(RECURSION_LIMIT - 1).unwrap_err();
    assert!(error.starts_with("RecursionError: "), "{error}");
}

/// What the recording leaves out, as the port answers another thing than Python there
/// (`docs/design.md`): a key with a number past 64 bits is an error that names it, where it is read;
/// an ID is the nearest 64-bit integer; and a mask of board.info has every bit.
#[test]
fn numbers_past_64_bits_are_errors_or_the_nearest() {
    let big = 1_u128 << 64;
    let error =
        |key: &str| format!("ValueError: The number in {key}.{big} is too big for this version.");
    let network = json!({
        "netmode": "bridge", "netconf.1.devname": "br0", "netconf.1.status": "enabled",
        "netconf.1.role": "mlan",
        "bridge.1.devname": "br0", "bridge.1.port.1.devname": "eth0",
    });
    let cfg = |changes| Config::from_value(&with(&network, changes)).unwrap();

    let vlan = format!("vlan.{big}.id");
    let mut numbered = cfg(json!({ vlan.clone(): "7" }));
    let before = pairs(&numbered);
    assert_eq!(renumber(&mut numbered, "vlan"), Err(error("vlan")));
    assert_eq!(pairs(&numbered), before);
    for id in [Some(7), None] {
        let plan = plan_mgmt_vlan(&numbered, id);
        assert_eq!(plan.unwrap_err(), error("vlan"));
    }

    let port = format!("bridge.1.port.{big}.devname");
    let mgmt_vlan = |changes| port::mgmt_vlan(with(&network, changes));
    assert_eq!(mgmt_vlan(json!({ port.clone(): "ath0" })), Ok(None));
    let br1 =
        json!({ port: "ath0", "bridge.2.devname": "br1", "bridge.2.port.1.devname": "eth0.7" });
    assert_eq!(mgmt_vlan(br1), Err(error("bridge.1.port")));
    let id = format!("eth0.{big}");
    let br1 = json!({ "bridge.2.devname": "br1", "bridge.2.port.1.devname": id });
    assert_eq!(mgmt_vlan(br1), Ok(Some(i64::MAX)));

    let modes = port::board_netmodes(json!({ "board.netmodes": big.to_string() }));
    assert_eq!(modes.unwrap(), MODES);
}

/// E03-REQ-17 and 17.5: each export that takes a `Config` is recorded with a plain dict of texts,
/// never a `{"$object": …}`, and answers something that an empty one does not.
#[test]
fn the_recorded_configurations_are_dicts_and_change_the_answers() {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
    let (mut given, mut changed) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let args = case["args"].as_array().expect("arguments");
        let text = |i: usize| args.get(i).and_then(Value::as_str).map(str::to_owned);
        let flag = |i: usize| args[i].as_bool().expect("a yes or no");
        let none = json!({});
        let name = case["fn"].as_str().expect("a function");
        let empty = match name {
            "is_ap" => port::is_ap(none).map(Value::from),
            "iface_side" => port::iface_side(none, text(1).expect("a name")).map(Value::from),
            "wpa_in_use" => port::wpa_in_use(none, text(1)).map(Value::from),
            "bridge_firewall" => port::bridge_firewall(none, text(1)),
            "nat_devname" => port::nat_devname(none, args[1].clone()).map(Value::from),
            "nat_on" => port::nat_on(none, args[1].clone()).map(Value::from),
            "mgmt_blocked" => port::mgmt_blocked(none, args[1].clone()).map(Value::from),
            "plan_nat" => port::plan_nat(none, args[1].clone(), flag(2)),
            "plan_block_mgmt" => port::plan_block_mgmt(none, args[1].clone(), flag(2)),
            "network_losses" => {
                let flavor = text(1).unwrap_or("v8".into());
                port::network_losses(none, flavor).map(Value::from)
            }
            "mgmt_vlan_offered" => {
                port::mgmt_vlan_offered(none, text(1), args[2].clone()).map(Value::from)
            }
            "advanced_network" => port::advanced_network(none).map(Value::from),
            "mgmt_vlan" => port::mgmt_vlan(none).map(Value::from),
            _ => continue,
        };
        Config::from_value(&args[0]).expect("a configuration");
        given.insert(name.to_owned());
        if case.get("ok").is_some_and(|ok| empty != Ok(ok.clone())) {
            changed.insert(name.to_owned());
        }
    }
    assert_eq!((given.len(), &changed), (13, &given));
}
