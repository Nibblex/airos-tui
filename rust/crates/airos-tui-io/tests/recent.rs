//! `recent.json` is the same file for both programs (E02-REQ-29 to 29.3; INV-5): each writes the
//! same bytes and reads the other's, compared with the repository's `airos_tui/cli.py`.

mod common;

use std::fs;

use airos_tui_io::recent::{
    Recent, device_address, forget_devices, recent_devices, remember_device,
};
use airos_tui_testing::Scratch;
use common::{data_dir, python, set_mode};
use serde_json::{Value, json};

/// Remembers each device of its input, and says its recent devices after the last one.
const REMEMBER: &str = r#"
from types import SimpleNamespace
from airos_tui import cli
for host, scheme, port, user in lines():
    cli.remember_device(SimpleNamespace(
        host=host, scheme=scheme, port=port, username=user, password="made-up-1"))
say(cli.recent_devices())
"#;

/// Says the recent devices of each file of its input.
const READ: &str = r#"
from airos_tui import cli
for path in lines():
    cli.RECENT_FILE = path
    say(cli.recent_devices())
"#;

/// Forgets the recent devices of each file of its input: what is wrong, if something is.
const FORGET: &str = r#"
from airos_tui import cli
for path in lines():
    cli.RECENT_FILE = path
    try:
        say(cli.forget_devices())
    except OSError as e:
        say(e.errno)
"#;

fn as_json(devices: &[Recent]) -> Value {
    let device = |d: &Recent| json!({"target": d.target, "user": d.user});
    devices.iter().map(device).collect()
}

#[test]
fn both_programs_write_the_same_file_and_read_the_others() {
    // Twelve, two of them one address with another user: eleven addresses, and ten stay. (the first
    // of those two is recent enough to stay among the ten, if it were not taken out)
    let devices = [
        ("10.0.0.1", "https", 443, "the oldest, which goes"),
        ("10.0.0.2", "https", 443, "ubnt"),
        ("10.0.0.3", "http", 80, "ubnt"),
        ("10.0.0.4", "https", 8443, "ubnt"),
        ("10.0.0.5", "http", 443, ""),
        ("10.0.0.6", "https", 80, "ubnt"),
        ("fe80::1%eth0", "https", 443, "ubnt"),
        ("2001:db8::1", "http", 8080, "ubnt"),
        ("antena.example", "https", 443, "ubnt"),
        (
            "10.0.0.10",
            "https",
            443,
            "\"a\\b\"/\t\n\r\u{8}\u{c}\u{1}\u{1f}\u{7f}\u{85}\u{2028}",
        ),
        ("antena.example", "https", 443, "señal 📡"),
        ("10.0.0.12", "https", 443, "ubnt"),
    ];
    let scratch = Scratch::new("both").unwrap();
    let (ours, theirs) = (scratch.path("rust"), scratch.path("python"));
    for (host, scheme, port, user) in devices {
        let address = device_address(host, scheme, port);
        remember_device(&data_dir(&ours), &address, user);
    }
    let inputs = devices.map(|device| json!(device));
    let read_by_python = python(REMEMBER, &theirs, &inputs).unwrap();

    let expected: Vec<Recent> = [
        ("10.0.0.12", "ubnt"),
        ("antena.example", "señal 📡"),
        ("10.0.0.10", devices[9].3),
        ("[2001:db8::1]:8080", "ubnt"),
        ("[fe80::1%eth0]", "ubnt"),
        ("10.0.0.6:80", "ubnt"),
        ("10.0.0.5:443", ""),
        ("10.0.0.4:8443", "ubnt"),
        ("10.0.0.3", "ubnt"),
        ("10.0.0.2", "ubnt"),
    ]
    .map(|(target, user)| Recent {
        target: target.to_owned(),
        user: user.to_owned(),
    })
    .to_vec();
    let file = |home| fs::read_to_string(data_dir(home).path().join("recent.json")).unwrap();
    assert_eq!(file(&ours), file(&theirs), "the same bytes");
    assert!(!file(&ours).contains("made-up-1"), "no password");
    assert_eq!(recent_devices(&data_dir(&ours)), expected);
    assert_eq!(recent_devices(&data_dir(&theirs)), expected);
    assert_eq!(read_by_python, [as_json(&expected)]);
    let path = json!(data_dir(&ours).path().join("recent.json"));
    let read_by_python = python(READ, &theirs, &[path]).unwrap();
    assert_eq!(read_by_python, [as_json(&expected)], "the Rust's file");
}

#[test]
fn a_bad_file_or_entry_is_read_as_the_python_reads_it() {
    let good = "[\n {\n  \"target\": \"10.0.0.1\",\n  \"user\": \"señal\"\n }\n]";
    let kept = || json!([{"target": "10.0.0.1", "user": "señal"}]);
    let mut files: Vec<(Vec<u8>, Option<Value>)> = vec![
        (good.into(), Some(kept())),
        // Not readable, or no list.
        ("".into(), Some(json!([]))),
        ([b"\xef\xbb\xbf", good.as_bytes()].concat(), Some(json!([]))),
        (
            b"[{\"target\": \"10.0.0.1\", \"user\": \"se\xf1al\"}]".into(),
            Some(json!([])),
        ),
        (
            r#"{"target": "10.0.0.1", "user": "ubnt"}"#.into(),
            Some(json!([])),
        ),
        (r#""10.0.0.1""#.into(), Some(json!([]))),
        ("null".into(), Some(json!([]))),
        (format!("{good} x").into(), Some(json!([]))),
        (r#"[{"target": "10.0.0.1",}]"#.into(), Some(json!([]))),
        // A list with entries that are not valid among good ones.
        (
            r#"[5, null, "10.0.0.9", ["target"], {}, {"user": "ubnt"}, {"target": null},
                {"target": 5}, {"target": ["10.0.0.9"]}, {"target": ""}, {"target": " \t\u001c"},
                {"target": " 10.0.0.1\n\u001f", "user": "señal"}]"#
                .into(),
            Some(kept()),
        ),
        // A user of each kind, odd keys, and a key given twice.
        (
            r#"[{"target": "a", "user": 5}, {"target": "b", "user": null}, {"target": "c"},
                {"target": "d", "user": 0}, {"target": "e", "user": true},
                {"target": "f", "user": " spaces stay "}, {"target": "g", "password": "x", "": 1},
                {"target": "h", "target": "i", "user": "1", "user": "2"}]"#
                .into(),
            Some(json!([
                {"target": "a", "user": "5"}, {"target": "b", "user": ""},
                {"target": "c", "user": ""}, {"target": "d", "user": ""},
                {"target": "e", "user": "True"}, {"target": "f", "user": " spaces stay "},
                {"target": "g", "user": ""}, {"target": "i", "user": "2"},
            ])),
        ),
        (
            r#"[{"target": "a", "user": 1e400}, {"target": "b", "user": NaN},
                {"target": "c", "user": -0.0}, {"target": "d", "user": 1e16},
                {"target": "e", "user": 123456789012345678901234567890},
                {"target": "f", "user": ["it's", {"$num": "NaN"}, null]},
                {"target": "g", "user": {"$object": {"a": 1}}}, {"target": "h", "user": []},
                {"target": "i", "user": -0}, {"$object": {"target": "j"}}]"#
                .into(),
            None,
        ),
        // Past ten, the first ones.
        (
            (1..=12)
                .map(|n| json!({"target": format!("10.0.0.{n}"), "user": "ubnt"}))
                .collect::<Value>()
                .to_string()
                .into(),
            None,
        ),
    ];
    // The good one, cut at each byte.
    files.extend((1..good.len()).map(|end| (good.as_bytes()[..end].to_vec(), Some(json!([])))));

    let scratch = Scratch::new("bad").unwrap();
    let mut paths = vec![json!(scratch.path("missing/airos-tui/recent.json"))];
    let mut found = vec![as_json(&recent_devices(&data_dir(
        &scratch.path("missing"),
    )))];
    for (n, (bytes, expected)) in files.iter().enumerate() {
        let dir = data_dir(&scratch.path(&n.to_string()));
        dir.create().unwrap();
        let path = dir.path().join("recent.json");
        fs::write(&path, bytes).unwrap();
        let devices = as_json(&recent_devices(&dir));
        if let Some(expected) = expected {
            assert_eq!(&devices, expected, "{}", String::from_utf8_lossy(bytes));
        }
        paths.push(json!(path));
        found.push(devices);
    }
    assert_eq!(found[0], json!([]), "a missing file");
    let answers = python(READ, &scratch.path("python"), &paths).unwrap();
    assert_eq!(answers.len(), paths.len(), "an answer for each file");
    for ((path, ours), theirs) in paths.iter().zip(found).zip(answers) {
        let text = fs::read(path.as_str().unwrap()).unwrap_or_default();
        assert_eq!(ours, theirs, "{path}: {}", String::from_utf8_lossy(&text));
    }
}

/// The known difference of `docs/design.md`: the Python reads it, as deep as its stack allows.
#[test]
fn a_file_nested_past_1000_levels_gives_no_device() {
    let scratch = Scratch::new("deep").unwrap();
    let dir = data_dir(&scratch.path(""));
    dir.create().unwrap();
    let file = |levels: usize| {
        let (open, close) = ("[".repeat(levels), "]".repeat(levels));
        format!(r#"[{{"target": "10.0.0.1"}}, {open}{close}]"#)
    };
    for (levels, devices) in [(999, 1), (1_000, 0), (100_000, 0)] {
        fs::write(dir.path().join("recent.json"), file(levels)).unwrap();
        assert_eq!(recent_devices(&dir).len(), devices, "{levels} levels more");
    }
}

/// E03-REQ-39 and 39.1: each program forgets the devices of a folder of its own.
#[test]
fn the_recent_devices_are_forgotten_as_the_python_forgets_them() {
    let scratch = Scratch::new("forget").unwrap();
    let folder = |whose: &str, what: &str| data_dir(&scratch.path(&format!("{whose}-{what}")));
    let there = |whose: &str| {
        let folders = ["good", "read-only", "a-folder"].map(|what| folder(whose, what));
        for dir in &folders {
            remember_device(dir, "10.0.0.1", "ubnt");
        }
        let [good, read_only, a_folder] = &folders;
        fs::write(good.path().join("other.json"), "{}").unwrap();
        set_mode(read_only.path(), 0o500).unwrap();
        // (what is there is no file)
        fs::remove_file(a_folder.path().join("recent.json")).unwrap();
        fs::create_dir(a_folder.path().join("recent.json")).unwrap();
    };
    there("rust");
    there("python");
    let cases = [
        ("good", None, false),
        ("good", None, false), // (there no longer)
        ("missing", None, false),
        ("read-only", Some(13), true),
        ("a-folder", Some(21), true),
    ];
    let paths = cases.map(|(what, _, _)| json!(folder("python", what).path().join("recent.json")));
    let theirs = python(FORGET, &scratch.path("python"), &paths).unwrap();
    for ((what, error, stays), theirs) in cases.into_iter().zip(theirs) {
        let dir = folder("rust", what);
        let ours = forget_devices(&dir).map_err(|error| error.raw_os_error().unwrap());
        assert_eq!(ours.err(), error, "{what}");
        assert_eq!(json!(error), theirs, "{what}");
        for whose in ["rust", "python"] {
            let path = folder(whose, what).path().join("recent.json");
            assert_eq!(path.exists(), stays, "{whose}, {what}");
        }
    }
    for whose in ["rust", "python"] {
        assert!(folder(whose, "good").path().join("other.json").exists());
        assert_eq!(recent_devices(&folder(whose, "read-only")).len(), 1);
        // (so that the scratch folder can be removed)
        set_mode(folder(whose, "read-only").path(), 0o700).unwrap();
    }
}
