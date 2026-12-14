//! The data of `tables.rs` against `data.py`'s (E01-REQ-20.7): every module-level table and
//! template but the two regexes, in the Python's order, written by `py::dumps` and by
//! `json.dumps`; and `countdown` against `_countdown`.

mod common;

use airos_tui_sim_data::port::py::{self, DEFAULT_SEPARATORS};
use airos_tui_sim_data::port::tables::{self as t, Channel};
use serde_json::{Value, json};

/// A dict as the bridge writes one with any keys (`$dict`): `py::dumps` writes each pair, so a
/// key that a table repeats by mistake shows as a pair Python's dict cannot have, where an
/// ordered map would merge the two.
fn dict(entries: impl IntoIterator<Item = (Value, Value)>) -> Value {
    json!({"$dict": entries.into_iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()})
}

fn pairs(pairs: &[(&str, &str)]) -> Value {
    dict(pairs.iter().map(|(k, v)| (json!(k), json!(v))))
}

/// A dict with int keys.
fn by_int<T>(rows: &[(i64, T)], value: impl Fn(&T) -> Value) -> Value {
    dict(rows.iter().map(|(k, v)| (json!(k), value(v))))
}

fn tuples(channels: &[Channel]) -> Value {
    channels
        .iter()
        .map(|&(f, c, w, e)| json!({"$tuple": [f, c, w, e]}))
        .collect()
}

fn lease(&(mac, host, secs, name): &(&str, i64, i64, &str)) -> Value {
    json!({"$tuple": [mac, host, secs, name]})
}

/// Each table of `tables.rs` under its Python name, in `data.py`'s order.
fn rust_tables() -> Vec<(&'static str, Value)> {
    vec![
        ("MAC", json!(t::MAC)),
        ("COMMON_CFG", json!(t::COMMON_CFG)),
        ("NET_BRIDGE", json!(t::NET_BRIDGE)),
        ("NET_ROUTER", json!(t::NET_ROUTER)),
        ("V8_EXTRA", json!(t::V8_EXTRA)),
        ("V6_EXTRA", json!(t::V6_EXTRA)),
        ("STATION", by_int(t::STATION, |p| pairs(p))),
        ("FIRMWARE", by_int(t::FIRMWARE, |v| json!(v))),
        ("MODEL", by_int(t::MODEL, |v| json!(v))),
        (
            "UI_LANGS",
            t::UI_LANGS.iter().map(|lang| pairs(lang)).collect(),
        ),
        ("BOARD", by_int(t::BOARD, |p| pairs(p))),
        ("_LOW", json!(t::LOW)),
        ("_HIGH", json!(t::HIGH)),
        ("CHANNELS", tuples(&t::CHANNELS)),
        ("_DFS", json!(t::DFS)),
        (
            "COUNTRIES",
            by_int(
                &t::COUNTRIES,
                |(name, iso, chans)| json!({"$tuple": [name, iso, tuples(chans)]}),
            ),
        ),
        ("SURVEY_TIME", json!(t::SURVEY_TIME)),
        (
            "NEIGHBORS",
            dict(
                (t::NEIGHBORS.iter())
                    .map(|(ip, (name, ms, ttl))| (json!(ip), json!({"$tuple": [name, ms, ttl]}))),
            ),
        ),
        ("SPEEDTEST_PEER", json!(t::SPEEDTEST_PEER)),
        (
            "LEASES",
            json!({"$tuple": t::LEASES.iter().map(lease).collect::<Vec<_>>()}),
        ),
        ("AV_ST", json!(*t::AV_ST)),
        ("AV_LT", json!(*t::AV_LT)),
        ("AV_FRAMES", json!(t::AV_FRAMES)),
        ("AV_HOURS", json!(t::AV_HOURS)),
        ("PORTFW_OFF", pairs(t::PORTFW_OFF)),
        ("_EB_PROTOS", pairs(t::EB_PROTOS)),
        ("_IP_PROTOS", pairs(t::IP_PROTOS)),
        ("_IPT_PROTOS", pairs(t::IPT_PROTOS)),
        ("_IPT_HEADER", json!(t::IPT_HEADER)),
        ("SURVEY_APS", json!(*t::SURVEY_APS)),
        ("PPPOE_USER", json!(t::PPPOE_USER)),
        ("PPPOE_PASSWORD", json!(t::PPPOE_PASSWORD)),
        ("PPPOE_SESSION", pairs(t::PPPOE_SESSION)),
        (
            "PPPINFO_LABELS",
            dict((t::PPPINFO_LABELS.iter()).map(|(lang, labels)| (json!(lang), json!(labels)))),
        ),
    ]
}

/// The names of `data.py`'s data (not its functions, modules, regexes or `__future__` import),
/// in its order, then `json.dumps` of each.
const SCRIPT: &str = r#"
import json, re, types
import airos_simulator.data as D
names = [n for n, v in vars(D).items() if not n.startswith("__") and n != "annotations"
         and not callable(v) and not isinstance(v, (types.ModuleType, re.Pattern))]
print(json.dumps(names))
for n in names:
    print(json.dumps(getattr(D, n)))
"#;

#[test]
fn tables_match_data_py_in_its_order() {
    let output = common::python(SCRIPT, "").unwrap();
    let mut lines = output.lines();
    let names: Vec<String> = serde_json::from_str(lines.next().unwrap()).unwrap();
    let tables = rust_tables();
    let rust_names: Vec<&str> = tables.iter().map(|(name, _)| *name).collect();
    assert_eq!(rust_names, names);
    for ((name, value), python) in tables.iter().zip(lines) {
        assert_eq!(
            py::dumps(value, DEFAULT_SEPARATORS).unwrap(),
            python,
            "{name}"
        );
    }
}

/// What `tables_match_data_py_in_its_order` relies on: a repeated key stays in the written text.
#[test]
fn a_repeated_key_shows_in_the_written_table() {
    let written = py::dumps(
        &pairs(&[("a", "1"), ("b", "2"), ("a", "3")]),
        DEFAULT_SEPARATORS,
    );
    assert_eq!(written.unwrap(), r#"{"a": "1", "b": "2", "a": "3"}"#);
}

#[test]
fn countdown_matches_python() {
    let secs = [
        0,
        1,
        59,
        60,
        61,
        3599,
        3600,
        3661,
        86_399,
        86_400,
        86_401,
        90_061,
        172_799,
        172_800,
        1_000_000,
        9_999_999_999,
        -1,
        -86_400,
        -86_401,
        -90_061,
        i64::MAX,
        i64::MIN,
    ];
    let script = concat!(
        "import json\n",
        "from airos_simulator.data import _countdown\n",
        "for line in sys.stdin:\n",
        "    print(json.dumps(_countdown(int(line))))\n",
    );
    let input: String = secs.iter().map(|s| format!("{s}\n")).collect();
    let output = common::python(script, &input).unwrap();
    assert_eq!(output.lines().count(), secs.len());
    for (s, line) in secs.iter().zip(output.lines()) {
        let python: String = serde_json::from_str(line).unwrap();
        assert_eq!(t::countdown(*s), python, "_countdown({s})");
    }
}
