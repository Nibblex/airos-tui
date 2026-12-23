//! What gate does not see of `airos_tui/device/wireless.py`, against the repository's `python3 -I`
//! (AD-37): `wireless_save` and `plan_wireless`, key by key and in order (E03-REQ-20), on whole
//! configurations, the simulator's and a real antenna's, with each field of both webs' states changed
//! alone, and on the recording's with several; what fails, a page or a field that is not there; that
//! these cases run every line that the recording does not (E03-REQ-20.2); the constants
//! (E03-REQ-19.2); and `port/text.rs`' texts and numbers (AD-48). And what the recording holds:
//! configurations that are plain dicts and change the answers (E03-REQ-17.5), but not the numbers
//! past 64 bits. The messages in Spanish are in `spanish.rs`. Every value that a test writes is
//! made up (INV-4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use airos_tui_core_config::port::config::{Config, Updates, dict, merge};
use airos_tui_device_wireless::port;
use airos_tui_device_wireless::port::page::{plan_wireless, wireless_save, wireless_state};
use airos_tui_device_wireless::port::tables::*;
use airos_tui_device_wireless::port::text::{State, but_two, join, quotient, slice, uesc_value};
use airos_tui_testing::{Rng, attempt, command, left_out, python, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = [
        "a_field_of_another_kind_is_an_error_that_names_it",
        "numbers_past_64_bits_are_the_nearest",
        "the_recorded_configurations_are_dicts_and_change_the_answers",
    ];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.2: by name and in order. A name in capitals that `__all__` gains, or loses, fails here.
/// `V6_SAVERS` holds functions, and the patterns are below.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import wireless
def plain(value):
    if isinstance(value, (set, frozenset)):
        return sorted(value)
    if isinstance(value, dict):
        return [[key, plain(inner)] for key, inner in value.items()]
    return value
for name in wireless.__all__:
    if name == name.upper():
        value = getattr(wireless, name)
        if name == "GENERIC_ANTENNAS":
            value = [list(antenna.items()) for antenna in value]
        say([name, None if name in ("V6_SAVERS", "MAC_RE") else plain(value)])
"#;
    let sorted = |table: &[i64]| json!(table.iter().collect::<BTreeSet<_>>());
    let fixed: Vec<i64> = (-1..3000).filter(|&cc| v6_fixed_country(cc)).collect();
    let pages = V6_PAGES.map(|(page, fields)| (page, fields.iter().collect::<BTreeSet<_>>()));
    let antennas = GENERIC_ANTENNAS.map(|(id, name, gain, band)| {
        json!([
            ["id", id],
            ["name", name],
            ["gain", gain],
            ["builtin", false],
            ["band", band]
        ])
    });
    let rust = [
        ("ATPC_TARGET", json!(ATPC_TARGET)),
        ("BULLET_AC_SYSIDS", json!(BULLET_AC_SYSIDS)),
        ("CHANBW_AUTO", json!(CHANBW_AUTO)),
        ("CHANBW_AUTO_AP", json!(CHANBW_AUTO_AP)),
        ("ETSI_COUNTRIES", sorted(&ETSI_COUNTRIES)),
        ("EU_LOCKED_CC", json!(EU_LOCKED_CC)),
        ("GENERIC_ANTENNAS", json!(antennas)),
        ("LIGHT_HALF", json!(LIGHT_HALF)),
        ("MAC_RE", Value::Null),
        ("NO_ACK_DISTANCE", json!(NO_ACK_DISTANCE)),
        ("STA_PRIORITIES", json!(STA_PRIORITIES)),
        ("TDD_DURATIONS", json!(TDD_DURATIONS)),
        ("V6_CAP_FAST_CLOCK", json!(V6_CAP_FAST_CLOCK)),
        ("V6_CAP_NO_HT40", json!(V6_CAP_NO_HT40)),
        ("V6_FIXED_COUNTRIES", json!(fixed)),
        ("V6_PAGES", json!(pages)),
        ("V6_PAGE_ORDER", json!(V6_PAGE_ORDER)),
        ("V6_PAIRWISE", json!(V6_PAIRWISE)),
        ("V6_SAVERS", Value::Null),
        ("V6_SECURITY", json!(V6_SECURITY)),
        ("V8_LOCKED_COUNTRIES", sorted(&V8_LOCKED_COUNTRIES)),
        ("V8_MIN_ACK", json!(V8_MIN_ACK)),
        ("V8_RATES", json!(V8_RATES)),
        ("V8_UNLOCKED_COUNTRIES", sorted(&V8_UNLOCKED_COUNTRIES)),
    ];
    let answers = run(command(script), &[]).expect("what python3 answers");
    assert_eq!(answers, rust.map(|(name, value)| json!([name, value])));
}

/// `MAC_RE` and `_ACL_KEY_RE`, and what `port/text.rs` has: slices by character, `_uesc`, a list as a
/// text, and the quotient of two ints, whose bits are compared.
#[test]
fn the_patterns_the_texts_and_the_quotients_are_pythons() {
    let script = r#"
import struct
from airos_tui.device import wireless
def text(value):
    return [bool(wireless.MAC_RE.match(value)), bool(wireless._ACL_KEY_RE.match(value)),
            value[:-2], value[6:8], value[8:], value[:6], wireless._uesc(value)]
def items(value):
    return ",".join(map(str, value))
def quotient(n, by):
    return struct.unpack(">q", struct.pack(">d", int(n) / by))[0]
for name, *args in lines():
    say(globals()[name](*args))
"#;
    let mut texts: Vec<String> = [
        "02:00:00:00:00:0c",
        "02:00:00:00:00:0C\n",
        "02:00:00:00:00:0c\n\n",
        "02:00:00:00:00:0c ",
        "02:00:00:00:00:0g",
        "02:00:00:00:00",
        "02:00:00:00:00:0c:0c",
        "0٢:00:00:00:00:0c",
        "02-00-00-00-00-0c",
        "wireless.1.mac_acl.1.mac",
        "wireless.1.mac_acl.12.",
        "wireless.1.mac_acl.٣.mac",
        "wireless.1.mac_acl.status",
        "wireless.1.mac_acl..mac",
        "wirelessx1.mac_acl.1.mac",
        "x.wireless.1.mac_acl.1.mac",
        "",
        "ñ",
        "11naht40plus",
        "ñandúes ñandúes",
        "&amp;amp;&lt;&#x27;&#x2F;&gt;&quot;&#x27",
        "&amp;lt;b&amp;gt;",
    ]
    .map(str::to_owned)
    .into();
    let mut rng = Rng(0x7e87_0001);
    let pieces = [
        "&amp;", "amp;", "&", "lt;", "&lt;", "#x27;", "ñ", "a", "40", "\n",
    ];
    texts.extend((0..500).map(|_| (0..rng.below(9)).map(|_| rng.pick(&pieces)).collect()));
    let lists = [
        json!([]),
        json!([5180]),
        json!([5180, -1, 0, "x", null, true]),
    ];
    let mut numbers = vec![
        0,
        1,
        -1,
        75,
        -75,
        150,
        1 << 53,
        (1 << 53) + 1,
        i64::MAX.into(),
    ];
    numbers.extend((0..3000).map(|_| i128::from(rng.next() as i64 >> rng.below(63))));
    // (what `v6_max_distance` divides: up to 2,000 times an `i64`)
    numbers.extend((0..500).map(|_| i128::from(rng.next() as i64) * 2000));
    let mut cases = Vec::new();
    for text in &texts {
        let slices = [
            slice(text, 6, 8),
            slice(text, 8, usize::MAX),
            slice(text, 0, 6),
        ];
        let [mac, rule] = [&MAC_RE, &ACL_KEY_RE].map(|pattern| pattern.is_match(text));
        let mut rust = vec![json!(mac), json!(rule), json!(but_two(text))];
        rust.extend(slices.map(Value::from));
        rust.push(uesc_value(&json!(text)));
        cases.push((json!(["text", text]), Value::Array(rust)));
    }
    for list in lists {
        let rust = join(list.as_array().unwrap());
        cases.push((json!(["items", list]), rust.into()));
    }
    for n in numbers {
        for by in [LIGHT_HALF, 300, 1000] {
            let bits = quotient(n, by).to_bits() as i64;
            cases.push((json!(["quotient", n.to_string(), by]), bits.into()));
        }
    }
    let inputs: Vec<Value> = cases.iter().map(|(input, _)| input.clone()).collect();
    for ((input, rust), python) in cases.iter().zip(python(script, &inputs)) {
        assert_eq!(*rust, python, "{input}");
    }
}

/// Takes the lines of the module to watch (`missed`), and then, for each page, `[configuration,
/// flavor, board, calls]`, what each call answers: a `["plan", changes]`, or a `["save", changes,
/// fields to take out of the state, page]`. A configuration is given as its pairs, in order. After
/// the last page, which of those lines never ran, or null where `sys.monitoring` is missing (before
/// 3.12).
const CALLS: &str = r#"
from airos_tui.core.config import Config
from airos_tui.device import wireless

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

left = watched(wireless, next(lines()))

def config(entries):
    cfg = Config()
    for key, value in entries.items():
        cfg.set(key, value)
    return cfg

def plan(cfg, flavor, board, changes):
    return list(wireless.plan_wireless(cfg, flavor, board, changes).items())

def save(cfg, flavor, board, changes, missing, page):
    st = dict(wireless.wireless_state(cfg, flavor, board), **changes)
    for field in missing:
        st.pop(field, None)
    cfg = wireless.wireless_save(cfg, flavor, board, st, page)
    return [[key, cfg.get(key)] for key in cfg.keys()]

for cfg, flavor, board, calls in lines():
    cfg = config(cfg)
    say([attempt(lambda: globals()[name](cfg, flavor, board, *args)) for name, *args in calls])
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

/// A page to ask both about: its configuration, its flavor, its board and the calls.
struct Page {
    cfg: Value,
    flavor: Option<&'static str>,
    board: Value,
    calls: Vec<Value>,
}

impl Page {
    fn new(cfg: &Value, flavor: Option<&'static str>, board: &Value) -> Self {
        let (cfg, board) = (cfg.clone(), board.clone());
        let calls = Vec::new();
        Self {
            cfg,
            flavor,
            board,
            calls,
        }
    }

    fn state(&self) -> State {
        let cfg = Config::from_value(&self.cfg).expect("a configuration");
        let board = dict(&self.board).expect("a board");
        wireless_state(&cfg, self.flavor, board).expect("a state")
    }

    /// The port's answers to its calls, as `CALLS` writes the Python's.
    fn answers(&self) -> Vec<Value> {
        let cfg = Config::from_value(&self.cfg).expect("a configuration");
        let board = dict(&self.board).expect("a board");
        let state = self.state();
        let answer = |call: &Value| {
            let changes = dict(&call[1])?;
            if call[0] == "plan" {
                return Ok(items(&plan_wireless(&cfg, self.flavor, board, changes)?));
            }
            let mut state = state.clone();
            state.extend(changes.clone());
            for field in call[2].as_array().expect("fields") {
                state.shift_remove(field.as_str().expect("a field"));
            }
            let page = call[3].as_str().expect("a page");
            Ok(pairs(&wireless_save(
                &cfg,
                self.flavor,
                board,
                &state,
                page,
            )?))
        };
        self.calls
            .iter()
            .map(|call| attempt(answer(call)))
            .collect()
    }
}

/// The lines of the module that the recording does not run, as `record` writes them: `87, 107-108`.
fn missed() -> Value {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("recorded-from.json")).expect("its fingerprint");
    let from: Value = serde_json::from_str(&text).expect("JSON");
    let files = from["coverage"]["files"].as_array().expect("files");
    let module = files.iter().find(|file| file["file"] == from["unit"]);
    module.expect("the module's lines")["missed"].clone()
}

/// Some pages with the Python's answers to their calls, and the lines that they left without running.
struct Live {
    pages: Vec<Page>,
    answers: Vec<Value>,
    left: Option<BTreeSet<i64>>,
}

impl Live {
    fn new(pages: Vec<Page>) -> Self {
        let input = |page: &Page| json!([page.cfg, page.flavor, page.board, page.calls]);
        let inputs = std::iter::once(missed()).chain(pages.iter().map(input));
        let inputs: Vec<Value> = inputs.collect();
        let mut answers = run(command(CALLS), &inputs).expect("what python3 answers");
        let left = answers.pop().expect("the lines that never ran");
        let left = left.as_array();
        assert_eq!(answers.len(), pages.len(), "an answer for each page");
        Self {
            left: left.map(|left| left.iter().map(|n| n.as_i64().expect("a line")).collect()),
            answers,
            pages,
        }
    }

    /// Compares each answer with the port's, and gives them back beside their pages and calls.
    fn same(&self) -> Vec<(&Page, &Value, &Value)> {
        let mut out = Vec::new();
        for (page, python) in self.pages.iter().zip(&self.answers) {
            let python = python.as_array().expect("the answers");
            let rust = page.answers();
            assert_eq!(rust.len(), python.len(), "an answer for each call");
            for ((call, rust), python) in page.calls.iter().zip(rust).zip(python) {
                // (as text: a JSON object compares its keys in any order)
                let [rust, right] = [&rust, python].map(Value::to_string);
                let (flavor, cfg, board) = (page.flavor, &page.cfg, &page.board);
                assert!(
                    rust == right,
                    "{call} of {flavor:?}, {cfg}, {board}: {rust} is not {right}"
                );
                out.push((page, call, python));
            }
        }
        out
    }
}

/// E03-REQ-20.5: whole configurations, each with its board: the simulator's of both webs, in two
/// modes, as access point and as station, and the real one of airOS 8, anonymized.
static WHOLE: LazyLock<Vec<Page>> = LazyLock::new(|| {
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
        let flavor = if device[0] == 6 { "v6" } else { "v8" };
        Page::new(&answer[0], Some(flavor), &answer[1])
    });
    let whole: Vec<Page> = whole.collect();
    let sizes = whole.iter().map(|page| dict(&page.cfg).unwrap().len());
    assert!(
        sizes.min() > Some(100),
        "configurations of too few keys to be whole"
    );
    whole
});

const PAGES: [&str; 4] = ["link", "advanced", "airmax", "acl"];
const MAC: &str = "02:00:00:00:00:0c";

/// What a field may have instead of `now`, each value of the kind that its state gives, and what each
/// web's save looks at: an empty text or list too, and `None` where the state may have it, as in
/// airOS 6's `rts` and `rx_sens`. The other numbers are never empty here, as the port refuses that:
/// `an_empty_number_is_an_error_that_names_it`.
fn values(web: Option<&str>, field: &str, now: &Value) -> Vec<Value> {
    let rule = |mac: Value, on: bool| json!({"mac": mac, "comment": "made up ñ", "on": on});
    let (json, texts): (Value, &[&str]) = match (field, now) {
        (_, Value::Bool(on)) => (json!([!on]), &[]),
        ("rts" | "rx_sens", _) if web == Some("v6") => (json!([null, 0, -90, 2346]), &[]),
        (_, Value::Number(_)) => (json!([0, -1, 1, 20, 30, 75, 2124, 5000, 40]), &[]),
        ("scan", _) => (json!([[], [5180], [5500, 5180]]), &[]),
        ("peers", _) => (json!([[], ["x"], [MAC, "", MAC, "x", "", MAC, "7th"]]), &[]),
        ("acl_rules", _) => {
            let whole = [rule(MAC.into(), true), rule("".into(), false)];
            let more = [
                &whole[..],
                &[rule(json!(null), true), rule(MAC.into(), false)],
            ]
            .concat();
            let idx = json!({"idx": 9, "mac": MAC, "on": false, "comment": null});
            (json!([[], whole, more, [idx]]), &[])
        }
        ("ssid", _) if web != Some("v6") => (json!([null]), &["", "a&amp;b", "&amp;lt;ñ&quot;"]),
        ("security" | "bk_security", _) => (
            json!([]),
            &[
                "", "none", "wep", "wep64", "wep128", "wpa", "wpatkip", "wpaaes", "wpa2",
                "wpa2tkip", "wpa2aes", "wpa9", "x",
            ],
        ),
        ("wpa_auth" | "bk_wpa_auth", _) => (json!([]), &["", "WPA-PSK", "WPA-EAP", "x"]),
        ("wmode6", _) => (json!([]), &["ap", "aprepeater", "sta"]),
        ("ieee", _) => (json!([]), &["", "11acvht", "11nght", "11naht", "b", "2"]),
        ("ext", _) => (json!([]), &["", "plus", "minus"]),
        (_, Value::Null) => (json!([null]), &["", "a&amp;b", MAC]),
        _ => (json!([]), &["", "a&amp;b ñ", MAC, "deny"]),
    };
    let mut out: Vec<Value> = texts.iter().map(|&text| text.into()).collect();
    out.extend(json.as_array().expect("values").iter().cloned());
    out.retain(|value| value != now);
    out
}

/// A whole configuration, as `WHOLE` numbers it, with `changes` of its page saved in it, after some
/// keys of its own and of its board's.
fn changed(whole: usize, changes: Value, keys: Value, board: Value) -> Page {
    let whole = &WHOLE[whole];
    let mut page = Page::new(&whole.cfg, whole.flavor, &whole.board);
    for (map, keys) in [(&mut page.cfg, keys), (&mut page.board, board)] {
        let keys = dict(&keys).unwrap().clone();
        map.as_object_mut().unwrap().extend(keys);
    }
    let mut cfg = Config::from_value(&page.cfg).unwrap();
    let (board, changes) = (dict(&page.board).unwrap(), dict(&changes).unwrap());
    let updates = plan_wireless(&cfg, page.flavor, board, changes).unwrap();
    merge(&mut cfg, &updates);
    let entries = cfg.keys().map(|key| (key.to_owned(), json!(cfg.get(key))));
    page.cfg = Value::Object(entries.collect());
    let state = page.state();
    for (field, value) in changes {
        assert_eq!(state[field], *value, "{field} of {:?}", page.flavor);
    }
    page
}

/// E03-REQ-20.4: each field of the state of each whole configuration, alone, with each of its values;
/// and nothing changed, or a field that no state has. Also of the pages where the simulator's leave a
/// field without use: enterprise profiles, a backup SSID with a key, RADIUS for the MACs, WEP…
static FIELDS: LazyLock<Live> = LazyLock::new(|| {
    let whole = WHOLE.iter();
    let mut pages: Vec<Page> = whole
        .map(|whole| Page::new(&whole.cfg, whole.flavor, &whole.board))
        .collect();
    let none = || json!({});
    let dual = || json!({"radio.1.ieee_modes": "15"});
    let ax = json!({"radio.1.polling_11ax_compat": "enabled"});
    let changes = json!({"ap": true, "ptp": false, "tdd_flex": 0, "tdd_duration": 0,
                         "country": 40, "rx_sens_on": true, "rx_sens": -90});
    pages.push(changed(1, changes, none(), dual()));
    let changes = json!({"ap": true, "ptp": false, "tdd_flex": 0, "tdd_duration": 5000,
                         "chanbw": 40, "wpa_auth": "WPA-EAP", "acct_on": true});
    pages.push(changed(1, changes, ax, none()));
    let changes = json!({"wpa_auth": "WPA-EAP", "bk_on": true, "bk_security": "wpa2",
                         "bk_wpa_auth": "WPA-PSK", "bk_psk": "a made-up key"});
    pages.push(changed(2, changes, none(), dual()));
    let changes = json!({"wmode6": "aprepeater", "peers": [MAC, "", "", "", "", ""],
                         "ieee": "11naht", "chanbw": 40, "ext": "plus", "security": "none",
                         "radius_mac_on": true, "acct_on": true});
    pages.push(changed(5, changes, none(), none()));
    let changes = json!({"security": "wpa2aes", "wpa_auth": "WPA-EAP"});
    pages.push(changed(6, changes, none(), none()));
    let no_dfs = json!({"radio.countrycode": "40", "radio.1.dfs.status": "disabled"});
    let other_band = json!({"radio.1.ieee_mode_a": "0"});
    pages.push(changed(
        5,
        json!({"security": "wep", "wep_key_length": "wep64"}),
        no_dfs,
        other_band,
    ));
    for page in &mut pages {
        page.calls = vec![json!(["plan", {}]), json!(["plan", {"no such field": 1}])];
        for (field, now) in &page.state() {
            let changes = values(page.flavor, field, now).into_iter();
            page.calls
                .extend(changes.map(|value| json!(["plan", { field: value }])));
        }
    }
    Live::new(pages)
});

#[test]
fn a_change_of_each_field_alone_is_planned_as_pythons() {
    let mut changes: BTreeMap<(&str, String), usize> = BTreeMap::new();
    let mut deleted = 0;
    for (page, call, python) in FIELDS.same() {
        let web = page.flavor.expect("a flavor");
        let (field, _) = dict(&call[1]).unwrap().iter().next().unzip();
        // (the page of an airOS 6 repeater writes six peers)
        let error = python[0] == "error";
        if error {
            assert_eq!(python[1], "IndexError: list index out of range", "{call}");
        }
        let updates = python[1].as_array().map_or(&[][..], Vec::as_slice);
        deleted += updates.iter().filter(|update| update[1].is_null()).count();
        let field = field.map_or("nothing", String::as_str).to_owned();
        let count = changes.entry((web, field)).or_default();
        *count += usize::from(error || !updates.is_empty());
    }
    assert!(deleted > 50, "{deleted} deletions");
    let still = changes.iter().filter(|(_, times)| **times == 0);
    let still: Vec<(&str, &str)> = still
        .map(|((web, field), _)| (*web, field.as_str()))
        .collect();
    // Every field changes something, but those that no save reads, and two: `acl_rebuild`, which
    // writes the same rules again, and `autoack_disabled`, which only the page of the distance reads.
    let expected = [
        ("v6", "airselect"),
        ("v6", "ap"),
        ("v6", "autoack_disabled"),
        ("v6", "flavor"),
        ("v6", "no such field"),
        ("v6", "nothing"),
        ("v8", "acl_rebuild"),
        ("v8", "flavor"),
        ("v8", "no such field"),
        ("v8", "nothing"),
    ];
    assert_eq!(still, expected);
}

/// The recording's configurations of `wireless_state`, with a bridge and what else only a save reads.
fn recorded(rng: &mut Rng) -> Vec<Page> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("cases.jsonl");
    let text = std::fs::read_to_string(path).expect("the recording");
    let cases = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("a case"));
    let cases = cases.filter(|case: &Value| case["fn"] == "wireless_state");
    let more = [
        ("bridge.1.devname", ["br0", "br0", ""]),
        ("bridge.1.port.1.devname", ["eth0", "ath0", ""]),
        ("bridge.1.port.3.devname", ["ath0", "ath0.7", "wlan0"]),
        ("bridge.4.devname", ["br1", "br1", ""]),
        ("bridge.4.port.1.devname", ["ath1", "wlan0.7", "eth0"]),
        ("ebtables.sys.arpnat.4.devname", ["ath9", "x", ""]),
        ("ebtables.sys.eap.1.status", ["enabled", "disabled", ""]),
        ("ebtables.status", ["enabled", "disabled", ""]),
        ("aaa.2.status", ["enabled", "enabled", "disabled"]),
        (
            "wpasupplicant.device.2.status",
            ["enabled", "enabled", "disabled"],
        ),
        ("radio.1.regulatory", ["1", "0", ""]),
        ("wireless.1.mac_acl.03.mac", [MAC, "x", ""]),
        ("wireless.1.mac_acl.x.mac", [MAC, "x", ""]),
    ];
    let pages = cases.map(|case| {
        let args = &case["args"];
        let flavor = [None, Some("v6"), Some("v8")];
        let flavor = flavor.into_iter().find(|flavor| json!(flavor) == args[1]);
        let mut page = Page::new(&args[0], flavor.expect("a flavor"), &args[2]);
        let cfg = page.cfg.as_object_mut().expect("a configuration");
        for (key, values) in &more {
            if rng.below(2) == 0 {
                cfg.insert((*key).to_owned(), rng.pick(values).into());
            }
        }
        if rng.below(3) == 0 {
            let board = page.board.as_object_mut().expect("a board");
            let least = rng.pick(&["-4", "5", "x"]);
            board.insert("radio.1.txpower.min".to_owned(), least.into());
            board.insert("radio.1.subsystemid".to_owned(), "0xe1f5".into());
        }
        page
    });
    pages.collect()
}

/// Up to `most` fields of a state, each with another value.
fn several(rng: &mut Rng, web: Option<&str>, state: &State, most: usize) -> State {
    let mut changes = State::new();
    for _ in 0..rng.below(most + 1) {
        let (field, now) = state.iter().nth(rng.below(state.len())).expect("a field");
        let values = values(web, field, now);
        changes.insert(field.clone(), values[rng.below(values.len())].clone());
    }
    changes
}

/// Several fields at once, on the recording's configurations: planned, and each page saved, whole or
/// without some fields, where the error is that of the first one that is read.
static SEVERAL: LazyLock<Live> = LazyLock::new(|| {
    let mut rng = Rng(0x5e4e_0004);
    let mut pages = recorded(&mut rng);
    for page in &mut pages {
        let state = page.state();
        let fields: Vec<&str> = state.keys().map(String::as_str).collect();
        for _ in 0..2 {
            let changes = several(&mut rng, page.flavor, &state, 8);
            page.calls.push(json!(["plan", changes]));
        }
        for name in PAGES {
            let changes = several(&mut rng, page.flavor, &state, 8);
            let missing = [0, 0, 0, 1, 2, 9][rng.below(6)];
            let missing: Vec<&str> = (0..missing).map(|_| rng.pick(&fields)).collect();
            page.calls.push(json!(["save", changes, missing, name]));
        }
    }
    Live::new(pages)
});

#[test]
fn several_changes_are_planned_and_saved_as_pythons() {
    let (mut plans, mut saves, mut errors) = (0, 0, 0);
    for (_, call, python) in SEVERAL.same() {
        match (call[0] == "plan", python[0] == "ok") {
            (true, true) => plans += usize::from(python[1] != json!([])),
            (false, true) => saves += 1,
            _ => errors += 1,
        }
    }
    let counts = (plans, saves, errors);
    assert!(plans > 1000 && saves > 1500 && errors > 200, "{counts:?}");
}

/// Each page of each whole configuration saved as it is, and without each field of its state, with
/// what makes a save read more of them; a rule of the MAC ACL without each of its fields; and a page
/// that airOS 6 does not have.
static MISSING: LazyLock<Live> = LazyLock::new(|| {
    let v8 = json!([
        {},
        {"ap": true, "ptp": false, "wds": false, "tdd_duration": 0, "country": 40, "wpa_auth": "x"},
        {"ap": true, "ptp": false, "tdd_duration": 1, "chanbw": 20, "rx_sens_on": true,
         "bk_security": "wpa2", "bk_wpa_auth": "WPA-PSK"},
        {"ap": false, "ptp": false, "security": "wpa2", "wpa_auth": "WPA-EAP", "bk_security": "wpa2"},
        {"ap": false, "security": "none", "bk_on": true, "ptp": true, "wds": false},
    ]);
    let v6 = json!([
        {},
        {"wmode6": "sta", "ieee": "11naht", "chanbw": 40, "security": "wpa2", "wpa_auth": "WPA-EAP"},
        {"wmode6": "sta", "wds": false, "security": "wpaaes", "wpa_auth": "WPA-PSK"},
        {"wmode6": "aprepeater", "ieee": "11naht", "chanbw": 40, "security": "none",
         "radius_mac_on": true, "acct_on": true, "aggr_on": true, "country": 840,
         "autoack_disabled": false, "acl_rules": [{"mac": MAC}, {"mac": "x"}]},
        {"wmode6": "ap", "security": "wpa", "wpa_auth": "WPA-EAP", "acct_on": true},
        {"security": "wep"},
    ]);
    let pages = WHOLE.iter().map(|whole| {
        let mut page = Page::new(&whole.cfg, whole.flavor, &whole.board);
        let (states, names) = if page.flavor == Some("v6") {
            (&v6, &PAGES[..])
        } else {
            (&v8, &PAGES[..1])
        };
        if page.flavor == Some("v8") {
            // (a board of both bands, and an AX-capable device: more fields to read)
            let board = page.board.as_object_mut().unwrap();
            board.insert("radio.1.ieee_modes".to_owned(), "15".into());
            let cfg = page.cfg.as_object_mut().unwrap();
            cfg.insert("radio.1.polling_11ax_compat".to_owned(), "enabled".into());
        }
        let state = page.state();
        for changes in states.as_array().unwrap() {
            for name in names {
                page.calls.push(json!(["save", changes, [], name]));
                let without = |field| json!(["save", changes, [field], name]);
                page.calls.extend(state.keys().map(without));
            }
        }
        let rule = json!({"idx": 1, "mac": MAC, "on": true, "comment": "x"});
        for field in ["idx", "mac", "on", "comment"] {
            let mut rule = rule.as_object().unwrap().clone();
            rule.shift_remove(field);
            let changes = json!({ "acl_rules": [rule] });
            page.calls
                .push(json!(["save", changes, [], names[names.len() - 1]]));
            page.calls.push(json!(["plan", changes]));
        }
        for name in ["", "x'", "Link"] {
            page.calls.push(json!(["save", {}, [], name]));
        }
        page
    });
    Live::new(pages.collect())
});

#[test]
fn a_field_or_a_page_that_is_missing_ends_as_pythons() {
    let mut named: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (page, _, python) in MISSING.same() {
        if python[0] == "error" {
            let said = python[1].as_str().unwrap();
            let web = page.flavor.expect("a flavor");
            named.entry(web).or_default().insert(said);
        }
    }
    let unknown = ["KeyError: ''", "KeyError: \"x'\"", "KeyError: 'Link'"];
    assert!(unknown.iter().all(|error| named["v6"].contains(error)));
    assert!(unknown.iter().all(|error| !named["v8"].contains(error)));
    let never = |web: &str| -> Vec<String> {
        let page = WHOLE.iter().find(|page| page.flavor == Some(web)).unwrap();
        let fields = page.state().into_iter().map(|(field, _)| field);
        fields
            .filter(|field| !named[web].contains(format!("KeyError: '{field}'").as_str()))
            .collect()
    };
    // The fields that no save reads, but `acl_rebuild`, which counts as `False` where it is missing.
    assert_eq!(never("v8"), ["acl_rebuild", "flavor"]);
    assert_eq!(never("v6"), ["ap", "airselect", "flavor"]);
}

/// E03-REQ-20.2: every line of the module that the recording does not run.
#[test]
fn the_cases_run_every_line_that_gate_does_not_see() {
    let live = [&FIELDS, &SEVERAL, &MISSING].map(|live| live.left.clone());
    let left = live.into_iter().reduce(|all, some| {
        let (all, some) = (all?, some?);
        Some(all.intersection(&some).copied().collect())
    });
    match left.flatten() {
        Some(left) => assert_eq!(left, BTreeSet::new(), "lines of wireless.py that never ran"),
        None => left_out("the lines that the cases run, which only Python 3.12 on can count"),
    }
}

/// What `wireless_state` never gives, and Python would take or refuse at some later place.
#[test]
fn a_field_of_another_kind_is_an_error_that_names_it() {
    let (cfg, board) = (Config::default(), State::new());
    for (web, field, value, kind) in [
        ("v8", "chanbw", json!("20"), "a whole number, not str"),
        ("v8", "distance", json!(1.5), "a whole number, not float"),
        ("v8", "scan", json!("5180"), "a list, not str"),
        ("v8", "acl_rules", json!([1]), "a list of dicts, not int"),
        ("v6", "ssid", json!(null), "a text, not NoneType"),
        ("v6", "country", json!(null), "a whole number, not NoneType"),
    ] {
        let mut state = wireless_state(&cfg, Some(web), &board).unwrap();
        state.insert(field.to_owned(), value);
        let saved = wireless_save(&cfg, Some(web), &board, &state, "link");
        let error = saved.map(|cfg| cfg.len()).unwrap_err();
        assert_eq!(error, format!("TypeError: {field} must be {kind}"));
    }
}

/// A number of the state that is empty, where Python deletes its key on airOS 8 and writes `None` on
/// airOS 6: the port refuses it (`docs/design.md`) wherever a save reads it, which is where the save
/// ends without the field. But airOS 6's `rts` and `rx_sens`, which may be empty.
#[test]
fn an_empty_number_is_an_error_that_names_it() {
    let (mut numbers, mut refused) = (BTreeSet::new(), BTreeSet::new());
    for page in &MISSING.pages {
        let (web, state) = (page.flavor.expect("a flavor"), page.state());
        let mut fields: Vec<&String> = state.keys().filter(|key| state[*key].is_i64()).collect();
        fields.retain(|field| web == "v8" || !["rts", "rx_sens"].contains(&field.as_str()));
        numbers.extend(fields.iter().map(|field| (web, field.to_string())));
        let mut empty = Page::new(&page.cfg, page.flavor, &page.board);
        let mut expected = Vec::new();
        for (call, without) in page.calls.iter().zip(page.answers()) {
            let Some(field) = fields.iter().find(|field| call[2] == json!([field])) else {
                continue;
            };
            let mut changes = call[1].clone();
            changes[field.as_str()] = Value::Null;
            empty.calls.push(json!(["save", changes, [], call[3]]));
            expected.push(
                if without == json!(["error", format!("KeyError: '{field}'")]) {
                    refused.insert((web, field.to_string()));
                    let error = format!("TypeError: {field} must be a whole number, not NoneType");
                    json!(["error", error])
                } else {
                    without
                },
            );
        }
        for ((call, answer), expected) in empty.calls.iter().zip(empty.answers()).zip(expected) {
            assert_eq!(answer, expected, "{call}");
        }
    }
    assert_eq!(refused, numbers);
    let of = |web| numbers.iter().filter(|(of, _)| *of == web).count();
    assert_eq!((of("v8"), of("v6")), (22, 11));
}

/// What the recording leaves out, as the port answers another thing than Python there
/// (`docs/design.md`): a number past 64 bits is the nearest one of 64, in the state and in what a
/// save writes; a mask of board.info has both bands; and such a width is not offered.
#[test]
fn numbers_past_64_bits_are_the_nearest() {
    let big = 10 * (1_u128 << 64);
    let (most, least) = (i64::MAX, i64::MIN);
    let cfg = |mode: &str| {
        let numbers = json!({
            "radio.1.mode": mode, "radio.1.txpower": format!("-{big}"),
            "radio.1.ackdistance": big.to_string(), "radio.countrycode": big.to_string(),
            "radio.1.rts": big.to_string(), "wireless.1.sens": big.to_string(),
        });
        Config::from_value(&numbers).unwrap()
    };
    let board = State::new();
    // Each web with the page that has the field, its number, and the key and the text that a save writes.
    let cases = [
        ("v8", "link", "power", least, "radio.1.txpower", least),
        ("v8", "link", "distance", most, "radio.1.ackdistance", most),
        (
            "v8",
            "link",
            "distance",
            most,
            "radio.1.acktimeout",
            61_489_146_912_365_208,
        ),
        ("v8", "link", "country", most, "radio.countrycode", most),
        ("v6", "link", "power", least, "radio.1.txpower", least),
        ("v6", "link", "distance", most, "radio.1.ackdistance", most),
        (
            "v6",
            "link",
            "distance",
            most,
            "radio.1.acktimeout",
            most / 150 + 21,
        ),
        ("v6", "link", "country", most, "radio.countrycode", most),
        ("v6", "advanced", "rts", most, "radio.1.rts", most),
        (
            "v6",
            "advanced",
            "rx_sens",
            most - 96,
            "wireless.1.sens",
            most,
        ),
    ];
    for (web, page, field, number, key, written) in cases {
        let cfg = cfg("master");
        let state = wireless_state(&cfg, Some(web), &board).unwrap();
        assert_eq!(state[field], number, "{field} of {web}");
        let saved = wireless_save(&cfg, Some(web), &board, &state, page).unwrap();
        assert_eq!(
            saved.get(key),
            Some(&*written.to_string()),
            "{key} of {web}"
        );
    }

    let bands = port::v8_bands(json!({ "radio.1.ieee_modes": (1_u128 << 64).to_string() }));
    assert_eq!(bands.unwrap(), json!({ "$tuple": [true, true] }));
    let widths = json!({ "radio.1.chanbw": format!("20,{big},-{big}") });
    let widths = port::v8_widths(json!({"ieee": "11acvht", "ptp": true}), widths, None);
    assert_eq!(widths.unwrap(), [20]);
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
        let none = json!({});
        let name = case["fn"].as_str().expect("a function");
        let empty = match name {
            "v6_band_a" => port::v6_band_a(none, args[1].clone()).map(Value::from),
            "_v6_country" => port::_v6_country(none, args[1].clone()).map(Value::from),
            "wireless_state" => {
                let flavor = args[1].as_str().map(str::to_owned);
                port::wireless_state(none, flavor, args[2].clone())
            }
            _ => continue,
        };
        Config::from_value(&args[0]).expect("a configuration");
        given.insert(name.to_owned());
        if case.get("ok").is_some_and(|ok| empty != Ok(ok.clone())) {
            changed.insert(name.to_owned());
        }
    }
    assert_eq!((given.len(), &changed), (3, &given));
}
