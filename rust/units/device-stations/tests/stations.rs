//! What gate does not see, or hardly, of `airos_tui/device/stations.py`, against the repository's
//! `python3 -I` (AD-37): a station with its whole panel, each of its fields with a value of every kind
//! and without it, an answer or an error, by its text (E03-REQ-15.12); the same of an earlier read;
//! and the constant (E03-REQ-19.4). The rows as data are in `rows.rs`, and the texts in Spanish, in
//! `spanish.rs`. Every value that a test writes is made up (INV-4).

use airos_tui_device_stations::port;
use airos_tui_device_stations::port::stations::BROADCAST_MAC;
use airos_tui_testing::{
    as_worded, attempt, command, every, kinds_within_64_bits, made_station, python, run,
    without_python,
};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// E03-REQ-19.4: a name in capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constant_is_pythons() {
    let script = "from airos_tui.device import stations\nsay(constants(stations))\n";
    let answer = run(command(script), &[]).expect("what python3 answers");
    assert_eq!(answer, [json!([["BROADCAST_MAC", BROADCAST_MAC]])]);
}

/// The port's answer to `[function, argument…]`, as the bridge writes the Python's: of the rows, also
/// the text of each one.
fn answer(case: &Value) -> Value {
    let arg = |i: usize| case[i].clone();
    let some = |i: usize| Some(arg(i)).filter(|value| !value.is_null());
    attempt(match case[0].as_str().expect("a function") {
        "station_rows" => {
            let rows = port::station_rows(arg(1), some(2), case[3].as_f64());
            rows.and_then(|rows| {
                let texts = rows.iter().cloned().map(port::station_text);
                let texts = texts.collect::<Result<Vec<_>, _>>()?;
                Ok(json!([rows, texts]))
            })
        }
        "fmt_elapsed" => port::fmt_elapsed(arg(1)).map(Value::from),
        "link_potential" => port::link_potential(arg(1)).map(Value::from),
        other => panic!("{other} has no call here"),
    })
}

/// E03-REQ-15.12: each field of a station and of its `remote`, of the wireless and of an earlier read,
/// alone, of each kind and missing: the same answer, or an error of the same class and text.
#[test]
fn a_field_of_another_kind_is_answered_as_pythons() {
    let numbers = json!([0, 1, 2, 3, 7, -7, 2.5, 0.0, 1000, 100_000, 86400]);
    let texts = ["0.0.0.0", "eth0", "ap-ptp", "abcd"];
    let kinds = kinds_within_64_bits(&texts, numbers, "usage");
    let every = |value: &Value| every(value, &kinds);
    let status = |mode: &str, sta: Value| json!({"wireless": {"mode": mode, "sta": [sta, {}]}});
    let mac = made_station()["mac"].as_str().expect("a MAC").to_owned();
    let earlier = |bytes: Value| json!({ mac.as_str(): bytes });
    let before = earlier(json!({ "$tuple": [104_000_000, 30_900_000] }));
    let mut cases = Vec::new();
    for sta in every(&made_station()) {
        cases.push(json!(["station_rows", status("ap-ptmp", sta), before, 2.5]));
    }
    for sta in every(&made_station()["remote"]) {
        let sta = json!({"mac": "02:00:00:00:00:02", "remote": sta});
        cases.push(json!(["station_rows", status("sta-ptp", sta), null, null]));
    }
    for status in every(&json!({"wireless": {"mode": "ap-ptmp", "sta": [{"signal": 0}]}})) {
        cases.push(json!(["station_rows", status, before, 2.5]));
    }
    let whole = [
        json!(null),
        json!(0),
        json!(104_857_600),
        json!(1_i64 << 60),
    ];
    for rx in &whole {
        for tx in &whole {
            for seconds in [
                json!(2.5),
                json!(1e-3),
                json!(0.0),
                json!(-2.5),
                json!(null),
            ] {
                let before = earlier(json!({ "$tuple": [rx, tx] }));
                let status = status("ap-ptmp", made_station());
                cases.push(json!(["station_rows", status, before, seconds]));
            }
        }
    }
    cases.extend(kinds.iter().map(|kind| json!(["fmt_elapsed", kind])));
    let scores = json!({"dl_avg_linkscore": 95, "ul_avg_linkscore": 98});
    cases.extend(
        every(&scores)
            .into_iter()
            .map(|sta| json!(["link_potential", sta])),
    );
    let script = r#"
from airos_tui.device import stations
def answer(name, args):
    given_back = getattr(stations, name)(*args)
    if name != "station_rows":
        return given_back
    return [back(given_back), [stations.station_text(row) for row in given_back]]
for name, *args in lines():
    say(attempt(lambda: answer(name, [given(arg) for arg in args])))
"#;
    let (mut errors, mut answers) = (0, 0);
    for (case, python) in cases.iter().zip(python(script, &cases)) {
        assert_eq!(as_worded(answer(case), &python), python, "{case}");
        if python[0] == "error" {
            errors += 1;
        } else {
            answers += 1;
        }
    }
    assert!(errors > 100 && answers > 1500, "{errors} {answers}");
}
