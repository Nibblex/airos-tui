//! Every text of `airos_tui/device/stations.py` in Spanish, against the repository's `python3 -I`
//! (INV-9, E03-REQ-15.14): in English a `tr()` that is lost changes nothing. The language is the
//! process's, so this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_stations::port;
use airos_tui_testing::{
    attempt, catalog, command, made_station, made_status, real_status, recorded, run,
    without_python,
};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// The port's answer to a recorded case, or `None` for an export that says nothing in a language. Of
/// `station_rows`, the text of each row, whose panel is then in that language too.
fn answer(case: &Value) -> Option<Value> {
    let arg = |i: usize| case["args"][i].clone();
    Some(attempt(match case["fn"].as_str().expect("a function") {
        "fmt_elapsed" => port::fmt_elapsed(arg(0)).map(Value::from),
        "station_rows" => {
            let before = Some(arg(1)).filter(|before| !before.is_null());
            port::station_rows(arg(0), before, arg(2).as_f64()).and_then(|rows| {
                let texts = rows.into_iter().map(port::station_text);
                texts.collect::<Result<Value, _>>()
            })
        }
        "station_text" => port::station_text(arg(0)).map(Value::from),
        _ => return None,
    }))
}

/// The recorded inputs, a whole status and the real one say every text of the module, as the last
/// answer of the Python checks.
#[test]
fn every_text_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.device import stations
never_said = spanish(stations)
def answer(case):
    given_back = getattr(stations, case["fn"])(*map(given, case["args"]))
    if case["fn"] == "station_rows":
        return [stations.station_text(row) for row in given_back]
    return given_back
for case in lines():
    say(attempt(lambda: answer(case)))
say(never_said())
"#;
    let mut cases = recorded(env!("CARGO_MANIFEST_DIR"));
    for status in [
        real_status(),
        made_status("ap-ptmp", &[made_station()]),
        made_status("ap-ptp", &[made_station(), json!({})]),
    ] {
        cases.push(json!({"fn": "station_rows", "args": [status, null, null]}));
    }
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
        // (a time without days, no station and an error are the same in both)
        let same = case["fn"] == "fmt_elapsed" || spanish[0] == "error" || spanish[1] == json!([]);
        assert!(same || spanish != *english, "{case} is in English");
        said += usize::from(spanish != *english);
    }
    assert!(said > 800, "{said} texts");
}
