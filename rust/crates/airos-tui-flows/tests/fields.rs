//! The checks of a field, beside `_ask_ip`, `_ask_mask` and `_ask_int` of `airos_tui/screens/app.py`
//! with a scripted UI (E03-REQ-50 to 51; INV-9): each text's error, or its value, in both languages.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_flows::fields::{address, netmask, number};
use airos_tui_testing::{Scratch, catalog};
use common::{outside, python};
use serde_json::{Value, json};

/// What each function says of a text: its value, or the error that its UI shows. An unexpected error
/// is its class.
const ASK: &str = r#"
from airos_tui.core.i18n import set_language
from airos_tui.screens.app import App

class Once:
    """A UI whose user gives a text and, if it is wrong, goes away."""
    def __init__(self, text):
        self.texts, self.error = [text], None

    def inputbox(self, title, prompt, init=""):
        return self.texts.pop() if self.texts else None

    def msgbox(self, title, text):
        self.error = text

for language, what, text, *rest in lines():
    set_language(language)
    ui = Once(text)
    app = App(ui, None)
    ask = {"address": lambda empty: app._ask_ip("", "", allow_empty=empty),
           "netmask": lambda: app._ask_mask("", ""),
           "number": lambda lo, hi: app._ask_int("", "", "", lo, hi)}[what]
    try:
        value = ask(*rest)
        say(["error", ui.error] if value is None else ["ok", value])
    except Exception as e:
        say([type(e).__name__])
"#;

/// What this program says of a line of `ASK`'s.
fn asked(line: &Value) -> Value {
    let text = line[2].as_str().unwrap_or_default();
    let said = match line[1].as_str() {
        Some("address") => address(text, line[3] == true).map(Value::from),
        Some("netmask") => netmask(text).map(Value::from),
        _ => {
            let end = |n: usize| line[n].as_i64().unwrap_or_default();
            number(text, end(3), end(4)).map(Value::from)
        }
    };
    said.map_or_else(
        |error| json!(["error", error]),
        |value| json!(["ok", value]),
    )
}

/// The texts of each check (E03-REQ-50, 50.1).
fn texts() -> Vec<Value> {
    let addresses = [
        "192.168.1.20",
        "  192.168.1.20\t",
        " 300.1.1.1 ",
        "0.0.0.0",
        "0.0.0.1",
        "192.168.01.20",
        "256.1.1.1",
        "255.255.255.255",
        "192.168.1",
        "192.168.1.20.1",
        "::1",
        "١٩٢.168.1.20",
        "192.168.1.²",
        "192.168.1.20/24",
        "a",
        "",
        "  ",
    ];
    let netmasks = [
        "24",
        "/24",
        "024",
        "0",
        "32",
        "33",
        " 33 ",
        " 24 ",
        "/33",
        "//24",
        " 255.255.255.0 ",
        "255.0.255.0",
        "0.0.0.255",
        "0.0.0.0",
        "255.255.255.255",
        "٢٤",
        "a",
        "",
        "  ",
    ];
    let numbers = [
        "1",
        "9",
        "0",
        "10",
        " 5 ",
        " 50 ",
        "005",
        "+5",
        "-5",
        "5.0",
        "٥",
        "²",
        "5 5",
        "5_0",
        "18446744073709551616",
        "99999999999999999999999999999999999999",
        "",
        "  ",
    ];
    let mut lines = Vec::new();
    for text in addresses {
        lines.extend([false, true].map(|empty| json!(["address", text, empty])));
    }
    lines.extend(netmasks.map(|text| json!(["netmask", text])));
    lines.extend(numbers.map(|text| json!(["number", text, 1, 9])));
    lines.extend(["-1", "0", "65535", "65536"].map(|text| json!(["number", text, 0, 65535])));
    lines
}

/// A text of `texts` in a language.
fn line(language: &str, text: &Value) -> Value {
    let rest = text.as_array().into_iter().flatten().cloned();
    std::iter::once(language.into()).chain(rest).collect()
}

/// E03-REQ-50, 50.1, 51: in a process of its own, whose language it changes.
#[test]
fn each_check_beside_the_pythons() {
    if outside("each_check_beside_the_pythons").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    let scratch = Scratch::new("fields").unwrap();
    for language in ["en", "es"] {
        assert_eq!(set_language(language), language);
        let lines: Vec<Value> = texts().iter().map(|text| line(language, text)).collect();
        let theirs = python(ASK, &scratch.0, &lines).unwrap();
        assert_eq!(theirs.len(), lines.len());
        for (line, theirs) in lines.iter().zip(&theirs) {
            assert_eq!(&asked(line), theirs, "{line}");
        }
        let good = theirs.iter().filter(|said| said[0] == "ok").count();
        assert!(
            good > 15 && theirs.len() - good > 30,
            "{good} of {}",
            theirs.len()
        );
    }
}

/// E03-REQ-50.2: where the Python has an unexpected error (`docs/design.md`).
#[test]
fn too_many_digits() {
    let digits = "1".repeat(4_301);
    let scratch = Scratch::new("many-digits").unwrap();
    let lines = [
        json!(["en", "netmask", digits]),
        json!(["en", "number", digits, 1, 9]),
        // (with one digit less it is as any other)
        json!(["en", "number", digits[1..], 1, 9]),
    ];
    let theirs = python(ASK, &scratch.0, &lines).unwrap();
    assert_eq!(theirs[..2], [json!(["ValueError"]), json!(["ValueError"])]);
    let short = "is not valid: type a whole number from 1 to 9.";
    assert_eq!(
        theirs[2],
        json!(["error", format!("\"{}\" {short}", &digits[1..])])
    );
    assert_eq!(asked(&lines[2]), theirs[2]);
    let wrong = format!("\"{digits}\" is not a valid netmask.");
    assert_eq!(netmask(&digits), Err(wrong));
    assert_eq!(number(&digits, 1, 9), Err(format!("\"{digits}\" {short}")));
}
