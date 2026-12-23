//! What gate does not see of `airos_tui/device/tools.py`, against the repository's `python3 -I`
//! (AD-37): the constants (E03-REQ-19.3), and the capitals and small letters of every character, which
//! the port takes from Rust's std (E03-REQ-09): the MAC and the security that an antenna answers go
//! through them. Every other line of the module runs in the recording. Also what its domain leaves
//! out: the numbers too long for Python, an error in both programs, and those past 64 bits, which are
//! of the port alone. The texts in Spanish are in `spanish.rs`.

use airos_tui_device_tools::port;
use airos_tui_device_tools::port::align::{
    CHAIN_DIFF_LIMIT, RSSI_MAX, SIGNAL_OVERSATURATION_LIMIT,
};
use airos_tui_device_tools::port::found::ANTENNA_DISCOVERY_SCANS;
use airos_tui_device_tools::port::network::{
    PING_COUNT, PING_SIZE, PING_SIZE_RANGE, TRACE_MAX_HOPS,
};
use airos_tui_device_tools::port::speedtest::{
    SPEEDTEST_DIRECTIONS, SPEEDTEST_DURATION, SPEEDTEST_DURATIONS, SPEEDTEST_PORT,
};
use airos_tui_testing::{attempt, left_out, python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["numbers_past_64_bits_are_the_nearest"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.3: by name and in order. A name in capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import tools
next(lines())
say([[name, list(value.items()) if isinstance(value, dict) else value]
     for name, value in ((name, getattr(tools, name)) for name in tools.__all__)
     if name == name.upper()])
"#;
    let constants = json!([
        ["ANTENNA_DISCOVERY_SCANS", ANTENNA_DISCOVERY_SCANS],
        ["CHAIN_DIFF_LIMIT", CHAIN_DIFF_LIMIT],
        ["PING_COUNT", PING_COUNT],
        ["PING_SIZE", PING_SIZE],
        ["PING_SIZE_RANGE", PING_SIZE_RANGE],
        ["RSSI_MAX", RSSI_MAX],
        ["SIGNAL_OVERSATURATION_LIMIT", SIGNAL_OVERSATURATION_LIMIT],
        ["SPEEDTEST_DIRECTIONS", SPEEDTEST_DIRECTIONS],
        ["SPEEDTEST_DURATION", SPEEDTEST_DURATION],
        ["SPEEDTEST_DURATIONS", SPEEDTEST_DURATIONS],
        ["SPEEDTEST_PORT", SPEEDTEST_PORT],
        ["TRACE_MAX_HOPS", TRACE_MAX_HOPS],
    ]);
    assert_eq!(python(script, &[json!(null)]), [constants]);
}

/// E03-REQ-09: `str.upper()` and `str.lower()` of each character alone, and of a sigma at the end of a
/// word and inside one, which has two small letters.
#[test]
fn capitals_and_small_letters_are_pythons() {
    let version = "import unicodedata\nnext(lines())\nsay(unicodedata.unidata_version)";
    let python_has = python(version, &[json!(null)]).remove(0);
    let (major, minor, update) = char::UNICODE_VERSION;
    if python_has != format!("{major}.{minor}.{update}") {
        left_out(&format!(
            "the letters of Unicode {python_has}, and Rust has {major}.{minor}"
        ));
        return;
    }
    let every: Vec<char> = (0..=0x10_ffff).filter_map(char::from_u32).collect();
    let mut texts: Vec<String> = every.iter().map(char::to_string).collect();
    texts.extend(["ΑΣ", "ΑΣ Β", "ΑΣΒ", "Σ", "ΑΣ.", "Α.Σ", "ΣΑΣ-1X", "802.1Σ"].map(str::to_owned));
    let lines: Vec<Value> = texts.chunks(4096).map(|texts| json!(texts)).collect();
    let script = "for texts in lines():\n    say([[t.upper(), t.lower()] for t in texts])";
    let answers = python(script, &lines);
    let answers = answers
        .iter()
        .flat_map(|answer| answer.as_array().expect("a list"));
    let mut count = 0;
    for (text, python) in texts.iter().zip(answers) {
        let rust = json!([text.to_uppercase(), text.to_lowercase()]);
        assert_eq!(rust, *python, "{text:?}");
        count += 1;
    }
    assert_eq!(count, texts.len());
}

/// A text of more than 4,300 digits, which `int()` does not read, and an int that no float holds. An
/// error of both is the same whatever each one says, as the maintainer decided.
#[test]
fn numbers_too_long_for_python_are_an_error() {
    let digits = json!("9".repeat(4301));
    let int = json!({"$int": "9".repeat(401)});
    let cases = [
        json!(["ping_problem", "count", digits]),
        json!(["ping_problem", "size", digits]),
        json!(["speedtest_problem", "port", digits]),
        json!(["speedtest_problem", "duration", digits]),
        json!(["survey_frequency", { "frequency": int }]),
        json!(["speedtest_done", { "duration": int }, 30]),
    ];
    let script = r#"
from airos_tui.device import tools
def given(v):
    if isinstance(v, dict):
        return int(v["$int"]) if "$int" in v else {k: given(x) for k, x in v.items()}
    return v
for name, *args in lines():
    say(attempt(lambda: getattr(tools, name)(*map(given, args))))
"#;
    for (case, python) in cases.iter().zip(python(script, &cases)) {
        let (name, first, second) = (&case[0], case[1].clone(), case[2].clone());
        let field = || first.as_str().unwrap().to_owned();
        let rust = attempt(match name.as_str().unwrap() {
            "ping_problem" => port::ping_problem(field(), second).map(|text| json!(text)),
            "speedtest_problem" => port::speedtest_problem(field(), second).map(|text| json!(text)),
            "survey_frequency" => port::survey_frequency(first).map(|text| json!(text)),
            _ => port::speedtest_done(first, second.as_i64().unwrap()).map(|done| json!(done)),
        });
        assert_eq!(
            [&rust[0], &python[0]],
            ["error"; 2],
            "{name}: {rust}, {python}"
        );
    }
}

/// What the recording leaves out, as the port answers another thing than Python there
/// (`docs/design.md`): a number of a link past 64 bits is the nearest one of 64, and what is worked
/// out with it stops at their ends. The CINR, with which it works nothing out, stays as it came.
#[test]
fn numbers_past_64_bits_are_the_nearest() {
    let (least, most) = (i64::MIN, i64::MAX);
    let past = |sign: &str| json!({"$int": format!("{sign}{}", 10 * (1_u128 << 64))});
    let (under, over) = (past("-"), past(""));
    let link = |place: &str, value: Value| {
        let mut status = json!({"wireless": {"rx_chainmask": 3, "sta": [{
            "signal": -60, "rssi": 36, "chainrssi": [33, 30], "noisefloor": -90,
            "airmax": {"rx": {"cinr": 24}, "tx": {"cinr": 31}},
        }]}});
        *status.pointer_mut(place).expect(place) = value;
        let link = port::align_link(status, "v8".to_owned(), None).unwrap();
        link.expect("a link")
    };
    // Each number, past an end and at it, with what the side shows of it: its signal, its bar, its
    // chains, their difference and its noise.
    let sta = |field: &str| format!("/wireless/sta/0/{field}");
    let mask = "/wireless/rx_chainmask".to_owned();
    let cases = [
        (
            sta("signal"),
            &under,
            least,
            json!([least, 100, [least, least], 0, -90]),
        ),
        (
            sta("signal"),
            &over,
            most,
            json!([null, 100, [most - 36, most - 36], 0, -90]),
        ),
        (
            sta("rssi"),
            &under,
            least,
            json!([-60, 0, [most - 26, most - 29], 3, -90]),
        ),
        (
            sta("rssi"),
            &over,
            most,
            json!([-60, 100, [least, least], 0, -90]),
        ),
        (
            sta("chainrssi/0"),
            &under,
            least,
            json!([-60, 100, [least, -66], most - 65, -90]),
        ),
        (
            sta("chainrssi/0"),
            &over,
            most,
            json!([-60, 100, [most - 96, -66], most - 30, -90]),
        ),
        (
            mask.clone(),
            &under,
            least,
            json!([-60, 100, [null, null], 0, -90]),
        ),
        (mask, &over, most, json!([-60, 100, [-63, -66], 3, -90])),
        (
            sta("noisefloor"),
            &under,
            least,
            json!([-60, 100, [-63, -66], 3, least]),
        ),
        (
            sta("noisefloor"),
            &over,
            most,
            json!([-60, 100, [-63, -66], 3, most]),
        ),
    ];
    for (place, past, end, shown) in cases {
        for value in [past.clone(), end.into()] {
            let side = &link(&place, value)["local"];
            let side = ["signal", "percent", "chains", "imbalance", "noise"].map(|key| &side[key]);
            assert_eq!(json!(side), shown, "{place} at {end}");
        }
    }
    let both = json!([over, least]);
    let chains = &link(&sta("chainrssi"), both)["local"];
    assert_eq!(chains["imbalance"], most, "{chains}");
    for cinr in [under, over, least.into(), most.into()] {
        let link = link(&sta("airmax/rx/cinr"), cinr.clone());
        assert_eq!(link["cinr"], json!({"$tuple": [cinr, 31]}));
    }
}
