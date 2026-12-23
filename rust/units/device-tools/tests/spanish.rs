//! Every text of `airos_tui/device/tools.py` in Spanish, against the repository's `python3 -I` (INV-9,
//! E03-REQ-23.3): in English a `tr()` that is lost changes nothing. The language is the process's, so
//! this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language, tr};
use airos_tui_device_tools::port;
use airos_tui_device_tools::port::speedtest::SPEEDTEST_DIRECTIONS;
use airos_tui_testing::{command, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// What the port answers to each call, `[function, argument…]`.
fn answers(calls: &[Value]) -> Vec<Value> {
    let answer = |call: &Value| {
        let arg = |n: usize| call[n].clone();
        let text = |n: usize| call[n].as_str().expect("a text").to_owned();
        let list = |n: usize| call[n].as_array().expect("a list").clone();
        match call[0].as_str().expect("a function") {
            "align_text" => {
                let link = Some(arg(1)).filter(|link| !link.is_null());
                json!(port::align_text(link, &mut arg(2)).unwrap())
            }
            "found_line" => json!(port::found_line(arg(1)).unwrap()),
            "format_found" => json!(port::format_found(arg(1)).unwrap()),
            "ping_problem" => json!(port::ping_problem(text(1), arg(2)).unwrap()),
            "ping_text" => json!(port::ping_text(list(1)).unwrap()),
            "trace_problem" => json!(port::trace_problem(arg(1)).unwrap()),
            "trace_text" => {
                let error = call[2].as_str().map(str::to_owned);
                json!(port::trace_text(list(1), error).unwrap())
            }
            "speedtest_problem" => json!(port::speedtest_problem(text(1), arg(2)).unwrap()),
            "speedtest_text" => {
                let ping = call[3].as_f64();
                json!(port::speedtest_text(arg(1), text(2), ping, text(4), 61_005.0).unwrap())
            }
            "directions" => json!(SPEEDTEST_DIRECTIONS.map(|(_, name)| tr(name, &[]))),
            other => panic!("{other} has no call here"),
        }
    };
    calls.iter().map(answer).collect()
}

/// Calls that say every text of the module, as the last answer of the Python checks.
fn calls() -> Vec<Value> {
    let side = json!({"signal": -20, "percent": 90, "chains": [-20, -30], "imbalance": 10,
                      "imbalance_high": true, "saturated": true, "noise": -92});
    let link =
        json!({"name": "tower", "local": side, "remote": side, "cinr": {"$tuple": [24, 31]}});
    let device = json!({"hwaddr": "02:00:00:00:00:01", "hostname": "tower", "wmode": 2,
                        "essid": "link-1", "product": "LiteBeam 5AC", "fwversion": "v8.7.19",
                        "ipv4": "192.0.2.1", "uptime": 90_061, "addresses": ["192.0.2.2"]});
    let replies = json!([
        {"host": "192.0.2.1", "time": 1.5, "ttl": 64}, {"host": "192.0.2.1", "timeout": true},
        {"host": "192.0.2.1", "timeout": true, "error": true},
    ]);
    let hop = json!({"hop": 1, "host": "gateway.example", "ip": "192.0.2.1", "responses": "1 · 2"});
    let figures = json!({"curr_rx": 1.5, "avg_rx": 1, "max_rx": 2, "curr_tx": 3, "avg_tx": 2.25,
                         "max_tx": 4});
    let mut calls = vec![
        json!(["align_text", null, {}]),
        json!(["align_text", link, {}]),
        json!(["found_line", {}]),
        json!(["format_found", device]),
        json!(["ping_text", []]),
        json!(["ping_text", replies]),
        json!(["trace_problem", " "]),
        json!(["trace_text", [], null]),
        json!(["trace_text", [hop], "HTTP 500"]),
        json!(["speedtest_text", figures, "dx", null, "x"]),
        json!(["speedtest_text", figures, "tx", 2.5, "x"]),
        json!(["directions"]),
    ];
    for (field, value) in [("ip", "x"), ("count", "0"), ("size", "1")] {
        calls.extend([
            json!(["ping_problem", field, ""]),
            json!(["ping_problem", field, value]),
        ]);
    }
    for (field, value) in [
        ("port", "0"),
        ("port", "50841"),
        ("duration", "9"),
        ("user", "x"),
        ("", "x"),
    ] {
        calls.push(json!(["speedtest_problem", field, ""]));
        calls.push(json!(["speedtest_problem", field, value]));
    }
    calls
}

#[test]
fn every_text_is_pythons_in_spanish() {
    let script = r#"
import ast
from airos_tui.core import i18n
from airos_tui.device import tools
assert i18n.set_language("es") == "es"
said, tr = set(), tools.tr
def noted(text, **values):
    said.add(text)
    return tr(text, **values)
tools.tr = noted

def given(v):
    if isinstance(v, dict) and list(v) == ["$tuple"]:
        return tuple(v["$tuple"])
    return {k: given(x) for k, x in v.items()} if isinstance(v, dict) else v

for name, *args in lines():
    if name == "directions":
        say([noted(text) for text in tools.SPEEDTEST_DIRECTIONS.values()])
    else:
        args += [61005.0] if name == "speedtest_text" else []
        say(getattr(tools, name)(*map(given, args)))
calls = [node for node in ast.walk(ast.parse(open(tools.__file__).read()))
         if isinstance(node, ast.Call) and getattr(node.func, "id", "") in ("tr", "N_")]
say(sorted({call.args[0].value for call in calls} - said))
"#;
    let calls = calls();
    let english = answers(&calls);
    // (read here, as no unit includes a file from outside its crate)
    let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/airos-tui-catalog/locales/es.json");
    assert!(install(&std::fs::read_to_string(catalog).unwrap()));
    assert_eq!(set_language("es"), "es");
    let mut python = run(command(script), &calls).expect("what python3 answers");
    assert_eq!(python.pop(), Some(json!([])), "texts that no call says");
    let spanish = answers(&calls);
    assert_eq!(spanish, python);
    for (call, (spanish, english)) in calls.iter().zip(spanish.iter().zip(&english)) {
        assert!(
            spanish.is_null() || spanish != english,
            "{call} is in English"
        );
    }
}
