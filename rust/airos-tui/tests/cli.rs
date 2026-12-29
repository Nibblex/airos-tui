//! `airos-tui`'s command line and what is around a search (C14; E02-REQ-31, 41 to 43, 45 to 47),
//! with the note on the addresses whose TLS is too old (E02-REQ-39), which the Python does not have.
//! What a search prints is compared with the Python's by `tests/compare_programs.py`.
//!
//! No test searches a network (INV-3): those that search ask an address of 127.0.0.0/8, which one
//! of them answers itself. Every process gets a Data folder of its own.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, UdpSocket};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Child, Command as Process, Output, Stdio};
use std::thread;

use airos_tui::cli::{Command, Options, Parsed, Problem, parse};
use airos_tui::{interrupt, reported, search};
use airos_tui_device_discovery::port::packets::parse_discovery;
use airos_tui_io::airos::Scheme;
use airos_tui_io::clock::{Clock as _, Stop, SystemClock};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use airos_tui_testing::{Scratch, python};
use serde_json::json;

type R<T> = Result<T, String>;

const PROGRAM: &str = env!("CARGO_BIN_EXE_airos-tui");
/// Tells a test that runs as a process of its own where its Data folder is.
const CHILD: &str = "AIROS_TUI_TEST_HOME";

fn told<E: std::fmt::Display>(error: E) -> String {
    error.to_string()
}

/// A process that speaks English unless `AIROS_LANG` says otherwise, with its Data folder in
/// `home`.
fn process(program: &str, args: &[&str], home: &Path) -> Process {
    let mut process = Process::new(program);
    process.args(args).stdin(Stdio::null());
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        process.env_remove(name);
    }
    process.env("AIROS_LANG", "en").env("XDG_DATA_HOME", home);
    process
}

/// What a process wrote, and its exit code.
fn end(out: &Output) -> (Option<i32>, String, String) {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (out.status.code(), text(&out.stdout), text(&out.stderr))
}

fn run(args: &[&str], home: &Path) -> R<(Option<i32>, String, String)> {
    let out = process(PROGRAM, args, home).output().map_err(told)?;
    Ok(end(&out))
}

/// Runs the ignored test `name` of this binary in a process of its own, with SIGINT at its default,
/// as from a terminal, also when cargo runs in the background.
fn child(name: &str, home: &Path) -> Process {
    let this = std::env::current_exe().unwrap_or_default();
    let this = this.to_string_lossy();
    let sigint = "--default-signal=INT";
    let args = [sigint, &this, "--ignored", "--exact", "--nocapture", name];
    let mut process = process("env", &args, home);
    process.env(CHILD, home);
    process
}

/// The child's Data folder; `None` in a process that `child` did not start.
fn in_child() -> Option<DataDir> {
    std::env::var_os(CHILD).map(|_| DataDir::from_env())
}

/// The MAC of the antenna of these tests.
const MAC: &str = "68:D7:9A:00:00:01";

/// What that antenna answers: its MAC and its firmware.
fn reply() -> Vec<u8> {
    let mut reply = b"\x01\0\0\0\x01\0\x06\x68\xd7\x9a\0\0\x01\x03\0\x17".to_vec();
    reply.extend(b"WA.ar934x.v8.7.19.48279");
    reply
}

/// Puts that antenna in what a search has found.
fn put_one(found: &Found) {
    if let Some(device) = parse_discovery(&reply(), "127.0.0.1") {
        found.put(MAC, device);
    }
}

// -- what a command line asks for ------------------------------------------------------------

fn parsed(args: &[&str]) -> Parsed {
    parse(args.iter().map(OsString::from))
}

/// The options of a line that has nothing wrong.
fn options(args: &[&str]) -> R<Options> {
    match parsed(args).command {
        Ok(Command::Run(options)) => Ok(options),
        other => Err(format!("{args:?}: {other:?}")),
    }
}

#[test]
fn each_option_takes_its_value_either_way() {
    let defaults = Options {
        device: None,
        target: None,
        user: None,
        scheme: None,
        discover: false,
        timeout: 3.0,
        listen: None,
        active_scan: false,
        ports: vec![443, 80],
        json: false,
        debug: false,
        language: None,
    };
    assert_eq!(options(&[]).unwrap(), defaults);
    let all = Options {
        device: None,
        target: Some("10.0.0.1".into()),
        user: Some("made-up".into()),
        scheme: Some(Scheme::Https),
        discover: true,
        timeout: 1.5,
        listen: Some(-1.0),
        active_scan: true,
        ports: vec![8443, 80],
        json: true,
        debug: true,
        language: Some("es".into()),
    };
    let apart = [
        "--target",
        "10.0.0.1",
        "--user",
        "made-up",
        "--https",
        "--wait",
        "20",
        "--timeout",
        "1.5",
        "--listen",
        "-1",
        "--lang",
        "es",
        "--ports",
        "8443, 80,8443",
        "--active-scan",
        "--discover",
        "--json",
        "--debug",
    ];
    assert_eq!(options(&apart).unwrap(), all);
    let joined = [
        "--discover",
        "--target=10.0.0.1",
        "--user=made-up",
        "--https",
        "--wait=20",
        "--timeout=1.5",
        "--listen=-1",
        "--lang=es",
        "--ports=8443 80",
        "--active-scan",
        "--json",
        "--debug",
    ];
    assert_eq!(options(&joined).unwrap(), all);
    // (what `float()` reads, as the Python; apart, `-inf` would be an option)
    for (text, value) in [("1_0", 10.0), (" 2 ", 2.0), ("-.5", -0.5)] {
        assert_eq!(options(&["--timeout", text]).unwrap().timeout, value);
    }
    let timeout = |arg: &str| options(&[arg]).unwrap().timeout;
    assert_eq!(timeout("--timeout=-inf"), f64::NEG_INFINITY);
    assert!(timeout("--timeout=nan").is_nan());
    // (what argparse takes for a value, though it starts with `-`)
    for target in ["-", "-5x", "-.5x", "-a b"] {
        let found = options(&["--target", target]).unwrap().target;
        assert_eq!(found.as_deref(), Some(target));
    }
}

/// E03-REQ-97.1, 97.4: DEVICE is the antenna to connect to, and `--target` where to look; for a search,
/// the second one wins. Empty, each is none, as for the Python.
#[test]
fn the_target_wins_over_the_device() {
    let (one, two) = (Some("10.0.0.1"), Some("10.0.0.2"));
    for (args, device, target, place) in [
        (&[][..], None, None, None),
        (&["10.0.0.1"], one, None, one),
        (&["10.0.0.1", "--target", "10.0.0.2"], one, two, two),
        (&["--target=10.0.0.2", "10.0.0.1"], one, two, two),
        (&["--", "--json"], Some("--json"), None, Some("--json")),
        (&["10.0.0.1", "--target="], one, None, one),
        (&["", "--target", "10.0.0.2"], None, two, two),
        (&["", "--target", ""], None, None, None),
    ] {
        for search in [&[][..], &["--discover"], &["--active-scan"]] {
            let args = [search, args].concat();
            let options = options(&args).unwrap();
            let found = (options.device.as_deref(), options.target.as_deref());
            assert_eq!(found, (device, target), "{args:?}");
            assert_eq!(options.place(), place, "{args:?}");
        }
    }
}

/// E03-REQ-97.2: what argparse gives for each way of `-u`; the last one is the one.
#[test]
fn the_user_is_taken_in_each_way() {
    for (args, user) in [
        (&["-u", "ubnt"][..], Some("ubnt")),
        (&["-uubnt"], Some("ubnt")),
        (&["-u=ubnt"], Some("ubnt")),
        (&["--user", "ubnt"], Some("ubnt")),
        (&["--user=ubnt"], Some("ubnt")),
        (&["-u==x"], Some("=x")),
        (&["-uA=B"], Some("A=B")),
        (&["--user==x"], Some("=x")),
        (&["-uh"], Some("h")),
        (&["-u", "-5"], Some("-5")),
        (&["-u", "-a b"], Some("-a b")),
        (&["-u", "one", "--user=two"], Some("two")),
        (&["-u", ""], None),
        (&["-u="], None),
        (&["--user="], None),
        (&["-u", "one", "-u="], None),
    ] {
        for search in [&[][..], &["--discover"]] {
            let args = [search, args].concat();
            assert_eq!(options(&args).unwrap().user.as_deref(), user, "{args:?}");
        }
    }
    for args in [
        &["-u"][..],
        &["--user"],
        &["-u", "-x"],
        &["-u", "--", "x"],
        &["--user", "--http"],
        &["--discover", "-u"],
    ] {
        let problem = Problem::NoValue("-u/--user");
        assert_eq!(parsed(args).command, Err(problem), "{args:?}");
    }
}

/// E03-REQ-97.3: the second one of both protocols is wrong, but after a help or a version.
#[test]
fn one_protocol_alone() {
    let both = |option, other| Err(Problem::NotWith(option, other));
    let run = |args: &[&str]| parsed(args).command;
    for search in [&[][..], &["--discover"], &["--active-scan"]] {
        let run = |args: &[&str]| run(&[search, args].concat());
        for (option, other, scheme) in [
            ("--http", "--https", Scheme::Http),
            ("--https", "--http", Scheme::Https),
        ] {
            for args in [&[option][..], &[option, option]] {
                let args = [search, args].concat();
                assert_eq!(options(&args).unwrap().scheme, Some(scheme), "{args:?}");
            }
            assert_eq!(run(&[option, other]), both(other, option));
            assert_eq!(run(&[option, other, option]), both(other, option));
            for (ends, command) in [("--help", Command::Help), ("--version", Command::Version)] {
                assert_eq!(run(&[ends, option, other]), Ok(command.clone()));
                assert_eq!(run(&[option, ends, other]), Ok(command));
                assert_eq!(run(&[option, other, ends]), both(other, option));
            }
        }
    }
    let scratch = Scratch::new("protocols").unwrap();
    for (args, said) in [
        (
            &["--http", "--https"][..],
            "argument --https: not allowed with argument --http",
        ),
        (
            &["--https", "--http", "--discover", "--help"],
            "argument --http: not allowed with argument --https",
        ),
        (
            &["--http", "--https", "--version", "--lang", "es"],
            "argumento --https: no se puede usar junto con --http",
        ),
        (
            &["--active-scan", "--lang=es", "--https", "--http"],
            "argumento --http: no se puede usar junto con --https",
        ),
    ] {
        let expected = (
            Some(2),
            String::new(),
            format!("airos-tui: error: {said}\n"),
        );
        assert_eq!(self::run(args, &scratch.0).unwrap(), expected, "{args:?}");
    }
}

/// E03-REQ-98, 98.1: `--wait` takes what `int()` reads, from 0 to 120, and changes nothing.
#[test]
fn a_wait_is_checked_and_ignored() {
    let zeros = |n: usize| "0".repeat(n);
    let (most, many, nines) = (zeros(4300), zeros(4301), "9".repeat(30));
    for search in [&[][..], &["--discover"]] {
        let plain = options(search).unwrap();
        for wait in [
            "0", "120", "1_0", " 7 ", "+5", "-0", "\u{663}", "0007", &most,
        ] {
            for args in [&["--wait", wait][..], &[&format!("--wait={wait}")]] {
                let args = [search, args].concat();
                assert_eq!(options(&args).unwrap(), plain, "{args:?}");
            }
        }
        for wait in ["121", "-1", "5.0", "x", "", "1__0", "_1", &many, &nines] {
            for args in [&["--wait", wait][..], &[&format!("--wait={wait}")]] {
                let args = [search, args].concat();
                assert_eq!(parsed(&args).command, Err(Problem::NotWait), "{args:?}");
            }
        }
    }
}

const NOT_PORTS: &str = "argument --ports: ports from 1 to 65535, separated by commas";

#[test]
fn what_is_wrong_is_named() {
    let unknown = |what: &str| Problem::Unknown(what.to_owned());
    for (args, problem, said) in [
        (
            &["--timeout", "x"][..],
            Problem::NotSeconds("--timeout", "x".into()),
            "argument --timeout: invalid float value: 'x'",
        ),
        (
            &["--listen="],
            Problem::NotSeconds("--listen", String::new()),
            "argument --listen: invalid float value: ''",
        ),
        (
            &["--discover", "--timeout"],
            Problem::NoValue("--timeout"),
            "argument --timeout: expected one argument",
        ),
        (
            &["--timeout", "--json"],
            Problem::NoValue("--timeout"),
            "argument --timeout: expected one argument",
        ),
        (
            &["--timeout", "-inf"],
            Problem::NoValue("--timeout"),
            "argument --timeout: expected one argument",
        ),
        (
            &["--timeout", "-5x"],
            Problem::NotSeconds("--timeout", "-5x".into()),
            "argument --timeout: invalid float value: '-5x'",
        ),
        (
            &["--target", "--", "10.0.0.1"],
            Problem::NoValue("--target"),
            "argument --target: expected one argument",
        ),
        (
            &["--disc"],
            unknown("--disc"),
            "unrecognized arguments: --disc",
        ),
        (
            &["--active"],
            unknown("--active"),
            "unrecognized arguments: --active",
        ),
        (
            &["--active-scan=1"],
            unknown("--active-scan=1"),
            "unrecognized arguments: --active-scan=1",
        ),
        (
            &["--active-scan", "--ports"],
            Problem::NoValue("--ports"),
            "argument --ports: expected one argument",
        ),
        (&["--ports", "0"], Problem::NotPorts, NOT_PORTS),
        (&["--ports", "443,x"], Problem::NotPorts, NOT_PORTS),
        (&["--ports="], Problem::NotPorts, NOT_PORTS),
        (&["--ports", "70000"], Problem::NotPorts, NOT_PORTS),
        (
            &["--json=1"],
            unknown("--json=1"),
            "unrecognized arguments: --json=1",
        ),
        (&["-x"], unknown("-x"), "unrecognized arguments: -x"),
        (&["-hx"], unknown("-hx"), "unrecognized arguments: -hx"),
        (&["-h=x"], unknown("-h=x"), "unrecognized arguments: -h=x"),
        (
            &["10.0.0.1", "10.0.0.2"],
            unknown("10.0.0.2"),
            "unrecognized arguments: 10.0.0.2",
        ),
        (
            &["--wait"],
            Problem::NoValue("--wait"),
            "argument --wait: expected one argument",
        ),
        (
            &["--wait", "121"],
            Problem::NotWait,
            "argument --wait: from 0 to 120 seconds",
        ),
        (
            &["--listen"],
            Problem::NoValue("--listen"),
            "argument --listen: expected one argument",
        ),
        (
            &["-u"],
            Problem::NoValue("-u/--user"),
            "argument -u/--user: expected one argument",
        ),
        (
            &["--http=1"],
            unknown("--http=1"),
            "unrecognized arguments: --http=1",
        ),
        (
            &["--lang", "fr"],
            Problem::NotLanguage("fr".into()),
            "argument --lang: invalid choice: 'fr' (choose from en, es)",
        ),
    ] {
        assert_eq!(parsed(args).command, Err(problem), "{args:?}");
        let scratch = Scratch::new("wrong").unwrap();
        let said = format!("airos-tui: error: {said}\n");
        let expected = (Some(2), String::new(), said);
        assert_eq!(run(args, &scratch.0).unwrap(), expected, "{args:?}");
    }
}

#[test]
fn the_language_is_the_first_one_wherever_it_is() {
    for (args, language) in [
        (&["--timeout", "x", "--lang", "es"][..], Some("es")),
        (&["--lang=es", "--lang=en"], Some("es")),
        (&["--lang", "fr"], Some("fr")),
        (&["--", "--lang", "es"], None),
        (&["--lang"], None),
    ] {
        assert_eq!(parsed(args).language.as_deref(), language, "{args:?}");
    }
    let scratch = Scratch::new("language").unwrap();
    let (code, out, err) = run(&["--timeout", "x", "--lang", "es"], &scratch.0).unwrap();
    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert_eq!(
        err,
        "airos-tui: error: argumento --timeout: valor float no válido: 'x'\n"
    );
}

// -- what it answers without a search --------------------------------------------------------

/// The options of a help, with their values, each with its text: `texts` has them as `(names, text)`. An
/// option goes by its long name.
fn by_name<'a>(texts: impl IntoIterator<Item = (&'a str, &'a str)>) -> BTreeMap<String, String> {
    let named = |(names, text): (&str, &str)| {
        let name = names.rsplit(", ").next().unwrap_or(names);
        (name.to_owned(), text.to_owned())
    };
    texts.into_iter().map(named).collect()
}

/// E03-REQ-96.1 to 96.4: what it is; each option but `--wait`, with the Python's whole text; and the
/// password's sentence last. Its usage has them all, after `airos-tui`.
#[test]
fn the_help_is_the_pythons() {
    let script = r#"
import contextlib, io, os, re
from airos_tui import cli
os.environ["COLUMNS"] = "9999"
for language in lines():
    said = io.StringIO()
    with contextlib.redirect_stdout(said), contextlib.suppress(SystemExit):
        cli.main(["--help", "--lang", language])
    said = said.getvalue().replace(str(cli.DEBUG_FILE), "DEBUG FILE")
    say([re.findall(r"^  (\S.*?)(?:  +|\n +)(\S.*)$", said, re.M), said.splitlines()[-1]])
"#;
    let scratch = Scratch::new("help").unwrap();
    let theirs = python(script, &[json!("en"), json!("es")]);
    let file = scratch.path("airos-tui/debug.log").display().to_string();
    for ((language, usage, device, wait, what), theirs) in [
        (
            "en",
            "usage: airos-tui [-h] ",
            "DEVICE",
            "--wait SEC",
            "Finds Ubiquiti airMAX antennas (airOS 8 and 6), connects to them and shows their status. \
             This version changes nothing in them.",
        ),
        (
            "es",
            "uso: airos-tui [-h] ",
            "EQUIPO",
            "--wait SEG",
            "Encuentra antenas Ubiquiti airMAX (airOS 8 y 6), se conecta a ellas y muestra su estado. \
             Esta versión no cambia nada en ellas.",
        ),
    ]
    .into_iter()
    .zip(&theirs)
    {
        let (code, out, err) = run(&["--help", "--lang", language], &scratch.0).unwrap();
        assert_eq!((code, err.as_str()), (Some(0), ""));
        // (the path of the Data folder, in one piece, may be longer)
        let long = out.lines().find(|l| l.chars().count() > 79);
        assert!(long.is_none_or(|l| l.contains("debug.log")), "{long:?}");

        // Its parts: the usage, what it is, the options and the password.
        let parts: Vec<&str> = out.trim_end().split("\n\n").collect();
        assert_eq!(parts.len(), 4, "{out}");
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(line(parts[0]).starts_with(usage), "{out}");
        assert_eq!(line(parts[1]), what);
        assert_eq!(line(parts[3]), theirs[1].as_str().unwrap());

        let options = parts[2].replace(&file, "DEBUG FILE");
        let options = options.strip_prefix("  ").unwrap().split("\n  ");
        let mut ours = Vec::<(String, String)>::new();
        for piece in options {
            match (piece.strip_prefix("    "), ours.last_mut()) {
                (Some(more), Some((_, text))) if text.is_empty() => more.clone_into(text),
                (Some(more), Some((_, text))) => *text += &format!(" {more}"),
                _ => ours.push((piece.to_owned(), String::new())),
            }
        }
        let ours = by_name(ours.iter().map(|(names, text)| (&**names, &**text)));
        let rows = theirs[0].as_array().unwrap().iter();
        let mut theirs = by_name(rows.map(|row| {
            let text = |at: usize| row[at].as_str().unwrap_or_default();
            (text(0), text(1))
        }));
        assert!(theirs.remove(wait).is_some(), "{theirs:?}");
        assert_eq!(ours, theirs);
        assert!(ours.contains_key(device) && ours.len() == 15, "{ours:?}");
        for option in ours.keys() {
            let option = match option.as_str() {
                "--help" => "-h",
                option if option == device => &format!("[{device}]"),
                option => option,
            };
            let option = option.replace("--user", "-u");
            assert!(line(parts[0]).contains(&option), "{option}: {out}");
        }
        assert!(!out.contains("--wait"));
    }
    let short = run(&["-h"], &scratch.0).unwrap();
    assert_eq!(short, run(&["--help"], &scratch.0).unwrap());
}

/// E02-REQ-46. That it reads nothing before is seen in `airos_tui::main`: no output shows it.
#[test]
fn the_version_needs_no_data_folder() {
    let scratch = Scratch::new("version").unwrap();
    fs::set_permissions(&scratch.0, fs::Permissions::from_mode(0o000)).unwrap();
    let version = format!("airos-tui {}\n", env!("CARGO_PKG_VERSION"));
    for args in [
        &["--version"][..],
        &["--discover", "--version", "--nothing"],
    ] {
        let mut program = process(PROGRAM, args, &scratch.0);
        let out = program.env("AIROS_LANG", "es").output().unwrap();
        assert_eq!(end(&out), (Some(0), version.clone(), String::new()));
    }
}

// -- an output that is closed ------------------------------------------------------------------

/// Answers one query at that address, as an antenna would, and gives how the search that is made of
/// it ends with those outputs.
fn searched(address: &str, out: Stdio, err: Stdio, home: &Path) -> R<Output> {
    let antenna = UdpSocket::bind((address, 10001)).map_err(told)?;
    let answers = thread::spawn(move || {
        let mut buffer = [0; 64];
        let (_, from) = antenna.recv_from(&mut buffer)?;
        antenna.send_to(&reply(), from)
    });
    let args = ["--discover", "--target", address, "--timeout", "5"];
    let mut program = process(PROGRAM, &args, home);
    let program = program.stdout(out).stderr(err);
    let out = program.output().map_err(told)?;
    if !answers.is_finished() {
        return Err("it asked nothing".into());
    }
    Ok(out)
}

#[test]
fn a_list_that_cannot_be_written_is_told() {
    let scratch = Scratch::new("closed").unwrap();
    let full = File::options().write(true).open("/dev/full").unwrap();
    // (a pipe whose reader has ended)
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    for (address, out, why) in [
        ("127.0.0.198", full.into(), "No space left on device"),
        ("127.0.0.199", writer.into(), "Broken pipe"),
    ] {
        let out = searched(address, out, Stdio::piped(), &scratch.0).unwrap();
        let (code, _, err) = end(&out);
        assert_eq!(code, Some(1), "{err}");
        let told = format!("The list could not be written: {why}\n");
        assert!(err.ends_with(&told) && !err.contains("panicked"), "{err}");
    }
    let full = File::options().write(true).open("/dev/full").unwrap();
    let help = process(PROGRAM, &["--help"], &scratch.0)
        .stdout(full)
        .output();
    assert_eq!(end(&help.unwrap()), (Some(1), String::new(), String::new()));
}

/// What it cannot say anywhere does not change how it ends.
#[test]
fn a_standard_error_that_is_full_changes_nothing_else() {
    let scratch = Scratch::new("mute").unwrap();
    let full = || File::options().write(true).open("/dev/full").unwrap();
    let out = searched("127.0.0.197", Stdio::piped(), full().into(), &scratch.0);
    let (code, out, _) = end(&out.unwrap());
    assert_eq!(code, Some(0));
    assert!(out.contains(MAC), "{out}");
    for (args, expected) in [
        (&["--discover", "--target", "10.0.0.0/8"][..], 2),
        (&["--disc"], 2),
        (&["--discover", "--target=127.0.0.197", "--timeout=0"], 1),
    ] {
        let out = process(PROGRAM, args, &scratch.0).stderr(full()).output();
        let (code, out, _) = end(&out.unwrap());
        assert_eq!((code, out.as_str()), (Some(expected), ""), "{args:?}");
    }
    let left = scratch.0.join("airos-tui/last-error.txt");
    assert!(!left.exists(), "it panicked");
}

// -- addresses with a TLS that this version does not support ------------------------------------

/// E02-REQ-39, 39.1 and INV-9: two addresses with TLS 1.0 alone, and one of them is an antenna that
/// Ubiquiti discovery finds.
#[test]
fn an_old_tls_is_noted_after_the_list() {
    let scratch = Scratch::new("old-tls").unwrap();
    for address in ["127.0.0.193:18443", "127.0.0.194:18443"] {
        let web = TcpListener::bind(address).unwrap();
        thread::spawn(move || {
            for mut client in web.incoming().flatten() {
                // (OpenSSL's alert to who speaks no TLS that it does: handshake_failure)
                let _ = client.read(&mut [0; 4096]);
                let _ = client.write_all(b"\x15\x03\x01\0\x02\x02\x28");
            }
        });
    }
    let antenna = UdpSocket::bind(("127.0.0.193", 10001)).unwrap();
    thread::spawn(move || {
        let mut buffer = [0; 64];
        while let Ok((_, from)) = antenna.recv_from(&mut buffer) {
            let _ = antenna.send_to(&reply(), from);
        }
    });
    let english = "1 address(es) answer over HTTPS with a TLS that this version does not support: \
                   127.0.0.194. airos-tui 2.x (the Python version, on PyPI) can open them.\n";
    let spanish = "1 dirección(es) responden por HTTPS con un TLS que esta versión no admite: \
                   127.0.0.194. airos-tui 2.x (la versión en Python, en PyPI) puede abrirlas.\n";
    let line = [
        "--active-scan",
        "--target=127.0.0.192/30",
        "--ports=18443",
        "--timeout=2",
    ];
    for (language, said) in [("en", english), ("es", spanish)] {
        let args = [&line[..], &["--lang", language]].concat();
        let (code, out, err) = run(&args, &scratch.0).unwrap();
        assert_eq!((code, out.lines().count()), (Some(0), 2), "{out}{err}");
        assert!(out.contains("127.0.0.193 ") && out.contains(MAC), "{out}");
        let listed = if language == "es" {
            "\n1 equipo(s).\n"
        } else {
            "\n1 device(s).\n"
        };
        assert!(err.ends_with(&format!("{listed}{said}")), "{err}");
        // (nobody can tell what they are)
        assert!(!said.contains("antenna") && !said.contains("antena"));

        let args = [&args[..], &["--json"]].concat();
        let (code, out, err) = run(&args, &scratch.0).unwrap();
        assert_eq!((code, err.as_str()), (Some(0), said), "{out}");
        assert!(out.contains(MAC) && !out.contains("127.0.0.194"), "{out}");
    }
    // (with nobody in the list, after what is said of it)
    let alone = ["--target=127.0.0.194", "--timeout=0"];
    let args = [&line[..], &alone[..]].concat();
    let (code, out, err) = run(&args, &scratch.0).unwrap();
    assert_eq!((code, out.as_str()), (Some(1), ""));
    let last = format!("blocks UDP 10001.\n{english}");
    assert!(err.ends_with(&last), "{err}");
}

// -- a search that fails ----------------------------------------------------------------------

#[test]
#[ignore = "run in a process of its own by the test below: its search fails"]
fn child_fails() {
    let Some(dir) = in_child() else {
        return;
    };
    let options = options(&["--discover", "--target=127.0.0.1", "--json"]).unwrap();
    let status = search(&options, &dir, |_, _, found, _| {
        put_one(found);
        Err(Error::from_io(&std::io::Error::from_raw_os_error(24)))
    });
    std::process::exit(status.into());
}

#[test]
fn a_search_that_fails_is_told_with_no_list() {
    let scratch = Scratch::new("fails").unwrap();
    let (code, out, err) = end(&child("child_fails", &scratch.0).output().unwrap());
    assert_eq!(
        (code, err.as_str()),
        (Some(1), "Error: Too many open files\n")
    );
    assert!(!out.contains('['), "a list: {out}");
}

// -- a panic -----------------------------------------------------------------------------------

/// The made-up trouble of the tests below, which the report must tell.
const TROUBLE: &str = "made-up trouble";

#[test]
#[ignore = "run in a process of its own by the test below: it panics"]
fn child_panics_in_a_worker() {
    let Some(dir) = in_child() else {
        return;
    };
    let options = options(&["--discover", "--target=127.0.0.1", "--json"]).unwrap();
    let status = reported(&dir, || {
        search(&options, &dir, |_, _, _, _| panic!("{TROUBLE}"))
    });
    std::process::exit(status.into());
}

#[test]
#[ignore = "run in a process of its own by the test below: it panics"]
fn child_panics_in_its_main_thread() {
    let Some(dir) = in_child() else {
        return;
    };
    let status = reported(&dir, || panic!("{TROUBLE}"));
    std::process::exit(status.into());
}

/// E02-REQ-74: by `reported`, which is all that `main` calls, so without the hook there is no report.
#[test]
fn a_panic_ends_in_a_report() {
    for (name, thread) in [
        ("child_panics_in_a_worker", "discovery"),
        (
            "child_panics_in_its_main_thread",
            "child_panics_in_its_main_thread",
        ),
    ] {
        let scratch = Scratch::new(name).unwrap();
        let (code, out, err) = end(&child(name, &scratch.0).output().unwrap());
        let report = scratch.0.join("airos-tui/last-error.txt");
        let said = format!(
            "Something went wrong in this program. The details are in {}.\n",
            report.display()
        );
        assert_eq!((code, err), (Some(1), said), "{out}");
        assert!(!out.contains('['), "a list: {out}");
        let mode = fs::metadata(&report).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o600);
        let report = fs::read_to_string(&report).unwrap();
        let place = format!(": thread '{thread}' panicked at ");
        assert!(report.contains(&place), "{report}");
        assert!(report.ends_with(&format!("\n{TROUBLE}\n")), "{report}");
    }
}

// -- Ctrl+C --------------------------------------------------------------------------------------

#[test]
#[ignore = "run in a process of its own by the test below: it waits for Ctrl+C"]
fn child_waits_for_ctrl_c() {
    if in_child().is_none() {
        return;
    }
    let mut out = std::io::stderr();
    let stop = Stop::new();
    interrupt::stop_at_ctrl_c(&stop).unwrap();
    writeln!(out, "ready").unwrap();
    assert!(SystemClock.sleep(600.0, &stop));
    writeln!(out, "stopped").unwrap();
    SystemClock.sleep(600.0, &Stop::new());
}

#[test]
#[ignore = "run in a process of its own by the test below: it waits for Ctrl+C"]
fn child_never_ends_its_search() {
    let Some(dir) = in_child() else {
        return;
    };
    let options = options(&["--discover", "--target=127.0.0.1"]).unwrap();
    let status = search(&options, &dir, |_, _, found, _| {
        put_one(found);
        writeln!(std::io::stderr(), "ready").unwrap();
        loop {
            thread::park();
        }
    });
    std::process::exit(status.into());
}

/// Its main thread waits for the standard output, which its search keeps.
#[test]
#[ignore = "run in a process of its own by the test below: it waits for Ctrl+C"]
fn child_cannot_write_its_list() {
    let Some(dir) = in_child() else {
        return;
    };
    let options = options(&["--discover", "--target=127.0.0.1", "--debug"]).unwrap();
    let status = search(&options, &dir, |_, _, found, _| {
        put_one(found);
        let _kept = std::io::stdout().lock();
        writeln!(std::io::stderr(), "ready").unwrap();
        loop {
            thread::park();
        }
    });
    std::process::exit(status.into());
}

/// Sends SIGINT to a process.
fn interrupt(process: &Child) -> R<()> {
    let sent = Process::new("sh")
        .args(["-c", r#"kill -INT "$1""#, "sh", &process.id().to_string()])
        .status();
    match sent.map_err(told)? {
        status if status.success() => Ok(()),
        status => Err(format!("kill: {status}")),
    }
}

/// Runs the ignored test `name` as `child` does, with a Ctrl+C at each of those lines of its
/// standard error, in their order; what it wrote, and its exit code.
fn interrupted(name: &str, home: &Path, at: &[&str]) -> R<(Option<i32>, String, String)> {
    let mut child = child(name, home);
    let child = child.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut process = child.spawn().map_err(told)?;
    let mut lines = BufReader::new(process.stderr.take().ok_or("no standard error")?).lines();
    let mut err = String::new();
    for said in at {
        loop {
            let line = lines.next().ok_or(format!("no {said:?} in {err}"))?;
            let line = line.map_err(told)?;
            err += &format!("{line}\n");
            if line.starts_with(said) {
                break;
            }
        }
        interrupt(&process)?;
    }
    for line in lines {
        err += &format!("{}\n", line.map_err(told)?);
    }
    let (code, out, _) = end(&process.wait_with_output().map_err(told)?);
    Ok((code, out, err))
}

#[test]
fn the_second_ctrl_c_ends_the_program() {
    let scratch = Scratch::new("ctrl-c").unwrap();
    let at = ["ready", "stopped"];
    let (code, _, err) = interrupted("child_waits_for_ctrl_c", &scratch.0, &at).unwrap();
    assert_eq!((code, err.as_str()), (Some(130), "ready\nstopped\n"));
}

#[test]
fn the_second_ctrl_c_tells_where_the_debug_log_is() {
    let scratch = Scratch::new("ctrl-c-log").unwrap();
    let at = ["ready", "Interrupted: "];
    let (code, out, err) = interrupted("child_cannot_write_its_list", &scratch.0, &at).unwrap();
    let log = scratch.0.join("airos-tui/debug.log");
    let told = format!(
        "\nWhat was sent to the device and what it answered: {}\n",
        log.display()
    );
    assert!(err.ends_with(&told), "{err}");
    assert_eq!(err.matches(&told).count(), 1, "{err}");
    assert_eq!(code, Some(130));
    assert!(log.exists() && !out.contains(MAC), "{out}");
}

#[test]
fn ctrl_c_lists_what_a_search_that_never_ends_has_found() {
    let scratch = Scratch::new("ctrl-c-list").unwrap();
    let ended = interrupted("child_never_ends_its_search", &scratch.0, &["ready"]);
    let (code, out, err) = ended.unwrap();
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains(MAC), "{out}");
    let told = "Interrupted: showing what was found so far.\n\n1 device(s).\n";
    assert!(err.ends_with(told), "{err}");
}
