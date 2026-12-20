//! `debug.log` is the Python's (E02-REQ-30 to 30.4; INV-4, INV-5): the same text for the same
//! exchanges, compared with the repository's `airos_tui/core/debuglog.py`, with no secret in it;
//! and its limit, a disk that is full, and several threads at once. Every secret here is made up.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use airos_tui_io::debug::{self, DEBUG_MAX, DebugLog, Exchange, Outcome};
use airos_tui_testing::Scratch;
use common::{R, data_dir, python};
use serde_json::{Value, json};

/// Writes each exchange of its input in its debug.log, as the client of the device does: the
/// request's headers in a dict, the answer's in an HTTPMessage.
const DEBUG: &str = r#"
from http.client import HTTPMessage
from airos_tui.core import debuglog
debuglog.start_debug()
for x in lines():
    answer = None if x["headers_back"] is None else HTTPMessage()
    for name, value in x["headers_back"] or []:
        answer[name] = value
    debuglog.debug_request(
        x["method"], x["url"], dict(x["headers"]), bytes(x["body"]), x["seconds"],
        status=x["status"], resp_headers=answer, data=bytes(x["data"]), error=x["error"],
        size=x["size"])
say(debuglog.debugging())
debuglog.stop_debug()
"#;

const NOW: &str = "
import time
say(time.strftime('%Y-%m-%d %H:%M:%S'))
";

/// An exchange of the tests: what `Exchange` borrows.
#[derive(Default)]
struct Case {
    method: &'static str,
    url: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    seconds: f64,
    status: u16,
    headers_back: Vec<(String, String)>,
    data: Vec<u8>,
    size: Option<u64>,
    error: Option<String>,
}

impl Case {
    fn exchange(&self) -> Exchange<'_> {
        let answer = Outcome::Answer {
            status: self.status,
            headers: &self.headers_back,
            data: &self.data,
            size: self.size,
        };
        Exchange {
            method: self.method,
            url: &self.url,
            headers: &self.headers,
            body: &self.body,
            seconds: self.seconds,
            outcome: self.error.as_deref().map_or(answer, Outcome::Failed),
        }
    }

    fn json(&self) -> Value {
        let failed = self.error.is_some();
        json!({
            "method": self.method, "url": self.url, "headers": self.headers, "body": self.body,
            "seconds": self.seconds, "status": (!failed).then_some(self.status),
            "headers_back": (!failed).then_some(&self.headers_back), "data": self.data,
            "size": self.size, "error": self.error,
        })
    }
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(k, v): &(&str, &str)| ((*k).to_owned(), (*v).to_owned());
    items.iter().map(owned).collect()
}

/// `text`, if its digits are where `shape` has zeros, and the rest is as in it.
fn has_shape(text: &str, shape: &str) -> bool {
    let zeros = |c: char| if c.is_ascii_digit() { '0' } else { c };
    text.chars().map(zeros).eq(shape.chars())
}

/// The log without its times: the date of its first line, and the hour of each exchange.
fn masked(log: &str) -> R<String> {
    const START: &str = "airos-tui --debug, ";
    let rest = log.strip_prefix(START).ok_or("no first line")?;
    let (date, rest) = rest.split_at_checked(19).ok_or("no date")?;
    if !has_shape(date, "0000-00-00 00:00:00") {
        return Err(format!("no date: {date}"));
    }
    let line = |line: &str| match line.split_at_checked(13) {
        Some((time, rest)) if has_shape(time, "00:00:00.000 ") => format!("(time) {rest}"),
        _ => line.to_owned(),
    };
    let lines: Vec<String> = rest.split('\n').map(line).collect();
    Ok(format!("{START}(date){}", lines.join("\n")))
}

/// Somewhere to write that the test reads: it takes a few bytes a time, as a file may.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Shared {
    fn text(&self) -> R<String> {
        let bytes = self.0.lock().map_err(|e| e.to_string())?;
        String::from_utf8(bytes.clone()).map_err(|e| e.to_string())
    }
}

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // (a long text in one piece: 20 MB of them would take too long)
        let taken = if bytes.len() > 4096 {
            bytes.len()
        } else {
            bytes.len().min(7)
        };
        let mut kept = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        kept.extend_from_slice(&bytes[..taken]);
        drop(kept);
        std::thread::yield_now();
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_log_is_the_pythons_without_its_secrets() {
    const FORM: &str = "application/x-www-form-urlencoded";
    let long = "línea <b>1</b>\r\nuno\n\ndos\n".repeat(40);
    let cases = [
        Case {
            method: "POST",
            url: "https://10.0.0.1/api/auth".into(),
            headers: pairs(&[
                ("User-Agent", "airos-tui/0"),
                ("Content-Type", FORM),
                ("Cookie", "AIROS_0418D6AABBCC=made-up-1; ok=made-up-2"),
                ("X-CSRF-ID", "made-up-3"),
            ]),
            body: b"username=ubnt&password=made-up-4%21&uri=%2Findex.cgi&empty=".into(),
            seconds: 0.125,
            status: 200,
            headers_back: pairs(&[
                ("Content-Type", "application/json"),
                (
                    "Set-Cookie",
                    "AIROS_0418D6AABBCC=made-up-5; Path=/; HttpOnly",
                ),
                ("set-cookie", "other=made-up-6; Max-Age=5"),
                ("X-CSRF-ID", "made-up-7"),
            ]),
            data: r#"{"user": "ubnt", "password": "made-up-8", "nombre": "señal"}"#.into(),
            ..Case::default()
        },
        Case {
            method: "GET",
            url: "https://10.0.0.1/status.cgi?token=made-up-9&_=5".into(),
            headers: pairs(&[("Accept", "*/*")]),
            seconds: 12.004,
            error: Some("timed out".into()),
            ..Case::default()
        },
        // Past 600 chars, of several lines; its type in another case, and given twice.
        Case {
            method: "GET",
            url: "http://10.0.0.1/".into(),
            seconds: 2.675,
            status: 200,
            headers_back: pairs(&[("CONTENT-TYPE", "text/html"), ("Content-Type", "image/png")]),
            data: long.into(),
            ..Case::default()
        },
        // Exactly 600 chars, not bytes: whole.
        Case {
            method: "GET",
            url: "http://10.0.0.1/600".into(),
            status: 200,
            data: "ñ".repeat(600).into(),
            ..Case::default()
        },
        // The configuration, with lines that hold a secret and a hash.
        Case {
            method: "GET",
            url: "http://10.0.0.1/getcfg.cgi".into(),
            status: 200,
            headers_back: pairs(&[("Content-type", "text/plain")]),
            data: b"users.1.name=ubnt\nusers.1.password=$1$made$up10\n\
                    aaa.1.wpa.psk=made-up-11\nnote=$6$made$up12\n"
                .into(),
            ..Case::default()
        },
        // Binary: by its type, by what it holds, and one that was saved to a file.
        Case {
            method: "GET",
            url: "http://10.0.0.1/support.cgi".into(),
            status: 200,
            headers_back: pairs(&[("Content-Type", "application/octet-stream")]),
            data: vec![0x1f, 0x8b, 0, 0xff],
            ..Case::default()
        },
        Case {
            method: "POST",
            url: "http://10.0.0.1/binary".into(),
            body: vec![b'a', 0, b'b'],
            status: 200,
            data: vec![0xff, 0xfe, b'x'],
            size: Some(7_654_321),
            ..Case::default()
        },
        // An uploaded file.
        Case {
            method: "POST",
            url: "http://10.0.0.1/system.cgi".into(),
            headers: pairs(&[("Content-Type", "multipart/form-data; boundary=x")]),
            body: b"--x\r\nmade-up-13\r\n--x--".into(),
            status: 302,
            headers_back: pairs(&[("Location", "/login.cgi?key=x")]),
            ..Case::default()
        },
        // The request's type is looked up in its case: this form is shown as it was sent.
        Case {
            method: "POST",
            url: "http://10.0.0.1/lower".into(),
            headers: pairs(&[("content-type", FORM)]),
            body: b"a=%41&password=made-up-14".into(),
            status: 500,
            ..Case::default()
        },
        // What a terminal obeys, in each line that it may reach: a header of several lines too.
        Case {
            method: "GET",
            url: "http://10.0.0.1/\u{1b}[2J".into(),
            headers: pairs(&[("X-Odd", "a\u{1b}[0mb\tc")]),
            status: 200,
            headers_back: pairs(&[
                ("Content-Type", "text/plain"),
                ("X-Folded", "one\r\n two\u{9b}1m\u{7f}"),
            ]),
            data: "uno\r\ndos\t\u{9b}2J\u{85}tres\n".into(),
            ..Case::default()
        },
        Case {
            method: "GET",
            url: "http://10.0.0.1/odd".into(),
            error: Some("BadStatusLine: SSH\u{1b}]0;x\u{7}\r\n".into()),
            ..Case::default()
        },
        // A form with nothing to show.
        Case {
            method: "POST",
            url: "http://10.0.0.1/nothing".into(),
            headers: pairs(&[("Content-Type", FORM)]),
            body: b"&".into(),
            status: 204,
            ..Case::default()
        },
    ];
    let scratch = Scratch::new("log").unwrap();
    let (ours, theirs) = (scratch.path("rust"), scratch.path("python"));

    // (the program's own log, which no other test opens)
    assert!(!debug::debugging());
    debug::request(&cases[0].exchange()); // (off: it goes nowhere)
    let path = debug::start(&data_dir(&ours)).unwrap();
    assert!(debug::debugging());
    for case in &cases {
        debug::request(&case.exchange());
    }
    debug::stop();
    assert!(!debug::debugging());
    debug::request(&cases[0].exchange());

    let inputs: Vec<Value> = cases.iter().map(Case::json).collect();
    assert_eq!(python(DEBUG, &theirs, &inputs).unwrap(), [json!(true)]);
    assert_eq!(path, data_dir(&ours).path().join("debug.log"));
    let log = fs::read_to_string(path).unwrap();
    let expected = fs::read_to_string(data_dir(&theirs).path().join("debug.log")).unwrap();
    assert_eq!(masked(&log).unwrap(), masked(&expected).unwrap());

    assert!(!log.contains("made"), "a secret: {log}");
    for shown in [
        "username=ubnt&password=***&uri=/index.cgi&empty=",
        "  > Cookie: AIROS_0418D6AABBCC=***; ok=***\n",
        "  < Set-Cookie: AIROS_0418D6AABBCC=***; Path=/; HttpOnly\n",
        r#"  < {"user": "ubnt", "password": "***", "nombre": "señal"}"#,
        " GET https://10.0.0.1/status.cgi?token=***&_=5 → timed out (12.00 s)\n  > Accept: */*\n\n",
        " characters)\n\n",
        "  < <4 bytes (application/octet-stream): not shown>\n",
        " → 200 (0.00 s, 7654321 bytes)\n",
        " GET http://10.0.0.1/ [2J → 200 (",
        "  > X-Odd: a [0mb\tc\n",
        "  < X-Folded: one   two 1m \n",
        "  < uno \n  < dos\t 2J tres\n",
        " → BadStatusLine: SSH ]0;x    (0.00 s)\n",
    ] {
        assert!(log.contains(shown), "{shown:?} is not in {log}");
    }
}

/// Each control character, but the tab, is a space in the log, and no other is: every one of C0, DEL
/// and C1, and those beside them, as the Python writes them.
#[test]
fn control_characters_are_spaces_in_the_log() {
    const CONTROLS: &str = "
from airos_tui.core import debuglog
say([n for n in range(0x110000) if debuglog._CONTROLS.sub(' ', chr(n)) != chr(n)])
";
    let scratch = Scratch::new("controls").unwrap();
    let theirs = python(CONTROLS, &scratch.path("python"), &[]).unwrap();
    let (kept, log) = (Shared::default(), DebugLog::new());
    log.start_on(kept.clone());
    let all = || (0..0x300).filter_map(char::from_u32);
    let error: String = all().map(|c| format!("a{c}b")).collect();
    let case = Case {
        method: "GET",
        url: "http://10.0.0.1/".into(),
        error: Some(error),
        ..Case::default()
    };
    log.request(&case.exchange());
    let text = kept.text().unwrap();
    let (_, shown) = text.split_once(" → ").unwrap();
    let mut spaces = Vec::new();
    let mut rest = shown;
    for c in all() {
        let mut came = rest.chars();
        let three = [came.next(), came.next(), came.next()];
        rest = came.as_str();
        let is = |middle| three == [Some('a'), Some(middle), Some('b')];
        if c != ' ' && is(' ') {
            spaces.push(u32::from(c));
        } else {
            assert!(is(c), "U+{:04X}: {three:?}", u32::from(c));
        }
    }
    assert_eq!([json!(spaces)], theirs[..]);
    assert_eq!(spaces.len(), 64, "{spaces:?}");
}

#[test]
fn its_time_is_the_computers_local_time() {
    let scratch = Scratch::new("time").unwrap();
    let now = || python(NOW, &scratch.path("python"), &[]).unwrap().remove(0);
    let (kept, log) = (Shared::default(), DebugLog::new());
    let before = now();
    log.start_on(kept.clone());
    let after = now();
    let text = kept.text().unwrap();
    let time = text.strip_prefix("airos-tui --debug, ").unwrap();
    let time = &time[..19];
    let (before, after) = (before.as_str().unwrap(), after.as_str().unwrap());
    assert!(before <= time && time <= after, "{before} {time} {after}");
}

/// The last entry that fits takes the file to its limit, counted in chars, as the Python counts.
#[test]
fn at_20_mb_it_says_that_the_rest_is_not_saved() {
    let (kept, log) = (Shared::default(), DebugLog::new());
    let failed = |error: String| Case {
        method: "GET",
        url: "http://10.0.0.1/".into(),
        error: Some(error),
        ..Case::default()
    };
    let length = |text: &str| text.chars().count();
    log.start_on(kept.clone());
    let first = length(&kept.text().unwrap());
    log.request(&failed(String::new()).exchange());
    let written = length(&kept.text().unwrap());
    let error = "é".repeat(DEBUG_MAX - written - (written - first));
    log.request(&failed(error).exchange());
    let full = kept.text().unwrap();
    assert_eq!(length(&full), DEBUG_MAX);
    assert!(log.debugging());

    for _ in 0..2 {
        log.request(&failed("one more".into()).exchange());
        assert!(!log.debugging());
        let text = kept.text().unwrap();
        let more = text.strip_prefix(&full);
        assert_eq!(
            more,
            Some("(the file reached 20 MB: the rest is not saved)\n")
        );
    }
}

/// A disk with room for some bytes, and how many times it was written to after them.
struct Disk {
    room: usize,
    refused: Arc<Mutex<usize>>,
}

impl Write for Disk {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.room == 0 {
            let mut refused = self.refused.lock().map_err(|_| io::ErrorKind::Other)?;
            *refused += 1;
            return Err(io::ErrorKind::StorageFull.into());
        }
        let taken = bytes.len().min(self.room);
        self.room -= taken;
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn on_a_full_disk_it_goes_on_as_without_debug() {
    let case = Case {
        method: "GET",
        url: "http://10.0.0.1/".into(),
        status: 200,
        ..Case::default()
    };
    // (full from the start, and in the middle of the first exchange)
    for (room, starts) in [(0, false), (110, true)] {
        let refused = Arc::new(Mutex::new(0));
        let log = DebugLog::new();
        log.start_on(Disk {
            room,
            refused: refused.clone(),
        });
        assert_eq!(log.debugging(), starts, "room for {room} bytes");
        for _ in 0..3 {
            log.request(&case.exchange());
            assert!(!log.debugging());
        }
        assert_eq!(*refused.lock().unwrap(), 1, "it is not tried again");
    }
}

#[test]
fn each_entry_is_whole_when_eight_threads_write() {
    const THREADS: usize = 8;
    const EACH: usize = 25;
    let (kept, log) = (Shared::default(), DebugLog::new());
    log.start_on(kept.clone());
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let log = &log;
            scope.spawn(move || {
                for n in 0..EACH {
                    let case = Case {
                        method: "GET",
                        url: format!("http://10.0.0.1/{thread}/{n}"),
                        headers: pairs(&[("Accept", "*/*")]),
                        status: 200,
                        data: format!("{thread}/{n} a\n{thread}/{n} b").into(),
                        ..Case::default()
                    };
                    log.request(&case.exchange());
                }
            });
        }
    });
    let text = masked(&kept.text().unwrap()).unwrap();
    let mut entries: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in text.split_terminator("\n\n").skip(1) {
        *entries.entry(entry).or_default() += 1;
    }
    assert_eq!(entries.len(), THREADS * EACH, "{text}");
    for thread in 0..THREADS {
        for n in 0..EACH {
            let (id, size) = (
                format!("{thread}/{n}"),
                format!("{thread}/{n} a\n").len() * 2,
            );
            let entry = format!(
                "(time) GET http://10.0.0.1/{id} → 200 (0.00 s, {} bytes)\n  > Accept: */*\n  < \
                 {id} a\n  < {id} b",
                size - 1
            );
            assert_eq!(entries.get(entry.as_str()), Some(&1), "{entry}");
        }
    }
}
