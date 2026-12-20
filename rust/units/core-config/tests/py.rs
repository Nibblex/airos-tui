//! The helpers of `port/py.rs` against the repository's `python3 -I` (AD-34; E02-REQ-15.2). The
//! texts use only characters that Unicode 15 (Python 3.12's) already had, with the properties they
//! have today; those of every code point say what an older Unicode leaves out.

mod common;

use std::collections::BTreeSet;
use std::io::Write as _;

use airos_tui_core_config::port::py::{self, Pattern};
use common::{Rng, attempted, python};
use serde_json::{Value, json};

/// Says that a test leaves out that part because of the Python that it found. Where the whole proof is
/// asked for, as in CI (`AIROS_WHOLE_PROOF`), the test fails (E02-REQ-67).
fn left_out(part: &str) {
    let said = format!("left out, for what this python3 is: {part}");
    assert!(std::env::var_os("AIROS_WHOLE_PROOF").is_none(), "{said}");
    // (not with `eprintln!`, which cargo hides in a test that passes)
    let _ = writeln!(std::io::stderr(), "{said}");
}

#[test]
fn no_test_here_passes_without_python() {
    common::without_python("no_test_here_passes_without_python", &[]);
}

/// Numbers in text, what surrounds them, and what almost is one.
fn numbers() -> Vec<String> {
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
        "+-1",
        "007",
        "- 1",
        "1 2",
        "٣_٣",
        "١٢٣٤",
        "１２",
        "𝟒𝟖𝟒",
        "+٤٨٤",
        "²",
        "½",
        "Ⅳ",
        "四",
        "−484",
        "1x",
        "1_x",
        "x1",
        "1\0",
        "1 \0",
        "\0 1",
        "a'b\"c\\",
        "\u{200b}3",
        "\u{feff}3",
        "\u{a0}\u{85} 7\u{3000}",
        "\u{2007}\u{2028}3\u{2029}\u{202f}",
        "\t\n\u{b}\u{c}\r5\r",
        "1e3",
        "484.0",
        "1.",
        ".5",
        ".",
        "-.5e-3",
        "1.e5",
        "1e",
        "e5",
        "1e+5",
        "1E-400",
        "1e400",
        "-1e400",
        "1_0.0_1e1_0",
        "1_.0",
        "1._0",
        "1e_5",
        "1_e5",
        "٣.٥",
        "0x10",
        "nan",
        "-NaN",
        "inf",
        "+Infinity",
        "-iNf",
        "infinit",
        "1f",
        "1d",
        "0.1",
        "1e-5",
        "4.9e-324",
        "1e23",
        "9223372036854775807",
        "-9223372036854775808",
        "1.7976931348623157e308",
    ]
    .map(String::from)
    .to_vec();
    texts.extend([
        "x".repeat(300),
        "ñ".repeat(250),
        "😀'".repeat(150),
        format!("{}1", "0".repeat(4299)),
        "1".repeat(4301),
        "0".repeat(4301),
        format!("-{}", "1".repeat(4301)),
        format!(" {} ", "٣".repeat(4301)),
        format!("0{}", "_0".repeat(4300)),
        format!("{}x", "1".repeat(4300)),
        format!("{}x", "1".repeat(4301)),
        format!("{}_", "1".repeat(4301)),
        format!("{}__1", "1".repeat(4301)),
        format!("{}_x", "1".repeat(4301)),
        format!("{}\u{e9}", "1".repeat(4301)),
    ]);
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..2000 {
        let parts = [
            "1", "0", "25", "_", ".", "e", "E", "-", "+", " ", "٣", "\u{1c}", "x", "\u{a0}",
        ];
        let count = 1 + rng.below(6);
        texts.push((0..count).map(|_| rng.pick(&parts)).collect());
    }
    texts
}

/// Every answer of `rust` to the texts is the Python's.
fn same(script: &str, texts: &[String], rust: impl Fn(&str) -> Value) {
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    for (text, answer) in texts.iter().zip(python(script, &inputs)) {
        assert_eq!(rust(text), answer, "{text:?}");
    }
}

/// A result as `attempt` writes it.
fn attempt(result: Result<Value, String>) -> Value {
    result.map_or_else(
        |error| json!(["error", error]),
        |value| json!(["ok", value]),
    )
}

#[test]
fn py_int_is_pythons_int() {
    let script = "for text in lines():\n    say(attempt(lambda: int(text)))";
    same(script, &numbers(), |text| {
        attempt(py::py_int(text).map(Value::from))
    });
}

/// Their bits, as the infinities are no JSON; a NaN has no sign that counts.
#[test]
fn py_float_is_pythons_float() {
    let script = r#"
import struct
def bits(text):
    try:
        x = float(text)
    except ValueError:
        return None
    return "nan" if x != x else struct.unpack("<Q", struct.pack("<d", x))[0]
for text in lines():
    say(bits(text))
"#;
    same(script, &numbers(), |text| {
        py::py_float(text).map_or(Value::Null, |x| {
            if x.is_nan() {
                json!("nan")
            } else {
                json!(x.to_bits())
            }
        })
    });
}

#[test]
fn white_space_and_lines_are_pythons() {
    let mut texts: Vec<String> = [
        "",
        "\n",
        "\r\n",
        "\n\r",
        "a",
        "a\n",
        "a\r\n\r\nb",
        "\r\r\n\n",
    ]
    .map(String::from)
    .to_vec();
    let mut rng = Rng(7);
    let parts = [
        "a", "ñ", " ", "\t", "\n", "\r", "\r\n", "\u{b}", "\u{c}", "\u{1c}", "\u{1d}", "\u{1e}",
        "\u{1f}", "\u{85}", "\u{a0}", "\u{2028}", "\u{2029}", "\u{3000}", "\u{200b}", "\u{feff}",
    ];
    for _ in 0..1000 {
        let count = rng.below(8);
        texts.push((0..count).map(|_| rng.pick(&parts)).collect());
    }
    let script = "for text in lines():\n    say([text.strip(), text.splitlines()])";
    same(script, &texts, |text| {
        json!([py::py_strip(text), py::splitlines(text)])
    });
}

#[test]
fn every_code_point_is_what_python_says() {
    let script = r#"
import re, unicodedata
chars = "".join(map(chr, range(0x110000)))
say([ord(c) for c in chars if c.isspace()])
say([ord(c) for c in re.findall(r"\s", chars)])
say([[ord(c), int(c)] for c in re.findall(r"\d", chars)])
say([ord(c) for c in re.findall(r"\w", chars)])
say(unicodedata.unidata_version)
"#;
    let answers = common::run(common::command(script), &[]);
    let [spaces, matched, digits, words, version] = answers.as_slice() else {
        panic!("{} lines", answers.len());
    };
    let all = || (0..=0x10_ffff).filter_map(char::from_u32);
    // What a pattern leaves of them all: those that its class, a negated one, does not take.
    let every: String = all().collect();
    let left = |text: &str| -> BTreeSet<u32> { text.chars().map(u32::from).collect() };
    let rust: Vec<u32> = all()
        .filter(|&c| py::py_isspace(c))
        .map(u32::from)
        .collect();
    assert_eq!((&json!(rust), &json!(rust)), (spaces, matched));
    static NO_SPACE: Pattern = Pattern::new(r"[^\s]+");
    assert_eq!(json!(left(&NO_SPACE.replace_all(&every, ""))), *spaces);

    // (in a class of more, as the patterns have it)
    static NO_WORD: Pattern = Pattern::new(r"[^\w.-]+");
    let mut rust = left(&NO_WORD.replace_all(&every, ""));
    assert!(rust.remove(&u32::from('.')) && rust.remove(&u32::from('-')));
    let words: BTreeSet<u32> = serde_json::from_value(words.clone()).expect("code points");
    let missed: Vec<_> = words.difference(&rust).collect();
    assert!(missed.is_empty(), "{missed:x?}");
    if version == "17.0.0" {
        let more: Vec<_> = rust.difference(&words).collect();
        assert!(more.is_empty(), "{more:x?}");
    } else {
        left_out("the word characters and the digits that the port has and an older Unicode lacks");
    }
    // (what `port/py.rs` adds to the crate's own classes, while they lack it)
    let own = regex::Regex::new(r"[^\p{L}\p{N}_]+").expect("a pattern");
    let own = left(&own.replace_all(&every, ""));
    assert_eq!(rust.len() - own.len(), 4657, "`NEW_WORD` has to change");

    static DIGIT: Pattern = Pattern::new(r"\A\d");
    let rust: Vec<Value> = all()
        .filter_map(|c| Some(json!([u32::from(c), py::py_decimal(c)?])))
        .collect();
    let digits = digits.as_array().expect("a list");
    for digit in digits {
        assert!(rust.contains(digit), "{digit}");
        let c = digit[0].as_u64().and_then(|c| char::from_u32(c as u32));
        assert!(DIGIT.is_match(&c.expect("a char").to_string()), "{digit}");
    }
    // (an older Unicode, which was told above, lacks the newest digits)
    if version == "17.0.0" {
        assert_eq!(rust.len(), digits.len());
    }
}

/// The groups of `Pattern`'s `captures` and `captures_iter`, against `re.search`, `re.match`,
/// `re.fullmatch` and `re.findall`, with a group that may take no part, lazy and greedy ones, and
/// `re.S`.
#[test]
fn groups_are_pythons() {
    static SEARCH: Pattern = Pattern::new(r"(\d+)(?:-(\w+))?|<b>(.*?)</b>");
    static MATCH: Pattern = Pattern::new(r"\A(\w*)\s*=\s*(\w.*)?");
    static FULL: Pattern = Pattern::new(r"\A(?:(\d+)\.(\d+)\n?)\z");
    static ALL: Pattern = Pattern::new(r"(?s)<td>(.*?)</td>\s*<td>(.*?)</td>");
    let script = r#"
import re
patterns = [re.compile(r"(\d+)(?:-(\w+))?|<b>(.*?)</b>"), re.compile(r"(\w*)\s*=\s*(\w.*)?"),
            re.compile(r"(\d+)\.(\d+)\n?"), re.compile(r"<td>(.*?)</td>\s*<td>(.*?)</td>", re.S)]
for text in lines():
    found = [patterns[0].search(text), patterns[1].match(text), patterns[2].fullmatch(text)]
    say([m and [m.group(0), *m.groups()] for m in found] + [patterns[3].findall(text)])
"#;
    let mut texts: Vec<String> = [
        "",
        "12-ab",
        "<b>x</b><b>y</b>",
        "k = v\nw",
        "1.2\n",
        "1.2\n\n",
    ]
    .map(String::from)
    .to_vec();
    let parts = [
        "1", "٣", "-", "ñ", "a", " ", "\n", "\u{1c}", "=", ".", "<b>", "</b>", "<td>", "</td>",
    ];
    let mut rng = Rng(0x9a77);
    for _ in 0..3000 {
        texts.push((0..rng.below(10)).map(|_| rng.pick(&parts)).collect());
    }
    let groups = |found: Option<py::Captures>| {
        found.map_or(Value::Null, |found| {
            let each = found.iter().map(|group| group.map(|group| group.as_str()));
            json!(each.collect::<Vec<_>>())
        })
    };
    same(script, &texts, |text| {
        let all = ALL
            .captures_iter(text)
            .into_iter()
            .map(|found| json!([1, 2].map(|i| found.get(i).map_or("", |group| group.as_str()))));
        json!([
            groups(SEARCH.captures(text)),
            groups(MATCH.captures(text)),
            groups(FULL.captures(text)),
            all.collect::<Vec<_>>()
        ])
    });
}

/// What a JSON answer of a device holds, with the markers of what JSON has no number for.
fn values() -> Vec<Value> {
    vec![
        json!(null),
        json!(true),
        json!(false),
        json!(0),
        json!(-7),
        json!(i64::MIN),
        json!(u64::MAX),
        json!(1.5),
        json!(-2.75),
        json!(0.0),
        json!(1e16),
        json!(-9.99e15),
        json!(1e-5),
        json!(0.0001),
        json!(1e300),
        json!(5e-324),
        json!(""),
        json!("484"),
        json!(" ٤٨٤ "),
        json!("x"),
        json!("ñ'\"\n"),
        json!("it's"),
        json!("天线 😀 \u{0}\u{7f}\u{a0}\u{200b}\u{e000}"),
        json!([]),
        json!([1, "a", null, true, 1.0, [[]], {"k": [0.1, -0.5]}]),
        json!({}),
        json!({"a": 1, "b": [1, 2], "ñ": {"x": null}, "it's": "\"q\""}),
        json!({"$int": "123456789012345678901234567890"}),
        json!({"$int": "-99999999999999999999"}),
        json!({"$num": "NaN"}),
        json!({"$num": "Infinity"}),
        json!({"$num": "-Infinity"}),
        json!({"$num": "-0"}),
        json!([{"$num": "NaN"}, 1e22, 0.001]),
        json!({"$object": {"$int": "5"}}),
        json!({"$object": {"$num": "NaN"}}),
        json!({"$num": "other"}),
        json!({"$int": 5}),
        json!({"$object": "Config", "attrs": {}}),
    ]
}

#[test]
fn kinds_texts_and_ints_of_a_value_are_pythons() {
    let script = r#"
import math
FLOATS = {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf, "-0": -0.0}
def dec(v):
    if isinstance(v, list):
        return [dec(x) for x in v]
    if not isinstance(v, dict):
        return v
    key, inner = next(iter(v.items())) if len(v) == 1 else (None, None)
    if key == "$num" and inner in FLOATS:
        return FLOATS[inner]
    if key == "$int" and isinstance(inner, str):
        return int(inner)
    return {k: dec(x) for k, x in (inner if key == "$object" else v).items()}
for v in lines():
    x = dec(v)
    say([type(x).__name__, bool(x), str(x), repr(x),
         attempt(lambda: max(-2 ** 63, min(int(x), 2 ** 63 - 1)))])
"#;
    let values = values();
    for (v, answer) in values.iter().zip(python(script, &values)) {
        let int = attempt(py::py_int_of(v).map(Value::from));
        let rust = json!([
            py::py_type(v),
            py::truthy(v),
            py::py_str(v),
            py::py_repr(v),
            int
        ]);
        assert_eq!(rust, answer, "{v}");
    }
}

#[test]
fn floats_are_written_as_python_does() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut floats = vec![
        0.0,
        -0.0,
        1e16,
        9_999_999_999_999_998.0,
        1e-4,
        9.999e-5,
        1e22,
        f64::MAX,
    ];
    floats.extend([
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        5e-324,
        1e100,
    ]);
    for i in 0..4000 {
        let r = rng.next();
        floats.push(match i % 4 {
            0 => f64::from_bits(r),
            1 => (r % 1_000_000_007) as f64 / 10_f64.powi((r >> 40) as i32 % 24),
            // (halfway between two texts as short)
            2 => (r >> 11) as f64 / 2_f64.powi(1 + (r & 7) as i32),
            _ => ((r % 4_000_000) as f64 + 9.998e15) * if r & 1 == 1 { -1.0 } else { 1.0 },
        });
    }
    let script = r#"
import struct
for bits in lines():
    x = struct.unpack("<d", struct.pack("<Q", bits))[0]
    say([repr(x), attempt(lambda: str(int(x)))])
"#;
    let bits: Vec<Value> = floats.iter().map(|x| json!(x.to_bits())).collect();
    for (x, answer) in floats.iter().zip(python(script, &bits)) {
        assert_eq!(json!(py::float_repr(*x)), answer[0], "{x:e}");
        let whole = py::finite(*x).map(|x| Value::from(py::whole_str(x.trunc())));
        assert_eq!(whole, attempted(&answer[1]), "{x:e}");
    }
}

/// An int beyond `i64` is its nearest end, the known difference that the maintainer accepted
/// (`docs/design.md`); `int_str` has all its digits.
#[test]
fn an_int_beyond_i64_is_its_nearest_end() {
    let script = r#"
for text in lines():
    say([max(-2 ** 63, min(int(text), 2 ** 63 - 1)), str(int(text))])
"#;
    let texts = [
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
        "-٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩",
        "1_0000000000000000000",
        " -00_099999999999999999999 ",
        "-000",
    ]
    .map(String::from);
    same(script, &texts, |text| {
        json!([py::py_int(text).ok(), py::int_str(text).ok()])
    });
}
