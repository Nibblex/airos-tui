//! The Python-semantics helpers against the repository's `python3 -I` (E01-REQ-20.3, 20.5): its
//! `int()`, `str.isspace`, decimal digits, `type()`, `str()`, `repr()`, `json.dumps` and float
//! `repr()`. The texts use only characters that Unicode 15 (Python 3.12's) already had, with
//! the properties they have today. They need Python 3.11 or newer: 3.10 words the digit limit's
//! error `Exceeds the limit (4300) for …`, without the `digits` that the port writes.

mod common;

use std::io::Write as _;

use airos_tui_sim_data::port::py::{self, DEFAULT_SEPARATORS, INT_TOO_LARGE};
use serde_json::{Value, json};

/// One JSON text a line, as the scripts below read them.
fn lines(values: &[Value]) -> String {
    values.iter().map(|v| format!("{v}\n")).collect()
}

/// Python's `int()` of `text` as `py_int` answers it: an int beyond `i64` is `INT_TOO_LARGE`.
fn expected_int(answer: &Value) -> Result<i64, String> {
    match (answer[0].as_str(), answer[1].as_str()) {
        (Some("ok"), Some(digits)) => digits.parse().map_err(|_| INT_TOO_LARGE.to_owned()),
        (_, Some(error)) => Err(error.to_owned()),
        _ => Err(format!("unreadable answer {answer}")),
    }
}

/// `["ok", str(f())]` or `["error", "<Class>: <message>"]`, for each step.
const ATTEMPT: &str = r#"
import json
def attempt(f):
    try:
        return ["ok", str(f())]
    except Exception as e:
        return ["error", f"{type(e).__name__}: {e}"]
"#;

/// Says that a test leaves out that part because of the Python that it found. Where the whole proof is
/// asked for, as in CI (`AIROS_WHOLE_PROOF`), the test fails (E02-REQ-67).
fn left_out(part: &str) {
    let said = format!("left out, for what this python3 is: {part}");
    assert!(std::env::var_os("AIROS_WHOLE_PROOF").is_none(), "{said}");
    // (not with `eprintln!`, which cargo hides in a test that passes)
    let _ = writeln!(std::io::stderr(), "{said}");
}

#[test]
fn py_int_reads_the_story_cases() {
    assert_eq!(py::py_int("٣"), Ok(3));
    assert_eq!(py::py_int(" 12 "), Ok(12));
    assert_eq!(py::py_int("1_0"), Ok(10));
    assert_eq!(
        py::py_int("x"),
        Err("ValueError: invalid literal for int() with base 10: 'x'".to_owned())
    );
}

#[test]
fn py_int_matches_python_int() {
    let mut texts: Vec<String> = [
        "٣",
        " 12 ",
        "1_0",
        "x",
        "\u{1c}1",
        "1\u{1f}",
        "1__0",
        "+_1",
        "_1",
        "1_",
        "_",
        "",
        " ",
        "+1",
        "-0",
        "007",
        "- 1",
        "1 2",
        "٣_٣",
        "١٢٣٤",
        "१२",
        "１２",
        "๑๒",
        "𝟒𝟖𝟒",
        "+٤٨٤",
        "\u{a0}\u{85} 7\u{3000}",
        "\u{2007}\u{2028}3\u{2029}\u{202f}",
        "\t\n\u{b}\u{c}\r5\r",
        "\u{200b}3",
        "\u{feff}3",
        "²",
        "①",
        "Ⅳ",
        "四",
        "−484",
        "1e3",
        "484.0",
        "a'b\"c\\",
        "9223372036854775807",
        "-9223372036854775808",
        "9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
    ]
    .map(String::from)
    .to_vec();
    texts.extend([
        "x".repeat(300),
        "ñ".repeat(250),
        "😀'".repeat(150),
        "1".repeat(4300),
        "1".repeat(4301),
        "0".repeat(4301),
        format!("-{}", "1".repeat(4301)),
        format!(" {} ", "٣".repeat(4301)),
        format!("{}1", "1_".repeat(4300)),
        format!("{}x", "1".repeat(4300)),
        format!("{}_", "1".repeat(4301)),
        format!("{} \0x", "1".repeat(4301)),
        format!("{}\u{a0}\0\u{e9}", "1".repeat(4301)),
        format!("{}\0", "٣".repeat(4301)),
        format!("{}\0\u{e9}", "1".repeat(4301)),
        format!("{}\u{e9}\0", "1".repeat(4301)),
        format!("{}\0", "1".repeat(4300)),
        "1\0".to_owned(),
        "1 \0".to_owned(),
        "\0 1".to_owned(),
        "\0".to_owned(),
    ]);
    let script = format!(
        "{ATTEMPT}\nfor line in sys.stdin:\n    \
         print(json.dumps(attempt(lambda: int(json.loads(line)))))\n"
    );
    let input = lines(&texts.iter().map(|t| json!(t)).collect::<Vec<_>>());
    let output = common::python(&script, &input).unwrap();
    assert_eq!(output.lines().count(), texts.len());
    for (text, line) in texts.iter().zip(output.lines()) {
        let answer: Value = serde_json::from_str(line).unwrap();
        assert_eq!(py::py_int(text), expected_int(&answer), "int({text:?})");
    }
}

#[test]
fn py_isspace_matches_python_over_every_code_point() {
    let script = "import json\nprint(json.dumps([c for c in range(0x110000) if chr(c).isspace()]))";
    let python: Vec<u32> = serde_json::from_str(&common::python(script, "").unwrap()).unwrap();
    let rust: Vec<u32> = (0..=0x10_ffff)
        .filter(|&c| char::from_u32(c).is_some_and(py::py_isspace))
        .collect();
    assert_eq!(rust, python);
}

#[test]
fn every_decimal_digit_of_python_reads_as_its_value() {
    let script = concat!(
        "import json, unicodedata\n",
        "digits = [[c, unicodedata.decimal(chr(c))] for c in range(0x110000)\n",
        "          if unicodedata.decimal(chr(c), None) is not None]\n",
        "print(json.dumps([unicodedata.unidata_version, digits]))\n",
    );
    let (version, digits): (String, Vec<(u32, u32)>) =
        serde_json::from_str(&common::python(script, "").unwrap()).unwrap();
    for &(code, value) in &digits {
        let c = char::from_u32(code).unwrap();
        assert_eq!(py::py_decimal(c), Some(value), "U+{code:04X}");
        assert_eq!(
            py::py_int(&c.to_string()),
            Ok(i64::from(value)),
            "U+{code:04X}"
        );
    }
    // An older Unicode (Python 3.12 has 15.0) lacks the newer digits; the same one, none.
    let rust = (0..=0x10_ffff)
        .filter_map(char::from_u32)
        .filter(|&c| py::py_decimal(c).is_some())
        .count();
    if version == py::UNICODE_VERSION {
        assert_eq!(rust, digits.len());
    } else {
        assert!(rust >= digits.len(), "Unicode {version}");
        left_out("the digits that the port has and an older Unicode lacks");
    }
}

/// `dec(v)`: a value of the bridge, its markers decoded as Python values.
const DECODE: &str = r#"
import math
def instance(name):
    return type(name, (), {})()
MARK = {
    "$tuple": lambda i: tuple(dec(x) for x in i), "$int": int,
    "$num": lambda i: {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf,
                       "-0": -0.0}[i],
    "$bytes": bytes, "$set": lambda i: {dec(x) for x in i},
    "$dict": lambda i: {dec(k): dec(x) for k, x in i},
    "$object": lambda i: {k: dec(x) for k, x in i.items()},
}
def dec(v):
    if isinstance(v, list):
        return [dec(x) for x in v]
    if not isinstance(v, dict):
        return v
    if len(v) == 2 and "attrs" in v and isinstance(v.get("$object"), str):
        return instance(v["$object"])
    if len(v) == 1 and next(iter(v)) in MARK:
        (key, inner), = v.items()
        return MARK[key](inner)
    return {k: dec(x) for k, x in v.items()}
"#;

/// The values below, decoded (`DECODE`), then what Python makes of each: its type's name,
/// `str()`, `repr()`, `json.dumps` with both separators, and `int()`.
const HELPERS: &str = r#"
for line in sys.stdin:
    x = dec(json.loads(line))
    print(json.dumps([type(x).__name__, attempt(lambda: str(x)), attempt(lambda: repr(x)),
                      attempt(lambda: json.dumps(x)),
                      attempt(lambda: json.dumps(x, separators=(",", ":"))),
                      attempt(lambda: int(x))]))
"#;

fn helper_cases() -> Vec<Value> {
    vec![
        json!(null),
        json!(true),
        json!(false),
        json!(0),
        json!(-7),
        json!(9_007_199_254_740_993_u64),
        json!(u64::MAX),
        json!(1.5),
        json!(-2.75),
        json!(0.1),
        json!(1e16),
        json!(1e-5),
        json!(-0.0),
        json!(1e300),
        json!(5e-324),
        json!(1_234_567_890_123_456.0),
        json!(""),
        json!("484"),
        json!(" ٤٨٤ "),
        json!("ñ'\"\n"),
        json!("it's"),
        json!("\\"),
        json!("天线 😀 \u{0}\u{1f}\u{7f}\u{85}\u{a0}\u{ad}\u{200b}\u{2028}\u{feff}\u{e000}"),
        json!([]),
        json!([1, "a", null, true, 1.0, [[]], {"k": [0.1, -0.0]}]),
        json!({}),
        json!({"a": 1, "b": [1, 2], "ñ": {"x": null}, "it's": "\"q\""}),
        json!({"$tuple": []}),
        json!({"$tuple": [1]}),
        json!({"$tuple": [1, "a"]}),
        json!({"$tuple": [[1], {"$tuple": [2]}, {"$tuple": []}]}),
        json!({"$int": "123456789012345678901234567890"}),
        json!({"$int": "-99999999999999999999999"}),
        json!({"$num": "NaN"}),
        json!({"$num": "Infinity"}),
        json!({"$num": "-Infinity"}),
        json!({"$num": "-0"}),
        json!([{"$num": "NaN"}, {"$num": "-Infinity"}, 1e22, 0.001]),
        json!({"$bytes": []}),
        json!({"$bytes": [0, 9, 10, 13, 34, 92, 127, 128, 255, 65]}),
        json!({"$bytes": [39]}),
        json!({"$bytes": [39, 34]}),
        json!({"$bytes": [52, 56, 52]}),
        json!({"$bytes": [32, 49, 95, 50, 10]}),
        json!({"$bytes": [217, 163]}),
        json!({"$set": []}),
        json!({"$set": [1]}),
        json!({"$set": [1, 2, 3]}),
        json!({"$set": ["only"]}),
        json!([{"$set": []}]),
        json!({"$dict": [[1, "a"], [2.5, "b"], [null, "c"], [false, "d"]]}),
        json!({"$dict": [["s", 1], [{"$num": "NaN"}, 2], [{"$int": "100000000000000000000"}, 3]]}),
        json!({"$dict": [[1, "a"], [{"$tuple": [1, 2]}, "e"]]}),
        json!({"$object": {"$tuple": [1]}}),
        json!({"$object": {"$int": "5"}}),
        json!({"$object": "Point", "attrs": {"x": 1}}),
        json!({"$int $num": 5}),
        json!({"$bytes": ([39].into_iter().chain([120; 250]).chain([34]).collect::<Vec<u8>>())}),
        json!([{"$object": "Point", "attrs": {}}]),
        json!({"$object": ("A".repeat(300)), "attrs": {}}),
        json!({"$bytes": ([b"1".repeat(4301), b"\0\x80".to_vec()].concat())}),
        json!({"$bytes": ([b"1".repeat(4300), b"\0".to_vec()].concat())}),
        json!({"$bytes": [0, 49]}),
    ]
}

#[test]
fn helpers_match_python_on_the_bridges_values() {
    let cases = helper_cases();
    let output = common::python(&format!("{ATTEMPT}{DECODE}{HELPERS}"), &lines(&cases)).unwrap();
    assert_eq!(output.lines().count(), cases.len());
    for (v, line) in cases.iter().zip(output.lines()) {
        let python: Value = serde_json::from_str(line).unwrap();
        let ok = |answer: &Value| {
            answer[1]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(String::new)
        };
        let text = |answer: &Value| match answer[0].as_str() {
            Some("ok") => ok(answer),
            _ => Err(answer[1].as_str().unwrap_or_default().to_owned()),
        };
        assert_eq!(
            Some(py::py_type(v).as_str()),
            python[0].as_str(),
            "type of {v}"
        );
        // An instance's str() and repr() hold its address, which no port can give.
        let instance = v.get("attrs").is_some() || line.contains(" object at 0x");
        if !instance {
            assert_eq!(Ok(py::py_str(v)), text(&python[1]), "str of {v}");
            assert_eq!(Ok(py::py_repr(v)), text(&python[2]), "repr of {v}");
        }
        assert_eq!(
            py::dumps(v, DEFAULT_SEPARATORS),
            text(&python[3]),
            "dumps of {v}"
        );
        assert_eq!(
            py::dumps(v, (",", ":")),
            text(&python[4]),
            "compact dumps of {v}"
        );
        assert_eq!(py::py_int_of(v), expected_int(&python[5]), "int of {v}");
    }
}

/// `json.dumps(x, indent=n)` of each value, for each `n` in the line's first item.
const INDENTED: &str = r#"
for line in sys.stdin:
    indent, v = json.loads(line)
    x = dec(v)
    print(json.dumps(attempt(lambda: json.dumps(x, indent=indent))))
"#;

#[test]
fn dumps_indented_matches_python_json_dumps_with_indent() {
    let mut values = helper_cases();
    values.extend([
        json!({"a": [], "b": {}, "c": [1, [2, {"d": [], "e": {"f": null}}]], "g": "x"}),
        json!([[], {}, [[]], [{}], {"k": {}}]),
        json!({"host": {"uptime": 259_200, "cpuload": 12.5, "height": null},
               "wireless": {"sta": [{"chainrssi": [37, 34, 0]}], "polling": {}},
               "big": {"$int": "123456789012345678901234567890"}}),
        json!({"$dict": [[1, []], [2.5, {"x": [1]}]]}),
        json!({"$tuple": [{"$tuple": []}, {"$set": []}]}),
    ]);
    let cases: Vec<(usize, &Value)> = [0, 1, 2, 4]
        .into_iter()
        .flat_map(|indent| values.iter().map(move |v| (indent, v)))
        .collect();
    let input = lines(&cases.iter().map(|(n, v)| json!([n, v])).collect::<Vec<_>>());
    let output = common::python(&format!("{ATTEMPT}{DECODE}{INDENTED}"), &input).unwrap();
    assert_eq!(output.lines().count(), cases.len());
    for ((indent, v), line) in cases.iter().zip(output.lines()) {
        let python: Value = serde_json::from_str(line).unwrap();
        let expected = match python[0].as_str() {
            Some("ok") => Ok(python[1].as_str().unwrap_or_default().to_owned()),
            _ => Err(python[1].as_str().unwrap_or_default().to_owned()),
        };
        assert_eq!(
            py::dumps_indented(v, *indent),
            expected,
            "indent {indent} of {v}"
        );
    }
}

#[test]
fn markers_without_a_known_type_are_named_by_their_key() {
    for v in [
        json!({"$path": "/tmp/x"}),
        json!({"$utf16": [52, 56, 52, 55296]}),
        json!({"$repr": "<x>", "text": "x"}),
        json!({"$tuple": 5}),
    ] {
        let key = v.as_object().unwrap().keys().next().unwrap().clone();
        assert_eq!(py::py_type(&v), key);
        assert_eq!(py::py_repr(&v), v.to_string());
        assert_eq!(py::py_str(&v), v.to_string());
        assert_eq!(
            py::dumps(&v, DEFAULT_SEPARATORS),
            Err(format!(
                "TypeError: Object of type {key} is not JSON serializable"
            ))
        );
        assert_eq!(
            py::py_int_of(&v),
            Err(format!(
                "TypeError: int() argument must be a string, a bytes-like object or a real \
                 number, not '{key}'"
            ))
        );
    }
    // A dict whose one key is not a marker is a dict.
    assert_eq!(py::py_repr(&json!({"$other": 1})), "{'$other': 1}");
}

#[test]
fn float_repr_writes_the_golden_cases() {
    for (x, text) in [
        (0.1, "0.1"),
        (1e16, "1e+16"),
        (1_234_567_890_123_456.0, "1234567890123456.0"),
        (0.0001, "0.0001"),
        (1e-5, "1e-05"),
        (-0.0, "-0.0"),
        (5e-324, "5e-324"),
        (0.0, "0.0"),
        (f64::NAN, "nan"),
        (f64::NEG_INFINITY, "-inf"),
        (f64::MAX, "1.7976931348623157e+308"),
    ] {
        assert_eq!(py::float_repr(x), text, "{x:e}");
    }
}

#[test]
fn float_repr_matches_python_repr() {
    // xorshift64: raw bit patterns, decimal fractions, and whole numbers around 1e16.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut floats = Vec::new();
    for i in 0..3000 {
        let r = next();
        floats.push(match i % 3 {
            0 => f64::from_bits(r),
            1 => (r % 1_000_000_007) as f64 / 10_f64.powi((r >> 40) as i32 % 24),
            _ => ((r % 4_000_000) as f64 + 9.998e15) * if r & 1 == 1 { -1.0 } else { 1.0 },
        });
    }
    let bits: Vec<Value> = floats.iter().map(|x| json!(x.to_bits())).collect();
    let script = concat!(
        "import struct\n",
        "for line in sys.stdin:\n",
        "    print(repr(struct.unpack('<d', struct.pack('<Q', int(line)))[0]))\n",
    );
    let output = common::python(script, &lines(&bits)).unwrap();
    assert_eq!(output.lines().count(), floats.len());
    for (x, text) in floats.iter().zip(output.lines()) {
        assert_eq!(py::float_repr(*x), text, "bits {:#x}", x.to_bits());
    }
}
