//! What the recording of `airos_tui/device/client.py` does not reach, against the repository's
//! `python3 -I` (AD-37): `json.loads` on JSON texts of every number form, `urlsplit` and `.port` on
//! locations, the NFKC chars that `_checknetloc` refuses, `html.unescape` with each of HTML5's
//! 2,231 names and the numeric references, each code point before `id="username"`, and the two
//! known differences of `_json`; and what the recording holds. The texts use only characters that
//! Unicode 15 (Python 3.12's) already had; every value is made up (INV-4).

mod common;

use std::collections::BTreeSet;

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_device_client::port::{client, entities, html, json, url};
use common::{Rng, left_out, python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recording_holds_no_object"];
    common::without_python("no_live_test_here_passes_without_python", &offline);
}

/// E02-REQ-13: the recording holds no `{"$object": …}`, which would stand for an object, not a
/// dict.
#[test]
fn the_recording_holds_no_object() {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
}

/// What the Python's `attempt` writes of a result.
fn attempt(result: Result<Value, String>) -> Value {
    result.map_or_else(|e| json!(["error", e]), |v| json!(["ok", v]))
}

/// A decoded value as the Python's `canon` writes one: each number with its kind, floats as
/// `repr()` writes them, dicts in their order.
const CANON: &str = r#"
def canon(v):
    if v is None or isinstance(v, (bool, str)):
        return v
    if isinstance(v, int):
        return {"int": str(v)}
    if isinstance(v, float):
        return {"float": "nan" if v != v else repr(v)}
    if isinstance(v, list):
        return [canon(x) for x in v]
    return {"dict": [[k, canon(x)] for k, x in v.items()]}
"#;

fn canon(v: &Value) -> Value {
    match (v, py::kind(v)) {
        (Value::Array(items), _) => Value::Array(items.iter().map(canon).collect()),
        (_, Kind::Int(digits)) => json!({ "int": digits }),
        (_, Kind::Float(x)) if x.is_nan() => json!({"float": "nan"}),
        (_, Kind::Float(x)) => json!({ "float": py::float_repr(x) }),
        (_, Kind::Dict(map)) => {
            let pairs: Vec<Value> = map.iter().map(|(k, x)| json!([k, canon(x)])).collect();
            json!({ "dict": pairs })
        }
        _ => v.clone(),
    }
}

/// A JSON text of an antenna's API, or almost one: values of every kind, the forms of each
/// number, escapes, white space, and what breaks it.
fn json_text(rng: &mut Rng, depth: usize) -> String {
    const NUMBERS: [&str; 40] = [
        "0",
        "-0",
        "-0.0",
        "0.0",
        "1",
        "-7",
        "26",
        "1.0",
        "1.5",
        "2.50",
        "1e5",
        "1E5",
        "1e+5",
        "1e-5",
        "1.5E-3",
        "1E400",
        "-1e309",
        "1.5e-400",
        "0.1",
        "1.7976931348623157e308",
        "5e-324",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
        "123456789012345678901234567890",
        "NaN",
        "Infinity",
        "-Infinity",
        "01",
        "1.",
        ".5",
        "-",
        "+1",
        "1e",
        "1e+",
        "--1",
        "1.e5",
        "-a",
    ];
    const STRINGS: [&str; 21] = [
        r#""""#,
        r#""a""#,
        r#""ñandú""#,
        r#""\u00f1\n\t\"\\\/\b\f\r""#,
        r#""\u00E9""#,
        r#""\ud83d\ude00""#,
        r#""\uD83D\uDE00x""#,
        r#""\u0000""#,
        r#""a	b""#,
        r#""\x""#,
        r#""\u12""#,
        r#""\u12g4""#,
        r#"""#,
        r#""ok"#,
        "\"\u{1f}\"",
        "\"\u{7f}\"",
        r#""10.0.0.1""#,
        r#""$int""#,
        r#""attrs""#,
        "\"\u{2028}\"",
        r#""\/""#,
    ];
    const SPACES: [&str; 8] = ["", "", " ", "\n", "\t", "\r\n", "\u{a0}", "\u{b}"];
    let space = |rng: &mut Rng| rng.pick(&SPACES).to_owned();
    let kind = if depth > 3 {
        3 + rng.below(3)
    } else {
        rng.below(6)
    };
    match kind {
        0 | 1 => {
            let count = rng.below(4);
            let items: Vec<String> = (0..count).map(|_| json_text(rng, depth + 1)).collect();
            let comma = if rng.below(20) == 0 { ",," } else { "," };
            let end = if rng.below(25) == 0 { ",]" } else { "]" };
            format!("[{}{}{end}", space(rng), items.join(comma))
        }
        2 => {
            let keys = [
                "a", "ñ", "error", "$int", "$tuple", "$object", "attrs", "$repr", "text", "",
            ];
            let count = rng.below(4);
            let pairs: Vec<String> = (0..count)
                .map(|_| {
                    let key = rng.pick(&keys);
                    let colon = if rng.below(30) == 0 { " " } else { ":" };
                    format!(
                        "\"{key}\"{}{colon}{}",
                        space(rng),
                        json_text(rng, depth + 1)
                    )
                })
                .collect();
            let open = if rng.below(30) == 0 { "{1:" } else { "{" };
            format!("{open}{}{}}}", space(rng), pairs.join(","))
        }
        3 => rng.pick(&NUMBERS).to_owned(),
        4 => rng.pick(&STRINGS).to_owned(),
        _ => rng
            .pick(&["null", "true", "false", "nul", "tru", "None"])
            .to_owned(),
    }
}

/// `_json` on texts of every number form, with escaped surrogate pairs, byte order marks and
/// bytes that are no UTF-8.
#[test]
fn json_is_pythons() {
    let script = format!(
        "{CANON}{}",
        r#"
from airos_tui.device.client import _json
for data in lines():
    say(attempt(lambda: canon(_json(bytes(data)))))
"#
    );
    let mut rng = Rng(0x0150_7e47);
    let mut texts: Vec<Vec<u8>> = vec![
        b"1".repeat(4300),
        b"1".repeat(4301),
        format!("-{}", "1".repeat(4300)).into_bytes(),
        format!("[1, {}]", "9".repeat(4301)).into_bytes(),
        format!("1.{}", "1".repeat(5000)).into_bytes(),
        b"\xef\xbb\xbf\xef\xbb\xbf{}".to_vec(),
        b"\xef\xbb[]".to_vec(),
        b"\xef\xbb\xbf".to_vec(),
        "\u{feff}[]".as_bytes().to_vec(),
        b"[1, 2] x".to_vec(),
        b"  {\"a\": 1, \"a\": 2, \"b\": 3}  ".to_vec(),
    ];
    for _ in 0..4000 {
        let mut data =
            format!("{}{}", rng.pick(&["", " ", "\n"]), json_text(&mut rng, 0)).into_bytes();
        if rng.below(8) == 0 {
            let bom: &[&[u8]] = &[b"\xef\xbb\xbf", b"\xef\xbb\xbf\xef\xbb\xbf", b"\xef\xbb"];
            data.splice(0..0, bom[rng.below(3)].iter().copied());
        }
        if rng.below(8) == 0 && !data.is_empty() {
            let broken: &[&[u8]] = &[
                b"\xff",
                b"\xc3",
                b"\xe2\x82",
                b"\x80",
                b"\xf0\x9f\x98",
                b"\xed\xa0\x80",
            ];
            let at = rng.below(data.len());
            data.splice(at..at, broken[rng.below(broken.len())].iter().copied());
        }
        texts.push(data);
    }
    let inputs: Vec<Value> = texts.iter().map(|data| json!(data)).collect();
    let mut decoded = 0;
    for (data, answer) in texts.iter().zip(python(&script, &inputs)) {
        let rust = json::decode(data).map(|v| canon(&v.unwrap_or(Value::Null)));
        decoded += usize::from(rust.as_ref().is_ok_and(|v| !v.is_null()));
        assert_eq!(attempt(rust), answer, "{:?}", String::from_utf8_lossy(data));
    }
    assert!((1000..3500).contains(&decoded), "{decoded} decoded");
}

/// The depth of a value, without recursion.
fn depth(mut v: &Value) -> usize {
    let mut depth = 0;
    loop {
        let inner = match v {
            Value::Array(items) => items.first(),
            Value::Object(map) => map.values().next(),
            _ => return depth,
        };
        depth += 1;
        match inner {
            Some(inner) => v = inner,
            None => return depth,
        }
    }
}

/// The two known differences of `_json` (`docs/design.md`): past 1,000 nested arrays or objects
/// the port raises the `RecursionError` of Python up to 3.13 (CPython 3.15 goes on as far as its C
/// stack allows, and 3.12 stops a few levels short of a thousand); an escaped lone surrogate becomes
/// U+FFFD.
#[test]
fn deep_json_and_lone_surrogates_are_the_known_differences() {
    let script = r#"
from airos_tui.device.client import _json
def depth(v):
    d = 0
    while isinstance(v, (list, dict)):
        d += 1
        if not v:
            break
        v = v[0] if isinstance(v, list) else next(iter(v.values()))
    return d
for data in lines():
    found = attempt(lambda: _json(bytes(data)))
    say(found if found[0] == "error" else ["ok", [ord(c) for c in found[1]] if isinstance(found[1], str) else depth(found[1])])
"#;
    let nested = |n: usize, object: bool| -> Vec<u8> {
        let (open, close) = if object {
            (r#"{"a": "#, "}")
        } else {
            ("[", "]")
        };
        format!("{}0{}", open.repeat(n), close.repeat(n)).into_bytes()
    };
    let cases = [
        nested(900, false),
        nested(900, true),
        nested(1_000, false),
        nested(1_001, false),
        nested(1_000, true),
        nested(1_001, true),
        // (an object at the 1,001st level, inside arrays)
        format!("{}{{}}{}", "[".repeat(1_000), "]".repeat(1_000)).into_bytes(),
        br#""\ud800""#.to_vec(),
        br#""\udc00x""#.to_vec(),
    ];
    let inputs: Vec<Value> = cases.iter().map(|data| json!(data)).collect();
    let answers = python(script, &inputs);
    let rust: Vec<Value> = cases
        .iter()
        .map(|data| match json::decode(data) {
            Err(e) => json!(["error", e]),
            Ok(Some(Value::String(s))) => {
                json!(["ok", s.chars().map(u32::from).collect::<Vec<_>>()])
            }
            Ok(v) => json!(["ok", depth(&v.unwrap_or_default())]),
        })
        .collect();
    let deep = |what: &str| {
        let text = "RecursionError: maximum recursion depth exceeded while decoding a JSON";
        json!(["error", format!("{text} {what} from a unicode string")])
    };
    let expected = [
        json!(["ok", 900]),
        json!(["ok", 900]),
        json!(["ok", 1_000]),
        deep("array"),
        json!(["ok", 1_000]),
        deep("object"),
        deep("object"),
        json!(["ok", [0xfffd]]),
        json!(["ok", [0xfffd, 0x78]]),
    ];
    assert_eq!(rust, expected);
    // The Python: the same at 900; past it, all decoded (3.15) or its own error (3.12).
    assert_eq!(answers[..2], expected[..2]);
    for (answer, rust) in answers[2..7].iter().zip(&rust[2..7]) {
        let decoded = answer[0] == "ok" && answer[1].as_u64() > Some(999);
        let older = answer[0] == "error"
            && answer[1]
                .as_str()
                .is_some_and(|e| e.starts_with("RecursionError"));
        assert!(decoded || older, "{answer} where the port gives {rust}");
    }
    assert_eq!(
        answers[7..],
        [json!(["ok", [0xd800]]), json!(["ok", [0xdc00, 0x78]])]
    );
}

/// A location: what a redirect's `Location` may hold, with the hosts and ports that `urlsplit`
/// refuses.
fn location(rng: &mut Rng) -> String {
    let scheme = rng.pick(&[
        "http://",
        "https://",
        "HTTPS://",
        "//",
        "ftp://",
        "1http://",
        " \u{1}https://",
        "ht\ttps://",
        "",
        "h\u{e9}://",
        "a+b-c.d://",
        "http:",
        "\nhttp://",
        "https:///",
    ]);
    let user = rng.pick(&["", "", "user@", "u:p@", "a@b@", "[::1]@"]);
    let host = rng.pick(&[
        "10.0.0.1",
        "[::1]",
        "[fe80::1%eth0]",
        "[fe80::1%]",
        "[fe80::1%%a]",
        "antena",
        "ñ",
        "\u{ff48}",
        "\u{2100}",
        "a\u{ff0f}b",
        "a\u{fe55}",
        "x\u{ff20}y",
        "[::1",
        "::1]",
        "[1.2.3.4]",
        "[v1.x]",
        "[vg.x]",
        "[v1.]",
        "[V1F.a:b]",
        "[::1]x",
        "x[::1]",
        "[]",
        "[::ffff:1.2.3.4]",
        "[1:2:3:4:5:6:7:8:9]",
        "[010.0.0.1]",
        "\u{e9}t\u{e9}",
        "",
    ]);
    let port = rng.pick(&[
        "",
        "",
        ":443",
        ":80",
        ":8080",
        ":0",
        ":65535",
        ":65536",
        ":x",
        ":",
        ":\u{663}",
        ":-1",
        ": 80",
        ":0443",
        ":99999999999999999999",
        ":8443",
    ]);
    let rest = rng.pick(&[
        "",
        "/",
        "/index.cgi",
        "?a=1",
        "#b",
        "/x?y#z",
        "?#",
        "/a#b?c",
    ]);
    format!("{scheme}{user}{host}{port}{rest}")
}

/// `urlsplit`, `.port`, `_elsewhere` and `_bracket_ipv6` on locations and typed addresses.
#[test]
fn urls_are_pythons() {
    let script = r#"
import sys
from urllib.parse import urlsplit
from airos_tui.device.client import _bracket_ipv6, _elsewhere
for text in lines():
    # (an IPvFuture with a capital V: 3.14 takes it, as the port's 3.15.3 does; an older one does not)
    if "[V" in text and sys.version_info < (3, 14):
        say(None)
        continue
    say([attempt(lambda: list(urlsplit(text))), attempt(lambda: urlsplit(text).port),
         attempt(lambda: _elsewhere(text, "http", 80)), attempt(lambda: _elsewhere(text, "https", 8443)),
         _bracket_ipv6(text)])
"#;
    let mut rng = Rng(0x0005_7e11);
    let mut texts: Vec<String> = [
        "",
        "/login.cgi",
        "login.cgi?uri=/",
        "fe80::1",
        "fe80::1%eth0",
        "fe80::1%",
        "https://2001:db8::20",
        "https://2001:db8::20//",
        "::ffff:1.2.3.4",
        "1::2::3",
        "a://b://::1",
    ]
    .map(String::from)
    .to_vec();
    texts.extend((0..4000).map(|_| location(&mut rng)));
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    let answers = python(script, &inputs);
    if answers.contains(&Value::Null) {
        left_out("the addresses with an IPvFuture whose V is a capital");
    }
    let mut refused = 0;
    for (text, answer) in texts.iter().zip(answers) {
        if answer.is_null() {
            continue;
        }
        let split = url::urlsplit(text);
        let parts = split
            .as_ref()
            .map(|u| json!([u.scheme, u.netloc, u.path, u.query, u.fragment]));
        let port = split
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|u| u.port())
            .map(|p| json!(p));
        refused += usize::from(split.is_err());
        let location = json!(text);
        let rust = json!([
            attempt(parts.map_err(|e| e.clone())),
            attempt(port),
            attempt(client::elsewhere(&location, "http", 80).map(Value::from)),
            attempt(client::elsewhere(&location, "https", 8443).map(Value::from)),
            client::bracket_ipv6(text),
        ]);
        assert_eq!(rust, answer, "{text:?}");
    }
    assert!((400..2500).contains(&refused), "{refused} refused");
}

/// `.hostname`, which discovery reads (`discovery_host`, `_https_port`): without the user, the
/// brackets and the port, and lower-cased but for an IPv6 address's zone.
#[test]
fn hostnames_are_pythons() {
    let script = r#"
import sys
from urllib.parse import urlsplit
for text in lines():
    if "[V" in text and sys.version_info < (3, 14):
        say(None)
        continue
    say(attempt(lambda: urlsplit(text).hostname))
"#;
    let mut texts: Vec<String> = [
        "//Antena.LOCAL:80",
        "HTTP://\u{d1}AND\u{da}/",
        "//[FE80::1%Eth0]:8443/",
        "//[Fe80::A%]",
        "//[FE80::B%25ZoNe]",
        "//user@HOST:",
        "//U:P@[::1]x",
        "//\u{391}\u{3a3}",
        "//\u{391}\u{3a3}%\u{391}\u{3a3}",
        "//\u{130}",
        "//:80",
        "//@",
        "//a@b@C",
        "//[]",
        "10.0.0.1:443",
        "//10.0.0.1:443",
    ]
    .map(String::from)
    .to_vec();
    let mut rng = Rng(0x0005_7e12);
    texts.extend((0..2000).map(|_| location(&mut rng)));
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    let answers = python(script, &inputs);
    if answers.contains(&Value::Null) {
        left_out("the names of the addresses with an IPvFuture whose V is a capital");
    }
    let mut named = 0;
    for (text, answer) in texts.iter().zip(answers) {
        if answer.is_null() {
            continue;
        }
        let host = url::urlsplit(text).map(|u| u.hostname());
        named += usize::from(host.as_ref().is_ok_and(Option::is_some));
        assert_eq!(attempt(host.map(|h| json!(h))), answer, "{text:?}");
    }
    assert!((300..700).contains(&named), "{named} named");
}

/// `_checknetloc`: each code point past ASCII in a netloc, which it refuses where NFKC turns it into
/// one of `/?#@:`.
#[test]
fn netloc_nfkc_is_pythons() {
    let script = r#"
from urllib.parse import _checknetloc
def refused(c):
    try:
        _checknetloc("a" + c)
    except ValueError:
        return True
    return False
say([n for n in range(0x80, 0x110000) if not 0xd800 <= n < 0xe000 and refused(chr(n))])
"#;
    let answer = common::run(common::command(script), &[]);
    let rust: Vec<u32> = (0x80..0x11_0000)
        .filter_map(char::from_u32)
        .filter(|c| url::urlsplit(&format!("//a{c}")).is_err())
        .map(u32::from)
        .collect();
    assert_eq!(rust.len(), 19);
    assert_eq!(json!(rust), answer[0]);
}

/// Each of HTML5's names, as `html.entities.html5` has it.
#[test]
fn entities_are_pythons() {
    let script = "from html.entities import html5\nsay(list(html5.items()))";
    let answer = common::run(common::command(script), &[]);
    let names = answer[0].as_array().unwrap();
    assert_eq!((names.len(), entities::count()), (2231, 2231));
    for pair in names {
        let (name, text) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_eq!(entities::entity(name), Some(text), "{name}");
    }
}

/// `html.unescape` on references of every kind: names whole, cut and with more after them,
/// numeric ones at the edges of what the standard replaces, and text around them.
#[test]
fn unescape_is_pythons() {
    let script = r#"
import html
for text in lines():
    say(attempt(lambda: html.unescape(text)))
"#;
    let mut texts: Vec<String> = Vec::new();
    let edges = [
        0..0x200,
        0xd7f0..0xd810,
        0xdff0..0xe010,
        0xfdc0..0xfe00,
        0xfff0..0x1_0010,
        0x1_fff0..0x2_0010,
        0x10_fff0..0x11_0010,
    ];
    for n in edges.into_iter().flatten() {
        texts.push(format!("&#{n};&#x{n:X}&#X{n:x};"));
    }
    texts.extend([
        format!("&#{};", "1".repeat(4300)),
        format!("&#{}", "1".repeat(4301)),
        format!("&#x{};", "f".repeat(5000)),
        format!("&#{}65;", "0".repeat(30)),
        format!("&{};", "a".repeat(40)),
        "&".to_owned(),
        "no reference".to_owned(),
    ]);
    let mut rng = Rng(0x00e5_ca9e);
    let parts = [
        "&amp;",
        "&amp",
        "&ampx",
        "&AMP;",
        "&notit;",
        "&notin;",
        "&not",
        "&nbsp",
        "&nbspx;",
        "&#;",
        "&#x;",
        "&;",
        "&",
        "&&amp;",
        "&\u{f1};",
        "&a\u{3000}b;",
        "&lt",
        "&LT;",
        "&fjlig;",
        "&NewLine;",
        "&Tab;",
        "&ThickSpace;",
        "&nbump;",
        "&acE;",
        "&copysr;",
        "&copy",
        "&#65",
        "&#x41g",
        "&#65;x",
        "&#X1F600;",
        "&#128512;",
        "&#00;",
        "&#x0D;",
        "&#13;",
        "<b>",
        "\u{f1}",
        " ",
        "\t",
        "\n",
        "\u{c}",
        "\r",
        "x",
        ";",
        "#",
        "&abcdefghijklmnopqrstuvwxyzabcdef;",
        "&supseteq;q",
    ];
    for _ in 0..3000 {
        texts.push((0..rng.below(8)).map(|_| rng.pick(&parts)).collect());
    }
    let inputs: Vec<Value> = texts.iter().map(|text| json!(text)).collect();
    for (text, answer) in texts.iter().zip(python(script, &inputs)) {
        assert_eq!(
            attempt(html::unescape(text).map(Value::from)),
            answer,
            "{text:?}"
        );
    }
}

/// `\b` before `id="username"`: each code point there, in an `<input>` of airOS 6.3's login page,
/// through the pattern of `_v6_username_changeable` (`client.py` writes it with `\b`, which
/// `Pattern` does not rewrite: `REALNAME` writes it with a class). One text holds an `<input>` for
/// each code point, its realname the code point's hex, and both sides read it in one pass.
#[test]
fn each_code_point_before_the_username_is_pythons() {
    let script = r#"
import re, unicodedata
REALNAME = re.compile(r'<input[^>]*\bid="username"[^>]*\brealname="([^"]*)"')
codes = [n for n in range(0x110000) if not 0xd800 <= n < 0xe000]
text = "".join(f'<input {chr(n)}id="username"realname="{n:x}">' for n in codes)
found = {int(m.group(1), 16) for m in REALNAME.finditer(text)}
say(unicodedata.unidata_version)
say([n for n in codes if n not in found])
"#;
    let answer = common::run(common::command(script), &[]);
    let codes: Vec<char> = (0..=0x10_ffff).filter_map(char::from_u32).collect();
    let input = |c: &char| format!(r#"<input {c}id="username"realname="{:x}">"#, u32::from(*c));
    // (in a few threads, as a debug build's regex takes its time)
    let found: BTreeSet<u32> = std::thread::scope(|scope| {
        let threads: Vec<_> = (codes.chunks(codes.len() / 8 + 1))
            .map(|chunk| {
                scope.spawn(move || {
                    let text: String = chunk.iter().map(input).collect();
                    let found = client::REALNAME.captures_iter(&text).into_iter();
                    found
                        .map(|m| u32::from_str_radix(&m[1], 16).unwrap())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    });
    let rust: BTreeSet<u32> = codes
        .iter()
        .map(|&c| u32::from(c))
        .filter(|n| !found.contains(n))
        .collect();
    let python: BTreeSet<u32> = serde_json::from_value(answer[1].clone()).unwrap();
    assert!(python.contains(&u32::from('>')) && python.contains(&u32::from('a')));
    assert!(!python.contains(&u32::from(' ')) && !python.contains(&u32::from('\n')));
    let missed: Vec<_> = python.difference(&rust).collect();
    assert!(missed.is_empty(), "{missed:x?}");
    // (an older Unicode lacks the newest letters)
    if answer[0] == "17.0.0" {
        let more: Vec<_> = rust.difference(&python).collect();
        assert!(more.is_empty(), "{more:x?}");
    } else {
        left_out("the letters that the port has before the username and an older Unicode lacks");
    }
}
