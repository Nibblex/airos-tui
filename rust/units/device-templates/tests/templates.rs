//! What the recording of `airos_tui/device/templates.py` holds: the sections of both webs and their
//! eight templates (E03-REQ-15.3), which `diff` compares with the port. Nothing here needs Python:
//! `bridge` left out only the two tables, `NETMODE_SECTIONS` and `NETMODE_TEMPLATES`, and the
//! exports give them whole.

use std::collections::{BTreeMap, BTreeSet};

use airos_tui_device_templates::port::templates::{mode_sections, mode_template};
use serde_json::Value;

const WEBS: [&str; 2] = ["v6", "v8"];
const MODES: [&str; 4] = ["bridge", "router_no_bridge", "router_with_bridge", "soho"];

/// The recorded answers of `function`, by its arguments.
fn recorded(function: &str) -> BTreeMap<Vec<String>, Value> {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    let cases = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a case"));
    cases
        .filter(|case| case["fn"] == function && case.get("ok").is_some())
        .map(|case| {
            let args = serde_json::from_value(case["args"].clone()).expect("texts");
            (args, case["ok"].clone())
        })
        .collect()
}

#[test]
fn the_recording_has_both_section_lists() {
    let found = recorded("mode_sections");
    let webs: Vec<&str> = found.keys().map(|args| args[0].as_str()).collect();
    assert_eq!(webs, WEBS);
    let lists: BTreeSet<String> = found.values().map(Value::to_string).collect();
    assert_eq!(lists.len(), 2, "{lists:?}");
    for (args, answer) in &found {
        let sections = mode_sections(&args[0]).expect("a web");
        assert_eq!(answer["$tuple"], serde_json::json!(sections));
    }
}

#[test]
fn the_recording_has_the_eight_templates() {
    let found = recorded("mode_template");
    let pairs: Vec<[&str; 2]> = (found.keys())
        .map(|args| [args[0].as_str(), args[1].as_str()])
        .collect();
    let all = WEBS.map(|web| MODES.map(|mode| [web, mode])).concat();
    assert_eq!(pairs, all);
    let texts: BTreeSet<&str> = found.values().filter_map(Value::as_str).collect();
    assert_eq!(texts.len(), 8, "eight different ones");
    for (args, answer) in &found {
        assert_eq!(
            mode_template(&args[0], &args[1]).as_deref(),
            Ok(answer.as_str().unwrap())
        );
    }
}
