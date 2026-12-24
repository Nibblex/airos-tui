//! Every text of `airos_tui/device/services.py` in Spanish, against the repository's `python3 -I`
//! (INV-9, E03-REQ-15.14): in English a `tr()` that is lost changes nothing. The language is the
//! process's, so this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_services::port;
use airos_tui_testing::{attempt, catalog, command, recorded, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// The port's answer to a recorded case, or `None` for an export that says nothing of its own.
fn answer(case: &Value) -> Option<Value> {
    let arg = |i: usize| case["args"][i].clone();
    let text = |i: usize| arg(i).as_str().expect("a text").to_owned();
    let said = match case["fn"].as_str().expect("a function") {
        "unms_key_problem" => port::unms_key_problem(text(0)),
        "unms_state" => port::unms_state(arg(0)).map(Some),
        "watchdog_problem" => port::watchdog_problem(text(0), arg(1)),
        "snmp_problem" => port::snmp_problem(text(0), arg(1)),
        "syslog_problem" => port::syslog_problem(text(0), arg(1)),
        "service_port_problem" => port::service_port_problem(text(0), text(1), arg(2), arg(3)),
        _ => return None,
    };
    Some(attempt(said.map(|said| json!(said))))
}

/// The recorded inputs of the exports that give a text say every one of the module, as the last
/// answer of the Python checks.
#[test]
fn every_text_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.device import services
never_said = spanish(services)
for case in lines():
    say(attempt(lambda: getattr(services, case["fn"])(*map(given, case["args"]))))
say(never_said())
"#;
    let mut cases = recorded(env!("CARGO_MANIFEST_DIR"));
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
        // (Python's own error is the same in both)
        if spanish[0] != "error" && !spanish[1].is_null() {
            assert_ne!(spanish, *english, "{case} is in English");
            said += 1;
        }
    }
    assert!(said > 500, "{said} texts");
}
