//! `airos-tui` itself, in a pseudo-terminal (E03-REQ-96, 97, 99, 99.13, 117.3, 118, 118.1; INV-4, INV-8):
//! what its command line opens, what it sends before the user chooses, a walk through its screens, how it
//! ends, and where its passwords are not.
//!
//! Every user and password here is made up.

#[path = "../../crates/airos-tui-io/tests/common/mod.rs"]
mod common;
#[path = "../../crates/airos-tui-flows/tests/face/mod.rs"]
mod face;
mod pty;

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::net::{Ipv4Addr, TcpListener, UdpSocket};
use std::os::unix::ffi::OsStrExt as _;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use airos_tui_io::data::DataDir;
use airos_tui_io::recent::{RECENT_FILE, recent_devices, remember_device};
use airos_tui_testing::Scratch;
use common::{ip, outside, simulator};
use face::{Holding, Site, api, ok, refused, status};
use pty::{Pty, R, Run, program, runs, told};
use rustix::process::Signal;
use serde_json::json;

const DOWN: &str = "\x1b[B";
const UP: &str = "\x1b[A";
const LEFT: &str = "\x1b[D";
const HOME: &str = "\x1b[H";
const ENTER: &str = "\r";
const ESC: &str = "\x1b";
const CTRL_C: &str = "\x03";
const BACKSPACE: &str = "\x7f";

/// The keys of the list, and those of the panel.
const LIST: &str = "Esc exit";
const PANEL: &str = "Esc disconnect";
/// The keys of a search.
const STOP: &str = "Esc stop";
/// Where the debug log is, as the program ends.
const LOG: &str = "What was sent to the device and what it answered: ";

/// A Data folder of its own, with two recent devices.
struct Folder {
    scratch: Scratch,
    data: DataDir,
}

impl Folder {
    fn new(name: &str) -> R<Self> {
        let new = Self::empty(name)?;
        remember_device(&new.data, "127.0.0.171:9", "other");
        remember_device(&new.data, "127.0.0.170:9", "ubnt");
        Ok(new)
    }

    /// With no device in it.
    fn empty(name: &str) -> R<Self> {
        let scratch = Scratch::new(name)?;
        let data = DataDir::at(scratch.path("airos-tui"));
        Ok(Self { scratch, data })
    }

    /// What `airos-tui` does with those arguments and those variables.
    fn runs(
        &self,
        args: &[&str],
        variables: &[(&str, &str)],
        meanwhile: impl FnOnce(&mut Pty),
    ) -> R<Run> {
        let mut process = program(args, &self.scratch.0);
        process.envs(variables.iter().copied());
        runs(process, &self.scratch, false, meanwhile)
    }

    fn remembered(&self) -> Vec<String> {
        let devices = recent_devices(&self.data).into_iter();
        devices.map(|device| device.target).collect()
    }
}

/// It ended with that code, and left the terminal as it was, with nothing on its standard error.
fn over(run: &Run, code: i32) {
    assert_eq!(run.status.code(), Some(code), "{}{}", run.text, run.errors);
    run.left();
    assert_eq!(run.report, None);
}

/// Esc in the list, and nothing for ← there.
fn leaves(pty: &mut Pty, list: &str) {
    pty.wait_for(list);
    pty.write(LEFT);
    pty.shows(DOWN, " 127.0.0.171:9."); // (the help line of the second device)
    pty.write(LEFT);
    thread::sleep(Duration::from_millis(100));
    pty.wait_for(list);
    pty.write(ESC);
}

/// E03-REQ-96, 97, 118, 118.1: with no search in the command line it opens on the list, whatever else it
/// has, in the language asked for; ← does nothing there, and Esc ends it with 0.
#[test]
fn it_opens_on_the_list() {
    let folder = Folder::new("opens-list").unwrap();
    for args in [
        &[][..],
        &["--json"],
        &["--timeout", "5"],
        &["--listen", "5"],
        &["--wait", "20"],
        &[
            "--target=192.0.2.0/24",
            "--ports=80",
            "--user",
            "admin",
            "--http",
        ],
    ] {
        let run = folder.runs(args, &[], |pty| {
            pty.wait_for("─ Recent devices ─");
            pty.wait_for("not connected");
            pty.wait_for("127.0.0.170:9");
            leaves(pty, LIST);
        });
        over(&run.unwrap(), 0);
    }
    for (args, language) in [(&["--lang", "es"][..], "en"), (&[], "es")] {
        let run = folder.runs(args, &[("AIROS_LANG", language)], |pty| {
            pty.wait_for("─ Recientes ─");
            pty.wait_for("sin conexión");
            leaves(pty, "Esc salir");
        });
        over(&run.unwrap(), 0);
    }

    let log = folder.data.path().join("debug.log");
    assert!(!log.exists());
    let run = folder
        .runs(&["--debug"], &[], |pty| leaves(pty, LIST))
        .unwrap();
    assert_eq!(run.status.code(), Some(0));
    run.restored();
    assert_eq!(run.errors, format!("{LOG}{}\n", log.display()));
    assert!(log.exists());
}

/// E03-REQ-97, 100: what follows `--` is an antenna's name. It is asked for in a namespace, where no name
/// is found.
#[test]
fn a_name_that_starts_as_an_option() {
    if outside("a_name_that_starts_as_an_option").unwrap() {
        return;
    }
    let folder = Folder::new("opens-name").unwrap();
    let run = folder.runs(&["--", "--discover"], &[], |pty| {
        pty.wait_for_box("─ Connection error ─");
        pty.wait_for("--discover");
        pty.shows(ENTER, LIST);
        pty.write(ESC);
    });
    let run = run.unwrap();
    over(&run, 0);
    let before = run.text.split("Connection error").next().unwrap();
    assert!(!before.contains("Recent devices"), "{before:?}");
}

/// A web that takes the login, at the address that it gives.
fn web(site: Site) -> R<(Holding, String)> {
    let web = Holding::new("127.0.0.179:0", site)?;
    let address = format!("http://{}", web.web.at);
    Ok((web, address))
}

/// E03-REQ-114, 114.1: an empty `AIROS_PASSWORD` is a password, which goes as it is and opens Status; one
/// that is no text is none, and the form asks for it.
#[test]
fn an_empty_password_and_one_that_is_no_text() {
    let (web, address) = web(Site::v8()).unwrap();
    let args = ["--user", "ubnt", &address];
    let logins = || -> Vec<String> {
        let log = web.log.take().into_iter();
        let request = |entry: serde_json::Value| entry[1].as_str().map(str::to_owned);
        log.filter_map(request)
            .filter(|request| request.starts_with("POST /api/auth"))
            .filter_map(|request| request.rsplit("\r\n").next().map(str::to_owned))
            .collect()
    };
    const FORM: &str = "─ Connect to";
    let folder = Folder::new("opens-empty").unwrap();
    let run = folder.runs(&args, &[("AIROS_PASSWORD", "")], |pty| {
        pty.wait_for("Esc back");
        pty.write(CTRL_C);
    });
    let run = run.unwrap();
    over(&run, 0);
    assert!(!run.text.contains(FORM), "{:?}", run.text);
    assert_eq!(logins(), ["username=ubnt&password="]);

    let mut process = program(&args, &folder.scratch.0);
    process.env("AIROS_PASSWORD", OsStr::from_bytes(b"made-up-\xff"));
    let run = runs(process, &folder.scratch, false, |pty| {
        pty.wait_for_box(FORM);
        pty.shows(ESC, LIST);
        pty.write(ESC);
    });
    over(&run.unwrap(), 0);
    assert_eq!(logins(), [""; 0]);
}

/// E03-REQ-97: the signals, in the list and in Status.
#[test]
fn a_signal_ends_it() {
    let (_web, address) = web(Site::v8()).unwrap();
    for (signal, code) in [(Signal::HUP, 129), (Signal::TERM, 143), (Signal::INT, 0)] {
        for args in [&[][..], &["-u", "ubnt", &address]] {
            let folder = Folder::new("opens-signal").unwrap();
            let run = folder.runs(args, &[("AIROS_PASSWORD", "made-up")], |pty| {
                pty.wait_for(if args.is_empty() { LIST } else { "Esc back" });
                pty.signal(signal).unwrap();
            });
            over(&run.unwrap(), code);
        }
    }
    // Ctrl+C, in both.
    for args in [&[][..], &["-u", "ubnt", &address]] {
        let folder = Folder::new("opens-ctrl-c").unwrap();
        let run = folder.runs(args, &[("AIROS_PASSWORD", "made-up")], |pty| {
            pty.wait_for(if args.is_empty() { LIST } else { "Esc back" });
            pty.write(CTRL_C);
        });
        over(&run.unwrap(), 0);
    }
}

/// E03-REQ-97: with no terminal it says so, and ends with 1.
#[test]
fn it_needs_a_terminal() {
    let folder = Folder::new("opens-none").unwrap();
    for (language, said) in [
        ("en", "The screens need a terminal.\n"),
        ("es", "Las pantallas necesitan una terminal.\n"),
    ] {
        for args in [&[][..], &["127.0.0.170:9"], &["--json"]] {
            let mut process = program(args, &folder.scratch.0);
            process.env("AIROS_LANG", language).stdin(Stdio::null());
            let out = process.output().unwrap();
            assert_eq!(out.status.code(), Some(1));
            assert_eq!(String::from_utf8_lossy(&out.stderr), said);
            assert!(out.stdout.is_empty());
        }
    }
}

/// The connections and the datagrams that left from this namespace so far, by `/proc/net/snmp` and
/// `snmp6`.
fn sent() -> R<[u64; 3]> {
    let read = |path: &str| fs::read_to_string(path).map_err(told("a counter"));
    let (four, six) = (read("/proc/net/snmp")?, read("/proc/net/snmp6")?);
    let mut counts = HashMap::<(String, String), u64>::new();
    let lines: Vec<&str> = four.lines().collect();
    for pair in lines.chunks(2) {
        let [names, values] = pair else {
            continue;
        };
        let (of, names) = names.split_once(": ").ok_or("no names")?;
        let values = values.split(' ').skip(1);
        for (name, value) in names.split(' ').zip(values) {
            let value = value.parse().unwrap_or(0); // (one of them is -1)
            counts.insert((of.to_owned(), name.to_owned()), value);
        }
    }
    let four = |of: &str, name: &str| {
        let count = counts.get(&(of.to_owned(), name.to_owned())).copied();
        count.ok_or(format!("no {name} of {of}"))
    };
    let six = six.lines().find_map(|line| {
        let count = line.strip_prefix("Udp6OutDatagrams")?;
        count.trim().parse().ok()
    });
    Ok([
        four("Tcp", "ActiveOpens")?,
        four("Udp", "OutDatagrams")?,
        six.ok_or("no Udp6OutDatagrams")?,
    ])
}

/// E03-REQ-99, 101.1, INV-8: 5 s with no key, and ↑↓ over every row at three sizes, with devices and with none,
/// send nothing: in a namespace with a way out for whatever were sent. A device that is chosen is connected
/// to, and a search that is chosen searches.
#[test]
fn nothing_is_sent_before_the_user_chooses() {
    if outside("nothing_is_sent_before_the_user_chooses").unwrap() {
        return;
    }
    for line in [
        "link add out type dummy",
        "address add 192.0.2.1/24 dev out",
        "link set out up",
        "route add default dev out",
    ] {
        ip(line).unwrap();
    }
    for has_devices in [true, false] {
        let folder = if has_devices {
            Folder::new("opens-quiet")
        } else {
            Folder::empty("opens-quiet")
        };
        let folder = folder.unwrap();
        let first = if has_devices {
            "password of ubnt"
        } else {
            "Enter open"
        };
        let before = sent().unwrap();
        let run = folder.runs(&["--target", "192.0.2.0/24"], &[], |pty| {
            pty.wait_for_box(LIST);
            thread::sleep(Duration::from_secs(5));
            for size in [(98, 30), (80, 22), (60, 18)] {
                pty.resizes(size).unwrap();
                for key in [DOWN, UP] {
                    for _ in 0..6 {
                        pty.write(key);
                        thread::sleep(Duration::from_millis(20));
                    }
                }
                pty.shows(HOME, first);
            }
            assert_eq!(sent().unwrap(), before);
            if has_devices {
                pty.write(ENTER);
                pty.wait_for_box("─ Connection error ─");
                let [opened, ..] = sent().unwrap();
                assert!(opened > before[0], "{opened} {before:?}");
                pty.shows(ENTER, LIST);
            } else {
                pty.write(DOWN);
                pty.shows(ENTER, STOP);
                pty.wait_for(" s left");
                thread::sleep(Duration::from_millis(500));
                let [opened, asked, _] = sent().unwrap();
                assert_eq!(opened, before[0]);
                assert!(asked > before[1], "{asked} {before:?}");
                pty.write(ESC);
                pty.wait_for_box(LIST);
            }
            pty.write(ESC);
        });
        over(&run.unwrap(), 0);
    }
}

/// E03-REQ-103.2, 14, 101.19: Ctrl+C in a search of each kind ends the program at once, with 0; and one that
/// goes on to its end takes its 3 s, whatever `--timeout` says.
#[test]
fn ctrl_c_ends_a_search() {
    // (nobody answers at that address, and the web there never does)
    let listener = TcpListener::bind("127.0.0.179:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    for active in [false, true] {
        let folder = Folder::empty("opens-search").unwrap();
        let args = [
            "--target",
            "127.0.0.179",
            "--ports",
            &port,
            "--timeout",
            "10",
        ];
        let mut pressed = None;
        let run = folder.runs(&args, &[], |pty| {
            pty.wait_for(LIST);
            pty.write(DOWN);
            pty.shows(ENTER, STOP);
            pty.wait_for("Looking for Ubiquiti antennas on 127.0.0.179 (about 3 s)…");
            if active {
                // (the keys that come before its end is in sight are not for the list)
                pty.write(ESC);
                pty.wait_for_box(LIST);
                let started = Instant::now();
                pty.shows(ENTER, STOP);
                pty.wait_for_box("No airOS antenna answered on 127.0.0.179.");
                let took = started.elapsed();
                assert!(took < Duration::from_secs(7), "{took:?}");
                pty.write(&DOWN.repeat(2));
                pty.shows(ENTER, "Where to search, address by address");
                pty.shows(DOWN, "Ports of the web to ask");
                pty.write(DOWN);
                pty.shows(ENTER, STOP);
                pty.wait_for("Asking 1 addresses for their web: 0 done…");
            }
            pressed = Some(Instant::now());
            pty.write(CTRL_C);
        });
        let run = run.unwrap();
        let took = pressed.unwrap().elapsed();
        over(&run, 0);
        assert!(took < Duration::from_millis(500), "{active}: {took:?}");
    }
}

/// Writes an address in place of the one that the box has.
fn writes_the_address(pty: &mut Pty, address: &str) {
    pty.wait_for_box("Leave it empty");
    pty.write(&BACKSPACE.repeat(40));
    pty.write(address);
    pty.wait_for(address.trim());
    pty.write(ENTER);
}

/// The first acceptance criterion: E03-REQ-96, 99.10, 99.13, 109, 111, 116 to 116.3, 117 to 117.3, 118.
/// From an address to Status on the simulator, with a wrong password in between; back to the list, with
/// that antenna first; and out.
#[test]
fn a_walk_through_it() {
    let simulator = simulator(8, "127.0.0.179", 0, None).unwrap();
    let (at, address) = (simulator.to_string(), format!("http://{simulator}"));
    let folder = Folder::new("opens-walk").unwrap();
    let run = folder.runs(&[], &[], |pty| {
        pty.wait_for(LIST);
        pty.shows(DOWN, "password of other");
        pty.shows(DOWN, "Enter open");
        pty.write(ENTER);
        writes_the_address(pty, &format!(" {address} "));
        pty.wait_for_box(&format!("─ Connect to {address} ─"));
        pty.write(ENTER); // (the user that it has)
        pty.shows("wrong", "•••••");
        pty.write(ENTER);
        pty.wait_for_box("! Wrong user or password");
        pty.wait_until("•", false);
        pty.shows("ubnt", "••••");
        pty.write(ENTER);
        // Status, with the focus and a reading each second.
        pty.wait_for("Esc back");
        pty.wait_for("─ Link with Client-North-01 ─");
        pty.wait_for("-58 dBm");
        pty.shows(ESC, PANEL);
        pty.wait_for(" s ago ─");
        // Staying, and then not.
        pty.shows(ESC, "Disconnect from AP-North-Tower?");
        pty.shows(ENTER, PANEL);
        pty.shows(ESC, "Disconnect from AP-North-Tower?");
        pty.write(LEFT);
        pty.shows(ENTER, LIST);
        pty.wait_for("not connected");
        pty.write(LEFT);
        thread::sleep(Duration::from_millis(100));
        pty.wait_for(&format!("password of ubnt at {at}."));
        pty.write(ESC);
    });
    over(&run.unwrap(), 0);
    let remembered = folder.remembered();
    assert_eq!(remembered, [&*at, "127.0.0.170:9", "127.0.0.171:9"]);
}

/// What an antenna at that address answers discovery with.
fn answers_discovery(ip: Ipv4Addr) -> R<()> {
    let mac = [0x68, 0xD7, 0x9A, 0, 0, 1];
    let texts: [(u8, &[u8]); 4] = [
        (0x02, &[&mac[..], &ip.octets()].concat()),
        (0x0B, b"Found-Tower"),
        (0x14, b"LiteBeam 5AC"),
        (0x03, b"WA.ar934x.v8.7.19.48279"),
    ];
    let one = |(kind, text): (u8, &[u8])| {
        let length = u16::try_from(text.len()).unwrap_or(0).to_be_bytes();
        [&[kind][..], &length, text].concat()
    };
    let body = texts.map(one).concat();
    let length = u16::try_from(body.len()).unwrap_or(0).to_be_bytes();
    let answer = [&[1, 0], &length[..], &body].concat();
    let socket = UdpSocket::bind((ip, 10001)).map_err(told("discovery's port"))?;
    thread::spawn(move || {
        while let Ok((_, from)) = socket.recv_from(&mut [0; 64]) {
            let _ = socket.send_to(&answer, from);
        }
    });
    Ok(())
}

/// The first acceptance criterion of the searches, E03-REQ-101, 101.17, 106 to 106.5: an antenna that is found
/// at `--target`, its data, a session in it, and back to the list, where it still is.
#[test]
fn a_walk_from_a_search() {
    if outside("a_walk_from_a_search").unwrap() {
        return;
    }
    let ip = Ipv4Addr::new(127, 0, 0, 179);
    let _web = simulator(8, "127.0.0.179", 80, None).unwrap();
    answers_discovery(ip).unwrap();
    let folder = Folder::empty("opens-found").unwrap();
    let variables = [("AIROS_PASSWORD", "ubnt")];
    let args = ["--user", "ubnt", "--target", "127.0.0.179"];
    let run = folder.runs(&args, &variables, |pty| {
        const FOUND: &str = "─ Found on 127.0.0.179: 1 · ";
        pty.wait_for(LIST);
        pty.write(DOWN);
        pty.shows(
            ENTER,
            "Looking for Ubiquiti antennas on 127.0.0.179 (about 3 s)…",
        );
        pty.wait_for_box(FOUND);
        pty.shows(
            ENTER,
            "It is on the network of your interface lo: you can connect.",
        );
        pty.wait_for("─ Found-Tower ─");
        // (its web is over HTTP alone, as for an address that is typed)
        pty.write(ENTER);
        pty.wait_for_box("Connect over HTTP anyway?");
        pty.write(LEFT);
        pty.write(ENTER);
        pty.wait_for("─ Link with Client-North-01 ─");
        pty.shows(ESC, PANEL);
        pty.shows(ESC, "Disconnect from AP-North-Tower?");
        pty.write(LEFT);
        pty.shows(ENTER, LIST);
        pty.wait_for("─ Recent devices ─");
        pty.wait_for(FOUND);
        pty.wait_for("Found-Tower · LiteBeam 5AC");
        pty.write(ESC);
    });
    over(&run.unwrap(), 0);
    assert_eq!(folder.remembered(), ["127.0.0.179"]);
}

/// INV-4: `AIROS_PASSWORD`, filled in a form and refused, the one typed after it, and a slip of the
/// program with both in it, the debug log on: in nothing that it writes.
#[test]
fn a_password_is_nowhere() {
    const GIVEN: &str = "s3cr3t-given";
    const TYPED: &str = "s3cr3t-typed";
    let good = status("v8.7.19");
    let mut bad = good.clone();
    bad["wireless"] = json!(["made up"]);
    let [good, bad] = [good, bad].map(|status| ok(status.to_string()));
    let site = Site::v8()
        .with("POST /api/auth", [refused(), api(1)])
        .with("GET /status.cgi", [good.clone(), good, bad]);
    let (web, address) = web(site).unwrap();
    let folder = Folder::new("opens-secret").unwrap();
    let variables = [("AIROS_PASSWORD", GIVEN)];
    let run = folder.runs(&["--debug", &address], &variables, |pty| {
        pty.wait_for_box("••••••••••••");
        pty.write(ENTER);
        pty.write(ENTER);
        pty.wait_for_box("! Wrong user or password");
        pty.shows(TYPED, "••••••••••••");
        pty.write(ENTER);
        pty.wait_for_box("─ Unexpected error ─");
        pty.shows(ENTER, "Esc back");
        pty.write(CTRL_C);
    });
    let run = run.unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", run.text);
    run.restored();
    let report = run.report.as_ref().unwrap();
    assert!(report.contains("AttributeError"), "{report}");

    // (the web got both)
    let asked = web.log.take();
    let asked = format!("{asked:?}");
    assert!(asked.contains(GIVEN) && asked.contains(TYPED));
    let hides = |what: &str, text: &str| {
        for part in ["s3cr3t", "given", "typed"] {
            assert!(!text.contains(part), "{what}: {text}");
        }
    };
    hides("the screen", &run.text);
    hides("standard error", &run.errors);
    let mut files = Vec::new();
    for entry in fs::read_dir(folder.data.path()).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read(&path).unwrap();
        hides(&path.display().to_string(), &String::from_utf8_lossy(&text));
        files.push(path.file_name().unwrap().to_string_lossy().into_owned());
    }
    for file in ["debug.log", "last-error.txt", RECENT_FILE] {
        assert!(files.iter().any(|there| there == file), "{file}: {files:?}");
    }
}
