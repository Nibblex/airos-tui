//! Every text of `airos_tui/device/status.py` in Spanish, against the repository's `python3 -I`
//! (INV-9, E03-REQ-15.14): in English a `tr()` that is lost changes nothing. The language is the
//! process's, so this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_status::port;
use airos_tui_testing::{attempt, catalog, command, real_status, recorded, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// The port's answer to a recorded case, or `None` for an export that says nothing in a language.
fn answer(case: &Value) -> Option<Value> {
    let arg = |i: usize| case["args"][i].clone();
    let some = |i: usize| Some(arg(i)).filter(|value| !value.is_null());
    let text = |i: usize| arg(i).as_str().map(str::to_owned);
    Some(attempt(match case["fn"].as_str().expect("a function") {
        "format_pppoe" => port::format_pppoe(arg(0)).map(Value::from),
        "pppoe_line" => port::pppoe_line(arg(0)).map(Value::from),
        "wireless_mode_label" => port::wireless_mode_label(arg(0)),
        "fmt_distance" => {
            let minimum = arg(1).as_bool().unwrap_or(true);
            port::fmt_distance(arg(0), minimum).map(|text| json!(text))
        }
        "tdd_framing" => port::tdd_framing(arg(0)).map(Value::from),
        "ethernet_rows" => {
            let ports = arg(0).as_array().expect("a list").clone();
            port::ethernet_rows(ports).map(Value::from)
        }
        "remote_rows" => port::remote_rows(arg(0), arg(1) == true),
        "format_status" => {
            let (version, ntp) = (text(2).expect("a version"), arg(3).as_bool());
            port::format_status(arg(0), text(1), version, ntp, some(4), some(5)).map(Value::from)
        }
        "short_status" => port::short_status(arg(0)).map(Value::from),
        "power_report" => port::power_report(arg(0), arg(1)).map(Value::from),
        _ => return None,
    }))
}

/// What the recording leaves out, as `domain.py` says, and the real status.
fn more() -> Vec<Value> {
    let call = |name: &str, args: Value| json!({"fn": name, "args": args});
    let mut cases = Vec::new();
    for error in ["not connected", "PPPoE is not enabled."] {
        cases.push(call("format_pppoe", json!([{ "error": error }])));
    }
    for role in ["bridge", "router", "soho", "x"] {
        let remote = json!({"remote": {"netrole": role}});
        cases.push(call("remote_rows", json!([remote, false])));
    }
    for uisp in [
        json!({}),
        json!({"status": 0}),
        json!({"status": 1}),
        json!({"status": 2}),
    ] {
        cases.push(call(
            "remote_rows",
            json!([{"remote": {"unms": uisp}}, false]),
        ));
    }
    for (web, gps) in [("v8", "1"), ("v8", "0"), ("v6", "0")] {
        let board = json!({ "feature.gps": gps });
        let args = json!([real_status(), web, "", true, {}, board]);
        cases.push(call("format_status", args));
    }
    cases
}

/// The recorded inputs, and those, say every text of the module, as the last answer of the Python
/// checks.
#[test]
fn every_text_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.device import status
never_said = spanish(status)
for case in lines():
    say(attempt(lambda: back(getattr(status, case["fn"])(*map(given, case["args"])))))
say(never_said())
"#;
    let mut cases = recorded(env!("CARGO_MANIFEST_DIR"));
    cases.extend(more());
    let english: Vec<Value> = cases.iter().filter_map(answer).collect();
    cases.retain(|case| answer(case).is_some());
    assert!(install(&catalog()));
    assert_eq!(set_language("es"), "es");
    let mut python = run(command(script), &cases).expect("what python3 answers");
    assert_eq!(python.pop(), Some(json!([])), "texts that no case says");
    assert_eq!(python.len(), cases.len());
    let mut said = 0;
    for ((case, python), english) in cases.iter().zip(&python).zip(&english) {
        let spanish = answer(case).expect("an answer");
        assert_eq!(spanish, *python, "{case}");
        // (every status has a heading; what is only a number is the same in both)
        let translated = spanish != *english;
        assert!(
            translated || case["fn"] != "format_status" || spanish[0] == "error",
            "{case} is in English"
        );
        said += usize::from(translated);
    }
    assert!(said > 1500, "{said} texts");
}
