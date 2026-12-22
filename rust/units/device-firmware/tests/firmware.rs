//! What gate does not see of `airos_tui/device/firmware.py`, against the repository's `python3 -I`
//! (AD-37): the versions as its patterns read them, on texts that no domain gives, with numbers past
//! 64 bits and past what `int()` takes; the MD5 of a MAC of any length; and each error code of a
//! rejected firmware. And what the recording holds: configurations that are plain dicts
//! (E03-REQ-17). Every value is made up (INV-4), and the texts use only characters that Unicode 15
//! (Python 3.12's) already had.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::Config;
use airos_tui_device_firmware::port;
use airos_tui_testing::{Rng, attempt, python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recorded_configurations_are_dicts_and_change_the_answers"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// Calls each case, `[function, argument…]`, with a `Config` made of a dict of texts.
const CALL: &str = r#"
from airos_tui.core.config import Config
from airos_tui.device import firmware
def config(d):
    c = Config()
    for k, v in d.items():
        c.set(k, v)
    return c
for name, *args in lines():
    if name == "update_query":
        args[2] = config(args[2])
    say(attempt(lambda: getattr(firmware, name)(*args)))
"#;

/// The port's answer to a case.
fn port(case: &Value) -> Result<Value, String> {
    let text = |i: usize| case[i].as_str().expect("a text").to_owned();
    Ok(match case[0].as_str().expect("a function") {
        "fw_prefix" => json!(port::fw_prefix(text(1))?),
        "fw_build" => json!(port::fw_build(text(1))?),
        "fmt_version" => json!(port::fmt_version(text(1))?),
        "web_fw_version" => json!(port::web_fw_version(case[1].clone())?),
        "fw_compatible" => json!(port::fw_compatible(text(1), text(2))?),
        "fw_error" => json!(port::fw_error(case[1].clone(), text(2), case[3].clone())?),
        "update_query" => port::update_query(case[1].clone(), text(2), case[3].clone())?,
        other => panic!("{other} has no call here"),
    })
}

/// Compares the port's answers with the Python's; gives how many different ones there are.
fn same(cases: &[Value]) -> usize {
    let mut answers = BTreeSet::new();
    for (case, answer) in cases.iter().zip(python(CALL, cases)) {
        assert_eq!(attempt(port(case)), answer, "{case}");
        answers.insert(answer.to_string());
    }
    answers.len()
}

#[test]
fn versions_are_read_as_pythons_patterns_do() {
    let mut rng = Rng(0x5eed_f1a5);
    let pieces = [
        ".",
        ".",
        ".",
        "v",
        "V",
        "8",
        "7",
        "0",
        "12",
        "٧",
        "ñ",
        "_",
        "-",
        "|",
        "\n",
        " ",
        "WA",
        "beta",
        "RC",
        "v8.0.0",
        "v7.1.6",
        "123456.7890",
        "𝟗",
    ];
    let mut text = |most: usize| -> String {
        let count = rng.below(most);
        (0..count).map(|_| rng.pick(&pieces)).collect()
    };
    let mut cases = Vec::new();
    for _ in 0..4000 {
        for name in ["fw_prefix", "fw_build", "fmt_version", "web_fw_version"] {
            cases.push(json!([name, text(14)]));
        }
        cases.push(json!([
            "fw_compatible",
            format!("WA.{}", text(7)),
            "WA.v8.0.0-beta5"
        ]));
    }
    let found = same(&cases);
    assert!(found > 1000, "{found} answers: the cases hardly vary");
}

/// The numbers of a version have no end in Python, and the nearest one of 64 bits is on the same side
/// of the 30 and 60 MHz support; past 4,300 digits, both give `int()`'s error.
#[test]
fn numbers_past_64_bits_are_on_the_same_side() {
    let (big, bigger) = ("9".repeat(30), "9".repeat(4301));
    let mut versions = vec!["WA.v8.7.14".to_owned(), "WA.v8.0.0-beta5".to_owned()];
    for n in [&big, &bigger, "9223372036854775807", "9223372036854775808"] {
        versions.push(format!("WA.v{n}.0.0"));
        versions.push(format!("WA.v7.{n}.0"));
        versions.push(format!("WA.v8.0.0-beta{n}"));
        versions.push(format!("WA.v8.0.0-devel{n}"));
        versions.push(format!("WA.v7.2.0-cs{n}"));
    }
    let pairs = versions
        .iter()
        .flat_map(|a| versions.iter().map(move |b| (a, b)));
    let cases: Vec<Value> = pairs.map(|(a, b)| json!(["fw_compatible", a, b])).collect();
    assert_eq!(same(&cases), 3, "yes, no and the error");
}

#[test]
fn every_error_code_has_pythons_text() {
    let board = json!({"board.required_fw_version": "524800"});
    let mut cases = Vec::new();
    for code in -2..130 {
        let codes = [
            json!(code),
            json!(code.to_string()),
            json!(f64::from(code) + 0.5),
        ];
        cases.extend(codes.map(|code| json!(["fw_error", code, "XC", board])));
    }
    cases.extend([
        json!(["fw_error", null, "", {}]),
        json!(["fw_error", 98, "WA", {}]),
        json!(["fw_error", [45], "WA", {}]),
        json!(["fw_error", {"error": 45}, "WA", {}]),
    ]);
    same(&cases);
}

/// `hashlib.md5` of the MAC, whatever its length: a digest pads at 56 and 64 bytes.
#[test]
fn the_hash_of_the_mac_is_pythons() {
    let cfg = json!({"gui.language": "es_ES"});
    let mut cases: Vec<Value> = (0..200)
        .map(|n| {
            let mac: String = "02:9A:ñ:😀".chars().cycle().take(n).collect();
            json!(["update_query", {"board.hwaddr": mac}, "WA.made.v8.7.14", cfg])
        })
        .collect();
    // (a MAC that is no text, as no board has)
    cases.extend(
        [json!(5), json!(true), json!(["02"]), json!(0), Value::Null].map(
            |mac| json!(["update_query", {"board.hwaddr": mac, "board.sysid": "0xe7fa"}, "", {}]),
        ),
    );
    let found = same(&cases);
    assert_eq!(
        found, 204,
        "a hash for each length, three errors and an empty MAC"
    );
}

/// E03-REQ-17 and 17.1: each export that takes a `Config` is recorded with a plain dict of texts,
/// never a `{"$object": …}`, and answers something that an empty one does not.
#[test]
fn the_recorded_configurations_are_dicts_and_change_the_answers() {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
    let (mut given, mut changed) = (0, BTreeSet::new());
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let args = case["args"].as_array().expect("arguments");
        let (cfg, empty) = match case["fn"].as_str().expect("a function") {
            "update_check_on" => (&args[0], port::update_check_on(json!({})).map(Value::from)),
            "update_query" => {
                let version = args[1].as_str().expect("a text").to_owned();
                (
                    &args[2],
                    port::update_query(args[0].clone(), version, json!({})),
                )
            }
            _ => continue,
        };
        Config::from_value(cfg).expect("a configuration");
        given += 1;
        if case["ok"] != empty.expect("an answer") {
            changed.insert(case["fn"].to_string());
        }
    }
    assert_eq!((given, changed.len()), (400, 2), "{changed:?}");
}
