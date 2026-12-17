//! E02-REQ-10.2: the recording, which `diff` holds the port to, has each kind of secret that the
//! module hides, with made-up values, and each odd name beside one. What is hidden here is written
//! by hand, so a recording that showed a secret would fail too.

use std::collections::HashMap;

use airos_tui_core_debuglog::port::debuglog::{self, DEBUG_BODY, HIDDEN};
use serde_json::{Value, json};

/// What the Python answered to each call, by the call's text.
fn recording() -> HashMap<String, Value> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("cases.jsonl");
    let text = std::fs::read_to_string(file).expect("the recording");
    let cases = text.lines().map(|line| {
        let case: Value = serde_json::from_str(line).expect("a case");
        (
            json!([case["fn"], case["args"]]).to_string(),
            case["ok"].clone(),
        )
    });
    cases.collect()
}

#[test]
fn the_recording_has_each_kind_of_secret() {
    const FORM: &str = "application/x-www-form-urlencoded";
    let kinds = [
        (
            "a line of the configuration",
            json!([
                "hide_secrets",
                ["users.1.name=ubnt\nusers.1.password=made-up-1\nwireless.1.ssid=made-up-2"]
            ]),
            json!("users.1.name=ubnt\nusers.1.password=***\nwireless.1.ssid=made-up-2"),
        ),
        (
            "JSON",
            json!([
                "hide_secrets",
                [r#"{"username": "ubnt", "password": "made-up-1", "psk" : 12345678, "n": 1}"#]
            ]),
            json!(r#"{"username": "ubnt", "password": "***", "psk" : "***", "n": 1}"#),
        ),
        (
            "a form",
            json!(["hide_secrets", ["username=ubnt&password=made-up-1&uri=/"]]),
            json!("username=ubnt&password=***&uri=/"),
        ),
        (
            "a query",
            json!(["hide_secrets", ["/status.cgi?token=made-up-1&_=5"]]),
            json!("/status.cgi?token=***&_=5"),
        ),
        (
            "a hash",
            json!([
                "hide_secrets",
                ["ubnt:$1$madeup12$madeupmadeupmadeup1234:0:0"]
            ]),
            json!("ubnt:***:0:0"),
        ),
        (
            "a cookie",
            json!([
                "_headers",
                [[
                    ["Cookie", "AIROS_0418D6AABBCC=madeup1; ok=1"],
                    ["Set-Cookie", "AIROS_0418D6AABBCC=madeup1; Path=/; HttpOnly"]
                ]]
            ]),
            json!([
                "Cookie: AIROS_0418D6AABBCC=***; ok=***",
                "Set-Cookie: AIROS_0418D6AABBCC=***; Path=/; HttpOnly"
            ]),
        ),
        (
            "the session's token",
            json!(["_headers", [[["X-CSRF-ID", "madeup1"], ["Accept", "*/*"]]]]),
            json!(["X-CSRF-ID: ***", "Accept: */*"]),
        ),
        (
            "Authorization",
            json!(["_headers", [[["Authorization", "Basic madeup1"]]]]),
            json!(["Authorization: ***"]),
        ),
        (
            "a form that is sent",
            json!([
                "_body",
                ["username=ubnt&password=made%2Dup+1&uri=%2F", FORM]
            ]),
            json!("username=ubnt&password=***&uri=/"),
        ),
        (
            "an uploaded file",
            json!([
                "_body",
                [
                    "--xx\r\nname=\"cfgfile\"\r\n\r\nradio.1.status=enabled\r\n--xx--",
                    "multipart/form-data; boundary=xx"
                ]
            ]),
            json!("<54 bytes, a form with a file: not shown>"),
        ),
        (
            "a file that comes",
            json!(["_body", [{"$bytes": [31, 139, 8, 0, 0]}, "application/octet-stream"]]),
            json!("<5 bytes (application/octet-stream): not shown>"),
        ),
    ];
    let recording = recording();
    for (kind, call, shown) in kinds {
        assert_eq!(recording.get(&call.to_string()), Some(&shown), "{kind}");
    }
}

/// Hidden, if the odd character is one of a name's for Python.
#[test]
fn the_recording_has_odd_names_beside_a_secret() {
    let recording = recording();
    for (name, hidden) in [
        ("ñpassword", true),
        ("ſpass", true),
        ("ſecret", true),
        ("to\u{212a}en", true),
        ("commUNıTY", true),
        ("commun\u{130}ty", true),
        ("cfgfıle", true),
        // A combining mark, and U+0345, which is an iota in any case.
        ("pass\u{301}word", false),
        ("\u{301}password", false),
        ("password\u{301}", false),
        ("password\u{345}", false),
        // What the `regex` crate's `\w` does not take.
        ("password²", true),
        ("①psk", true),
        ("৴key", true),
        // Letters and digits of Unicode 17.
        ("\u{a7ce}key", true),
        ("\u{10940}key", true),
        ("key\u{323b0}", true),
        ("\u{11de0}key", true),
        ("😀key", false),
    ] {
        let text = format!("{name}=made-up-1");
        let shown = if hidden {
            format!("{name}={HIDDEN}")
        } else {
            text.clone()
        };
        let recorded = recording.get(&json!(["hide_secrets", [text]]).to_string());
        assert_eq!(recorded, Some(&json!(shown)), "{name}");
        assert_eq!(debuglog::hide_secrets(&text), shown, "{name}");
    }
}

/// As `airos-tui-io` calls it.
#[test]
fn a_long_body_is_cut_at_its_characters() {
    let headers = debuglog::headers([("Host", "192.0.2.1"), ("Cookie", "AIROS_X=madeup1")]);
    assert_eq!(headers, ["Host: 192.0.2.1", "Cookie: AIROS_X=***"]);

    let text = "ñ".repeat(DEBUG_BODY);
    assert_eq!(debuglog::body(text.as_bytes(), "text/plain"), text);
    let longer = format!("{text}password=x");
    // (counted once the secret is hidden)
    let shown = format!("{text}… (612 characters)");
    assert_eq!(debuglog::body(longer.as_bytes(), ""), shown);
    assert_eq!(debuglog::body(b"", "text/plain"), "");
}
