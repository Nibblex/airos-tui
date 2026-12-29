//! The command line (C14, AD-44): a short parser on lexopt, with no abbreviations and no argparse
//! layout. It gives a value or a problem, and no text: what is said waits for the language, which
//! may come after what is wrong.

use std::ffi::{OsStr, OsString};

use airos_tui_core_config::port::py::{py_decimal, py_float, py_int};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_core_i18n::port::repr::repr;
use airos_tui_device_discovery::port::plans::parse_ports;
use airos_tui_device_limits::port::limits::fmt_g;
use airos_tui_io::active::ACTIVE_PORTS;
use airos_tui_io::airos::Scheme;
use airos_tui_io::data::DataDir;
use airos_tui_io::debug::DEBUG_FILE;
use airos_tui_io::neighbors::NEIGHBOR_LISTEN;

/// `DISCOVERY_SECONDS`: how long `--discover` asks by default.
pub const DISCOVERY_SECONDS: f64 = 3.0;
/// `LANGUAGES`.
const LANGUAGES: [&str; 2] = ["en", "es"];
/// `-u` and `--user`, as what is wrong names them.
const USER: &str = "-u/--user";
/// The columns of the help.
const WIDTH: usize = 79;

/// What a command line asks for, and the language in which to answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// The first `--lang`, whatever its value, also in a line that is wrong: `_lang_arg`.
    pub language: Option<String>,
    pub command: Result<Command, Problem>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Version,
    Help,
    Run(Options),
}

/// The options, with their defaults. An empty text is none, as for the Python. `--wait` is not here:
/// it is checked, and nothing uses it until E04 (E03-REQ-98).
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// `DEVICE`: the antenna to connect to or, with a search, where it looks.
    pub device: Option<String>,
    /// `--target`: where the searches look, the interface's too.
    pub target: Option<String>,
    /// The last `--user`.
    pub user: Option<String>,
    /// `--http` or `--https`: the one protocol to use.
    pub scheme: Option<Scheme>,
    pub discover: bool,
    pub timeout: f64,
    /// The seconds of `--listen`; with none, they depend on the target.
    pub listen: Option<f64>,
    /// Whether it searches actively too, with or without `--discover`.
    pub active_scan: bool,
    /// The web's ports that the active search asks.
    pub ports: Vec<u16>,
    pub json: bool,
    pub debug: bool,
    /// The last `--lang`.
    pub language: Option<String>,
}

impl Options {
    /// Where `--discover` and `--active-scan` look, if the line says it: `--target` wins.
    pub fn place(&self) -> Option<&str> {
        self.target.as_deref().or(self.device.as_deref())
    }
}

/// What is wrong in a command line, with the option as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// An option that there is not, a second `DEVICE`, or a flag with a value.
    Unknown(String),
    NoValue(&'static str),
    NotSeconds(&'static str, String),
    NotPorts,
    /// A `--wait` that is not from 0 to 120.
    NotWait,
    NotLanguage(String),
    /// An option, after another one that it does not go with.
    NotWith(&'static str, &'static str),
}

impl Problem {
    /// What to say of it, as argparse says it under the usage.
    pub fn text(&self) -> String {
        let of = |option: &str, message: String| {
            tr("argument %(argument_name)s: %(message)s", &[])
                .replace("%(argument_name)s", option)
                .replace("%(message)s", &message)
        };
        let message = match self {
            Self::Unknown(what) => tr("unrecognized arguments: %s", &[]).replace("%s", what),
            Self::NoValue(option) => of(option, tr("expected one argument", &[])),
            Self::NotSeconds(option, value) => of(
                option,
                tr("invalid %(type)s value: %(value)r", &[])
                    .replace("%(type)s", "float")
                    .replace("%(value)r", &repr(value)),
            ),
            Self::NotPorts => of(
                "--ports",
                tr("ports from 1 to 65535, separated by commas", &[]),
            ),
            Self::NotWait => of("--wait", tr("from 0 to 120 seconds", &[])),
            Self::NotWith(option, other) => of(
                option,
                tr("not allowed with argument %s", &[]).replace("%s", other),
            ),
            Self::NotLanguage(value) => of(
                "--lang",
                tr("invalid choice: %(value)r (choose from %(choices)s)", &[])
                    .replace("%(choices)s", &LANGUAGES.join(", "))
                    .replace("%(value)r", &repr(value)),
            ),
        };
        format!("airos-tui: error: {message}")
    }
}

/// Reads the arguments, without the program's name. `--version` and `--help` end it where they
/// are, as the first thing that is wrong does.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Parsed {
    let args: Vec<OsString> = args.into_iter().collect();
    Parsed {
        language: language(&args),
        command: command(lexopt::Parser::from_args(args)),
    }
}

/// `_lang_arg`: the value of the first `--lang`.
fn language(args: &[OsString]) -> Option<String> {
    for (i, arg) in args.iter().enumerate() {
        let arg = arg.to_string_lossy();
        if arg == "--" {
            break;
        }
        if arg == "--lang"
            && let Some(language) = args.get(i + 1)
        {
            return Some(language.to_string_lossy().into_owned());
        }
        if let Some(language) = arg.strip_prefix("--lang=") {
            return Some(language.to_owned());
        }
    }
    None
}

fn command(mut parser: lexopt::Parser) -> Result<Command, Problem> {
    use lexopt::Arg::{Long, Short, Value};

    let mut options = Options {
        device: None,
        target: None,
        user: None,
        scheme: None,
        discover: false,
        timeout: DISCOVERY_SECONDS,
        listen: None,
        active_scan: false,
        ports: ACTIVE_PORTS.to_vec(),
        json: false,
        debug: false,
        language: None,
    };
    // (`-h=x` keeps its `=`: what is wrong is named as it is written)
    parser.set_short_equals(false);
    // (its one error is a value that a flag left, and `flag` leaves none)
    while let Some(arg) = parser.next().map_err(|e| Problem::Unknown(e.to_string()))? {
        match arg {
            Long("version") => return flag(&mut parser, "--version").map(|()| Command::Version),
            Long("help") => return flag(&mut parser, "--help").map(|()| Command::Help),
            Short('h') => return flag(&mut parser, "-h").map(|()| Command::Help),
            Long("discover") => {
                flag(&mut parser, "--discover")?;
                options.discover = true;
            }
            Long("active-scan") => {
                flag(&mut parser, "--active-scan")?;
                options.active_scan = true;
            }
            Long("json") => {
                flag(&mut parser, "--json")?;
                options.json = true;
            }
            Long("debug") => {
                flag(&mut parser, "--debug")?;
                options.debug = true;
            }
            Long("target") => options.target = Some(value(&mut parser, "--target")?),
            Long("user") => options.user = Some(value(&mut parser, USER)?),
            // (`-u=x` is `x`, also with the `=` that the parser keeps)
            Short('u') => {
                let joined = parser.optional_value();
                let user = joined.map(|user| {
                    let user = user.to_string_lossy();
                    user.strip_prefix('=').unwrap_or(&user).to_owned()
                });
                options.user = Some(user.map_or_else(|| value(&mut parser, USER), Ok)?);
            }
            Long("http") => only(&mut parser, &mut options, Scheme::Http)?,
            Long("https") => only(&mut parser, &mut options, Scheme::Https)?,
            Long("wait") => {
                let wait = py_int(&value(&mut parser, "--wait")?);
                if !wait.is_ok_and(|wait| (0..=120).contains(&wait)) {
                    return Err(Problem::NotWait);
                }
            }
            Long("timeout") => options.timeout = seconds(&mut parser, "--timeout")?,
            Long("listen") => options.listen = Some(seconds(&mut parser, "--listen")?),
            Long("ports") => options.ports = ports(&mut parser)?,
            Long("lang") => {
                let language = value(&mut parser, "--lang")?;
                if !LANGUAGES.contains(&language.as_str()) {
                    return Err(Problem::NotLanguage(language));
                }
                options.language = Some(language);
            }
            Long(other) => return Err(Problem::Unknown(format!("--{other}"))),
            Short(other) => return Err(Problem::Unknown(format!("-{other}"))),
            Value(given) => {
                let given = given.to_string_lossy().into_owned();
                if options.device.is_some() {
                    return Err(Problem::Unknown(given));
                }
                options.device = Some(given);
            }
        }
    }
    for text in [&mut options.device, &mut options.target, &mut options.user] {
        text.take_if(|text| text.is_empty());
    }
    Ok(Command::Run(options))
}

/// `--http` or `--https`, which do not go together.
fn only(parser: &mut lexopt::Parser, options: &mut Options, scheme: Scheme) -> Result<(), Problem> {
    let (option, other) = match scheme {
        Scheme::Http => ("--http", "--https"),
        Scheme::Https => ("--https", "--http"),
    };
    flag(parser, option)?;
    match options.scheme.replace(scheme) {
        Some(before) if before != scheme => Err(Problem::NotWith(option, other)),
        _ => Ok(()),
    }
}

/// An option with no value: `--json=1` and `-hx` are errors.
fn flag(parser: &mut lexopt::Parser, option: &str) -> Result<(), Problem> {
    match parser.optional_value() {
        None => Ok(()),
        Some(value) => {
            let joint = if option.starts_with("--") { "=" } else { "" };
            let value = value.to_string_lossy();
            Err(Problem::Unknown(format!("{option}{joint}{value}")))
        }
    }
}

/// The value of an option, after `=` or in the next argument, if that is no option itself.
fn value(parser: &mut lexopt::Parser, option: &'static str) -> Result<String, Problem> {
    let joined = parser.optional_value();
    let value = joined.or_else(|| {
        let mut rest = parser.try_raw_args()?;
        rest.next_if(|next| !is_option(next))
    });
    let value = value.ok_or(Problem::NoValue(option))?;
    Ok(value.to_string_lossy().into_owned())
}

/// Whether an argument is an option, as argparse tells it: it starts with `-`, and it is not that
/// alone, nor starts as a negative number (`-\.?\d`), nor holds a space.
fn is_option(arg: &OsStr) -> bool {
    let arg = arg.to_string_lossy();
    let Some(rest) = arg.strip_prefix('-').filter(|rest| !rest.is_empty()) else {
        return false;
    };
    let digits = rest.strip_prefix('.').unwrap_or(rest);
    !digits.starts_with(|c| py_decimal(c).is_some()) && !arg.contains(' ')
}

fn seconds(parser: &mut lexopt::Parser, option: &'static str) -> Result<f64, Problem> {
    let text = value(parser, option)?;
    py_float(&text).ok_or(Problem::NotSeconds(option, text))
}

/// `_ports_arg`: `--ports`, from 1 to 65535, separated by commas.
fn ports(parser: &mut lexopt::Parser) -> Result<Vec<u16>, Problem> {
    let found = parse_ports(&value(parser, "--ports")?).map_err(|_| Problem::NotPorts)?;
    let found: Result<Vec<u16>, _> = found.into_iter().map(u16::try_from).collect();
    found.map_err(|_| Problem::NotPorts)
}

/// `--help`: the usage, what the program does, each option and where the password comes from. `--wait`,
/// which nothing uses yet, is not in it (E03-REQ-96.1).
#[expect(
    clippy::too_many_lines,
    reason = "it is one text, with an entry for each option (E02-REQ-77)"
)]
pub fn help(dir: &DataDir) -> String {
    let (device, sec, ports) = (tr("DEVICE", &[]), tr("SEC", &[]), tr("PORTS", &[]));
    let user = tr("USER", &[]);
    let usual = ACTIVE_PORTS.map(|port| port.to_string()).join(",");
    let seconds = |x: f64| [("seconds", Arg::Num(fmt_g(x)))];
    let path = dir.path().join(DEBUG_FILE).display().to_string();
    let options = [
        (
            device.clone(),
            tr(
                "IP or name of the device (also http://IP:port or https://IP)",
                &[],
            ),
        ),
        (
            format!("-u {user}, --user {user}"),
            tr("user (asked by default; it is usually ubnt)", &[]),
        ),
        (
            "--http".to_owned(),
            tr("use HTTP without trying HTTPS", &[]),
        ),
        ("--https".to_owned(), tr("use HTTPS only", &[])),
        (
            "--discover".to_owned(),
            tr(
                concat!(
                    "list the airOS antennas on the network (Ubiquiti discovery, CDP and ",
                    "LLDP) and exit; the device, if you give it, is where to look"
                ),
                &[],
            ),
        ),
        (
            "--target IP".to_owned(),
            tr(
                concat!(
                    "where to look: a specific IP (it gets there even with routers in ",
                    "between), a range such as 10.3.0.0/24 (one of your networks, with ",
                    "its broadcast; any other, address by address, up to a /22) or the ",
                    "broadcast of one of your networks (only there); by default, all ",
                    "your networks. It also applies to the discovery of the connection ",
                    "screen and of Tools"
                ),
                &[],
            ),
        ),
        (
            format!("--timeout {sec}"),
            tr(
                "seconds asking with Ubiquiti discovery (default {seconds})",
                &seconds(DISCOVERY_SECONDS),
            ),
        ),
        (
            format!("--listen {sec}"),
            tr(
                concat!(
                    "seconds listening for the CDP and LLDP announcements, which cannot ",
                    "be asked for: they arrive about once a minute and only from your ",
                    "own link, and it needs root. Default: {seconds} when searching your ",
                    "networks, 0 with a target"
                ),
                &seconds(NEIGHBOR_LISTEN),
            ),
        ),
        (
            "--active-scan".to_owned(),
            tr(
                concat!(
                    "also search actively: each address of your networks (or of ",
                    "--target, up to a /22) is asked for its web, without a user or ",
                    "password; on your networks, ARP gives their MAC. It finds the ",
                    "antennas even with discovery, CDP and LLDP off; it implies ",
                    "--discover"
                ),
                &[],
            ),
        ),
        (
            format!("--ports {ports}"),
            tr(
                concat!(
                    "the web's ports the active search asks (default {ports}); also ",
                    "those the discovery screen proposes"
                ),
                &[("ports", Arg::Str(&usual))],
            ),
        ),
        (
            "--json".to_owned(),
            tr("with --discover, the list as JSON", &[]),
        ),
        (
            format!("--lang {{{}}}", LANGUAGES.join(",")),
            tr(
                "interface language (default: AIROS_LANG or the system locale)",
                &[],
            ),
        ),
        (
            "--debug".to_owned(),
            tr(
                concat!(
                    "save what is sent to the device and what it answers in {path}, ",
                    "only for you, with passwords, keys and session cookies hidden"
                ),
                &[("path", Arg::Str(&path))],
            ),
        ),
        (
            "--version".to_owned(),
            tr("show program's version number and exit", &[]),
        ),
        (
            "-h, --help".to_owned(),
            tr("show this help message and exit", &[]),
        ),
    ];
    let usage = [
        format!("{}airos-tui", tr("usage: ", &[])),
        "[-h]".to_owned(),
        format!("[-u {user}]"),
        "[--http | --https]".to_owned(),
        "[--discover]".to_owned(),
        "[--target IP]".to_owned(),
        format!("[--timeout {sec}]"),
        format!("[--listen {sec}]"),
        "[--active-scan]".to_owned(),
        format!("[--ports {ports}]"),
        "[--json]".to_owned(),
        format!("[--lang {{{}}}]", LANGUAGES.join(",")),
        "[--debug]".to_owned(),
        "[--version]".to_owned(),
        format!("[{device}]"),
    ];
    let usage = usage.iter().map(String::as_str);
    let what = tr(
        concat!(
            "Finds Ubiquiti airMAX antennas (airOS 8 and 6), connects to them and shows ",
            "their status. This version changes nothing in them."
        ),
        &[],
    );
    let password = tr(
        "The password is asked on screen or taken from AIROS_PASSWORD.",
        &[],
    );
    let mut out = format!(
        "{}\n{}\n",
        wrapped(usage, "", "    "),
        wrapped(what.split(' '), "", "")
    );
    for (option, text) in options {
        out += &format!(
            "  {option}\n{}",
            wrapped(text.split(' '), "      ", "      ")
        );
    }
    out + "\n" + &wrapped(password.split(' '), "", "")
}

/// Those words in lines of `WIDTH` columns at most, if none is longer: the first one after `first`,
/// and the others after `next`.
fn wrapped<'a>(words: impl Iterator<Item = &'a str>, first: &str, next: &str) -> String {
    let (mut out, mut line) = (String::new(), first.to_owned());
    let mut empty = true;
    for word in words {
        if !empty && line.chars().count() + 1 + word.chars().count() > WIDTH {
            out += &line;
            out.push('\n');
            next.clone_into(&mut line);
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line += word;
        empty = false;
    }
    out + &line + "\n"
}
