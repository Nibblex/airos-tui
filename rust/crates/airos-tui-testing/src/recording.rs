//! What a unit's folder says of its recording: its cases, and the lines of its module that they ran.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

fn read(unit: &str, file: &str) -> String {
    std::fs::read_to_string(Path::new(unit).join(file)).expect(file)
}

/// The cases of `cases.jsonl` in `unit`, a unit's folder, with no `{"$object": …}`, which stands for
/// an object, not for a dict, and records wrong answers (E02-REQ-13, E03-REQ-17).
pub fn recorded(unit: &str) -> Vec<Value> {
    let text = read(unit, "cases.jsonl");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
    let cases = text.lines();
    cases
        .map(|line| serde_json::from_str(line).expect("a case"))
        .collect()
}

/// Of the recorded cases that take a configuration, how many each function has, and how many of them
/// answer something else than the port with an empty one in its place. That is `empty`'s answer, from
/// the name of a function and its arguments, or `None` for the functions that take none. An error of
/// the port with the empty one, where the recording has an answer, is no other answer: it fails.
pub fn beside_empty(
    unit: &str,
    empty: impl Fn(&str, &[Value]) -> Option<Result<Value, String>>,
) -> BTreeMap<String, [usize; 2]> {
    let mut counts: BTreeMap<String, [usize; 2]> = BTreeMap::new();
    for case in recorded(unit) {
        let name = case["fn"].as_str().expect("a function");
        let Some(empty) = empty(name, case["args"].as_array().expect("arguments")) else {
            continue;
        };
        let [given, other] = counts.entry(name.to_owned()).or_default();
        *given += 1;
        if let Some(ok) = case.get("ok") {
            let empty = empty.map_err(|error| format!("{name}: {error}"));
            *other += usize::from(empty.expect("an answer with an empty configuration") != *ok);
        }
    }
    counts
}

/// The unit's module, and the lines of it that the recording does not run, as `record` writes them:
/// `60-68, 321`.
pub(crate) fn missed(unit: &str) -> Value {
    let from: Value = serde_json::from_str(&read(unit, "recorded-from.json")).expect("JSON");
    let files = from["coverage"]["files"].as_array().expect("files");
    let module = files.iter().find(|file| file["file"] == from["unit"]);
    json!([from["unit"], module.expect("the module's lines")["missed"]])
}
