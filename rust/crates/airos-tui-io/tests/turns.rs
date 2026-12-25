//! One client for two threads, as a speed test's and its pings' (E03-REQ-29.2, 29.3, 32 to 35.3;
//! AD-49): one request at a time, with the login that it may need, and what a client keeps from its
//! probe to its new password. The web of most tests answers each connection in a thread of its own,
//! and holds each answer for a while, or until another request comes: two at once always meet there.
//! Every user, password and session here is made up.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use airos_tui_device_limits::port::limits::DeviceLimits;
use airos_tui_io::airos::{AirOS, Call, WebSession};
use airos_tui_io::error::{Error, Refusal, Transport};
use common::{Crowd, PATIENT, R, Web, header_of, page, path_of};
use serde_json::json;

type Ask = fn(&AirOS) -> Result<(), Error>;

/// How long an answer is held for a request that should not come.
const A_WHILE: Duration = Duration::from_millis(50);
const LOGIN: &str = "/api/auth";
const PING: &str = "/pingtest_action.cgi";
const PONG: &str = "0|10.0.0.1|1.5|64";

fn client(at: impl std::fmt::Display) -> Result<AirOS, Error> {
    let target = format!("http://{at}");
    let mut dev = AirOS::new(&target, "ubnt", "made-up-1", "airos-tui/0", None, PATIENT)?;
    dev.flavor = Some(airos_tui_core_config::port::config::Flavor::V8);
    Ok(dev)
}

/// An antenna whose only session is the one that a login with that password gives.
fn antenna(password: &'static str) -> impl Fn(&str) -> Vec<u8> {
    move |request| {
        let knows = header_of(request, "Cookie") == "AIROS_1=made-up-2"
            && header_of(request, "X-CSRF-ID") == "made-up-3";
        match path_of(request) {
            LOGIN if request.ends_with(&format!("username=ubnt&password={password}")) => {
                let cookie = "Set-Cookie: AIROS_1=made-up-2; Path=/\r\n";
                page(200, &format!("X-CSRF-ID: made-up-3\r\n{cookie}"), "{}")
            }
            LOGIN => page(403, "", r#"{"error": "wrong"}"#),
            _ if !knows => page(401, "", ""),
            PING => page(200, "", PONG),
            _ => page(200, "", "{}"),
        }
    }
}

/// The session that such an antenna knows.
fn session() -> WebSession {
    WebSession {
        cookies: vec![("AIROS_1".to_owned(), "made-up-2".to_owned())],
        csrf: Some("made-up-3".to_owned()),
    }
}

/// How many of the requests that a web got are for that path.
fn count(web: &Crowd, path: &str) -> usize {
    let came = web.came();
    came.iter().filter(|came| path_of(came) == path).count()
}

/// E03-REQ-32.
#[test]
fn one_request_at_a_time() {
    let web = Crowd::start("127.0.0.180:0", |_| A_WHILE, |_| page(200, "", "ok")).unwrap();
    let dev = client(web.at).unwrap();
    thread::scope(|scope| {
        for path in ["/one", "/two"] {
            let dev = &dev;
            scope.spawn(move || {
                for _ in 0..20 {
                    assert_eq!(dev.request(&Call::get(path)).unwrap().body, b"ok");
                }
            });
        }
    });
    assert_eq!((count(&web, "/one"), count(&web, "/two")), (20, 20));
    assert_eq!(web.most(), 1);
}

/// E03-REQ-32: what has its own turn, or needs none, does not wait for a request that waits.
#[test]
fn raw_takes_no_turn() {
    let raw = |dev: &AirOS| dev.raw(&Call::get("/quick")).map(|_| ());
    let asks: [(&str, Ask); 2] = [("/quick", raw), (LOGIN, AirOS::login)];
    for (path, ask) in asks {
        // (the slow one is answered when the other one is there)
        let keeps = |request: &str| match path_of(request) {
            "/slow" => PATIENT / 2,
            _ => Duration::ZERO,
        };
        let answer = |request: &str| match path_of(request) {
            LOGIN => antenna("made-up-1")(request),
            _ => page(200, "", "ok"),
        };
        let web = Crowd::start("127.0.0.181:0", keeps, answer).unwrap();
        let dev = client(web.at).unwrap();
        let started = Instant::now();
        thread::scope(|scope| {
            let slow = scope.spawn(|| dev.request(&Call::get("/slow")));
            web.wait_for("/slow").unwrap();
            ask(&dev).unwrap();
            assert_eq!(slow.join().unwrap().unwrap().body, b"ok");
        });
        assert_eq!((web.most(), web.came().len()), (2, 2), "{path}");
        assert!(started.elapsed() < PATIENT / 2, "{path} waited");
    }
}

/// E03-REQ-33: the second one finds the session that the first one renewed.
#[test]
fn a_session_lost_by_two_is_renewed_once() {
    let web = Crowd::start("127.0.0.182:0", |_| A_WHILE, antenna("made-up-1")).unwrap();
    let dev = client(web.at).unwrap();
    dev.set_session(WebSession {
        cookies: vec![("AIROS_1".to_owned(), "made-up-old".to_owned())],
        csrf: None,
    });
    let start = std::sync::Barrier::new(2);
    thread::scope(|scope| {
        for path in ["/one", "/two"] {
            let (dev, start) = (&dev, &start);
            scope.spawn(move || {
                start.wait();
                assert_eq!(dev.request(&Call::get(path)).unwrap().body, b"{}");
            });
        }
    });
    let came = web.came();
    assert_eq!((count(&web, LOGIN), came.len()), (1, 4), "{came:?}");
    assert_eq!(path_of(&came[0]), path_of(&came[2]), "the lost one, again");
    assert_eq!(web.most(), 1);
}

/// E03-REQ-35: a login beside them may take their session away, but this web asks for none.
#[test]
fn a_client_is_shared() {
    let answer = |request: &str| match path_of(request) {
        PING => page(200, "", PONG),
        LOGIN => page(200, "X-CSRF-ID: made-up-3\r\n", "{}"),
        _ => page(200, "", "{}"),
    };
    let web = Crowd::start("127.0.0.183:0", |_| Duration::ZERO, answer).unwrap();
    let dev = Arc::new(client(web.at).unwrap());
    let threads = [0, 1].map(|_| {
        let dev = Arc::clone(&dev);
        thread::spawn(move || {
            for _ in 0..5 {
                assert_eq!(json!(dev.status().unwrap()), json!({}));
                dev.login().unwrap();
                let pong = dev.ping_once("10.0.0.1", 56).unwrap();
                assert_eq!(
                    json!(pong),
                    json!({"host": "10.0.0.1", "time": 1.5, "ttl": 64})
                );
            }
        })
    });
    for thread in threads {
        thread.join().unwrap();
    }
    assert_eq!(web.came().len(), 30);
}

/// E03-REQ-35.1 and 35.2: while another thread's ping waits for its answer.
#[test]
fn a_new_password_takes_its_turn() {
    let keeps = |request: &str| match path_of(request) {
        PING => 10 * A_WHILE,
        _ => A_WHILE,
    };
    let web = Crowd::start("127.0.0.184:0", keeps, antenna("made-up-new")).unwrap();
    let dev = client(web.at).unwrap();
    dev.set_session(session());
    thread::scope(|scope| {
        let ping = scope.spawn(|| dev.ping_once("10.0.0.1", 56));
        web.wait_for(PING).unwrap();
        dev.new_password("made-up-new").unwrap();
        assert_eq!(ping.join().unwrap().unwrap()["ttl"], 64);
    });
    assert_eq!(json!(dev.status().unwrap()), json!({}));
    let paths = |web: &Crowd| -> Vec<String> {
        let came = web.came();
        came.iter().map(|came| path_of(came).to_owned()).collect()
    };
    assert_eq!(paths(&web), [PING, LOGIN, "/status.cgi"]);

    let refused = Err(Error::Auth {
        message: "Wrong user or password (wrong).".to_owned(),
        detail: "wrong".to_owned(),
        which: Refusal::Refused,
    });
    assert_eq!(dev.new_password("made-up-wrong"), refused);
    // (with no session now, the next request logs in, with the wrong one)
    assert_eq!(dev.status().map(|_| ()), refused);
    let came = web.came();
    let expected = [PING, LOGIN, "/status.cgi", LOGIN, "/status.cgi", LOGIN];
    assert_eq!(paths(&web), expected);
    for came in [&came[3], &came[5]] {
        assert!(came.ends_with("&password=made-up-wrong"), "{came}");
    }
    assert_eq!(web.most(), 1);
}

/// E03-REQ-35.3.
#[test]
fn the_user_is_given_after_the_probe() {
    let web = Web::of_requests("127.0.0.185:0", antenna("made-up-1")).unwrap();
    let target = format!("http://{}", web.at);
    let mut dev = AirOS::new(&target, "", "", "airos-tui/0", None, PATIENT).unwrap();
    dev.probe().unwrap();
    assert_eq!(web.got().unwrap().len(), 1);
    dev.set_user("ubnt", "made-up-1");
    assert_eq!(dev.username, "ubnt");
    assert_eq!(json!(dev.connect().unwrap()), json!({}));
    let got = web.got().unwrap();
    let got = got.iter().map(|got| String::from_utf8_lossy(got));
    let paths: Vec<String> = got.map(|got| path_of(&got).to_owned()).collect();
    assert_eq!(paths, [LOGIN, "/status.cgi"]);
}

/// What a program keeps while it is connected.
/// E03-REQ-30.2: each tool waits for its own time, which is longer than the client's here, and Device
/// Discovery for longer than its 5 s, as it adds how long the antenna listens. What has no time of its
/// own waits for the client's.
#[test]
fn each_tool_waits_its_own_time() {
    const DISCOVERY: &str = "/discovery.cgi";
    let answer = |request: &str| {
        let path = path_of(request);
        thread::sleep(Duration::from_secs(if path == DISCOVERY { 6 } else { 2 }));
        page(200, "", if path == PING { PONG } else { "{}" })
    };
    let web = Crowd::start("127.0.0.187:0", |_| Duration::ZERO, answer).unwrap();
    let short = Duration::from_millis(500);
    let tools: [(&str, Ask); 6] = [
        ("airview_data", |dev| dev.airview_data().map(|_| ())),
        ("site_survey", |dev| dev.site_survey(false).map(|_| ())),
        ("device_discovery", |dev| {
            dev.device_discovery(10_000).map(|_| ())
        }),
        ("ping_once", |dev| dev.ping_once("10.0.0.1", 56).map(|_| ())),
        ("traceroute_hop", |dev| {
            dev.traceroute_hop("10.0.0.1", 1, false).map(|_| ())
        }),
        ("speed_test", |dev| {
            dev.speed_test(&[("action", "status")]).map(|_| ())
        }),
    ];
    let with_short = || {
        let target = format!("http://{}", web.at);
        let mut dev = AirOS::new(&target, "u", "p", "airos-tui/0", None, short).unwrap();
        dev.flavor = Some(airos_tui_core_config::port::config::Flavor::V8);
        dev
    };
    thread::scope(|scope| {
        for (name, ask) in tools {
            let dev = with_short();
            scope.spawn(move || assert_eq!(ask(&dev), Ok(()), "{name}"));
        }
    });
    let error = with_short().ip_scan().unwrap_err();
    let is_late = matches!(&error, Error::Io { error, .. } if *error == Transport::Timeout);
    assert!(is_late, "{error:?}");
}

struct Connected {
    dev: Arc<AirOS>,
    limits: DeviceLimits<'static>,
}

fn connected(at: impl std::fmt::Display) -> R<Connected> {
    let dev = Arc::new(client(at).map_err(|error| error.to_string())?);
    let limits = dev.device_limits().map_err(|error| error.to_string())?;
    Ok(Connected { dev, limits })
}

/// E03-REQ-29.2 and 29.3. JSON nested past 1,000 levels is a difference of `docs/design.md`.
#[test]
fn the_limits_stay_beside_the_client() {
    let fails = Arc::new(AtomicBool::new(false));
    let failing = Arc::clone(&fails);
    let web = Web::start("127.0.0.186:0", move |path| match path {
        "/api/regdomain?cc=5" => page(200, "", "[".repeat(1_001)),
        _ if !path.starts_with("/api/regdomain") => page(200, "", "{}"),
        _ if failing.load(Ordering::SeqCst) => Vec::new(),
        _ => page(200, "", r#"{"data": ["5180 5180 36 A 20 36.0 1"]}"#),
    });
    let web = web.unwrap();
    let mut kept = connected(web.at).unwrap();
    assert_eq!(web.got().unwrap().len(), 1, "its board");

    fails.store(true, Ordering::SeqCst);
    assert_eq!(kept.limits.channels(840, 20), Ok(None));
    fails.store(false, Ordering::SeqCst);
    assert_eq!(kept.limits.channels(840, 20), Ok(None));
    assert_eq!(web.got().unwrap().len(), 1, "it is not asked again");

    let channels = kept.limits.channels(724, 20).unwrap().unwrap();
    assert_eq!((channels.len(), channels[0].center), (1, 5180));
    assert_eq!(kept.dev.regdomain(724, 20).unwrap(), Some(channels));
    assert_eq!(web.got().unwrap().len(), 2);

    for _ in 0..2 {
        let error = kept.limits.channels(5, 20).unwrap_err();
        assert!(error.starts_with("RecursionError: "), "{error}");
    }
    assert_eq!(web.got().unwrap().len(), 2, "an error that is not kept");
    let error = kept.dev.regdomain(5, 20).unwrap_err();
    assert!(matches!(&error, Error::Bug { class, .. } if class == "RecursionError"));
}
