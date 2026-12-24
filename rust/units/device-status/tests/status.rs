//! What gate does not see, or hardly, of `airos_tui/device/status.py`, against the repository's
//! `python3 -I` (AD-37): each field of a status with a value of every kind and without it, an answer
//! or an error, by its text (E03-REQ-15.12); the distance between two places, by its bits
//! (E03-REQ-15.13); the constants (E03-REQ-19.4); and what the port makes for itself of Python:
//! `isdigit`, `//`, `/` and `f"{x:.0f}"` (E03-REQ-09). Also the numbers past 64 bits, which are of the
//! port alone, and what the recording holds (E03-REQ-17.9). The rows as data are in `rows.rs`, and the
//! texts in Spanish, in `spanish.rs`. Every value that a test writes is made up (INV-4).

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::Config;
use airos_tui_device_status::port;
use airos_tui_device_status::port::distance::{
    DISTANCE_TOLERANCE, EARTH_RADIUS, MIN_DISTANCE, distance_between,
};
use airos_tui_device_status::port::ethernet::py_isdigit;
use airos_tui_device_status::port::formats::{ATPC_LABELS, WIRELESS_MODES};
use airos_tui_device_status::port::num::{fixed, floor_over, over};
use airos_tui_device_status::port::pppoe::PPPOE_ERRORS;
use airos_tui_testing::{
    Rng, as_worded, attempt, beside_empty, changed, command, every, kinds_within_64_bits, left_out,
    made_station, made_status, number, python, run, with, without_python,
};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = [
        "numbers_past_64_bits_are_the_nearest",
        "the_recorded_configurations_are_dicts_and_change_the_answers",
    ];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// E03-REQ-19.4: by name and in order. A name in capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = "from airos_tui.device import status\nsay(constants(status))\n";
    let answer = run(command(script), &[]).expect("what python3 answers");
    let rust = json!([
        ["ATPC_LABELS", ATPC_LABELS],
        ["DISTANCE_TOLERANCE", DISTANCE_TOLERANCE],
        ["EARTH_RADIUS", EARTH_RADIUS],
        ["MIN_DISTANCE", MIN_DISTANCE],
        ["PPPOE_ERRORS", PPPOE_ERRORS],
        ["WIRELESS_MODES", WIRELESS_MODES],
    ]);
    assert_eq!(answer, [rust]);
}

/// What a field may hold instead of what it should, but the numbers past 64 bits.
fn some_kinds() -> Vec<Value> {
    let numbers = json!([0, 1, 2, 3, 7, -7, 2.5, 0.0, 1.0, 100_000]);
    kinds_within_64_bits(&["ath0", "eth0", "ap-ptp", "abcd"], numbers, "status")
}

/// The port's answer to `[function, argument…]`, as the bridge writes the Python's.
fn answer(case: &Value) -> Value {
    let arg = |i: usize| case[i].clone();
    let some = |i: usize| Some(arg(i)).filter(|value| !value.is_null());
    let flavor = case[2].as_str().map(str::to_owned);
    attempt(match case[0].as_str().expect("a function") {
        "format_status" => {
            let ntp = case[4].as_bool();
            let text = port::format_status(arg(1), flavor, String::new(), ntp, some(5), some(6));
            text.map(Value::from)
        }
        "short_status" => port::short_status(arg(1)).map(Value::from),
        "remote_rows" => port::remote_rows(arg(1), case[2] == true),
        "ethernet_rows" => port::ethernet_rows(vec![arg(1)]).map(Value::from),
        "gps_rows" => port::gps_rows(arg(1)).map(Value::from),
        "coordinates" => port::coordinates(arg(1), some(2), some(3)).map(|place| json!(place)),
        "format_pppoe" => port::format_pppoe(arg(1)).map(Value::from),
        "pppoe_line" => port::pppoe_line(arg(1)).map(Value::from),
        "wireless_mode_label" => port::wireless_mode_label(arg(1)),
        "fmt_bytes_if" => port::fmt_bytes_if(arg(1)).map(Value::from),
        "fmt_distance" => port::fmt_distance(arg(1), case[2] != false).map(|text| json!(text)),
        "no_ack_distance" => port::no_ack_distance(arg(1)).map(Value::from),
        "service_uptime" => port::service_uptime(arg(1)).map(|text| json!(text)),
        "tdd_framing" => port::tdd_framing(arg(1)).map(Value::from),
        "wlan_disabled" => port::wlan_disabled(arg(1)).map(Value::from),
        "distance_limit_reached" => {
            let meters = case[1].as_f64().expect("a distance");
            port::distance_limit_reached(meters, arg(2)).map(Value::from)
        }
        "power_report" => port::power_report(arg(1), arg(2)).map(Value::from),
        other => panic!("{other} has no call here"),
    })
}

/// The fields that others hide in a made-up status, and that status without those others.
const HIDDEN: [&str; 6] = [
    "/wireless/polling/ff_frame_dur",
    "/wireless/polling/gps_sync",
    "/wireless/opmode",
    "/wireless/polling/quality",
    "/wireless/polling/capacity",
    "/host/cpuload",
];

fn with_nothing_hidden(status: &Value) -> Value {
    let (host, link) = (&status["host"], &status["wireless"]);
    let no_capacity = json!({"fixed_frame": true, "dl_capacity": null, "ul_capacity": null});
    let polling = with(&link["polling"], no_capacity);
    let link = with(link, json!({"ieeemode": null, "polling": polling}));
    let host = with(host, json!({"cputotal": null}));
    with(status, json!({"host": host, "wireless": link}))
}

/// E03-REQ-15.12: each field of a status, of a station, of its `remote` and of an interface, alone, of
/// each kind and missing: the same answer, or an error of the same class and text.
#[test]
fn a_field_of_another_kind_is_answered_as_pythons() {
    let kinds = some_kinds();
    let every = |value: &Value| every(value, &kinds);
    let mut cases = Vec::new();
    // (the fields of the stations are changed in a PtMP with one, and in one with two)
    let one = made_status("ap-ptmp", &[made_station()]);
    let two = made_status(
        "ap-ptmp",
        &[made_station(), json!({"mac": "02:00:00:00:00:03"})],
    );
    let link = made_status("sta-ptp", &[made_station()]);
    let board = json!({"feature.gps": "1"});
    let place = json!({"system.latitude": "10.5", "system.longitude": "20.5"});
    for status in every(&one) {
        cases.push(json!([
            "format_status",
            status,
            "v8",
            "",
            true,
            place,
            board
        ]));
        cases.push(json!(["format_status", status, "v6", "", null, null, null]));
        cases.push(json!(["short_status", status]));
        cases.push(json!(["wlan_disabled", status]));
    }
    for status in every(&two).into_iter().chain(every(&link)) {
        cases.push(json!(["format_status", status, "v8", "", null, null, null]));
    }
    for sta in every(&made_station()) {
        cases.push(json!(["remote_rows", sta, true]));
        cases.push(json!(["coordinates", {}, null, sta]));
    }
    for value in every(&one["interfaces"])
        .iter()
        .flat_map(|all| all.as_array().cloned())
    {
        cases.extend(
            value
                .into_iter()
                .map(|iface| json!(["ethernet_rows", iface])),
        );
    }
    let open = with_nothing_hidden(&one);
    let mut hidden = changed(&open, &kinds);
    hidden.retain(|(place, _)| HIDDEN.contains(&place.as_str()));
    // (each one also missing)
    assert_eq!(hidden.len(), HIDDEN.len() * (kinds.len() + 1));
    for (_, status) in hidden {
        cases.push(json!(["format_status", status, "v8", "", null, null, null]));
    }
    for polling in [&one, &open].map(|status| every(&status["wireless"]["polling"])) {
        cases.extend(polling.into_iter().map(|of| json!(["tdd_framing", of])));
    }
    let frame = json!({"fixed_frame": false, "flex_mode": 0});
    let limited = json!({"wireless": {"mode": "ap-ptmp", "chanbw": 40, "polling": frame}});
    for status in every(&limited) {
        cases.push(json!(["distance_limit_reached", 19300.0, status]));
    }
    let powered = json!({"wireless": {"txpower": 10, "polling": {"atpc_status": 2}}});
    for status in every(&powered) {
        for asked in ["7", "20"] {
            let changes = json!([{"$tuple": ["radio.1.txpower", "10", asked]}]);
            cases.push(json!(["power_report", changes, status]));
        }
    }
    let gps = every(&one["gps"]);
    cases.extend(gps.into_iter().map(|gps| json!(["gps_rows", gps])));
    let session = json!({"error": "Not connected ", "local": false, "name": "tower",
                         "iplocal": "192.0.2.9", "duration": "00:01"});
    let mut sessions = every(&session);
    sessions.extend(every(
        &json!({"iplocal": "192.0.2.9", "name": "ñ", "dns2": 7}),
    ));
    for info in sessions {
        cases.push(json!(["format_pppoe", info]));
        cases.push(json!(["pppoe_line", info]));
    }
    for name in [
        "wireless_mode_label",
        "fmt_bytes_if",
        "fmt_distance",
        "no_ack_distance",
        "service_uptime",
    ] {
        cases.extend(kinds.iter().map(|kind| json!([name, kind])));
    }
    cases.extend(
        kinds
            .iter()
            .map(|kind| json!(["fmt_distance", kind, false])),
    );
    let script = r#"
from airos_tui.device import status
for name, *args in lines():
    args = [given(arg) for arg in args]
    if name == "ethernet_rows":
        args = [args]
    say(attempt(lambda: back(getattr(status, name)(*args))))
"#;
    let (mut errors, mut answers) = (0, 0);
    for (case, python) in cases.iter().zip(python(script, &cases)) {
        let rust = as_worded(answer(case), &python);
        assert_eq!(rust.to_string(), python.to_string(), "{case}");
        if python[0] == "error" {
            errors += 1;
        } else {
            answers += 1;
        }
    }
    assert!(errors > 2000 && answers > 5000, "{errors} {answers}");
}

/// E03-REQ-15.13: 100,000 pairs of places up to 60 km apart; some at both ends of the Earth, and some
/// that are the same one with a latitude past the pole, where the Python may ask for the root of a
/// number under 0; and some of no place at all, infinite ones too. This one also runs with `--release`: a debug
/// build hides what the compiler makes of `powf(2.0)`.
#[test]
fn the_distance_between_two_places_is_pythons_to_its_last_bit() {
    let mut rng = Rng(0xd157_a9ce);
    let mut between = |least: f64, most: f64| {
        let part = rng.below(1 << 40) as f64 / (1_u64 << 40) as f64;
        least + (most - least) * part
    };
    let mut pairs: Vec<[f64; 4]> = Vec::new();
    for _ in 0..100_000 {
        let (lat, lon) = (between(-70.0, 70.0), between(-179.0, 179.0));
        // (30 km each way, so 42 km at most, or twice as far for some)
        let far = between(0.0, 0.38);
        let away = between(0.0, std::f64::consts::TAU);
        let there = (
            lat + far * away.sin(),
            lon + far * away.cos() / lat.to_radians().cos(),
        );
        pairs.push([lat, lon, there.0, there.1]);
    }
    for _ in 0..3000 {
        let (lat, lon) = (between(-90.0, 90.0), between(0.0, 180.0));
        pairs.push([lat, lon, -lat, lon - 180.0]);
        pairs.push([lat, lon, 180.0 - lat, lon - 180.0]);
    }
    let ends = [
        0.0,
        -80.0,
        100.0,
        180.0,
        1e300,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for (a, b) in ends.iter().flat_map(|a| ends.map(|b| (*a, b))) {
        pairs.extend(ends.iter().flat_map(|c| ends.map(|d| [a, b, *c, d])));
    }
    let script = r#"
import struct
from airos_tui.device.status import distance_between
def bits(x):
    # (a NaN of any bits)
    return "nan" if x != x else struct.pack(">d", x).hex()
for pairs in lines():
    say([attempt(lambda: bits(distance_between((a, b), (c, d)))) for a, b, c, d in given(pairs)])
"#;
    let written = |pair: &[f64; 4]| Value::from(pair.map(number).to_vec());
    let inputs = pairs.chunks(4096);
    let inputs: Vec<Value> = inputs
        .map(|pairs| pairs.iter().map(written).collect())
        .collect();
    let answers = python(script, &inputs);
    let answers = answers
        .iter()
        .flat_map(|all| all.as_array().expect("a list"));
    let (mut count, mut furthest) = (0, 0.0_f64);
    let mut errors = BTreeSet::new();
    for (&[a, b, c, d], python) in pairs.iter().zip(answers) {
        let rust = distance_between((a, b), (c, d));
        if count < 100_000 {
            furthest = furthest.max(*rust.as_ref().expect("a distance"));
        }
        if let Err(error) = &rust {
            errors.insert(error.split(',').next().map(str::to_owned));
        }
        let rust = attempt(rust.map(|meters| match meters.is_nan() {
            true => "nan".into(),
            false => format!("{:016x}", meters.to_bits()).into(),
        }));
        assert_eq!(as_worded(rust, python), *python, "({a}, {b}) to ({c}, {d})");
        count += 1;
    }
    assert_eq!(count, pairs.len());
    assert!((40_000.0..60_000.0).contains(&furthest), "{furthest}");
    assert_eq!(errors.len(), 2, "{errors:?}");
}

/// E03-REQ-09: `str.isdigit()` of every character, and of some texts.
#[test]
fn the_digits_are_pythons() {
    let version = "import unicodedata\nnext(lines())\nsay(unicodedata.unidata_version)";
    let python_has = python(version, &[json!(null)]).remove(0);
    if python_has != "17.0.0" {
        left_out(&format!(
            "the digits of Unicode {python_has}, and the port has 17.0"
        ));
        return;
    }
    let every = (0..=0x10_ffff).filter_map(char::from_u32);
    let mut texts: Vec<String> = every.map(|c| c.to_string()).collect();
    texts.extend(["", "10", "1²", "1.7", "٣1", " 1", "-1"].map(str::to_owned));
    let lines: Vec<Value> = texts.chunks(4096).map(|texts| json!(texts)).collect();
    let script = "for texts in lines():\n    say([t.isdigit() for t in texts])";
    let answers = python(script, &lines);
    let answers = answers
        .iter()
        .flat_map(|all| all.as_array().expect("a list"));
    let (mut count, mut digits) = (0, 0);
    for (text, python) in texts.iter().zip(answers) {
        assert_eq!(json!(py_isdigit(text)), *python, "{text:?}");
        count += 1;
        digits += usize::from(*python == true);
    }
    assert_eq!(count, texts.len());
    assert!(digits > 800, "{digits}");
}

/// E03-REQ-09: `n // by` and `n / by` of ints, the divisor negative too.
#[test]
fn ints_are_divided_as_pythons() {
    let mut rng = Rng(0x0f10_0501);
    let ends = [1, -1, 2, -2, 3, 7, -7, 99, 100, -100, i64::MAX, i64::MIN];
    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for n in ends.into_iter().chain([0]) {
        pairs.extend(ends.map(|by| (n, by)));
    }
    for _ in 0..20_000 {
        let mut any = || (rng.next() as i64) >> rng.below(63);
        pairs.push((any(), any()));
    }
    // (the only divisor whose opposite is past 64 bits)
    pairs.retain(|(_, by)| *by != 0 && *by != i64::MIN);
    let inputs: Vec<Value> = pairs.iter().map(|pair| json!(pair)).collect();
    let script = r#"
for n, by in lines():
    say([str(100 * n // by), number(100 * n / by)])
"#;
    for ((n, by), python) in pairs.into_iter().zip(python(script, &inputs)) {
        let times = 100 * i128::from(n);
        let whole = floor_over(times, by.into()).to_string();
        assert_eq!(json!([whole, number(over(times, by))]), python, "{n} {by}");
    }
}

/// E03-REQ-09: `f"{x:.0f}"` and `f"{x:.1f}"`: halves, NaN and the infinities among them.
#[test]
fn a_float_is_written_as_pythons() {
    let mut floats = vec![
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        -0.4,
        1e300,
    ];
    floats.extend((-400..400).map(|n| f64::from(n) / 8.0));
    floats.extend((-400..400).map(|n| f64::from(n) / 20.0));
    let mut rng = Rng(0xf10a_7001);
    for _ in 0..5000 {
        floats.push(rng.next() as i64 as f64 / 2f64.powi(rng.below(80) as i32));
    }
    let inputs: Vec<Value> = floats.iter().map(|&x| number(x)).collect();
    let script = r#"
for x in map(given, lines()):
    say([f"{x:.0f}", f"{x:.1f}"])
"#;
    for (x, python) in floats.into_iter().zip(python(script, &inputs)) {
        assert_eq!(json!([fixed(x, 0), fixed(x, 1)]), python, "{x}");
    }
}

/// What the recording leaves out, as the port answers another thing than Python there
/// (`docs/design.md`): a number past 64 bits that the module divides by itself is the nearest one of
/// 64.
#[test]
fn numbers_past_64_bits_are_the_nearest() {
    let past = |sign: &str| json!({"$int": format!("{sign}{}", 10 * (1_u128 << 64))});
    let ends = [(past("-"), i64::MIN), (past(""), i64::MAX)];
    let text = |changes: &[(&str, &Value)], web: &str| {
        let mut status = made_status("ap-ptmp", &[made_station(), made_station()]);
        for (place, value) in changes {
            *status.pointer_mut(place).expect(place) = (*value).clone();
        }
        port::format_status(
            status,
            Some(web.to_owned()),
            String::new(),
            None,
            None,
            None,
        )
        .unwrap()
    };
    let right = text(&[], "v8");
    for place in [
        "/wireless/polling/dl_capacity",
        "/wireless/polling/ul_capacity",
        "/wireless/sta/0/airmax/dl_capacity",
        "/wireless/sta/0/airmax/ul_capacity",
        "/host/cpubusy",
        "/host/cputotal",
        "/host/totalram",
        "/host/freeram",
    ] {
        for (past, nearest) in &ends {
            let nearest = text(&[(place, &json!(nearest))], "v8");
            assert_eq!(text(&[(place, past)], "v8"), nearest, "{place}");
            assert!(nearest != right || place == "/host/cputotal", "{place}");
        }
    }
    // (the CPU of airOS 8 comes alone)
    let none = Value::Null;
    for (past, nearest) in &ends {
        let cpu = |load: &Value| text(&[("/host/cputotal", &none), ("/host/cpuload", load)], "v8");
        assert_eq!(cpu(past), cpu(&json!(nearest)));
        assert!(cpu(past).contains("9223372036854775808 %"), "{}", cpu(past));
    }
    let memory = text(&[("/host/totalram", &past(""))], "v8");
    assert!(memory.contains("100 % of 8796093022208 MB"), "{memory}");
    let capacity = text(&[("/wireless/polling/dl_capacity", &past(""))], "v8");
    assert!(
        capacity.contains("9223372036854776 / 122 Mbps"),
        "{capacity}"
    );
}

/// E03-REQ-17.9: both exports that take a configuration were recorded with some that give another
/// answer than the empty one.
#[test]
fn the_recorded_configurations_are_dicts_and_change_the_answers() {
    let counts = beside_empty(env!("CARGO_MANIFEST_DIR"), |name, args| {
        let arg = |i: usize| args.get(i).filter(|value| !value.is_null()).cloned();
        let text = |i: usize| arg(i).and_then(|value| value.as_str().map(str::to_owned));
        let st = args[0].clone();
        let none = Some(json!({}));
        let (cfg, empty) = match name {
            "coordinates" => {
                let place = port::coordinates(st, none, arg(2));
                (arg(1)?, place.map(|place| json!(place)))
            }
            "format_status" => {
                let ntp = args[3].as_bool();
                let version = text(2).expect("a version");
                let text = port::format_status(st, text(1), version, ntp, none, arg(5));
                (arg(4)?, text.map(Value::from))
            }
            _ => return None,
        };
        Config::from_value(&cfg).expect("a configuration");
        Some(empty)
    });
    let changed = counts.values().filter(|[_, other]| *other > 10).count();
    assert_eq!((counts.len(), changed), (2, 2), "{counts:?}");
}
