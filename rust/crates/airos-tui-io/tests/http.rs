//! One request and its answer are Python's `http.client`'s (E02-REQ-20.1, 21 to 22.1): what it
//! makes of each answer, whole, cut or no HTTP at all, with a limit and without; which failure is
//! which; how long it waits; and the name of a host that is not ASCII. The live tests compare with the repository's
//! `AirOS._raw` and, with a limit, with its active search's `_get`.

mod common;

use std::io::Read as _;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use airos_tui_io::airos::{AirOS, Call};
use airos_tui_io::error::{Error, Transport};
use airos_tui_io::http::{self, Answer, BodyLimit, Failure, Method, Request};
use airos_tui_io::idna;
use airos_tui_testing::{Scratch, left_out};
use common::{Front, R, Web, get, ip, little_by_little, outside, python};
use serde_json::{Value, json};

/// Its limit in the Python (`_get`).
const LIMIT: usize = 65536;

/// What came of a request, as the Python script below tells it.
fn told(result: Result<Answer, Failure>) -> Value {
    match result {
        Ok(answer) => json!([answer.status, answer.headers, answer.body]),
        Err(failure) => {
            assert!(
                matches!(failure.error, Transport::BadAnswer(_)),
                "{failure:?}"
            );
            json!([failure.reason])
        }
    }
}

/// The limit of `AirOS` (AD-61).
const LARGEST: usize = 16 << 20;

/// Asks for each path twice: as `AirOS` does, and as the active search, with a limit.
const ASK: &str = r#"
from airos_tui.device import client, discovery
def told(ask, why):
    try:
        status, headers, body = ask()
    except Exception as e:
        return [repr(why(e))]
    return [status, headers.items(), list(body)]
say(sys.version_info[:3] == (3, 15, 3))
for ip, port, path in lines():
    dev = client.AirOS(f"http://{ip}:{port}", "u", "p", timeout=30)
    say([told(lambda: dev._raw("GET", path), lambda e: e.__cause__),
         told(lambda: discovery._get(ip, port, "http", path, None), lambda e: e)])
"#;

/// The answers that a web may give. Those with `true` are read in another way by some other Python,
/// older, patched by its distribution or newer, so they are compared only on exactly 3.15.3, the one
/// that the program follows, which CI has.
fn answers() -> Vec<(&'static str, bool, Vec<u8>)> {
    let ok = |rest: &[u8]| [b"HTTP/1.1 200 OK\r\n", rest].concat();
    let chunked = |rest: &[u8]| ok(&[b"Transfer-Encoding: chunked\r\n\r\n", rest].concat());
    let headers = |n: usize| {
        let lines: String = (0..n).map(|i| format!("H{i}: x\r\n")).collect();
        ok(format!("{lines}\r\nhi").as_bytes())
    };
    let repeated = |line: &str, n: usize, rest: &str| (line.repeat(n) + rest).into_bytes();
    let hello = b"Content-Length: 2\r\n\r\nok";
    let same = |name, answer: &[u8]| (name, false, answer.to_vec());
    let only_there = |name, answer: &[u8]| (name, true, answer.to_vec());
    vec![
        // What is no HTTP, and odd status lines.
        same("empty", b""),
        same("garbage", b"garbage\r\n\r\n"),
        same("ssh", b"SSH-2.0-dropbear\r\n"),
        same("only status", b"HTTP/1.1 200 OK\r\n"),
        same("no status", b"HTTP/1.1\r\n\r\n"),
        same("no reason", b"HTTP/1.1 200\r\n\r\nhi"),
        same("cut status", b"HTTP/1.1 200"),
        same("http09", b"HTTP/0.9 200 OK\r\n\r\nhi"),
        same("http10", b"HTTP/1.0 200 OK\r\n\r\nhi"),
        same("http12", b"HTTP/1.2 200 OK\r\n\r\nhi"),
        same("http2", b"HTTP/2.0 200 OK\r\n\r\nhi"),
        same("lower http", b"http/1.1 200 OK\r\n\r\nhi"),
        same("lf only", b"HTTP/1.1 200 OK\nA: b\nContent-Length: 2\n\nhi"),
        same("status 99", b"HTTP/1.1 99 X\r\n\r\n"),
        same("status 1000", b"HTTP/1.1 1000 X\r\n\r\n"),
        same("status -200", b"HTTP/1.1 -200 X\r\n\r\n"),
        same("status +200", b"HTTP/1.1 +200 X\r\n\r\nhi"),
        same("status 2_00", b"HTTP/1.1 2_00 X\r\n\r\nhi"),
        same("status abc", b"HTTP/1.1 abc X\r\n\r\n"),
        same("status spaces", b"HTTP/1.1   200   Fine  \r\n\r\nhi"),
        same("status odd spaces", b"HTTP/1.1\x1c200\xa0Fine\r\n\r\nhi"),
        same("quotes", b"it's \"garbage\" \\ \xe1\x80\xff\t\r\n"),
        same("long status", &repeated("x", LIMIT + 10, "\r\n\r\n")),
        same("leading crlf", &[b"\r\n", &ok(hello)[..]].concat()),
        same(
            "100 then 200",
            &[b"HTTP/1.1 100 Continue\r\nX: y\r\n\r\n", &ok(hello)[..]].concat(),
        ),
        same(
            "103 then 200",
            &[b"HTTP/1.1 103 Early\r\nX: y\r\n\r\n", &ok(hello)[..]].concat(),
        ),
        only_there("only 100", &repeated("HTTP/1.1 100 C\r\n\r\n", 101, "")),
        // Its headers.
        same("no colon", &ok(b"A: b\r\nnocolon\r\nC: d\r\n\r\nhi")),
        same("space before colon", &ok(b"A : b\r\nC: d\r\n\r\nhi")),
        same("folded", &ok(b"A: b\r\n  c\r\n\td\r\nC: d\r\n\r\nhi")),
        same("first folded", &ok(b" x\r\nC: d\r\n\r\nhi")),
        only_there("folded from its start", &ok(b"A:\r\n b\r\nC: d\r\n\r\nhi")),
        same(
            "folded with no name",
            &ok(b"A: b\r\n: c\r\n d\r\nC: d\r\n\r\nhi"),
        ),
        same("latin1", &ok(b"A: \xe1\x80\xff\r\n\r\nhi")),
        same("latin1 name", &ok(b"\xe1: b\r\nC: d\r\n\r\nhi")),
        same("empty name", &ok(b": b\r\nC: d\r\n\r\nhi")),
        same("name with space", &ok(b"A b: c\r\nD: e\r\n\r\nhi")),
        same("name non-token", &ok(b"A(b): c\r\nD: e\r\n\r\nhi")),
        same(
            "from",
            &ok(b"From me\r\nA: b\r\nFrom: c\r\nFrom x: d\r\n e\r\nC: d\r\n\r\nhi"),
        ),
        same("tabs", &ok(b"A:\tb\t\r\n\r\nhi")),
        same("nul in value", &ok(b"A: b\x00c\r\nD: e\r\n\r\nhi")),
        same("bare cr", &ok(b"A: b\rc\r\nD: e\r\n\r\nhi")),
        same("bare cr, a header", &ok(b"A: b\rc: d\r\r\nD: e\r\n\r\nhi")),
        same("cut header", &ok(b"A: b\r\nC: d")),
        only_there("100 headers", &headers(100)),
        same("99 headers", &headers(99)),
        same("101 headers", &headers(101)),
        same("long line", &ok(&repeated("x", LIMIT + 64, "\r\n\r\nhi"))),
        same(
            "64k line",
            &ok(&[b"A: ", &repeated("x", LIMIT - 5, "\r\n\r\nhi")[..]].concat()),
        ),
        same(
            "cookies",
            &ok(b"Set-Cookie: a=1; Path=/\r\nset-cookie: b = 2 ;x\r\n\r\n"),
        ),
        // Its body: by length.
        same("by length", &ok(hello)),
        same("long body", &ok(b"Content-Length: 2\r\n\r\nhi there")),
        same("cut body", &ok(b"Content-Length: 10\r\n\r\nhi")),
        same("no body", &ok(b"Content-Length: 10\r\n\r\n")),
        same("bad length", &ok(b"Content-Length: x\r\n\r\nhi")),
        same("negative length", &ok(b"Content-Length: -2\r\n\r\nhi")),
        only_there("plus length", &ok(b"Content-Length: +2\r\n\r\nhi there")),
        only_there(
            "two lengths",
            &ok(b"Content-Length: 2\r\nContent-Length: 4\r\n\r\nhi there"),
        ),
        same("spaced length", &ok(b"Content-Length:  2 \r\n\r\nhi there")),
        same("empty length", &ok(b"Content-Length:\r\n\r\nhi")),
        same("204", b"HTTP/1.1 204 No\r\nContent-Length: 2\r\n\r\nhi"),
        same("304", b"HTTP/1.1 304 No\r\n\r\nhi"),
        same(
            "204 chunked",
            b"HTTP/1.1 204 No\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nhi\r\n0\r\n",
        ),
        // In chunks.
        same(
            "chunked",
            &chunked(b"2\r\nhi\r\n3;x=y\r\n yo\r\n0\r\nT: r\r\n\r\n"),
        ),
        same("chunked lf", &chunked(b"2\nhi\r\nA\n0123456789\r\n0\n\n")),
        same(
            "Chunked+length",
            &ok(b"Transfer-Encoding: Chunked\r\nContent-Length: 1\r\n\r\n2\r\nhi\r\n0\r\n\r\n"),
        ),
        same(
            "gzip, chunked",
            &ok(b"Transfer-Encoding: gzip, chunked\r\n\r\n2\r\nhi\r\n0\r\n\r\n"),
        ),
        same("chunk cut", &chunked(b"5\r\nhi")),
        same("second chunk cut", &chunked(b"2\r\nhi\r\n5\r\nhi")),
        same("no last chunk", &chunked(b"2\r\nhi\r\n")),
        same("no line after its chunk", &chunked(b"2\r\nhi")),
        same("no end line", &chunked(b"2\r\nhi\r\n0\r\n")),
        same("no line at all", &chunked(b"2\r\nhi\r\n0")),
        same(
            "bad chunk size",
            &chunked(b"2\r\nhi\r\nzz\r\nhi\r\n0\r\n\r\n"),
        ),
        same("bad chunk end", &chunked(b"2\r\nhiXX0\r\n\r\n")),
        same(
            "long chunk size",
            &chunked(&repeated("0", LIMIT + 1, "\r\n")),
        ),
        same(
            "long trailer",
            &chunked(
                &repeated("x", LIMIT + 1, "\r\n")
                    .splice(0..0, *b"0\r\n")
                    .collect::<Vec<u8>>(),
            ),
        ),
        same(
            "100 trailers",
            &chunked(&[b"1\r\na\r\n0\r\n", &repeated("T: r\r\n", 100, "\r\n")[..]].concat()),
        ),
        only_there(
            "101 trailers",
            &chunked(&[b"1\r\na\r\n0\r\n", &repeated("T: r\r\n", 101, "\r\n")[..]].concat()),
        ),
        // Past the limit, at it, and cut before it.
        same(
            "long, to the end",
            &ok(&[b"\r\n", &vec![b'x'; LIMIT + 5000][..]].concat()),
        ),
        same(
            "long, by length",
            &ok(&[b"Content-Length: 70000\r\n\r\n", &vec![b'x'; 70000][..]].concat()),
        ),
        same(
            "long, cut",
            &ok(&[b"Content-Length: 80000\r\n\r\n", &vec![b'x'; 70000][..]].concat()),
        ),
        same(
            "long, in chunks",
            &chunked(
                &[
                    &b"9C40\r\n"[..],
                    &[b'x'; 40000],
                    b"\r\n9c40\r\n",
                    &[b'y'; 40000],
                    b"\r\n0\r\n\r\n",
                ]
                .concat(),
            ),
        ),
        same(
            "the limit, in chunks",
            &chunked(&[&b"10000\r\n"[..], &[b'x'; LIMIT], b"\r\n0\r\n\r\n"].concat()),
        ),
    ]
}

/// E02-REQ-21 to 22.
#[test]
fn each_answer_is_read_as_the_python_reads_it() {
    let answers = answers();
    let bytes: Vec<Vec<u8>> = answers.iter().map(|(_, _, bytes)| bytes.clone()).collect();
    let web = Web::start("127.0.0.180:0", move |path| {
        let n: Option<usize> = path.strip_prefix('/').and_then(|n| n.parse().ok());
        n.and_then(|n| bytes.get(n).cloned()).unwrap_or_default()
    });
    let web = web.unwrap();
    let host = web.at.ip().to_string();
    let paths: Vec<String> = (0..answers.len()).map(|n| format!("/{n}")).collect();
    let inputs = paths.iter().map(|path| json!([host, web.at.port(), path]));
    let scratch = Scratch::new("answers").unwrap();
    let mut expected = python(ASK, &scratch.path("python"), &inputs.collect::<Vec<_>>()).unwrap();
    let is_followed = expected.remove(0) == json!(true);
    assert_eq!(expected.len(), answers.len());
    if !is_followed {
        let names = answers.iter().filter(|(_, only_there, _)| *only_there);
        let names: Vec<&str> = names.map(|(name, _, _)| *name).collect();
        left_out(&format!("the answers {names:?}, on 3.15.3 alone"));
    }

    let mut compared = 0;
    for (((name, only_there, _), path), expected) in answers.iter().zip(&paths).zip(&expected) {
        if *only_there && !is_followed {
            continue;
        }
        for (limit, expected) in [
            (None, &expected[0]),
            (Some(BodyLimit::Fail(LARGEST)), &expected[0]),
            (Some(BodyLimit::Cut(LIMIT)), &expected[1]),
        ] {
            let request = Request {
                body_limit: limit,
                ..get(web.at, &host, path)
            };
            let answer = told(http::request(request));
            assert!(
                answer == *expected,
                "{name}, limit {limit:?}:\n{answer:.900}\n{expected:.900}"
            );
            compared += 1;
        }
    }
    assert!(compared >= 3 * (answers.len() - 6), "{compared}");
}

/// E02-REQ-20.1: the port that the caller names as the default, and only that one.
#[test]
fn host_leaves_out_only_the_default_port() {
    let web = Web::start("127.0.0.181:0", |_| b"HTTP/1.1 200 OK\r\n\r\n".to_vec()).unwrap();
    let host_header = |request: Request<'_>| -> R<String> {
        http::request(request).map_err(|failure| format!("{failure:?}"))?;
        let got = web.got()?;
        assert_eq!(got.len(), 1, "one connection");
        let text = String::from_utf8_lossy(&got[0]).into_owned();
        let line = text.lines().find(|line| line.starts_with("Host: "));
        Ok(line.ok_or(text.clone())?.to_owned())
    };
    // (each on a connection already open, as the active search gives its first one)
    for (port, default, expected) in [
        (443, 80, "Host: 127.0.0.181:443"),
        (443, 443, "Host: 127.0.0.181"),
        (80, 80, "Host: 127.0.0.181"),
        (80, 443, "Host: 127.0.0.181:80"),
    ] {
        let request = Request {
            port,
            host_default_port: default,
            stream: Some(TcpStream::connect(web.at).unwrap()),
            ..get(web.at, "127.0.0.181", "/")
        };
        assert_eq!(host_header(request).unwrap(), expected);
    }
    let front = Front::start("host", "127.0.0.181:8443", web.at, &[]).unwrap();
    let request = Request {
        tls: true,
        host_default_port: 443,
        ..get(front.at, "127.0.0.181", "/")
    };
    assert_eq!(host_header(request).unwrap(), "Host: 127.0.0.181:8443");
}

/// The name that goes is the one in ASCII, in `Host` and in the TLS handshake.
#[test]
fn a_name_that_is_not_ascii_goes_in_ascii() {
    let web = Web::start("127.0.0.185:0", |_| b"HTTP/1.1 200 OK\r\n\r\n".to_vec()).unwrap();
    let mut front = Front::start("name", "127.0.0.185:0", web.at, &[]).unwrap();
    for (at, tls) in [(web.at, false), (front.at, true)] {
        let request = Request {
            tls,
            host_default_port: at.port(),
            stream: Some(TcpStream::connect(at).unwrap()), // (the name is not looked up)
            ..get(at, "ñandú", "/")
        };
        http::request(request).unwrap();
        let got = web.got().unwrap();
        let start = b"GET / HTTP/1.1\r\nHost: xn--and-6ma2c\r\n";
        assert!(got.len() == 1 && got[0].starts_with(start), "TLS: {tls}");
    }
    let handshake = front.line().unwrap();
    assert!(handshake.contains(" sni=xn--and-6ma2c "), "{handshake}");
}

/// A body ends where it says, not where the connection does: a web may keep it open. One that stops
/// in the middle is a timeout.
#[test]
fn a_body_ends_with_the_connection_open() {
    let web = Web::open("127.0.0.186:0", |path| {
        let (status, rest) = match path {
            "/length" => ("200 OK", "Content-Length: 2\r\n\r\nok"),
            "/chunks" => (
                "200 OK",
                "Transfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            ),
            "/204" => ("204 No Content", "\r\n"),
            "/stops" => ("200 OK", "Content-Length: 3\r\n\r\nok"),
            "/stops-in-chunks" => ("200 OK", "Transfer-Encoding: chunked\r\n\r\n3\r\nok"),
            _ => ("200 OK", "\r\nok"), // (to an end that does not come)
        };
        format!("HTTP/1.1 {status}\r\n{rest}").into_bytes()
    });
    let web = web.unwrap();
    for limit in [
        None,
        Some(BodyLimit::Fail(LARGEST)),
        Some(BodyLimit::Cut(LIMIT)),
    ] {
        let body = |path: &str, read_timeout| {
            let answer = http::request(Request {
                body_limit: limit,
                read_timeout,
                ..get(web.at, "127.0.0.186", path)
            });
            answer.map(|a| a.body).map_err(|failure| failure.error)
        };
        for (path, expected) in [("/length", "ok"), ("/chunks", "ok"), ("/204", "")] {
            let answer = body(path, Duration::from_secs(30));
            assert_eq!(answer, Ok(expected.into()), "{path}, limit {limit:?}");
        }
        for path in ["/stops", "/stops-in-chunks", "/no-end"] {
            let answer = body(path, Duration::from_millis(500));
            assert_eq!(answer, Err(Transport::Timeout), "{path}, limit {limit:?}");
        }
    }
}

/// E02-REQ-84: with a limit for the whole exchange, a web that never ends its answer is a timeout
/// wherever it is in it, though each read is in time; over TLS too.
#[test]
fn an_answer_that_never_ends_is_left_after_the_time_for_all_of_it() {
    const SOON: Duration = Duration::from_millis(500);
    let fronts = [
        ("a status line", "HTTP/1.1 200 "),
        ("a header", "HTTP/1.1 200 OK\r\nX: "),
        ("a body", "HTTP/1.1 200 OK\r\n\r\n"),
        (
            "a body with its length",
            "HTTP/1.1 200 OK\r\nContent-Length: 60000\r\n\r\n",
        ),
        (
            "a chunk",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nea60\r\n",
        ),
    ];
    let fronts = fronts.map(|(what, start)| {
        let pieces = std::iter::once(start.into()).chain(std::iter::repeat(b"a".to_vec()));
        let web = little_by_little("127.0.0.196:0", SOON / 10, pieces).unwrap();
        let front = Front::start(what, "127.0.0.196:0", web, &[]).unwrap();
        (what, web, front)
    });
    for (what, web, front) in &fronts {
        for (tls, at) in [(false, *web), (true, front.at)] {
            let failure = http::request(Request {
                tls,
                answer_timeout: Some(SOON),
                body_limit: Some(BodyLimit::Cut(LIMIT)),
                ..get(at, "127.0.0.196", "/")
            });
            let failure = failure.unwrap_err();
            assert_eq!(failure.error, Transport::Timeout, "{what}, TLS {tls}");
        }
    }
}

/// E02-REQ-84.2: the requests of `AirOS` have no such limit. An answer of 16 s, with 2 s between its
/// bytes, is read whole by a client that waits 8 s for each, over HTTP and over HTTPS.
#[test]
fn a_slow_answer_to_the_client_is_read_whole() {
    let start = b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\n".to_vec();
    let pieces = std::iter::once(start).chain(b"whole ok".iter().map(|&b| vec![b]));
    let web = little_by_little("127.0.0.197:0", Duration::from_secs(2), pieces).unwrap();
    let front = Front::start("slow-answer", "127.0.0.197:0", web, &[]).unwrap();
    let started = Instant::now();
    std::thread::scope(|scope| {
        let asking = [format!("http://{web}"), format!("https://{}", front.at)].map(|target| {
            scope.spawn(move || {
                let answer = said(&target, "/", &[], 8.0);
                (target, answer.map(|answer| answer.body))
            })
        });
        for asked in asking {
            let (target, body) = asked.join().unwrap();
            assert_eq!(body.unwrap(), b"whole ok", "{target}");
        }
    });
    let took = started.elapsed();
    assert!(took >= Duration::from_secs(16), "{took:?}");
}

/// E03-REQ-37 to 37.2 (AD-61): `AirOS` gives whole a body of 16 MiB. Of one that passes them it gives
/// nothing, wherever that body says its end; nor does it of one that is cut.
#[test]
fn a_body_past_its_limit_is_a_bad_answer() {
    // (`/how/said/sent`: how it says its end, how many bytes it says and how many of them it sends)
    let web = Web::start("127.0.0.188:0", |path| {
        let mut parts = path.trim_start_matches('/').split('/');
        let how = parts.next().unwrap();
        let [said, sent] = [(); 2].map(|()| parts.next().unwrap().parse::<usize>().unwrap());
        let chunk = |said: usize, sent: usize| {
            let size = format!("{said:x}\r\n").into_bytes();
            [size, vec![b'x'; sent]].concat()
        };
        let chunked = "Transfer-Encoding: chunked\r\n\r\n".into();
        let half = said / 2;
        let mut answer: Vec<Vec<u8>> = match how {
            "length" => vec![
                format!("Content-Length: {said}\r\n\r\n").into(),
                vec![b'x'; sent],
            ],
            "close" => vec!["\r\n".into(), vec![b'x'; sent]],
            "chunk" => vec![chunked, chunk(said, sent)],
            _ => {
                let second = chunk(said - half, sent - half);
                vec![chunked, chunk(half, half), "\r\n".into(), second]
            }
        };
        if how.starts_with("chunk") && said == sent {
            answer.push("\r\n0\r\n\r\n".into());
        }
        [b"HTTP/1.1 200 OK\r\n".to_vec(), answer.concat()].concat()
    });
    let target = format!("http://{}", web.unwrap().at);
    let asked = |how: &str, size: usize, sent: usize| {
        let answer = said(&target, &format!("/{how}/{size}/{sent}"), &[], 30.0);
        answer.map(|answer| answer.body)
    };
    let badly = |error: &str| {
        Err(Error::Io {
            message: format!("127.0.0.188 cut the connection or answered badly ({error})."),
            error: Transport::BadAnswer(error.to_owned()),
        })
    };
    let more = LARGEST + 1;
    let too_long = "BodyTooLong('got more than 16777216 bytes when reading body')";
    for how in ["length", "close", "chunk", "chunks"] {
        let body = asked(how, LARGEST, LARGEST).unwrap();
        assert_eq!(body.len(), LARGEST, "{how}");
        assert!(body.iter().all(|&b| b == b'x'), "{how}");
        assert_eq!(asked(how, more, more), badly(too_long), "{how}");
    }
    let less = LARGEST - 1;
    for (how, error) in [
        (
            "length",
            format!("IncompleteRead({less} bytes read, 1 more expected)"),
        ),
        ("chunk", "IncompleteRead(0 bytes read)".to_owned()),
        (
            "chunks",
            format!("IncompleteRead({} bytes read)", LARGEST / 2),
        ),
    ] {
        assert_eq!(asked(how, LARGEST, less), badly(&error), "{how}");
    }

    // What says that it is longer is not read, and what never ends is left there: these stay open.
    let start = |rest: &str| format!("HTTP/1.1 200 OK\r\n{rest}").into_bytes();
    let says = [
        start("Content-Length: 11\r\n\r\n"),
        start("Transfer-Encoding: chunked\r\n\r\n5\r\nxxxxx\r\n6\r\n"),
    ];
    let says = says.map(|says| Web::open("127.0.0.189:0", move |_| says.clone()).unwrap());
    let pieces = std::iter::once(start("\r\n")).chain(std::iter::repeat(b"xxx".to_vec()));
    let endless = little_by_little("127.0.0.189:0", Duration::from_millis(1), pieces).unwrap();
    let expected = "BodyTooLong('got more than 10 bytes when reading body')".to_owned();
    for at in [says[0].at, says[1].at, endless] {
        let failure = http::request(Request {
            body_limit: Some(BodyLimit::Fail(10)),
            ..get(at, "127.0.0.189", "/")
        });
        let error = failure.unwrap_err().error;
        assert_eq!(error, Transport::BadAnswer(expected.clone()));
    }
}

/// E02-REQ-72: a peer that stops reading. The time to read is also the time of each write.
#[test]
fn a_body_that_nobody_reads_is_left_after_the_time_to_read() {
    let peer = TcpListener::bind("127.0.0.195:0").unwrap();
    let body = vec![b'x'; 16 << 20];
    let request = Request {
        method: Method::Post,
        body: Some(&body),
        read_timeout: Duration::from_millis(500),
        ..get(peer.local_addr().unwrap(), "127.0.0.195", "/")
    };
    let failure = http::request(request).unwrap_err();
    assert_eq!(failure.error, Transport::Timeout);
    // (it was still sending, not waiting for an answer: the body did not come whole)
    let mut came = Vec::new();
    let (mut client, _) = peer.accept().unwrap();
    client.read_to_end(&mut came).unwrap();
    assert!(came.starts_with(b"POST / HTTP/1.1\r\n"));
    assert!(came.len() < body.len(), "{} bytes", came.len());
}

/// INV-4: a panic that shows an answer writes it in `last-error.txt`.
#[test]
fn an_answer_does_not_show_what_it_holds() {
    let answer = Answer {
        status: 200,
        headers: vec![("Set-Cookie".to_owned(), "AIROS_1=made-up-1".to_owned())],
        body: b"made-up-2".into(),
    };
    assert_eq!(format!("{answer:?}"), "Answer(200, 1 headers, 9 bytes)");
}

/// The time to connect is not the time to read: a web may take longer to answer than to connect.
#[test]
fn a_slow_web_is_read_with_a_short_time_to_connect() {
    let web = Web::start("127.0.0.187:0", |_| {
        std::thread::sleep(Duration::from_secs(6));
        b"HTTP/1.1 200 OK\r\n\r\nok".to_vec()
    });
    let web = web.unwrap();
    let request = Request {
        connect_timeout: Duration::from_secs(5),
        read_timeout: Duration::from_secs(60),
        ..get(web.at, "127.0.0.187", "/")
    };
    assert_eq!(http::request(request).unwrap().body, b"ok");
}

/// And the time to read is not the time to connect. In a namespace, with a neighbor that is not
/// there: its address is known, so the kernel sends it each SYN and nothing comes back.
#[test]
fn an_address_that_does_not_answer_is_left_after_the_time_to_connect() {
    if outside("an_address_that_does_not_answer_is_left_after_the_time_to_connect").unwrap() {
        return;
    }
    ip("link add v0 type veth peer name v1").unwrap();
    ip("addr add 10.77.1.1/24 dev v0").unwrap();
    ip("link set v0 up").unwrap();
    ip("link set v1 up").unwrap();
    ip("neigh add 10.77.1.9 lladdr 02:00:00:00:00:09 dev v0 nud permanent").unwrap();
    let request = Request {
        connect_timeout: Duration::from_millis(500),
        read_timeout: Duration::from_secs(60),
        ..get(SocketAddr::from(([10, 77, 1, 9], 80)), "10.77.1.9", "/")
    };
    let started = Instant::now();
    let failure = http::request(request).unwrap_err();
    assert_eq!(failure.error, Transport::Timeout);
    let took = started.elapsed();
    assert!(took < Duration::from_secs(30), "{took:?}");
}

const RAW: &str = r#"
from airos_tui.device import client
for x in lines():
    dev = client.AirOS(x["target"], "u", "p", timeout=x["timeout"])
    try:
        dev._raw("GET", x["path"], headers=dict(x["headers"]))
        say(None)
    except client.AirOSError as e:
        say(str(e))
    except Exception as e:
        say(f"{type(e).__name__}: {e}")
"#;

/// What the client says of a request, as that script.
fn said(target: &str, path: &str, headers: &[(&str, &str)], timeout: f64) -> Result<Answer, Error> {
    let timeout = Duration::from_secs_f64(timeout);
    let dev = AirOS::new(target, "u", "p", "airos-tui/0", None, timeout)?;
    let call = Call {
        headers,
        ..Call::get(path)
    };
    dev.raw(&call)
}

/// E02-REQ-22: in a namespace, where nothing is reached but 127.0.0.0/8.
#[test]
fn each_failure_is_told_apart_with_the_pythons_text() {
    if outside("each_failure_is_told_apart_with_the_pythons_text").unwrap() {
        return;
    }
    ip("route add unreachable 10.9.0.0/16").unwrap();
    // (it accepts in the kernel, and nobody answers)
    const SILENT: &str = "127.0.0.182";
    let _silent = TcpListener::bind((SILENT, 80)).unwrap();
    let invalid = |host: &str| Transport::InvalidAddress(host.to_owned());
    let long = "a".repeat(64);
    let cases = [
        ("127.0.0.183", Some(Transport::Refused)),
        ("127.1", Some(Transport::Refused)),
        (SILENT, Some(Transport::Timeout)),
        ("10.1.2.3", Some(Transport::Unreachable)), // (no route to its network)
        ("10.9.0.1", Some(Transport::Unreachable)), // (no route to it)
        (
            "fe80::1",
            Some(Transport::Other("Invalid argument".to_owned())),
        ),
        ("192.168..20", Some(invalid("192.168..20"))),
        ("192.168.1 .20", Some(invalid("192.168.1 .20"))),
        (&long, Some(invalid(&long))),
        // (with the system's text)
        ("no-such-name", None),
        ("antena.", None),
        ("300.1.1.1", None),
        ("ñandú", None),
    ];
    // (only the silence is waited for)
    let timeout = |host: &str| if host == SILENT { 0.5 } else { 30.0 };
    let inputs = cases.iter().map(|(host, _)| {
        let target = format!("http://{host}");
        json!({"target": target, "path": "/", "headers": [], "timeout": timeout(host)})
    });
    let scratch = Scratch::new("failures").unwrap();
    let python = python(RAW, &scratch.path("python"), &inputs.collect::<Vec<_>>()).unwrap();
    assert_eq!(python.len(), cases.len());
    for ((host, expected), python) in cases.into_iter().zip(python) {
        let error = said(&format!("http://{host}"), "/", &[], timeout(host)).unwrap_err();
        assert_eq!(json!(error.to_string()), python, "{host}");
        let Error::Io { error, .. } = error else {
            panic!("{host}: {error:?}");
        };
        match expected {
            Some(expected) => assert_eq!(error, expected, "{host}"),
            None => assert!(
                matches!(error, Transport::Unresolved(_)),
                "{host}: {error:?}"
            ),
        }
    }
}

/// Nothing that would make another request leaves: the Python refuses it too, with that text.
#[test]
fn what_cannot_be_sent_is_refused_before_connecting() {
    let web = Web::start("127.0.0.184:0", |_| b"HTTP/1.1 200 OK\r\n\r\n".to_vec()).unwrap();
    let target = format!("http://{}", web.at);
    let cases: [(&str, &[(&str, &str)]); 12] = [
        ("/a b", &[]),
        ("/a\r\nX: 1", &[]),
        ("/it's\u{7f}", &[]),
        ("/ñ", &[]),
        ("/", &[("A", "€")]),
        ("/", &[("Ñ", "a")]),
        ("/", &[("A", "b\nC: d")]),
        ("/", &[("A", "b\rC: d")]),
        ("/", &[("A", "it's\r\nñ")]),
        ("/", &[("A", "it's\n\"b\"\\")]),
        ("/", &[("A:", "b")]),
        ("/", &[(" A", "b")]),
    ];
    let inputs = cases
        .iter()
        .map(|(path, headers)| json!({"target": target, "path": path, "headers": headers, "timeout": 30}));
    let scratch = Scratch::new("refused").unwrap();
    let python = python(RAW, &scratch.path("python"), &inputs.collect::<Vec<_>>()).unwrap();
    assert_eq!(python.len(), cases.len());
    for ((path, headers), python) in cases.iter().zip(python) {
        let error = said(&target, path, headers, 30.0).unwrap_err();
        assert_eq!(json!(error.to_string()), python, "{path:?} {headers:?}");
    }
    assert_eq!(web.got().unwrap(), [b""; 0]);
    // (a folded value is one header)
    said(&target, "/", &[("A", "b\r\n c")], 30.0).unwrap();
    assert!(web.got().unwrap()[0].ends_with(b"\r\nA: b\r\n c\r\n\r\n"));
}

/// Each letter of those blocks inside a name, then names of them, in the lower case that the
/// client gives them: the text, whether it has a letter (null: it is a name), and what IDNA makes of it.
const IDNA: &str = r#"
import random, unicodedata
def encoded(name):
    try:
        return name.encode("idna").decode()
    except UnicodeError:
        return None
blocks = [range(0x80, 0x2b0), range(0x370, 0x530), range(0x1e00, 0x1f00)]
each = [chr(c) for block in blocks for c in block]
for c in each:
    name = f"a{c}b".lower()
    say([name, unicodedata.category(c)[0] == "L", encoded(name)])
draw = random.Random(0)
kept = [c for c in each if c.islower() and c not in "ªº" and unicodedata.normalize("NFKC", c) == c
        and encoded(c) == encoded(c.casefold())] + list("abcxyz019-") * 8
names = ["ñandú", "españa.local", "straße.de", "ß", "ςίσυφος.gr", "кот.рф.", "ñ..b", ".ñ", "xn--ñ"]
names += ["ñ" * n for n in range(50, 70)] + ["a" * n + "é" for n in range(50, 64)]
for _ in range(600):
    labels = ("".join(draw.choices(kept, k=draw.randint(1, 30))) for _ in range(draw.randint(1, 3)))
    names.append(".".join(labels))
for name in names:
    say([name, None, encoded(name)])
"#;

#[test]
fn a_name_that_is_not_ascii_is_the_pythons() {
    let scratch = Scratch::new("idna").unwrap();
    let names = python(IDNA, &scratch.path("python"), &[]).unwrap();
    let (mut letters, mut refused, mut encoded) = (0, Vec::new(), 0);
    for case in &names {
        let (name, is_letter) = (case[0].as_str().unwrap(), case[1] == json!(true));
        let (ours, python) = (idna::encode(name), case[2].as_str());
        letters += usize::from(is_letter);
        if case[1].is_null() {
            assert_eq!(ours.as_deref(), python, "{name}");
            encoded += usize::from(ours.is_some());
        } else if ours.is_none() && is_letter {
            refused.push(name);
        } else if ours.is_some() {
            assert_eq!(ours.as_deref(), python, "{name}");
        }
    }
    // Those that IDNA changes, and İ, which is an i with a combining mark in lower case.
    assert_eq!((letters, refused.len()), (1082 + 96, 37 + 1), "{refused:?}");
    assert!(refused.contains(&"aªb") && refused.contains(&"aŀb") && refused.contains(&"aϐb"));
    assert!(encoded > 300, "{encoded}"); // (others have a label too long)
    for other in ["e\u{301}", "日本", "שלום", "ａ.b", "a。b"] {
        assert_eq!(idna::encode(other), None, "{other}");
    }
}
