//! What gate does not see of `airos_tui/device/system.py`, against the repository's `python3 -I`
//! (AD-37): its 25 public constants (E03-REQ-19.1); Python's dates, on every day of some years and
//! on texts that no domain gives; the feet and meters of any length (E03-REQ-09); the device's name on
//! both webs; and the rules of the passwords, which count UTF-16 units. And what the recording holds:
//! configurations that are plain dicts (E03-REQ-17). Every value is made up (INV-4), and the texts
//! use only characters that Unicode 15 (Python 3.12's) already had.

use std::collections::{BTreeMap, BTreeSet};

use airos_tui_core_config::port::config::Config;
use airos_tui_device_system::port;
use airos_tui_device_system::port::accounts::{
    ADMIN_USER, SETUP_FIELD_MAX, USERNAME_MAX, USERNAME_RE, V6_USERNAME_MAX,
};
use airos_tui_device_system::port::device::{
    DEVICE_NAME_KEY, DEVICE_NAME_MAX, DEVICE_SWITCHES, PROVMODE_DISABLED, PROVMODE_KEY,
    TDD_REPORTING, TDD_REPORTING_KEY, UI_LANGUAGE, UI_LANGUAGE_KEY,
};
use airos_tui_device_system::port::location::{FEET_PER_METER, LOCATION_FIELDS};
use airos_tui_device_system::port::maintenance::{
    DEFAULT_PASSWORD, DEFAULT_URL, DEFAULT_USER, PART_RE, RESET_WAIT,
};
use airos_tui_device_system::port::passwords::PASSWORD_MAX;
use airos_tui_device_system::port::time::{DATE_KEYS, NTP_SERVER, TIME_ZONES};
use airos_tui_testing::{Rng, attempt, command, left_out, python, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recorded_configurations_are_dicts_and_change_the_answers"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.1: the 23 constants that JSON holds, by name and in order. A name in capitals that
/// `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import system
names = [n for n in system.__all__ if n == n.upper()]
values = {n: getattr(system, n) for n in names}
patterns = [n for n in names if hasattr(values[n], "fullmatch")]
say([patterns, {n: v for n, v in values.items() if n not in patterns}])
"#;
    let answer = run(command(script), &[]).expect("what python3 answers");
    let fields = LOCATION_FIELDS.map(|f| json!([f.name, f.key, f.label, f.low, f.high]));
    let rust = json!({
        "ADMIN_USER": ADMIN_USER,
        "DATE_KEYS": DATE_KEYS,
        "DEFAULT_PASSWORD": DEFAULT_PASSWORD,
        "DEFAULT_URL": DEFAULT_URL,
        "DEFAULT_USER": DEFAULT_USER,
        "DEVICE_NAME_KEY": DEVICE_NAME_KEY,
        "DEVICE_NAME_MAX": DEVICE_NAME_MAX,
        "DEVICE_SWITCHES": DEVICE_SWITCHES,
        "FEET_PER_METER": FEET_PER_METER,
        "LOCATION_FIELDS": fields,
        "NTP_SERVER": NTP_SERVER,
        "PASSWORD_MAX": PASSWORD_MAX,
        "PROVMODE_DISABLED": PROVMODE_DISABLED,
        "PROVMODE_KEY": PROVMODE_KEY,
        "RESET_WAIT": RESET_WAIT,
        "SETUP_FIELD_MAX": SETUP_FIELD_MAX,
        "TDD_REPORTING": TDD_REPORTING,
        "TDD_REPORTING_KEY": TDD_REPORTING_KEY,
        "TIME_ZONES": TIME_ZONES.as_slice(),
        "UI_LANGUAGE": UI_LANGUAGE,
        "UI_LANGUAGE_KEY": UI_LANGUAGE_KEY,
        "USERNAME_MAX": USERNAME_MAX,
        "V6_USERNAME_MAX": V6_USERNAME_MAX,
    });
    let (python, rust) = (answer[0][1].as_object(), rust.as_object());
    let (python, rust) = (python.expect("the constants"), rust.expect("the constants"));
    for (name, value) in python {
        assert_eq!(rust.get(name), Some(value), "{name}");
    }
    assert_eq!(rust.len(), python.len());
    assert_eq!(answer[0][0], json!(["PART_RE", "USERNAME_RE"]));
}

/// The other two: patterns, which every caller uses whole.
#[test]
fn the_public_patterns_take_what_pythons_take() {
    let script = r#"
from airos_tui.device.system import PART_RE, USERNAME_RE
for text in lines():
    say([r.fullmatch(text) is not None for r in (PART_RE, USERNAME_RE)])
"#;
    let mut cases: Vec<Value> = [
        "### PART ###",
        "### PART SHA512 ###",
        "### PART###",
        "### PART ### ",
        "### PART ###\n",
        "### PART \n###",
        "### PART##",
        "### PART\u{2028}###",
        "tower",
        "_x",
        "9",
        "a.b-c_d",
        "-x",
        ".x",
        "tower\n",
        "ñandú",
        "",
        "a b",
        "٩",
    ]
    .map(Value::from)
    .to_vec();
    let mut rng = Rng(0x9a77_e125);
    let pieces = [
        "### PART", "###", "#", " ", "a", "Z", "_", ".", "-", "0", "ñ", "\n",
    ];
    for _ in 0..3000 {
        let count = rng.below(6);
        let text: String = (0..count).map(|_| rng.pick(&pieces)).collect();
        cases.push(text.clone().into());
        cases.push(format!("### PART{text}###").into());
    }
    let mut seen = [[0; 2]; 2];
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let text = case.as_str().unwrap();
        let rust = [&PART_RE, &USERNAME_RE].map(|pattern| pattern.is_match(text));
        assert_eq!(json!(rust), answer, "{case}");
        for (seen, matches) in seen.iter_mut().zip(rust) {
            seen[usize::from(matches)] += 1;
        }
    }
    assert!(seen.as_flattened().iter().all(|&n| n > 50), "{seen:?}");
}

/// Calls each case, `[function, argument…]`; a date as its `str()`.
const CALL: &str = r#"
import datetime
from airos_tui.device import system
def shown(x):
    return str(x) if isinstance(x, datetime.date) else x
for name, *args in lines():
    say(attempt(lambda: shown(getattr(system, name)(*args))))
"#;

/// The port's answer to a case.
fn port(case: &Value) -> Result<Value, String> {
    let text = |i: usize| case[i].as_str().expect("a text").to_owned();
    let flag = |i: usize| case[i].as_bool().expect("a yes or no");
    Ok(match case[0].as_str().expect("a function") {
        "device_name_problem" => {
            let flavor = case[2].as_str().map(str::to_owned);
            json!(port::device_name_problem(text(1), flavor)?)
        }
        "startup_date" => {
            let date = port::startup_date(text(1))?;
            date.map_or(Value::Null, |date| date["$date"].clone())
        }
        "plan_date" => port::plan_date(case[1].clone())?,
        "height_shown" => json!(port::height_shown(text(1), flag(2))?),
        "height_saved" => json!(port::height_saved(text(1), flag(2))?),
        "location_problem" => json!(port::location_problem(text(1), case[2].clone())?),
        "password_problem" => {
            json!(port::password_problem(text(1), text(2), case[3].as_i64())?)
        }
        "ro_password_problem" => json!(port::ro_password_problem(text(1))?),
        "v6_password_verdict" => json!(port::v6_password_verdict(text(1), text(2))?),
        "v6_password_problem" => json!(port::v6_password_problem(text(1), text(2))?),
        "airview_offered" => json!(port::airview_offered(case[1].clone())?),
        "plan_location" => port::plan_location(case[1].clone())?,
        "support_filename" => json!(port::support_filename(text(1), case[2].clone())?),
        "backup_filename" => json!(port::backup_filename(text(1), case[2].clone())?),
        other => panic!("{other} has no call here"),
    })
}

/// Compares the port's answers with the Python's; gives each function's different ones, with how many
/// times each came.
fn same(cases: &[Value]) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut answers: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for (case, answer) in cases.iter().zip(python(CALL, cases)) {
        assert_eq!(attempt(port(case)), answer, "{case}");
        let name = case[0].as_str().unwrap().to_owned();
        let answers = answers.entry(name).or_default();
        *answers.entry(answer.to_string()).or_default() += 1;
    }
    answers
}

/// The device's name on both webs, near the ends of its length and with characters that airOS 6 does
/// not take, whose message the recording leaves out (`domain.py` says why).
#[test]
fn the_devices_name_is_checked_as_pythons() {
    let pieces = [
        "a", "Z", "9", " ", "~", "-", "ñ", "😀", "\t", "\u{7f}", "\u{3000}",
    ];
    let mut names: Vec<String> = ["", " ", "\u{1c}", "Torre 9", "tower\n", "ñandú"]
        .map(str::to_owned)
        .to_vec();
    let sizes = [1, 31, 32, 33, 63, 64, 65, 80];
    names.extend(pieces.iter().flat_map(|c| sizes.map(|size| c.repeat(size))));
    let mut rng = Rng(0x4a3e_0d06);
    for _ in 0..2000 {
        let count = rng.below(7);
        names.push((0..count).map(|_| rng.pick(&pieces)).collect());
    }
    let webs = [json!("v8"), json!("v6"), Value::Null];
    let cases: Vec<Value> = (names.iter())
        .flat_map(|name| {
            webs.iter()
                .map(move |web| json!(["device_name_problem", name, web]))
        })
        .collect();
    let said = &same(&cases)["device_name_problem"];
    assert_eq!(said.len(), 4, "none, airOS 8's two and airOS 6's: {said:?}");
    assert!(said.values().all(|&times| times > 10), "{said:?}");
}

/// E03-REQ-09: `strptime`'s two formats with its calendar, and `strftime`, which pads a year before
/// 1000 from Python 3.14 on: with an older one, `plan_date` gets no such year.
#[test]
fn dates_are_pythons() {
    let mut texts: Vec<String> = Vec::new();
    for year in ["1900", "2000", "2023", "2024", "2100", "9999"] {
        for month in 0..=13 {
            for day in 0..=32 {
                texts.push(format!("{month}/{day}/{year}"));
                texts.push(format!("{year}-{month:02}-{day:02}"));
            }
        }
    }
    let short = [
        "0000",
        "0001",
        "0004",
        "0999",
        "1/1/0000",
        "02/29/0004",
        "02/29/0100",
    ];
    texts.extend(short.iter().map(|text| format!("01/02/{text}")));
    texts.extend(short.map(str::to_owned));
    let mut rng = Rng(0xda7e_5eed);
    // (digits of other scripts, which its patterns take after the first one; and white space, which
    // `strip()` takes off, or not)
    let digits = ["0", "1", "2", "2", "3", "9", "٠", "٢", "९", "９", "𝟗"];
    let ends = ["/", "/", "-", " ", ""];
    let around = ["", "", "", " ", "\n", "\u{1c}", "\u{3000}", "\u{200b}", "x"];
    for _ in 0..30000 {
        let mut number = |sizes: &[usize]| -> String {
            let size = sizes[rng.below(sizes.len())];
            let space = if rng.below(9) == 0 { " " } else { "" };
            let digits: String = (0..size).map(|_| rng.pick(&digits)).collect();
            format!("{space}{digits}")
        };
        let (day, month, year) = (
            number(&[1, 2, 2]),
            number(&[1, 1, 2]),
            number(&[4, 4, 4, 3, 5]),
        );
        let end = if rng.below(8) > 0 {
            ["/", "-"][rng.below(2)]
        } else {
            rng.pick(&ends)
        };
        let text = match end {
            "-" => format!("{year}-{month}-{day}"),
            _ => format!("{month}{end}{day}{end}{year}"),
        };
        texts.push(format!("{}{text}{}", rng.pick(&around), rng.pick(&around)));
    }
    let script = "import datetime\nsay(datetime.date(999, 1, 1).strftime('%Y') == '0999')";
    let pads = run(command(script), &[]).expect("what python3 answers")[0] == true;
    if !pads {
        left_out("plan_date with a year before 1000, which an older strftime does not pad");
    }
    let mut cases = Vec::new();
    for text in &texts {
        cases.push(json!(["startup_date", text]));
        let date = port::startup_date(text.clone()).expect("a date or none");
        let iso = date.as_ref().and_then(|date| date["$date"].as_str());
        if pads || iso.is_none_or(|iso| iso >= "1000") {
            let more = json!({"zone": "", "startup": true, "ntp": false, "server": "ntp.example"});
            let mut settings = more.as_object().unwrap().clone();
            settings.insert("date".to_owned(), text.clone().into());
            cases.push(json!(["plan_date", settings]));
        }
    }
    let answers = same(&cases);
    let dates = &answers["startup_date"];
    let none = dates[&json!(["ok", null]).to_string()];
    let found: usize = dates.values().sum::<usize>() - none;
    assert!(
        found > 5000 && none > 5000,
        "{found} dates and {none} texts that are none"
    );
}

/// E03-REQ-09: whole, negative, with 30 digits and with 400, which is Python's `OverflowError` for
/// whole feet; and the ranges of the Location.
#[test]
fn feet_and_meters_are_pythons() {
    let mut texts: Vec<String> = [
        "0",
        "-0",
        "-0.0",
        "-0.1",
        "0.15",
        "0.1524",
        "0.45719999",
        "12",
        "-12",
        "8848.86",
        "1,000",
        "+5",
        "1.",
        ".5",
        "1e3",
        "",
        " ",
        " 12.5 ",
        "12\n",
        "\u{1c}12",
        "12\u{1f}",
        "\u{3000}12",
        "٩",
        "x",
        "90",
        "90.0",
        "90.00000000000000001",
        "90.0000000000001",
        "-180",
        "-180.1",
        "10000",
        "10000.01",
        "00012",
        "-00",
    ]
    .map(str::to_owned)
    .to_vec();
    for digits in [15, 16, 17, 18, 19, 20, 30, 308, 309, 310, 400] {
        for text in ["9".repeat(digits), "1".to_owned() + &"0".repeat(digits - 1)] {
            texts.extend([format!("-{text}"), format!("{text}.5"), text]);
        }
    }
    let mut rng = Rng(0xfee7_3e7e);
    for _ in 0..6000 {
        let sign = ["", "", "-"][rng.below(3)];
        let whole = rng.next() >> (8 + rng.below(56));
        texts.push(match rng.below(3) {
            0 => format!("{sign}{whole}"),
            1 => format!("{sign}{whole}.{}", rng.below(1000)),
            _ => format!("{sign}{}.{}", rng.below(300), rng.next()),
        });
    }
    let mut cases = Vec::new();
    for text in &texts {
        for feet in [true, false] {
            cases.push(json!(["height_shown", text, feet]));
            cases.push(json!(["height_saved", text, feet]));
        }
        for field in ["lat", "lon", "height", "x"] {
            cases.push(json!(["location_problem", field, text]));
        }
    }
    let answers = same(&cases);
    let said = |function: &str, text: &str| {
        let mut said = answers[function].keys();
        assert!(
            said.any(|answer| answer.contains(text)),
            "{function}: {text}"
        );
    };
    said(
        "height_shown",
        "OverflowError: cannot convert float infinity to integer",
    );
    said(
        "height_shown",
        "ValueError: could not convert string to float",
    );
    said("height_saved", "inf");
    said("location_problem", "StopIteration: ");
}

/// Both webs' rules of a password, which JavaScript runs on UTF-16 units, on passwords of a few
/// characters each: long runs, pieces again and again, line ends, and characters of two units. With
/// the words that airOS 8 refuses, whose message the recording leaves out (`domain.py` says why).
#[test]
fn the_passwords_rules_are_pythons() {
    let alphabets: [&[&str]; 7] = [
        &["a", "B", "3", "!"],
        &["a", "b", "C", "D", "1", "2", "3", "_"],
        &["a", "B", "7", "😀", "𝕏"],
        &["x", "Y", "0", "9", "#", "~", ",", "\n"],
        &["a", "B", "1", "-", "\r", "\u{2028}", "\u{2029}", "\u{85}"],
        &["ñ", "Ñ", "İ", "ß", "Σ", "σ", "a", "K"],
        &[
            "ubnt", "UBNT", "Password", "passWORD", "a", "B", "1", "-", ".", "x",
        ],
    ];
    let mut rng = Rng(0x9a55_3042);
    let mut cases = Vec::new();
    for _ in 0..20000 {
        let alphabet = alphabets[rng.below(alphabets.len())];
        let count = if rng.below(6) > 0 {
            6 + rng.below(16)
        } else {
            rng.below(80)
        };
        let new = if rng.below(4) == 0 {
            let piece: String = (0..=rng.below(5)).map(|_| rng.pick(alphabet)).collect();
            let units = piece.repeat(1 + count / 2);
            units.chars().take(count).chain("aB1!".chars()).collect()
        } else {
            (0..count).map(|_| rng.pick(alphabet)).collect::<String>()
        };
        let part: String = new.chars().skip(1).take(rng.below(9)).collect();
        let user = match rng.below(6) {
            0 => new.to_lowercase(),
            1 => format!("{new}x"),
            2 => part.to_uppercase(),
            3 => String::new(),
            _ => "tower".to_owned(),
        };
        let current = if rng.below(9) == 0 { &new } else { &part };
        let longest = [63, 63, 63, 8, 31, 0, -1][rng.below(7)];
        cases.extend([
            json!(["password_problem", new, current, longest]),
            json!(["ro_password_problem", new]),
            json!(["v6_password_verdict", new, user]),
            json!(["v6_password_problem", new, user]),
        ]);
    }
    let answers = same(&cases);
    // (the one that takes it, the empty one, too long at each length, the current one, too short,
    // three in a row and the known words)
    let said = &answers["password_problem"];
    let known = said.iter().find(|(text, _)| text.contains("known facts"));
    assert!(known.is_some_and(|(_, &times)| times > 100), "{said:?}");
    assert_eq!(said.len(), 11, "{said:?}");
    let verdicts = &answers["v6_password_verdict"];
    assert_eq!(verdicts.len(), 4, "{verdicts:?}");
    assert!(verdicts.values().all(|&times| times > 50), "{verdicts:?}");
    assert_eq!(answers["v6_password_problem"].len(), 4);
}

/// E03-REQ-09: Python's `AttributeError` for a field of the Location, or a MAC, that is no text; a
/// falsy MAC is an empty one.
#[test]
fn values_that_are_no_texts_give_pythons_error() {
    let falsy = [
        json!(null),
        json!(false),
        json!(0),
        json!(0.0),
        json!([]),
        json!({}),
    ];
    let truthy = [
        json!(true),
        json!(5),
        json!(1.5),
        json!(["02"]),
        json!({"02": 1}),
    ];
    let mut cases = Vec::new();
    for value in falsy.iter().chain(&truthy) {
        for field in ["lat", "lon", "height"] {
            let mut loc = json!({"lat": "1", "lon": " 2 ", "height": ""});
            loc[field] = value.clone();
            cases.push(json!(["plan_location", loc]));
        }
        for function in ["support_filename", "backup_filename"] {
            cases.push(json!([function, "WA.made.v8.7.14", {"board.hwaddr": value}]));
        }
    }
    // (an error for each of the six kinds; and for the MAC, of the five that are truthy, and a name)
    let answers = same(&cases);
    let different: Vec<usize> = answers.values().map(BTreeMap::len).collect();
    assert_eq!(different, [6, 6, 6], "{answers:?}");
}

/// The radios left out of the web: the port looks for the numbers that the Python counts, and gives
/// `int()`'s error for one that it cannot read.
#[test]
fn airview_is_offered_as_python_counts_the_radios() {
    let digits = "9".repeat(4301);
    let mut cases = vec![
        json!(["airview_offered", { format!("radio.{digits}.x"): "1" }]),
        json!(["airview_offered", { format!("radio.{digits}"): "1" }]),
        json!(["airview_offered", { format!("radio.{digits}.x"): "1", "feature.g3": "1" }]),
        json!(["airview_offered", {"radio.3.x": "1", "radio.2.web_exclude": 1}]),
        json!(["airview_offered", {"radio.2.web_exclude": "", "radio.02.web_exclude": "1"}]),
        json!(["airview_offered", {"radio.0.web_exclude": "1"}]),
    ];
    let mut rng = Rng(0xa1b1_e200);
    for _ in 0..3000 {
        let mut board = serde_json::Map::new();
        for _ in 0..rng.below(5) {
            let n = rng.pick(&[
                "0", "1", "2", "9", "10", "01", "٢", "", "x", "1_0", "-1", "300",
            ]);
            let last = rng.pick(&["web_exclude", "web_exclude", "chanbw", "web_exclude.x", ""]);
            let start = rng.pick(&["radio", "radio", "radio", "xradio", "Radio"]);
            let value = [json!("1"), json!("0"), json!(""), json!(0), Value::Null];
            board.insert(format!("{start}.{n}.{last}"), value[rng.below(5)].clone());
        }
        cases.push(json!(["airview_offered", board]));
    }
    assert_eq!(
        same(&cases)["airview_offered"].len(),
        3,
        "yes, no and the error"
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
        let text = |i: usize| args[i].as_str().map(str::to_owned);
        let none = json!({});
        let empty = match case["fn"].as_str().expect("a function") {
            "device_name" => port::device_name(none, text(1), args[2].clone()).map(Value::from),
            "date_settings" => port::date_settings(none),
            "switch_on" => port::switch_on(none, text(1).expect("a key")).map(Value::from),
            "ui_language" => port::ui_language(none).map(Value::from),
            "tdd_reporting" => port::tdd_reporting(none).map(Value::from),
            "provmode_startup" => port::provmode_startup(none).map(Value::from),
            "accounts" => port::accounts(none),
            "location" => port::location(none),
            _ => continue,
        };
        Config::from_value(&args[0]).expect("a configuration");
        given += 1;
        if case
            .get("ok")
            .is_some_and(|answer| empty != Ok(answer.clone()))
        {
            changed.insert(case["fn"].to_string());
        }
    }
    assert_eq!((given, changed.len()), (1600, 8), "{changed:?}");
}
