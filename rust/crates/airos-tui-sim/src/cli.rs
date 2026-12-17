//! The command line of `airos-tui-simulator` (C1; `airos_simulator/cli.py`): the Python's flags,
//! types, defaults, choices and checks, in its order, with argparse's usage, help and errors
//! (`argparse.rs`) and its texts from the catalog; then the banner, and the simulator serving
//! until it is killed (SIGTERM ends it).
//!
//! The Rust-only flags (`--journal`, `--control`, `--bind`, `--sim-passwords`) come after the
//! Python's. With `--control`, the process also ends when its standard input does: whoever
//! controls the simulator holds the other end, so it never outlives them.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::thread;

use airos_tui_core_i18n::port::catalog::{Arg, detect_language_from, install, set_language, tr};
use airos_tui_sim_data::port::pyrandom::Random;
use airos_tui_sim_data::port::tables;

use crate::argparse::{Action, Choices, Exit, Kind, Namespace, Parser, Type, Value};
use crate::journal::Journal;
use crate::passwords;
use crate::pyint::Int;
use crate::pytext::strip;
use crate::server::{Make, MakeError, make_server};
use crate::shared::Stop;

/// The program's name when the process gives none.
const PROG: &str = "airos-tui-simulator";

/// `_lang_arg`: the first `--lang LANG` or `--lang=LANG`, read before the parser is built so
/// that its texts come out translated.
fn lang_arg(args: &[String]) -> Option<&str> {
    for (i, arg) in args.iter().enumerate() {
        if arg == "--lang" && i + 1 < args.len() {
            return Some(&args[i + 1]);
        }
        if let Some(lang) = arg.strip_prefix("--lang=") {
            return Some(lang);
        }
    }
    None
}

/// `fw_update_arg`: `offline`, or the firmware the update check finds (`WA.v8.7.20`, from
/// `v8.7.20`, `8.7.20` or `WA.v8.7.20`, in any case); `None` if it is neither.
pub fn fw_update_arg(value: &str) -> Option<String> {
    let text = strip(value);
    if text.to_lowercase() == "offline" {
        return Some("offline".into());
    }
    let mut rest = text;
    if rest.len() >= 3 && rest.is_char_boundary(3) && rest[..3].eq_ignore_ascii_case("wa.") {
        rest = &rest[3..];
    }
    rest = rest.strip_prefix(['v', 'V']).unwrap_or(rest);
    let parts: Vec<&str> = rest.split('.').collect();
    let version = parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    version.then(|| format!("WA.v{rest}"))
}

fn value(dest: &'static str, ty: Type, metavar: Option<String>, help: Option<String>) -> Action {
    Action {
        dest,
        options: vec![option(dest)],
        kind: Kind::Value(ty, Choices::None),
        metavar,
        help,
    }
}

fn flag(dest: &'static str, help: String) -> Action {
    Action {
        dest,
        options: vec![option(dest)],
        kind: Kind::Flag,
        metavar: None,
        help: Some(help),
    }
}

/// The option of a `dest`: `--` and its words joined by `-`.
fn option(dest: &'static str) -> &'static str {
    match dest {
        "airos" => "--airos",
        "port" => "--port",
        "user" => "--user",
        "password" => "--password",
        "restart" => "--restart",
        "test_time" => "--test-time",
        "mode" => "--mode",
        "mgmt_ip" => "--mgmt-ip",
        "dhcp_ip" => "--dhcp-ip",
        "advanced" => "--advanced",
        "station" => "--station",
        "web_follow" => "--web-follow",
        "discovery" => "--discovery",
        "announce" => "--announce",
        "announce_every" => "--announce-every",
        "emergency" => "--emergency",
        "fw_update" => "--fw-update",
        "no_setup_wizard" => "--no-setup-wizard",
        "first_setup" => "--first-setup",
        "factory_password" => "--factory-password",
        "airview_period" => "--airview-period",
        "lang" => "--lang",
        "seed" => "--seed",
        "journal" => "--journal",
        "control" => "--control",
        "bind" => "--bind",
        "sim_passwords" => "--sim-passwords",
        _ => "--",
    }
}

/// The parser of `cli.py`'s `main`, then the Rust-only flags; built in the language in use.
fn parser(prog: &str, columns: Option<String>) -> Parser {
    let mut p = Parser::new(
        prog,
        tr("airOS antenna simulator to test airos-tui.", &[]),
        columns,
    );
    let mut airos = value("airos", Type::Int, None, None);
    airos.kind = Kind::Value(Type::Int, Choices::Ints(vec![6, 8]));
    p.add(airos);
    p.add(value("port", Type::Int, Some(tr("PORT", &[])), None));
    p.add(value("user", Type::Str, Some(tr("USER", &[])), None));
    p.add(value(
        "password",
        Type::Str,
        Some(tr("PASSWORD", &[])),
        None,
    ));
    p.add(value(
        "restart",
        Type::Float,
        Some(tr("SEC", &[])),
        Some(tr(
            "seconds without answering after applying (default 8)",
            &[],
        )),
    ));
    p.add(value(
        "test_time",
        Type::Int,
        Some(tr("SEC", &[])),
        Some(tr("test mode length in seconds (default 180)", &[])),
    ));
    let mut mode = value(
        "mode",
        Type::Str,
        None,
        Some(tr("network mode of the initial configuration", &[])),
    );
    mode.kind = Kind::Value(Type::Str, Choices::Strs(vec!["bridge", "router"]));
    p.add(mode);
    p.add(value(
        "mgmt_ip",
        Type::Str,
        Some("127.0.0.X".into()),
        Some(tr(
            "management IP (or the LAN IP in router mode) within 127.0.0.0/8: the simulator \
             answers there and moves if you change it",
            &[],
        )),
    ));
    p.add(value(
        "dhcp_ip",
        Type::Str,
        Some("127.0.0.X".into()),
        Some(tr(
            "IP it \"gets\" over DHCP with --mgmt-ip (default 127.0.0.77)",
            &[],
        )),
    ));
    p.add(flag(
        "advanced",
        tr(
            "the advanced network configuration of the airOS 8 web (where it has the firewall \
             and the DHCP reservations)",
            &[],
        ),
    ));
    p.add(flag(
        "station",
        tr("station (client, CPE) instead of access point", &[]),
    ));
    p.add(flag(
        "web_follow",
        tr(
            "airOS 8: its web answers at the port of its configuration (httpd.port, PORT at \
             first) and moves if you change it, as the real one does (over HTTP only)",
            &[],
        ),
    ));
    p.add(value(
        "discovery",
        Type::Int,
        Some(tr("PORT", &[])),
        Some(tr("answer Ubiquiti discovery on 127.0.0.1:PORT", &[])),
    ));
    p.add(value(
        "announce",
        Type::Str,
        Some(tr("IFACE", &[])),
        Some(tr(
            "send CDP and LLDP announcements through IFACE as the device would (it needs root \
             or CAP_NET_RAW: use it inside a network namespace)",
            &[],
        )),
    ));
    p.add(value(
        "announce_every",
        Type::Float,
        Some(tr("SEC", &[])),
        Some(tr("seconds between announcements (default 60)", &[])),
    ));
    let mut emergency = value(
        "emergency",
        Type::Int,
        Some(tr("CODE", &[])),
        Some(tr(
            "the notice the device has as it starts (airOS 8): 0 a reboot by the ping \
             watchdog, 1 a flash memory failure, 2 or 3 a crash",
            &[],
        )),
    );
    emergency.kind = Kind::Value(Type::Int, Choices::Ints(vec![0, 1, 2, 3]));
    p.add(emergency);
    p.add(value(
        "fw_update",
        Type::Str,
        Some(tr("VERSION", &[])),
        Some(tr(
            "what \"Check Now\" finds (airOS 8): a newer firmware, for example v8.7.20, which \
             the simulator itself serves, or \"offline\" to fail as a device without internet \
             does",
            &[],
        )),
    ));
    p.add(flag(
        "no_setup_wizard",
        tr(
            "an airOS 8 older than its first setup: after a reset, user and password ubnt (by \
             default, as 8.7.x, it waits for its first setup: the country, its terms and a new \
             administrator)",
            &[],
        ),
    ));
    p.add(flag(
        "first_setup",
        tr(
            "airOS 8 waiting for its first setup now, as just reset (--user and --password: \
             the factory ones)",
            &[],
        ),
    ));
    p.add(flag(
        "factory_password",
        tr(
            "airOS 8 set up, but with the factory password still: its web asks for a new \
             administrator, or a backup (--user and --password: the factory ones)",
            &[],
        ),
    ));
    p.add(value(
        "airview_period",
        Type::Float,
        Some(tr("SEC", &[])),
        Some(tr(
            "seconds between the reads of its airView (airOS 8, default 1; a real one gives \
             one every 6 or so)",
            &[],
        )),
    ));
    p.add(Action {
        dest: "verbose",
        options: vec!["-v", "--verbose"],
        kind: Kind::Flag,
        metavar: None,
        help: Some(tr("log every request to stderr", &[])),
    });
    let mut lang = value(
        "lang",
        Type::Str,
        None,
        Some(tr(
            "interface language (default: AIROS_LANG or the system locale)",
            &[],
        )),
    );
    lang.kind = Kind::Value(Type::Str, Choices::Strs(vec!["en", "es"]));
    p.add(lang);
    p.add(value(
        "seed",
        Type::Int,
        Some("N".into()),
        Some(tr(
            "draw the session ids and tokens from N: the same ones each time it starts (for the \
             tests; default: at random)",
            &[],
        )),
    ));
    // C1's Rust-only flags
    p.add(value(
        "journal",
        Type::Str,
        Some(tr("FILE", &[])),
        Some(tr(
            "write the journal of the requests to FILE: a line of JSON each (for the tests)",
            &[],
        )),
    ));
    p.add(flag(
        "control",
        tr("answer the control API of the tests under /__sim/", &[]),
    ));
    p.add(value(
        "bind",
        Type::Str,
        Some("127.0.0.X".into()),
        Some(tr(
            "the address of its first listener, within 127.0.0.0/8 (for the tests; default \
             127.0.0.1)",
            &[],
        )),
    ));
    p.add(value(
        "sim_passwords",
        Type::Str,
        Some(tr("FILE", &[])),
        Some(tr(
            "a file that the simulators of one test process share: the hash of each password \
             they make, and the password",
            &[],
        )),
    ));
    p
}

/// The parsed options, with `cli.py`'s defaults.
struct Args {
    airos: Int,
    port: Int,
    user: String,
    password: String,
    restart: f64,
    test_time: Int,
    mode: String,
    mgmt_ip: Option<String>,
    dhcp_ip: String,
    advanced: bool,
    station: bool,
    web_follow: bool,
    discovery: Option<Int>,
    announce: Option<String>,
    announce_every: f64,
    emergency: Option<Int>,
    fw_update: Option<String>,
    no_setup_wizard: bool,
    first_setup: bool,
    factory_password: bool,
    airview_period: f64,
    verbose: bool,
    lang: Option<String>,
    seed: Option<Int>,
    journal: Option<String>,
    control: bool,
    bind: Option<String>,
    sim_passwords: Option<String>,
}

impl Args {
    fn new(namespace: &Namespace) -> Args {
        let get = |dest: &str| {
            namespace
                .iter()
                .find(|(d, _)| *d == dest)
                .map(|(_, value)| value.clone())
        };
        let text = |dest: &str| match get(dest) {
            Some(Value::Str(text)) => Some(text),
            _ => None,
        };
        let number = |dest: &str| match get(dest) {
            Some(Value::Int(value)) => Some(value),
            _ => None,
        };
        let float = |dest: &str, default: f64| match get(dest) {
            Some(Value::Float(value)) => value,
            _ => default,
        };
        let on = |dest: &str| matches!(get(dest), Some(Value::Bool(true)));
        Args {
            airos: number("airos").unwrap_or(Int::Small(8)),
            port: number("port").unwrap_or(Int::Small(8080)),
            user: text("user").unwrap_or_else(|| "ubnt".into()),
            password: text("password").unwrap_or_else(|| "ubnt".into()),
            restart: float("restart", 8.0),
            test_time: number("test_time").unwrap_or(Int::Small(180)),
            mode: text("mode").unwrap_or_else(|| "bridge".into()),
            mgmt_ip: text("mgmt_ip"),
            dhcp_ip: text("dhcp_ip").unwrap_or_else(|| "127.0.0.77".into()),
            advanced: on("advanced"),
            station: on("station"),
            web_follow: on("web_follow"),
            discovery: number("discovery"),
            announce: text("announce"),
            announce_every: float("announce_every", 60.0),
            emergency: number("emergency"),
            fw_update: text("fw_update"),
            no_setup_wizard: on("no_setup_wizard"),
            first_setup: on("first_setup"),
            factory_password: on("factory_password"),
            airview_period: float("airview_period", 1.0),
            verbose: on("verbose"),
            lang: text("lang"),
            seed: number("seed"),
            journal: text("journal"),
            control: on("control"),
            bind: text("bind"),
            sim_passwords: text("sim_passwords"),
        }
    }
}

/// Writes what argparse's exit wrote, and gives its code.
fn emit(exit: &Exit, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let _ = out.write_all(exit.stdout.as_bytes());
    let _ = err.write_all(exit.stderr.as_bytes());
    let _ = out.flush();
    u8::try_from(exit.code).unwrap_or(1)
}

/// The command line `args` of `prog` with the environment `env`: its checks, the banner, then
/// the simulator serving until the process ends. Returns the exit code of a command line that
/// does not start it.
pub fn run(
    prog: &str,
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    install(airos_tui_catalog::ES);
    set_language(detect_language_from(lang_arg(args), env));
    let parser = parser(prog, env("COLUMNS"));
    let a = match parser.parse_args(args) {
        Ok(namespace) => Args::new(&namespace),
        Err(exit) => return emit(&exit, out, err),
    };
    if let Some(lang) = a.lang.as_deref().filter(|lang| !lang.is_empty()) {
        set_language(lang);
    }
    let fail = |message: String, out: &mut dyn Write, err: &mut dyn Write| {
        emit(&parser.error(&message), out, err)
    };
    if let Some(ip) = a.mgmt_ip.as_deref().filter(|ip| !ip.is_empty())
        && !ip.starts_with("127.")
    {
        return fail(tr("--mgmt-ip must be within 127.0.0.0/8", &[]), out, err);
    }
    let mut fw_update = None;
    if let Some(value) = &a.fw_update {
        if a.airos.small() != Some(8) {
            return fail(tr("--fw-update only applies to airOS 8", &[]), out, err);
        }
        match fw_update_arg(value) {
            Some(version) => fw_update = Some(version),
            None => {
                let message = tr(
                    "--fw-update: \"{value}\" is not a version such as v8.7.20, nor \"offline\"",
                    &[("value", Arg::Str(value))],
                );
                return fail(message, out, err);
            }
        }
    }
    let bind = a.bind.as_deref().filter(|ip| !ip.is_empty());
    if bind.is_some_and(|ip| !ip.starts_with("127.")) {
        return fail(tr("--bind must be within 127.0.0.0/8", &[]), out, err);
    }
    let cannot_write = |path: &str, error: &str| {
        tr(
            "--journal: cannot write {path} ({error})",
            &[("path", Arg::Str(path)), ("error", Arg::Str(error))],
        )
    };
    let journal = match a.journal.as_deref() {
        None => None,
        Some(path) => match Journal::create(Path::new(path)) {
            Ok(journal) => Some(journal),
            Err(e) => return fail(cannot_write(path, &e.to_string()), out, err),
        },
    };
    if let Some(path) = a.sim_passwords.as_deref()
        && let Err(e) = passwords::share(Path::new(path))
    {
        let message = tr(
            "Could not open {path}: {error}",
            &[
                ("path", Arg::Str(path)),
                ("error", Arg::Str(&e.to_string())),
            ],
        );
        return fail(format!("--sim-passwords: {message}"), out, err);
    }
    let made = make_server(Make {
        version: a.airos.small().unwrap_or(8),
        port: a.port.small().unwrap_or(i64::MAX),
        user: &a.user,
        password: &a.password,
        restart: a.restart,
        test_secs: a.test_time,
        bind: bind.unwrap_or("127.0.0.1"),
        verbose: a.verbose,
        mode: &a.mode,
        mgmt_ip: a.mgmt_ip.as_deref(),
        dhcp_ip: &a.dhcp_ip,
        discovery_port: a.discovery.as_ref().map(|p| p.small().unwrap_or(i64::MAX)),
        station: a.station,
        announce: a.announce.as_deref(),
        announce_every: a.announce_every,
        emergency: a.emergency.as_ref().and_then(Int::small).unwrap_or(-1),
        fw_update: fw_update.as_deref(),
        web_follow: a.web_follow,
        setup_wizard: !a.no_setup_wizard,
        first_setup: a.first_setup,
        factory_password: a.factory_password,
        journal,
        control: a
            .control
            .then(|| -> Stop { Box::new(|| std::process::exit(0)) }),
    });
    let cannot_listen = |host: &str, port: &Int, error: &str, err: &mut dyn Write| {
        let address = format!("{host}:{}", port.text());
        let line = tr(
            "Cannot listen at {address}: {error}",
            &[("address", Arg::Str(&address)), ("error", Arg::Str(error))],
        );
        let _ = writeln!(err, "{line}");
        1
    };
    let simulator = match made {
        Ok(simulator) => simulator,
        Err(MakeError::Listen(host, error)) => return cannot_listen(&host, &a.port, &error, err),
        Err(MakeError::Discovery(error)) => {
            let port = a.discovery.unwrap_or(Int::Small(0));
            return cannot_listen("127.0.0.1", &port, &error, err);
        }
        Err(MakeError::Announce(error)) => {
            let message = tr(
                "--announce needs root or CAP_NET_RAW ({error})",
                &[("error", Arg::Str(&error))],
            );
            return fail(message, out, err);
        }
        Err(MakeError::Journal(error)) => {
            let path = a.journal.as_deref().unwrap_or_default();
            return fail(cannot_write(path, &error), out, err);
        }
        Err(MakeError::Device(error)) => {
            let _ = writeln!(err, "{error}");
            return 1;
        }
    };
    {
        let mut dev = simulator.shared.device();
        if a.advanced {
            for cfg in dev.configs() {
                cfg.insert("gui.network.advanced.status".into(), "enabled".into());
            }
        }
        dev.airview_period = a.airview_period;
        // (a seed past i64 draws as i64::MAX)
        dev.rng = a
            .seed
            .as_ref()
            .map(|seed| Random::new(seed.small().unwrap_or(i64::MAX)));
    }
    let host = a
        .mgmt_ip
        .as_deref()
        .filter(|ip| !ip.is_empty())
        .or(bind)
        .unwrap_or("127.0.0.1");
    let mut banner = vec![tr(
        "airOS {version} simulator ({mode}) at http://{host}:{port} (user {user}, password \
         {password}). Ctrl+C to exit.",
        &[
            ("version", Arg::Num(a.airos.text())),
            ("mode", Arg::Str(&a.mode)),
            ("host", Arg::Str(host)),
            ("port", Arg::Num(a.port.text())),
            ("user", Arg::Str(&a.user)),
            ("password", Arg::Str(&a.password)),
        ],
    )];
    match fw_update.as_deref() {
        Some("offline") => banner.push(tr(
            "\"Check Now\" fails, as on a device without internet.",
            &[],
        )),
        Some(version) => banner.push(tr(
            "\"Check Now\" finds the firmware {version}.",
            &[("version", Arg::Str(version))],
        )),
        None => {}
    }
    if a.mode == "router" {
        banner.push(tr(
            "PPPoE on the WAN: the simulated provider accepts {user} / {password}.",
            &[
                ("user", Arg::Str(tables::PPPOE_USER)),
                ("password", Arg::Str(tables::PPPOE_PASSWORD)),
            ],
        ));
    }
    for line in banner {
        let _ = writeln!(out, "{line}");
    }
    let _ = out.flush();
    if a.control
        && let Err(e) = thread::Builder::new().spawn(exit_with_stdin)
    {
        let _ = writeln!(err, "{e}");
        return 1;
    }
    simulator.serve_forever();
    0
}

/// Ends the process once its standard input does.
fn exit_with_stdin() {
    let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
    std::process::exit(0);
}

/// `airos-tui-simulator`'s entry point: the process's arguments through lexopt (AD-16), its
/// name as argparse's `prog` (the file name of the zeroth argument), its environment.
pub fn main() -> ExitCode {
    let mut parser = lexopt::Parser::from_env();
    let prog = parser
        .bin_name()
        .and_then(|name| Path::new(name).file_name())
        .map_or_else(
            || PROG.to_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
    let args: Vec<String> = parser
        .raw_args()
        .map(|raw| {
            raw.map(|arg: OsString| arg.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    let env = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
    ExitCode::from(run(
        &prog,
        &args,
        &env,
        &mut io::stdout(),
        &mut io::stderr(),
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    use super::{Args, PROG, fw_update_arg, parser};

    /// With no flag, every option that the Python has is its default (`defaults`, which
    /// `golden/capture.py` takes from `cli.py`'s parser), and the Rust-only ones are off.
    #[test]
    fn the_defaults_are_cli_pys() {
        let golden = include_str!("../tests/golden/cli.json");
        let golden: Json = serde_json::from_str(golden).unwrap();
        let namespace = parser(PROG, None).parse_args(&[]).unwrap();
        // (each field by its name: a new one does not compile until it is here)
        let Args {
            airos,
            port,
            user,
            password,
            restart,
            test_time,
            mode,
            mgmt_ip,
            dhcp_ip,
            advanced,
            station,
            web_follow,
            discovery,
            announce,
            announce_every,
            emergency,
            fw_update,
            no_setup_wizard,
            first_setup,
            factory_password,
            airview_period,
            verbose,
            lang,
            seed,
            journal,
            control,
            bind,
            sim_passwords,
        } = Args::new(&namespace);
        let ours = json!({
            "airos": airos.json(),
            "port": port.json(),
            "user": user,
            "password": password,
            "restart": restart,
            "test_time": test_time.json(),
            "mode": mode,
            "mgmt_ip": mgmt_ip,
            "dhcp_ip": dhcp_ip,
            "advanced": advanced,
            "station": station,
            "web_follow": web_follow,
            "discovery": discovery.map(|port| port.json()),
            "announce": announce,
            "announce_every": announce_every,
            "emergency": emergency.map(|code| code.json()),
            "fw_update": fw_update,
            "no_setup_wizard": no_setup_wizard,
            "first_setup": first_setup,
            "factory_password": factory_password,
            "airview_period": airview_period,
            "verbose": verbose,
            "lang": lang,
            "seed": seed.map(|seed| seed.json()),
        });
        assert_eq!(ours, golden["defaults"]);
        assert_eq!(
            (journal, control, bind, sim_passwords),
            (None, false, None, None)
        );
    }

    #[test]
    fn fw_update_arg_as_cli_py() {
        assert_eq!(fw_update_arg(" OffLine ").as_deref(), Some("offline"));
        assert_eq!(fw_update_arg("v8.7.20").as_deref(), Some("WA.v8.7.20"));
        assert_eq!(fw_update_arg("wa.V8.7.20").as_deref(), Some("WA.v8.7.20"));
        assert_eq!(fw_update_arg("8.7.20").as_deref(), Some("WA.v8.7.20"));
        for bad in [
            "",
            "8.7",
            "v8.7.20.1",
            "WAv8.7.20",
            "x8.7.20",
            "8.7.2a",
            "8..7",
        ] {
            assert_eq!(fw_update_arg(bad), None, "{bad}");
        }
    }
}
