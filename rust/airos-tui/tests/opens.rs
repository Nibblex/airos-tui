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
use std::os::unix::ffi::OsStrExt as _;
use std::process::Stdio;
use std::thread;
use std::time::Duration;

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
/// Where the debug log is, as the program ends.
const LOG: &str = "What was sent to the device and what it answered: ";

/// A Data folder of its own, with two recent devices.
struct Folder {
    scratch: Scratch,
    data: DataDir,
}

impl Folder {
    fn new(name: &str) -> R<Self> {
        let scratch = Scratch::new(name)?;
        let data = DataDir::at(scratch.path("airos-tui"));
        remember_device(&data, "127.0.0.171:9", "other");
        remember_device(&data, "127.0.0.170:9", "ubnt");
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

/// E03-REQ-99, INV-8: 5 s with no key, and ↑↓ over every row at three sizes, send nothing: in a namespace
/// with a way out for whatever were sent. A device that is chosen is connected to.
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
    let folder = Folder::new("opens-quiet").unwrap();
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
            pty.shows(HOME, "password of ubnt");
        }
        assert_eq!(sent().unwrap(), before);
        pty.write(ENTER);
        pty.wait_for_box("─ Connection error ─");
        let [opened, ..] = sent().unwrap();
        assert!(opened > before[0], "{opened} {before:?}");
        pty.shows(ENTER, LIST);
        pty.write(ESC);
    });
    over(&run.unwrap(), 0);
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
