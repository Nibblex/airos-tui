//! The journal tells what happened, in order (C2; E01-REQ-37, 50 to 52, 79): the line of each
//! request and datagram is in the file before its client can see the outcome, an answer or a close
//! without one, also with every core busy; a start that fails leaves the file as it was; and each
//! request with no answer says why.
//!
//! The fields of an entry are `server.rs`'s and `discovery.rs`'s; a head cut short, which leaves
//! no line, is `control.rs`'s.

mod common;

use std::fs::{File, Permissions};
use std::hint::spin_loop;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{JoinHandle, available_parallelism, spawn};
use std::time::Duration;

use airos_tui_sim::discovery::serve_discovery;
use airos_tui_sim::journal::Journal;
use airos_tui_sim::server::Make;
use airos_tui_sim::shared::Shared;
use common::*;
use serde_json::{Value, json};

/// This suite's port, on addresses that the crate's other suites use with theirs.
const JOURNAL_PORT: i64 = PORT + 10;
/// The pairs of each test of the order under load; and the few of a run whose requests go late
/// (`AIROS_SIM_TEST_LATE`), which would take hours with them all.
const PAIRS: (usize, usize) = (3000, 6);

/// The simulator of `make` at this suite's port, with its journal at `path`.
fn journaled(make: Make<'_>, path: &Path) -> R<(Arc<Shared>, SocketAddr)> {
    start(Make {
        port: JOURNAL_PORT,
        journal: Some(Journal::create(path).map_err(|e| e.to_string())?),
        ..make
    })
}

fn mode(path: &Path) -> R<u32> {
    let file = std::fs::metadata(path).map_err(|e| e.to_string())?;
    Ok(file.permissions().mode() & 0o777)
}

/// Every core busy until this is dropped. One test at a time has them.
struct Busy {
    over: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
    _turn: MutexGuard<'static, ()>,
}

impl Busy {
    fn start() -> R<Busy> {
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let over = Arc::new(AtomicBool::new(false));
        let cores = available_parallelism().map_err(|e| e.to_string())?;
        let threads = (0..cores.get())
            .map(|_| {
                let over = Arc::clone(&over);
                spawn(move || {
                    while !over.load(Ordering::Relaxed) {
                        spin_loop();
                    }
                })
            })
            .collect();
        Ok(Busy {
            over,
            threads,
            _turn: turn,
        })
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// `PAIRS` times with every core busy: `first`, then a request once its outcome is read. `told`
/// is what the line of the `n`th first one says. After every other first one the file is read
/// before the request goes, and the rest of the time after both: so a line that comes late shows,
/// and so do two that come swapped.
fn in_order(
    path: &Path,
    at: &str,
    first: impl Fn(usize) -> R<()>,
    told: impl Fn(usize) -> Value,
) -> R<()> {
    let pairs = if lateness()?.is_none() {
        PAIRS.0
    } else {
        PAIRS.1
    };
    let busy = Busy::start()?;
    let mut journal = Tail::new(path)?;
    let (mut late, mut all) = (0, Vec::new());
    for n in 0..pairs {
        let before = all.len();
        first(n)?;
        if n % 2 == 0 {
            all.extend(journal.new_lines()?);
            late += usize::from(all.len() != before + 1);
        }
        let request = format!("GET /?pair={n} HTTP/1.1\r\n\r\n");
        assert_eq!(answered(at, request.as_bytes())?.status, 200);
        all.extend(journal.new_lines()?);
        late += usize::from(all.len() != before + 2);
    }
    drop(busy);

    let all = read_lines(path)?;
    assert_eq!(all.len(), 2 * pairs, "one line each");
    let swapped = (0..pairs)
        .filter(|&n| {
            let says = |line: &Value, told: &Value| {
                let told = told.as_object().into_iter().flatten();
                told.into_iter().all(|(key, value)| line[key] == *value)
            };
            let request = json!({"kind": "http", "path": "/", "query": [["pair", n.to_string()]]});
            !says(&all[2 * n], &told(n)) || !says(&all[2 * n + 1], &request)
        })
        .count();
    assert_eq!(
        (late, swapped),
        (0, 0),
        "reads that did not find their line, and pairs swapped, of {pairs}"
    );
    let counted = all.iter().zip(1..).all(|(line, seq)| line["seq"] == seq);
    assert!(counted, "`seq` is the order of the lines");
    Ok(())
}

#[test]
fn a_refused_head_comes_before_the_request_that_follows_its_answer() -> R<()> {
    const REFUSED: [(&[u8], u16, &str, &str); 3] = [
        (b"\x16\x03\x01 x y\r\n\r\n", 400, "", ""), // (as an HTTPS probe's, words and all)
        (b"GET /new HTTP/2.0\r\n\r\n", 505, "", ""),
        (b"PUT /put HTTP/1.1\r\n\r\n", 501, "PUT", "/put"),
    ];
    let dir = scratch("refused")?;
    let path = dir.join("journal.jsonl");
    let (_, at) = journaled(make("127.0.0.160"), &path)?;
    let at = at.to_string();
    in_order(
        &path,
        &at,
        |n| {
            let (head, status, _, _) = REFUSED[n % REFUSED.len()];
            assert_eq!(answered(&at, head)?.status, status);
            Ok(())
        },
        |n| {
            let (_, status, method, path) = REFUSED[n % REFUSED.len()];
            json!({"kind": "http", "answered": true, "status": status, "method": method,
                   "path": path})
        },
    )?;
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_datagram_comes_before_the_request_that_follows_its_reply() -> R<()> {
    let dir = scratch("replied")?;
    let path = dir.join("journal.jsonl");
    let bind = "127.0.0.161";
    let (shared, at) = journaled(make(bind), &path)?;
    let responder = serve_discovery(&shared, bind, 0)?;
    let client = UdpSocket::bind((bind, 0)).map_err(|e| e.to_string())?;
    client.connect(responder).map_err(|e| e.to_string())?;
    client
        .set_read_timeout(Some(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let query = |n: usize| [&[1, 0][..], &(n as u32).to_be_bytes()].concat();
    in_order(
        &path,
        &at.to_string(),
        |n| {
            client.send(&query(n)).map_err(|e| e.to_string())?;
            let reply = client.recv(&mut [0; 2048]);
            reply.map(|_| ()).map_err(|e| format!("no reply: {e}"))
        },
        |n| json!({"kind": "udp", "answered": true, "data": hex(&query(n))}),
    )?;
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_simulator_of_its_own() {
    simulator_of_its_own();
}

/// (In a process of its own, as each of them leaves a line on its standard error.)
#[test]
fn a_request_with_no_answer_comes_before_the_one_that_follows_its_close() -> R<()> {
    // a handler that fails before it reads the body, and one after
    const FAILED: [(&str, &str, Option<u32>); 2] = [
        ("/unread", "Content-Length: x", None),
        ("/read", "Cookie: a,b=1\r\nContent-Length: 3", Some(3)),
    ];
    let dir = scratch("unanswered")?;
    let path = dir.join("journal.jsonl");
    let file = path.to_str().ok_or("no path")?;
    let bind = "127.0.0.169";
    let at = format!("{bind}:{JOURNAL_PORT}");
    let mut process = Process::start(&at, &["--bind", bind, "--journal", file], &[])?;
    let said = process.said()?;
    in_order(
        &path,
        &at,
        |n| {
            let (path, headers, _) = FAILED[n % FAILED.len()];
            let request = format!("POST {path}?first={n} HTTP/1.1\r\n{headers}\r\n\r\na=1");
            // (one closed with its body unread is reset: an error instead of the end)
            let answer = exchange(&at, request.as_bytes());
            assert!(answer.map_or(true, |bytes| bytes.is_empty()), "{request:?}");
            Ok(())
        },
        |n| {
            let (path, _, size) = FAILED[n % FAILED.len()];
            json!({"kind": "http", "answered": false, "cause": "failed", "status": null,
                   "path": path, "query": [["first", n.to_string()]], "body_size": size})
        },
    )?;
    drop(process);
    while let Some(line) = said.line()? {
        assert!(line.contains(" failed: "), "{line}");
    }
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_start_that_fails_leaves_the_journal_as_it_was() -> R<()> {
    let dir = scratch("failed-start")?;
    let path = dir.join("journal.jsonl");
    let (bind, free, port) = ("127.0.0.162", "127.0.0.163", JOURNAL_PORT.to_string());
    let (_, at) = journaled(make(bind), &path)?;
    let at = at.to_string();
    answered(&at, b"GET /?a=1 HTTP/1.1\r\n\r\n")?;
    let held = UdpSocket::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let taken = held.local_addr().map_err(|e| e.to_string())?.port();
    let taken = taken.to_string();
    let missing = dir.join("missing");
    let missing = missing.to_str().ok_or("no path")?;

    // the journal of the one that runs, and another file, whose mode shows that it is left alone
    let other = dir.join("other.jsonl");
    std::fs::write(&other, "an old line\n").map_err(|e| e.to_string())?;
    std::fs::set_permissions(&other, Permissions::from_mode(0o640)).map_err(|e| e.to_string())?;
    for (path, private) in [(&path, 0o600), (&other, 0o640)] {
        let before = std::fs::read(path).map_err(|e| e.to_string())?;
        assert!(!before.is_empty());
        let journal = path.to_str().ok_or("no path")?;
        for (ip, flags, code, error) in [
            (bind, &[][..], 1, "Address already in use"),
            (free, &["--discovery", &taken], 1, "Address already in use"),
            (free, &["--sim-passwords", missing], 2, "No such file"),
            // (an interface that does not exist: refused to anybody, root too)
            (
                free,
                &["--announce", "airos-none"],
                2,
                "--announce needs root or CAP_NET_RAW ([Errno ",
            ),
        ] {
            let args = ["--lang", "en", "--bind", ip, "--port", &port];
            let (ended, err) = ended(&[&args[..], &["--journal", journal], flags].concat());
            assert_eq!(ended, code, "{flags:?}: {err}");
            assert!(err.contains(error), "{flags:?}: {err}");
            assert_eq!(std::fs::read(path).unwrap(), before, "{flags:?}");
            assert_eq!(mode(path)?, private, "{flags:?}");
        }
    }
    answered(&at, b"GET /?a=2 HTTP/1.1\r\n\r\n")?;
    let lines = read_lines(&path)?;
    let seen: Vec<_> = lines.iter().map(|l| (&l["seq"], &l["query"])).collect();
    assert_eq!(
        seen,
        [
            (&json!(1), &json!([["a", "1"]])),
            (&json!(2), &json!([["a", "2"]]))
        ]
    );

    // a file that cannot be opened is an error of the command line
    let folder = dir.to_str().ok_or("no path")?;
    let args = ["--lang", "en", "--bind", free, "--port", &port];
    let (code, err) = ended(&[&args[..], &["--journal", folder]].concat());
    let said = format!("--journal: cannot write {folder} (Is a directory (os error 21))");
    assert_eq!(code, 2);
    assert!(err.contains(&said), "{err}");
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_journal_that_cannot_be_emptied_is_an_error_that_names_it() {
    // it opens, and its mode cannot be changed, not even by root (never /dev/null: root's would be)
    const REFUSED: &str = "/proc/self/comm";
    let port = JOURNAL_PORT.to_string();
    let args = ["--lang", "en", "--bind", "127.0.0.170", "--port", &port];
    let (code, err) = ended(&[&args[..], &["--journal", REFUSED]].concat());
    assert_eq!(code, 2, "{err}");
    let said = format!("--journal: cannot write {REFUSED} (Operation not permitted (os error 1))");
    assert!(err.contains(&said), "{err}");
}

#[test]
fn a_journal_emptied_meanwhile_goes_on_from_its_start() -> R<()> {
    let dir = scratch("emptied")?;
    let path = dir.join("journal.jsonl");
    let (_, at) = journaled(make("127.0.0.164"), &path)?;
    let at = at.to_string();
    for (a, seq) in [(1, 1), (2, 2)] {
        answered(&at, format!("GET /?a={a} HTTP/1.1\r\n\r\n").as_bytes())?;
        let lines = read_lines(&path)?; // (which reads from the first byte)
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["seq"], json!(seq));
        assert_eq!(lines[0]["query"], json!([["a", a.to_string()]]));
        std::fs::write(&path, "").map_err(|e| e.to_string())?;
    }
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn each_request_with_no_answer_says_why() -> R<()> {
    let dir = scratch("causes")?;
    let path = dir.join("journal.jsonl");
    let (old, new) = ("127.0.0.165", "127.0.0.166");
    let (shared, at) = journaled(
        Make {
            mgmt_ip: Some(old),
            ..make("127.0.0.1")
        },
        &path,
    )?;
    let at = at.to_string();
    let mut journal = Tail::new(&path)?;
    // the one line of a request that gets no answer, and what says why
    let mut unanswered = |raw: &str| -> R<Value> {
        // (one closed with its body unread is reset: an error instead of the end)
        let answer = exchange(&at, raw.as_bytes());
        assert!(answer.map_or(true, |bytes| bytes.is_empty()), "{raw:?}");
        let lines = journal.new_lines()?;
        assert_eq!(lines.len(), 1, "{raw:?}: {lines:?}");
        let line = &lines[0];
        assert_eq!((&line["form"], &line["files"]), (&json!([]), &json!([])));
        let keys = ["cause", "status", "answered", "body_size", "body_sha256"];
        Ok(keys.iter().map(|key| line[key].clone()).collect())
    };
    let post = |headers: &str| format!("POST /apply.cgi HTTP/1.1\r\n{headers}\r\n\r\napply=yes");

    // a handler that fails: before it reads the body, and after
    assert_eq!(
        unanswered(&post("Content-Length: x"))?,
        json!(["failed", null, false, null, null])
    );
    assert_eq!(
        unanswered(&post("Cookie: a,b=1\r\nContent-Length: 9"))?,
        json!(["failed", null, false, 9, null])
    );
    shared.device().down_until = f64::INFINITY;
    assert_eq!(
        unanswered(&post("Content-Length: 9"))?,
        json!(["restarting", null, false, 9, null])
    );
    assert_eq!(
        unanswered("GET / HTTP/1.1\r\n\r\n")?,
        json!(["restarting", null, false, null, null])
    );
    {
        let mut dev = shared.device();
        dev.down_until = 0.0;
        let key = dev.running.iter().find(|(_, value)| *value == old);
        let key = key.map(|(key, _)| key.clone()).ok_or("no address")?;
        dev.running.insert(key, new.to_owned());
    }
    assert_eq!(
        unanswered(&post("Content-Length: 9"))?,
        json!(["moved", null, false, 9, null])
    );
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_journal_that_is_no_regular_file_is_written_all_the_same() -> R<()> {
    let dir = scratch("fifo")?;
    let path = dir.join("journal.fifo");
    let made = Command::new("mkfifo").arg(&path).status();
    assert!(made.map_err(|e| e.to_string())?.success());
    let reading = path.clone();
    let reader = spawn(move || {
        let mut line = String::new();
        let file = File::open(reading).map_err(|e| e.to_string())?;
        let read = BufReader::new(file).read_line(&mut line);
        read.map(|_| line).map_err(|e| e.to_string())
    });
    let (_, at) = journaled(make("127.0.0.168"), &path)?;
    answered(&at.to_string(), b"GET /fifo HTTP/1.1\r\n\r\n")?;
    let line = reader.join().map_err(|_| "the reader panicked")??;
    let line: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    assert_eq!((&line["seq"], &line["path"]), (&json!(1), &json!("/fifo")));
    assert_eq!(mode(&path)?, 0o600);
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}

#[test]
fn a_refused_head_is_an_answered_entry_with_what_was_read_of_it() -> R<()> {
    let dir = scratch("heads")?;
    let path = dir.join("journal.jsonl");
    let (_, at) = journaled(make("127.0.0.167"), &path)?;
    let at = at.to_string();
    let mut journal = Tail::new(&path)?;
    let long = format!("GET /{} HTTP/1.1\r\n\r\n", "x".repeat(65_536));
    let many = format!("GET /a?b=1 HTTP/1.1\r\n{}\r\n", "H: 1\r\n".repeat(101));
    for (raw, status, method, path, query, headers) in [
        (
            "GET /a?b=1 HTTP/x\r\nH: 1\r\n\r\n",
            400,
            "",
            "",
            json!([]),
            json!([]),
        ),
        (
            "GET /a?b=1 HTTP/2.0\r\nH: 1\r\n\r\n",
            505,
            "",
            "",
            json!([]),
            json!([]),
        ),
        (&long, 414, "", "", json!([]), json!([])),
        (&many, 431, "GET", "/a", json!([["b", "1"]]), json!([])),
        (
            "PUT /a?b=1 HTTP/1.1\r\nH: 1\r\nContent-Length: 2\r\n\r\nab",
            501,
            "PUT",
            "/a",
            json!([["b", "1"]]),
            json!([["H", "1"], ["Content-Length", "2"]]),
        ),
    ] {
        // (some of them are closed with bytes left to read, and then the answer may be lost)
        let answer = answered(&at, raw.as_bytes());
        assert!(answer.is_err() || answer.is_ok_and(|reply| reply.status == status));
        let lines = journal.new_lines()?;
        assert_eq!(lines.len(), 1, "{status}: {lines:?}");
        let line = &lines[0];
        let expected = json!({"method": method, "path": path, "query": query, "headers": headers,
                              "form": [], "files": [], "body_size": 0, "body_sha256": null,
                              "answered": true, "status": status, "cause": null});
        for (key, value) in expected.as_object().ok_or("no entry")? {
            assert_eq!(&line[key], value, "{status}: {key}");
        }
    }
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}
