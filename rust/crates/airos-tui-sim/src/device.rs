//! The simulated device (`device.py`): its three configurations (flash, `/tmp/system.cfg` and
//! the one in use), its restarts and test mode, its sessions, the addresses it answers at, what
//! `status.cgi` tells, and airOS 8's maintenance: backups, firmware, the first setup, the factory
//! reset, the passwords, the management radio, the warnings and the support file. Its tools and
//! live data (ping, traceroute, the speed test, discovery, airView) are `tools.rs`'s, and its
//! firewall, port forwarding and DHCP listings `listings.rs`'s: more `impl Device` blocks. airOS 6
//! shares it, with its own `status.cgi` and `apply_running`. Its answer to Ubiquiti discovery and
//! its CDP and LLDP announcements are here too; `discovery.rs` and `announce.rs` send them.
//!
//! A configuration is an `IndexMap`, as a Python dict: a key set again keeps its place, a new
//! key goes last. Where the Python raises (an `int()` of a bad value, a listener that cannot
//! open), a method returns `Err` with the exception's text. The Python's regexes are the `regex`
//! crate's, compiled once, as rust/RULES.md's Regexes rule writes them.

use std::cmp::Ordering;
use std::fs::File;
use std::io::Read;
use std::sync::LazyLock;

use airos_tui_sim_cfgfile::port::cfg;
use airos_tui_sim_data::port::py;
use airos_tui_sim_data::port::pyrandom::Random;
use airos_tui_sim_data::port::tables;
use airos_tui_sim_frames::port::frames::{LLDP_TRUE, ip_bytes};
use airos_tui_sim_frames::port::{cdp_frame, lldp_frame};
use indexmap::IndexMap;
use md5::{Digest, Md5};
use regex::Regex;
use regex::bytes::Regex as BytesRegex;
use serde_json::{Map, Value, json};

use crate::argparse::int_text;
use crate::clock;
use crate::passwords;
use crate::pyfloat::py_float;
use crate::support;
use crate::tools::Speedtest;

/// A configuration: `key=value`, in the dict's order.
pub type Cfg = IndexMap<String, String>;

/// `on_address`: tells the servers an address and port the device answers at.
pub type OnAddress = Box<dyn Fn(&str, i64) -> Result<(), String> + Send + Sync>;

/// What a timer runs on the device, under its lock.
pub type Task = fn(&mut Device) -> Result<(), String>;

/// `threading.Timer(delay, task).start()`: the server runs `task` on the device after `delay`
/// seconds, in a thread of its own, taking the device's lock as the Python's `with self.lock`.
pub type Timer = Box<dyn Fn(f64, Task) -> Result<(), String> + Send + Sync>;

/// `parse_cfg(text)`, through `sim-cfgfile`.
pub fn parse_cfg(text: &str) -> Cfg {
    cfg::parse(text)
        .into_iter()
        .map(|(key, value)| {
            let value = match value {
                Value::String(text) => text,
                other => other.to_string(),
            };
            (key, value)
        })
        .collect()
}

/// `cfg_text(c)`, through `sim-cfgfile` (the map escaped as the bridge writes a dict).
pub fn cfg_text(c: &Cfg) -> Result<String, String> {
    let map: Map<String, Value> = c
        .iter()
        .map(|(key, value)| (key.clone(), Value::String(value.clone())))
        .collect();
    airos_tui_sim_cfgfile::port::cfg_text(py::escaped(map))
}

/// A pattern compiled once (rust/RULES.md, Regexes). The patterns below are constants that
/// compile (a unit test checks each); were one not to, it would match nothing.
pub(crate) fn compiled(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

/// `PASSWORD_RE` (`data.py:16`, `^(users\.\d+\.password|mac-telnetd\.users\.\d+\.password)$`):
/// `re.match` from `\A`, `\d` Unicode's decimal digits, `$` also before one final newline.
static PASSWORD_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    compiled(r"\A(?:users\.\d+\.password|mac-telnetd\.users\.\d+\.password)\n?\z")
});

/// `BACKUP_PART_RE` (`data.py:15`, `^### PART.*###$` with `re.M`): lines end at `\n` only, and
/// `.` takes any other char, `\r` included.
static BACKUP_PART_RE: LazyLock<Option<Regex>> = LazyLock::new(|| compiled(r"(?m)^### PART.*###$"));

/// `setup_backup_problem`'s `#+\s*([^.]+\.v[^.]+\..*)` (`device.py:196`) for `re.match`, with
/// Python's `\s` (`str.isspace`, U+001C to U+001F included).
static FIRMWARE_LINE_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| compiled(r"\A#+[\s\x1c-\x1f]*([^.]+\.v[^.]+\..*)"));

/// `check_firmware`'s `rb"\b([A-Z0-9]+)\.(v\d+\.\d+\.\d+[0-9A-Za-z.-]*)"` (`device.py:238`), a
/// bytes pattern: ASCII `\b` and `\d`.
static FIRMWARE_NAME_RE: LazyLock<Option<BytesRegex>> =
    LazyLock::new(|| BytesRegex::new(r"(?-u)\b([A-Z0-9]+)\.(v\d+\.\d+\.\d+[0-9A-Za-z.-]*)").ok());

/// `PASSWORD_RE.match(key)`: `users.N.password` or `mac-telnetd.users.N.password`.
pub fn is_password_key(key: &str) -> bool {
    PASSWORD_RE.as_ref().is_some_and(|re| re.is_match(key))
}

/// `{k: ("-" if PASSWORD_RE.match(k) else v) for k, v in c.items()}`: its passwords masked.
pub fn masked(c: &Cfg) -> Cfg {
    c.iter()
        .map(|(k, v)| {
            let v = if is_password_key(k) { "-" } else { v };
            (k.clone(), v.to_owned())
        })
        .collect()
}

/// `BOARD[version]`, copied: each device has its own (`Device::board`).
fn board(version: i64) -> Cfg {
    let pairs = tables::BOARD.iter().find(|(v, _)| *v == version);
    pairs
        .map_or(&[][..], |(_, pairs)| pairs)
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// `MODEL[version]` or `FIRMWARE[version]`.
fn by_version(table: &[(i64, &'static str)], version: i64) -> &'static str {
    table
        .iter()
        .find(|(v, _)| *v == version)
        .map_or("", |(_, text)| text)
}

/// `bytes.fromhex(MAC)`.
fn mac_bytes() -> Vec<u8> {
    let digits: Vec<u8> = tables::MAC
        .chars()
        .filter_map(|c| c.to_digit(16)?.try_into().ok())
        .collect();
    digits
        .chunks(2)
        .map(|pair| pair[0] << 4 | pair[1])
        .collect()
}

/// `n.to_bytes(size, "big")`'s error for an int that does not fit.
fn too_big<E>(_: E) -> String {
    "OverflowError: int too big to convert".to_owned()
}

/// Discovery's TLV: `bytes([kind]) + len(value).to_bytes(2, "big") + value`, appended to `out`.
fn discovery_tlv(out: &mut Vec<u8>, kind: u8, value: &[u8]) -> Result<(), String> {
    out.push(kind);
    out.extend(u16::try_from(value.len()).map_err(too_big)?.to_be_bytes());
    out.extend(value);
    Ok(())
}

/// `BACKUP_PART_RE.split(text)[-1]`: what follows the last match, or the whole text.
fn last_backup_part(text: &str) -> &str {
    let last = BACKUP_PART_RE
        .as_ref()
        .and_then(|re| re.find_iter(text).last());
    last.map_or(text, |m| &text[m.end()..])
}

/// `str.splitlines()`: the lines of a text, split at any of Python's line boundaries.
fn py_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| {
        matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        )
    })
}

/// `FIRMWARE_LINE_RE.match(line)`'s group, for a line of `splitlines()` (no `\n` in it).
fn firmware_line(line: &str) -> Option<&str> {
    let caps = FIRMWARE_LINE_RE.as_ref()?.captures(line)?;
    caps.get(1).map(|group| group.as_str())
}

/// `FIRMWARE_NAME_RE.search(head)`'s two groups.
fn firmware_name(head: &[u8]) -> Option<(&[u8], &[u8])> {
    let caps = FIRMWARE_NAME_RE.as_ref()?.captures(head)?;
    Some((caps.get(1)?.as_bytes(), caps.get(2)?.as_bytes()))
}

/// `_cc(text)` of a form's text: `int()`, or 0 where it raises; `None` for an int past `i64`,
/// which is no country.
fn cc_of(text: &str) -> Option<i64> {
    match py::py_int(text) {
        Ok(cc) => Some(cc),
        Err(e) if e == py::INT_TOO_LARGE => None,
        Err(_) => Some(0),
    }
}

/// `cc in COUNTRIES`.
fn is_country(cc: Option<i64>) -> bool {
    cc.is_some_and(|cc| tables::COUNTRIES.iter().any(|(code, _)| *code == cc))
}

/// `re.fullmatch(rf"{prefix}(\d+){suffix}", key)`'s group: the Unicode decimal digits between.
pub(crate) fn numbered<'a>(key: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    let digits = key.strip_prefix(prefix)?.strip_suffix(suffix)?;
    let decimal = !digits.is_empty() && digits.chars().all(|c| py::py_decimal(c).is_some());
    decimal.then_some(digits)
}

/// An int as Python's `int()` gives it, which may not fit an `i64`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Int {
    Small(i64),
    /// Its `str()`.
    Big(String),
}

impl Int {
    /// `int(text)`.
    pub fn parse(text: &str) -> Result<Int, String> {
        match py::py_int(text) {
            Ok(value) => Ok(Int::Small(value)),
            Err(error) if error == py::INT_TOO_LARGE => Ok(Int::Big(int_text(text))),
            Err(error) => Err(error),
        }
    }

    /// The value in JSON: a number, or `sim-data`'s `$int` marker past `i64`.
    pub fn json(&self) -> Value {
        match self {
            Int::Small(value) => json!(value),
            Int::Big(text) => json!({"$int": text}),
        }
    }

    /// The value for comparisons and small sums: past `i64`, a value past any other.
    pub fn saturated(&self) -> i128 {
        match self {
            Int::Small(value) => i128::from(*value),
            Int::Big(text) if text.starts_with('-') => -(1_i128 << 100),
            Int::Big(_) => 1 << 100,
        }
    }

    pub fn is_zero(&self) -> bool {
        *self == Int::Small(0)
    }

    /// `self // 1000`.
    fn floor_div_1000(&self) -> Int {
        match self {
            Int::Small(value) => Int::Small(value.div_euclid(1000)),
            Int::Big(text) => {
                let (negative, digits) = match text.strip_prefix('-') {
                    Some(digits) => (true, digits),
                    None => (false, text.as_str()),
                };
                let (high, low) = digits.split_at(digits.len().saturating_sub(3));
                let mut high = if high.is_empty() {
                    "0".to_owned()
                } else {
                    high.to_owned()
                };
                if negative && low.chars().any(|c| c != '0') {
                    high = increment(&high);
                }
                let text = if negative { format!("-{high}") } else { high };
                Int::parse(&text).unwrap_or(Int::Big(text))
            }
        }
    }

    /// `str(self)`.
    pub fn text(&self) -> String {
        match self {
            Int::Small(value) => value.to_string(),
            Int::Big(text) => text.clone(),
        }
    }

    /// `float(self)`, correctly rounded (`as` and `parse` round to nearest, ties to even, as
    /// CPython does); past the floats, Python's `OverflowError`.
    pub fn to_f64(&self) -> Result<f64, String> {
        let x = match self {
            Int::Small(value) => *value as f64,
            Int::Big(text) => text.parse::<f64>().unwrap_or(f64::INFINITY),
        };
        if x.is_infinite() {
            return Err("OverflowError: int too large to convert to float".to_owned());
        }
        Ok(x)
    }
}

/// Two magnitudes' digits, without leading zeros.
fn cmp_digits(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// Ints by value, as Python orders them (`sorted` of a set of them).
impl Ord for Int {
    fn cmp(&self, other: &Int) -> Ordering {
        if let (Int::Small(a), Int::Small(b)) = (self, other) {
            return a.cmp(b);
        }
        let (a, b) = (self.text(), other.text());
        match (a.strip_prefix('-'), b.strip_prefix('-')) {
            (None, None) => cmp_digits(&a, &b),
            (Some(a), Some(b)) => cmp_digits(b, a),
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
        }
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Int) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `x` against `i` as Python compares a float with an int (`float_richcompare`): exactly, by the
/// float's whole part and then its fraction; `None` for NaN, which every comparison calls false.
pub fn cmp_float_int(x: f64, i: &Int) -> Option<Ordering> {
    if x.is_nan() {
        return None;
    }
    if x.is_infinite() {
        return Some(if x > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Less
        });
    }
    let whole = x.trunc();
    // (a whole float's `{:.0}` is its exact digits)
    let text = format!("{whole:.0}");
    let int = Int::parse(&text).unwrap_or(Int::Big(text));
    let fraction = (x - whole).partial_cmp(&0.0).unwrap_or(Ordering::Equal);
    Some(int.cmp(i).then(fraction))
}

/// A decimal text plus one.
fn increment(digits: &str) -> String {
    let mut out: Vec<u8> = digits.bytes().rev().collect();
    let mut carry = true;
    for digit in out.iter_mut() {
        if !carry {
            break;
        }
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            carry = false;
        }
    }
    if carry {
        out.push(b'1');
    }
    out.iter().rev().map(|&b| char::from(b)).collect()
}

/// `int(x)` of a float: truncated; NaN and the infinities raise as in Python.
pub fn int_of_float(x: f64) -> Result<i64, String> {
    if x.is_nan() {
        return Err("ValueError: cannot convert float NaN to integer".to_owned());
    }
    if x.is_infinite() {
        return Err("OverflowError: cannot convert float infinity to integer".to_owned());
    }
    Ok(x.trunc() as i64)
}

/// `int(x) + 86400 * 3`, `status.cgi`'s uptime. Past `i64` it is the nearest one, where the Python
/// writes every digit: a known difference, which the maintainer accepted.
fn uptime(x: f64) -> Result<i64, String> {
    int_of_float(x)?; // (its errors)
    let up = (x.trunc() as i128).saturating_add(86400 * 3);
    Ok(up.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64)
}

/// A float in JSON: a number, or `sim-data`'s `$num` marker for what JSON lacks.
pub fn float_json(x: f64) -> Value {
    match x {
        _ if x.is_nan() => json!({"$num": "NaN"}),
        f64::INFINITY => json!({"$num": "Infinity"}),
        f64::NEG_INFINITY => json!({"$num": "-Infinity"}),
        _ => json!(x),
    }
}

/// `next(m for m in range(1, 9) if …)`-style lookups read `c.get(f"…{m}…")`.
pub(crate) fn get<'a>(c: &'a Cfg, key: &str) -> Option<&'a str> {
    c.get(key).map(String::as_str)
}

/// `c.get(key) or default`: the value when it is not empty.
pub(crate) fn get_or<'a>(c: &'a Cfg, key: &str, default: &'a str) -> &'a str {
    get(c, key).filter(|v| !v.is_empty()).unwrap_or(default)
}

/// `_netconf_by_role(c, role)` (`device.py:25`).
fn netconf_by_role(c: &Cfg, role: &str) -> Result<Option<i64>, String> {
    let mut items: Vec<(&String, &String)> = c.iter().collect();
    items.sort();
    for (key, value) in items {
        if let Some(n) = numbered(key, "netconf.", ".role")
            && value == role
            && get(c, &format!("netconf.{n}.status")) == Some("enabled")
        {
            return py::py_int(n).map(Some);
        }
    }
    Ok(None)
}

/// What a session keeps, as each web's dict: airOS 8's `{"csrf": …}`, airOS 6's
/// `{"auth": …, "token": …}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Session {
    V8 {
        csrf: String,
    },
    V6 {
        /// Whether it has logged in.
        auth: bool,
        /// The hidden token its forms carry.
        token: String,
    },
}

/// The simulated device. Each field keeps `Device.__init__`'s name and first value.
pub struct Device {
    pub version: i64,
    pub user: String,
    /// `None` after a backup whose password hash no simulated device made.
    pub password: Option<String>,
    pub restart: f64,
    pub test_secs: Int,
    pub pw_hash: String,
    pub ip_follow: bool,
    pub follow: bool,
    pub web_follow: bool,
    /// Where its first server listens: `(mgmt_ip or bind, port)`.
    pub at: (String, i64),
    pub dhcp_ip: String,
    /// Its board's table, `BOARD[version]` as it starts: the Python's devices share one, which a
    /// test changes before it starts a device; here the control API changes this device's.
    pub board: Cfg,
    pub saved: Cfg,
    pub system: Cfg,
    pub running: Cfg,
    pub modified: bool,
    /// Each session by its id, in their order.
    pub sessions: IndexMap<String, Session>,
    /// Where `token` draws from: `None`, at random; `Random::new(N)` with `--seed N`.
    pub rng: Option<Random>,
    pub down_until: f64,
    pub wizard: bool,
    pub setup_pending: bool,
    pub factory_password: bool,
    pub setup_before_backup: Option<(bool, bool)>,
    pub survey_until: Option<f64>,
    pub backup_loaded: bool,
    pub fw_version: String,
    pub fw_pending: Option<String>,
    pub fw_third_party: bool,
    pub emerg_reason: i64,
    pub provmode_until: Option<f64>,
    pub pings: i64,
    /// The speed test in progress.
    pub speedtest: Option<Speedtest>,
    pub speedtest_speedup: f64,
    pub airview_period: f64,
    pub airview_frame: i64,
    pub airview_at: f64,
    /// The last read `/airviewdata.cgi` gave (its payload's `json.dumps`), until a new one.
    pub airview_cache: Option<Vec<u8>>,
    pub on_vlan: bool,
    pub fw_available: Option<String>,
    pub fw_download_seconds: f64,
    pub fw_download_started: Option<f64>,
    pub flash_delay: f64,
    pub radio_caps: i64,
    pub fw_check_error: bool,
    pub unms_state: i64,
    pub kicked_until: IndexMap<String, f64>,
    pub test_until: Option<f64>,
    pub boot: f64,
    pub events: Vec<String>,
    pub on_address: Option<OnAddress>,
    /// How the device starts a `threading.Timer` (the flash with `flash_delay`); the server sets
    /// it.
    pub timer: Option<Timer>,
    pub ppp_up_at: f64,
    pub ui_lang: String,
    pub prev_running: Option<Cfg>,
    pub running_cfg_at: f64,
}

/// `Device(...)`'s arguments.
pub struct Setup<'a> {
    pub version: i64,
    pub user: &'a str,
    pub password: &'a str,
    pub restart: f64,
    pub test_secs: Int,
    pub mode: &'a str,
    pub mgmt_ip: Option<&'a str>,
    pub dhcp_ip: &'a str,
    pub station: bool,
}

impl Device {
    /// `Device.__init__` (`device.py:33-113`).
    pub fn new(setup: &Setup<'_>) -> Result<Device, String> {
        let net = if setup.mode == "router" {
            tables::NET_ROUTER
        } else {
            tables::NET_BRIDGE
        };
        let extra = if setup.version == 8 {
            tables::V8_EXTRA
        } else {
            tables::V6_EXTRA
        };
        let mut c = parse_cfg(&format!("{}{net}{extra}", tables::COMMON_CFG));
        let pw_hash = passwords::sim_hash(setup.password)?;
        c.insert("users.1.name".into(), setup.user.into());
        c.insert("users.1.password".into(), pw_hash.clone());
        if setup.station {
            let station = tables::STATION.iter().find(|(v, _)| *v == setup.version);
            for (key, value) in station.map_or(&[][..], |(_, pairs)| pairs) {
                c.insert((*key).into(), (*value).into());
            }
        }
        if c.contains_key("mac-telnetd.users.1.password") {
            c.insert("mac-telnetd.users.1.password".into(), pw_hash.clone());
        }
        let mgmt_ip = setup.mgmt_ip.filter(|ip| !ip.is_empty());
        if let Some(ip) = mgmt_ip {
            let role = if setup.mode == "router" {
                "lan"
            } else {
                "mlan"
            };
            let n = netconf_by_role(&c, role)?.map_or("None".to_owned(), |n| n.to_string());
            c.insert(format!("netconf.{n}.ip"), ip.into());
            if setup.mode == "router" {
                let base = ip.rsplit_once('.').map_or(ip, |(base, _)| base);
                c.insert("dhcpd.1.start".into(), format!("{base}.100"));
                c.insert("dhcpd.1.end".into(), format!("{base}.200"));
            }
        }
        let now = clock::now();
        Ok(Device {
            version: setup.version,
            user: setup.user.into(),
            password: Some(setup.password.into()),
            restart: setup.restart,
            test_secs: setup.test_secs.clone(),
            pw_hash,
            ip_follow: mgmt_ip.is_some(),
            follow: mgmt_ip.is_some(),
            web_follow: false,
            at: (mgmt_ip.unwrap_or("127.0.0.1").into(), 0),
            dhcp_ip: setup.dhcp_ip.into(),
            board: board(setup.version),
            saved: c.clone(),
            system: c.clone(),
            running: c,
            modified: false,
            sessions: IndexMap::new(),
            rng: None,
            down_until: 0.0,
            wizard: false,
            setup_pending: false,
            factory_password: false,
            setup_before_backup: None,
            survey_until: None,
            backup_loaded: false,
            fw_version: if setup.version == 8 {
                "v8.7.19"
            } else {
                "v6.3.16"
            }
            .into(),
            fw_pending: None,
            fw_third_party: false,
            emerg_reason: -1,
            provmode_until: None,
            pings: 0,
            speedtest: None,
            speedtest_speedup: 1.0,
            airview_period: 1.0,
            airview_frame: 0,
            airview_at: now,
            airview_cache: None,
            on_vlan: false,
            fw_available: None,
            fw_download_seconds: 0.0,
            fw_download_started: None,
            flash_delay: 0.0,
            radio_caps: 8192,
            fw_check_error: false,
            unms_state: 0,
            kicked_until: IndexMap::new(),
            test_until: None,
            boot: now,
            events: Vec::new(),
            on_address: None,
            timer: None,
            ppp_up_at: now,
            ui_lang: "en".into(),
            prev_running: None,
            running_cfg_at: 0.0,
        })
    }

    /// `token()`: a new session id or token, 32 lowercase hex digits (C5): 16 bytes of
    /// `/dev/urandom` or, with `--seed`, the next `getrandbits(128)`.
    pub fn token(&mut self) -> Result<String, String> {
        if let Some(rng) = &mut self.rng {
            let words = rng.getrandbits(128); // (the least significant word first)
            return Ok(words.iter().rev().map(|w| format!("{w:08x}")).collect());
        }
        let mut bytes = [0_u8; 16];
        File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|e| format!("OSError: /dev/urandom: {e}"))?;
        Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Its board's table as its web gives it: a `key=value` line each.
    pub fn board_text(&self) -> String {
        self.board
            .iter()
            .map(|(k, v)| format!("{k}={v}\n"))
            .collect()
    }

    /// `login_name()`: the administrator of the configuration in use.
    pub fn login_name(&self) -> &str {
        get_or(&self.running, "users.1.name", &self.user)
    }

    /// `tick()`: test mode over, the saved configuration back.
    pub fn tick(&mut self) -> Result<(), String> {
        if self.test_until.is_some_and(|until| clock::now() >= until) {
            self.system = self.saved.clone();
            self.running = self.saved.clone();
            self.test_until = None;
            self.modified = false;
            self.soft_restart(1.0)?;
            self.events.push("test-expired".into());
        }
        Ok(())
    }

    /// `soft_restart(factor)`: no answer for `restart * factor` seconds, and the servers told
    /// where it now answers.
    pub fn soft_restart(&mut self, factor: f64) -> Result<(), String> {
        self.down_until = clock::now() + self.restart * factor;
        self.ppp_up_at = self.down_until + 1.0;
        if let Some(on_address) = &self.on_address {
            for (ip, port) in self.endpoints()? {
                on_address(&ip, port)?;
            }
        }
        Ok(())
    }

    /// `apply_running(new)` (`device.py:122-127`): airOS 6 starts using `new`
    /// (`rc.softrestart`); until `running_cfg_at`, `pppinfo.cgi` reads the one of before.
    pub fn apply_running(&mut self, new: Cfg) -> Result<(), String> {
        self.prev_running = Some(std::mem::replace(&mut self.running, new));
        self.soft_restart(1.0)?;
        self.running_cfg_at = self.down_until + 2.0;
        Ok(())
    }

    /// `time.time() + restart + test_secs`, a float: when a test mode started now ends.
    pub(crate) fn test_deadline(&self) -> Result<f64, String> {
        Ok(clock::now() + self.restart + self.test_secs.to_f64()?)
    }

    /// `_reboot()` (`server.py:87-94`).
    pub fn reboot(&mut self) -> Result<(), String> {
        self.system = self.saved.clone();
        self.running = self.saved.clone();
        self.test_until = None;
        self.modified = false;
        self.backup_loaded = false;
        self.sessions.clear();
        self.boot = clock::now();
        self.soft_restart(2.0)?;
        self.events.push("reboot".into());
        Ok(())
    }

    /// `apply_backup()` (`device.py:219-232`): a backup waiting is used and saved.
    pub fn apply_backup(&mut self) -> Result<(), String> {
        self.running = self.system.clone();
        self.saved = self.system.clone();
        self.backup_loaded = false;
        self.setup_before_backup = None;
        self.user = get_or(&self.running, "users.1.name", &self.user).to_owned();
        if get(&self.running, "users.1.password") != Some(self.pw_hash.as_str()) {
            self.pw_hash = get(&self.running, "users.1.password")
                .unwrap_or("")
                .to_owned();
            self.password = passwords::password_of(&self.pw_hash);
        }
        self.soft_restart(1.0)?;
        self.events.push("backup-applied".into());
        Ok(())
    }

    /// The three configurations, to change each alike.
    fn configs(&mut self) -> [&mut Cfg; 3] {
        [&mut self.saved, &mut self.system, &mut self.running]
    }

    /// `factory_reset()` (`device.py:149-168`): the configuration it starts with (bridge,
    /// access point, user and password ubnt) and a reboot; the address stays.
    pub fn factory_reset(&mut self) -> Result<(), String> {
        let extra = if self.version == 8 {
            tables::V8_EXTRA
        } else {
            tables::V6_EXTRA
        };
        let mut c = parse_cfg(&format!(
            "{}{}{extra}",
            tables::COMMON_CFG,
            tables::NET_BRIDGE
        ));
        self.user = "ubnt".into();
        self.password = Some("ubnt".into());
        self.pw_hash = passwords::sim_hash("ubnt")?;
        c.insert("users.1.name".into(), "ubnt".into());
        c.insert("users.1.password".into(), self.pw_hash.clone());
        if c.contains_key("mac-telnetd.users.1.password") {
            c.insert("mac-telnetd.users.1.password".into(), self.pw_hash.clone());
        }
        self.saved = c.clone();
        self.system = c.clone();
        self.running = c;
        self.test_until = None;
        self.modified = false;
        self.backup_loaded = false;
        self.sessions.clear();
        self.setup_pending = self.wizard;
        self.factory_password = false;
        self.setup_before_backup = None;
        self.boot = clock::now();
        self.soft_restart(2.0)?;
        self.events.push("reset".into());
        Ok(())
    }

    /// `backup_file()` (`device.py:170-180`): `cfg.cgi`'s backup, as its backupcfg makes it.
    pub fn backup_file(&self) -> Result<String, String> {
        let mut head = vec![
            format!("# {}", int_of_float(clock::now())?),
            format!("#WA.{}", self.fw_version),
        ];
        // (`BOARD[8]`, whatever its version: only airOS 8's web asks for it)
        let other = (self.version != 8).then(|| board(8));
        let board = other.as_ref().unwrap_or(&self.board);
        head.extend(board.iter().map(|(k, v)| format!("{k}={v}")));
        let digest = Md5::digest(format!("{}\n", head.join("\n")).as_bytes());
        head.push(digest.iter().map(|b| format!("{b:02x}")).collect());
        let sha512 = get(&self.system, "users.1.password").is_some_and(|p| p.starts_with("$6$"));
        let mut out = "### PART ###\n".to_owned();
        for line in &head {
            out.push_str(&format!("#{line}\n"));
        }
        let kind = if sha512 { "SHA512 " } else { "" };
        out.push_str(&format!("### PART {kind}###\n"));
        out.push_str(&cfg_text(&self.system)?);
        Ok(out)
    }

    /// `backup_config(text)`: the configuration of a backup, its last part.
    pub fn backup_config(text: &str) -> Cfg {
        parse_cfg(last_backup_part(text))
    }

    /// `setup_backup_problem(text)` (`device.py:187-202`): the first setup's check of a backup,
    /// `None` or its error.
    pub fn setup_backup_problem(text: &str) -> Option<&'static str> {
        let new = Self::backup_config(text);
        let structure = ["radio.status", "radio.1.status"]
            .iter()
            .all(|k| matches!(get(&new, k), Some("enabled" | "disabled")));
        if !structure {
            return Some("Invalid configuration file structure");
        }
        let Some(fw) = py_lines(text).find_map(firmware_line) else {
            return Some("Error reading firmware version from uploaded config.");
        };
        let kind = fw.split('.').next().unwrap_or(fw);
        if kind != "WA" && kind != "XC" {
            return Some(
                "Uploaded configuration file is not compatible with current firmware version",
            );
        }
        None
    }

    /// `upload_backup(data)` (`device.py:204-217`): the file's last part waits to be applied;
    /// a password missing from it is kept. `false` without `radio.status=enabled`.
    pub fn upload_backup(&mut self, data: &[u8]) -> bool {
        let mut new = Self::backup_config(&String::from_utf8_lossy(data));
        if get(&new, "radio.status") != Some("enabled") {
            return false;
        }
        for (k, v) in &self.system {
            if is_password_key(k) && !new.contains_key(k) {
                new.insert(k.clone(), v.clone());
            }
        }
        self.system = new;
        self.backup_loaded = true;
        self.events.push("backup-uploaded".into());
        true
    }

    /// `check_firmware(data)` (`device.py:234-247`): `/fwupl.cgi`'s answer.
    pub fn check_firmware(&mut self, data: &[u8]) -> Value {
        let head = &data[..data.len().min(512)];
        let name = firmware_name(head);
        let Some((arch, version)) = name.filter(|_| data.starts_with(b"UBNT")) else {
            return json!({"code": 1, "err": 101, "message": "Invalid firmware file"});
        };
        if arch != b"WA" {
            return json!({"code": 1, "err": 68, "message": "Wrong firmware architecture"});
        }
        let pending = format!("WA.{}", String::from_utf8_lossy(version));
        self.fw_pending = Some(pending.clone());
        self.fw_third_party = head.windows(11).any(|w| w == b"third-party");
        self.events.push("fw-uploaded".into());
        json!({"code": 0, "version": pending, "thirdParty": self.fw_third_party})
    }

    /// `flash_firmware()` (`device.py:249-259`): it writes the pending firmware and reboots
    /// with it. Without one, the Python's exception.
    pub fn flash_firmware(&mut self) -> Result<(), String> {
        let pending = self
            .fw_pending
            .as_deref()
            .ok_or("AttributeError: 'NoneType' object has no attribute 'split'")?;
        let (_, version) = pending
            .split_once('.')
            .ok_or("IndexError: list index out of range")?;
        self.fw_version = version.to_owned();
        self.fw_pending = None;
        self.fw_third_party = false;
        self.system = self.saved.clone();
        self.running = self.saved.clone();
        self.test_until = None;
        self.backup_loaded = false;
        self.sessions.clear();
        self.boot = clock::now();
        self.soft_restart(3.0)?;
        self.events.push("fw-flashed".into());
        Ok(())
    }

    /// `warnings_info()`: `GET /api/warnings`.
    pub fn warnings_info(&self) -> Value {
        let pending = self.fw_pending.as_deref().unwrap_or("");
        json!({"isDefaultPasswd": self.password.as_deref() == Some("ubnt"),
               "customScripts": false, "isWatchdogReset": 0, "label": 0, "chAvailable": false,
               "emergReasonCode": self.emerg_reason,
               "firmware": {"isThirdParty": self.fw_third_party, "requirePasswd": false,
                            "version": pending, "uploaded": !pending.is_empty()}})
    }

    /// `support_file()` (`device.py:373-391`): `/support.cgi`'s `.tar.gz`, its folder
    /// `support-WA-<mac>` with the uptime, `status.cgi` and the configuration in use (passwords
    /// masked).
    pub fn support_file(&self) -> Result<Vec<u8>, String> {
        let folder = format!("support-WA-{}", tables::MAC.to_lowercase());
        let uptime = format!("{}\n", int_of_float(clock::now() - self.boot)?);
        let status = py::dumps_indented(&self.status()?, 1)?;
        let system = cfg_text(&masked(&self.running))?;
        support::tar_gz(
            &folder,
            &[
                ("uptime", uptime),
                ("status.cgi.txt", status),
                ("system.cfg", system),
            ],
        )
    }

    /// `set_ro_password(password)`: `/pwd.cgi` with `ro=1`, saved at once, the account on.
    pub fn set_ro_password(&mut self, password: &str) -> Result<(), String> {
        let digest = passwords::sim_hash(password)?;
        for c in self.configs() {
            c.insert("users.2.password".into(), digest.clone());
            c.insert("users.2.status".into(), "enabled".into());
        }
        self.events.push("ro-password".into());
        Ok(())
    }

    /// `management_radio(start)`: `POST /api/provmode`, on for 15 minutes or off; its web server
    /// restarts.
    pub fn management_radio(&mut self, start: bool) -> Result<(), String> {
        self.provmode_until = start.then(|| clock::now() + 900.0);
        self.soft_restart(0.5)?;
        let event = if start {
            "provmode-start"
        } else {
            "provmode-stop"
        };
        self.events.push(event.into());
        Ok(())
    }

    /// `set_password(password)`: `/pwd.cgi`, the administrator's new password, saved at once.
    pub fn set_password(&mut self, password: &str) -> Result<(), String> {
        self.password = Some(password.to_owned());
        self.pw_hash = passwords::sim_hash(password)?;
        let hash = self.pw_hash.clone();
        for c in self.configs() {
            c.insert("users.1.password".into(), hash.clone());
            if c.contains_key("mac-telnetd.users.1.password") {
                c.insert("mac-telnetd.users.1.password".into(), hash.clone());
            }
        }
        self.events.push("password".into());
        Ok(())
    }

    /// `first_setup(form)` (`device.py:427-478`): airOS 8's `POST /api/auth` with
    /// `device_setup`, its checks in the Python's order. The country and language (`first`) and
    /// a new administrator, then its quick restart; or a backup (`new_config`) that waits to be
    /// applied. `None`, or the error it answers. A field missing from the form is `None`, which
    /// equals a `None` password (an unknown backup's).
    pub fn first_setup(
        &mut self,
        form: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<String>, String> {
        let error = |text: &str| Ok(Some(text.to_owned()));
        let kind = form("device_setup");
        let (first, cfg) = (
            kind.as_deref() == Some("first"),
            kind.as_deref() == Some("cfg"),
        );
        let backup = form("new_config").filter(|b| !b.is_empty());
        let ccode = form("new_ccode").filter(|cc| !cc.is_empty());
        if first && ccode.is_none() {
            return error("Missing device setup params.");
        }
        if first && !self.setup_pending {
            return error("Device setup is already complete.");
        }
        if !first && !(self.setup_pending || self.factory_password) {
            return error(if cfg {
                "Cannot upload backup config because device is already setup."
            } else {
                "Cannot create new username & password because they are already setup."
            });
        }
        if form("username").as_deref() != Some(self.login_name())
            || form("password") != self.password
        {
            return error("Invalid credentials");
        }
        if cfg && backup.is_none() {
            return error("Please provide backup config for device setup.");
        }
        let cc = ccode.as_deref().and_then(cc_of);
        if first && !is_country(cc) {
            return error("Invalid country code");
        }
        let cc = cc.unwrap_or(0);
        let lang = form("new_lang")
            .filter(|l| !l.is_empty())
            .unwrap_or_else(|| "en_US".into());
        if let Some(backup) = backup.filter(|_| first || cfg) {
            if let Some(problem) = Self::setup_backup_problem(&backup) {
                return error(problem);
            }
            let mut new = Self::backup_config(&backup);
            if first {
                new.insert("radio.countrycode".into(), cc.to_string());
                new.insert("radio.1.countrycode".into(), cc.to_string());
                new.insert("gui.language".into(), lang);
            }
            self.setup_before_backup = Some((self.setup_pending, self.factory_password));
            self.system = new;
            self.backup_loaded = true;
            self.setup_pending = false;
            self.factory_password = false;
            self.events.push("first-setup-backup".into());
            return Ok(None);
        }
        let user = form("new_username").filter(|u| !u.is_empty());
        let password = form("new_password").filter(|p| !p.is_empty());
        let (Some(user), Some(password)) = (user, password) else {
            return error("Please provide username and password for user setup.");
        };
        if first {
            self.change_country(cc)?;
        }
        self.pw_hash = passwords::sim_hash(&password)?;
        self.user = user.clone();
        self.password = Some(password);
        let hash = self.pw_hash.clone();
        for c in self.configs() {
            c.insert("users.1.name".into(), user.clone());
            c.insert("users.1.password".into(), hash.clone());
            if c.contains_key("mac-telnetd.users.1.password") {
                c.insert("mac-telnetd.users.1.password".into(), hash.clone());
            }
            if first {
                c.insert("gui.language".into(), lang.clone());
            }
        }
        self.setup_pending = false;
        self.factory_password = false;
        self.soft_restart(0.5)?;
        self.events.push("first-setup".into());
        Ok(None)
    }

    /// `change_country(cc)` (`device.py:480-492`): both country keys (and the mode of a dual-band
    /// board in `auto`), saved, and `rc.softrestart save`.
    pub fn change_country(&mut self, cc: i64) -> Result<(), String> {
        let mut c = self.system.clone();
        c.insert("radio.countrycode".into(), cc.to_string());
        c.insert("radio.1.countrycode".into(), cc.to_string());
        let modes = py::py_int(get_or(&self.board, "radio.1.ieee_modes", "0"))?;
        if modes & 5 != 0 && modes & 10 != 0 && get_or(&c, "radio.1.ieee_mode", "auto") == "auto" {
            let mode = if tables::channels(cc).len() >= 3 {
                "11acvht80"
            } else {
                "11nght40"
            };
            c.insert("radio.1.ieee_mode".into(), mode.into());
        }
        self.system = c.clone();
        self.running = c.clone();
        self.saved = c;
        self.test_until = None;
        self.soft_restart(1.0)?;
        self.events.push("country".into());
        Ok(())
    }

    // -- where it answers --------------------------------------------------------------------

    fn dhcp_on(&self, dev: &str) -> bool {
        let c = &self.running;
        get(c, "dhcpc.status") == Some("enabled")
            && (1..9).any(|m| {
                get(c, &format!("dhcpc.{m}.devname")) == Some(dev)
                    && get(c, &format!("dhcpc.{m}.status")) == Some("enabled")
            })
    }

    fn mgmt_blocked(&self, dev: &str) -> bool {
        let c = &self.running;
        get(c, "iptables.sys.mgmt.status") == Some("enabled")
            && (1..9).any(|m| {
                matches!(get(c, &format!("iptables.sys.mgmt.{m}.devname")), Some(d) if d == dev || d == "ppp+")
                    && get(c, &format!("iptables.sys.mgmt.{m}.status")) == Some("enabled")
            })
    }

    /// `iface_ip(n)`: the IP of `netconf.n`, the one DHCP gives when it is on.
    pub fn iface_ip(&self, n: &str) -> String {
        let c = &self.running;
        if self.dhcp_on(get_or(c, &format!("netconf.{n}.devname"), "")) {
            return self.dhcp_ip.clone();
        }
        get_or(c, &format!("netconf.{n}.ip"), "0.0.0.0").to_owned()
    }

    /// `reachable_ips()` (`device.py:529-546`).
    pub fn reachable_ips(&self) -> Vec<String> {
        let c = &self.running;
        let router = matches!(get(c, "netmode"), Some("router" | "soho"));
        let (mut first, mut then) = (Vec::new(), Vec::new());
        let mut items: Vec<(&String, &String)> = c.iter().collect();
        items.sort();
        for (key, role) in items {
            let Some(n) = numbered(key, "netconf.", ".role") else {
                continue;
            };
            if get(c, &format!("netconf.{n}.status")) != Some("enabled") {
                continue;
            }
            let dev = get_or(c, &format!("netconf.{n}.devname"), "");
            if (router && role == "lan") || (!router && role == "mlan") {
                if !router && !self.vlan_ports(dev).is_empty() && !self.on_its_vlan(dev) {
                    continue;
                }
                first.push(self.iface_ip(n));
            } else if router && role == "wan" && !self.mgmt_blocked(dev) {
                then.push(self.iface_ip(n));
            }
        }
        first
            .into_iter()
            .chain(then)
            .filter(|ip| !ip.is_empty() && ip != "0.0.0.0")
            .collect()
    }

    /// `endpoints()`: where its web answers. A port past `i64` stays past any real one.
    pub fn endpoints(&self) -> Result<Vec<(String, i64)>, String> {
        let (ip, mut port) = (self.at.0.clone(), self.at.1);
        if self.web_follow {
            let text = get(&self.running, "httpd.port").unwrap_or("");
            let digits: String = text
                .chars()
                .take_while(|&c| py::py_decimal(c).is_some())
                .collect();
            if !digits.is_empty() {
                port = match Int::parse(&digits)? {
                    Int::Small(value) => value,
                    Int::Big(_) => i64::MAX,
                };
            }
        }
        let ips = if self.ip_follow {
            self.reachable_ips()
        } else {
            vec![ip]
        };
        Ok(ips.into_iter().map(|ip| (ip, port)).collect())
    }

    /// `_vlan_ports(dev)`: the ports of bridge `dev` when it is made only of VLANs.
    fn vlan_ports(&self, dev: &str) -> Vec<String> {
        let c = &self.running;
        let bridge = c.iter().find_map(|(k, v)| {
            (v == dev)
                .then(|| numbered(k, "bridge.", ".devname"))
                .flatten()
        });
        let Some(b) = bridge else {
            return Vec::new();
        };
        let prefix = format!("bridge.{b}.port.");
        let ports: Vec<String> = c
            .iter()
            .filter(|(k, _)| numbered(k, &prefix, ".devname").is_some())
            .map(|(_, v)| v.clone())
            .collect();
        if !ports.is_empty() && ports.iter().all(|p| p.contains('.')) {
            ports
        } else {
            Vec::new()
        }
    }

    /// `_on_its_vlan(dev)`: this computer reaches the management on its VLAN.
    fn on_its_vlan(&self, dev: &str) -> bool {
        let c = &self.running;
        let on = [
            "ebtables.status",
            "ebtables.sys.status",
            "ebtables.sys.vlan.status",
        ]
        .iter()
        .all(|k| get(c, k) == Some("enabled"));
        if !self.on_vlan || !on {
            return false;
        }
        let rules: Vec<(Option<&str>, Option<&str>)> = c
            .iter()
            .filter_map(|(k, v)| {
                let n = numbered(k, "ebtables.sys.vlan.", ".status")?;
                (v == "enabled").then(|| {
                    (
                        get(c, &format!("ebtables.sys.vlan.{n}.devname")),
                        get(c, &format!("ebtables.sys.vlan.{n}.id")),
                    )
                })
            })
            .collect();
        self.vlan_ports(dev)
            .iter()
            .filter(|p| p.starts_with("eth"))
            .any(|p| match p.split_once('.') {
                Some((d, id)) => rules.contains(&(Some(d), Some(id))),
                None => false,
            })
    }

    // -- status.cgi --------------------------------------------------------------------------

    /// `radio_up()`: no netconf entry of `ath0` with `up` disabled.
    pub fn radio_up(&self) -> bool {
        let c = &self.running;
        !c.iter().any(|(k, v)| {
            v == "ath0"
                && numbered(k, "netconf.", ".devname")
                    .is_some_and(|n| get(c, &format!("netconf.{n}.up")) == Some("disabled"))
        })
    }

    /// `v8_stations()` (`device.py:269-287`).
    pub fn v8_stations(&self) -> Result<Vec<Value>, String> {
        let now = clock::now();
        let kicked = self
            .kicked_until
            .get("68:D7:9A:11:22:33")
            .copied()
            .unwrap_or(0.0);
        if now < kicked || !self.radio_up() {
            return Ok(Vec::new());
        }
        let up = (now - self.boot).max(0.0);
        Ok(vec![json!({
            "mac": "68:D7:9A:11:22:33", "signal": -58, "rssi": 38, "noisefloor": -96,
            "chainrssi": [37, 34, 0], "distance": 1200, "lastip": "192.168.1.21",
            "uptime": 5400, "tx_latency": 2, "dl_avg_linkscore": 88,
            "ul_avg_linkscore": 92,
            "stats": {"rx_bytes": int_of_float(up * 250_000.0)?,
                      "tx_bytes": int_of_float(up * 500_000.0)?,
                      "rx_pps": 180, "tx_pps": 320},
            "airmax": {"dl_capacity": 210000, "ul_capacity": 190000,
                       "rx": {"cinr": 28, "usage": 31}, "tx": {"cinr": 27, "usage": 52}},
            "remote": {"hostname": "Client-North-01", "signal": -60, "rssi": 36,
                       "noisefloor": -96, "rx_chainmask": 3, "chainrssi": [35, 33, 0],
                       "platform": "LiteBeam 5AC",
                       "version": "WA.ar934x.v8.7.19.48279.250811.0636"}
        })])
    }

    /// `pppoe_state()` (`device.py:129-147`): `{"error": …}` or the session.
    pub fn pppoe_state(&self) -> Result<Value, String> {
        let entry = |c: &Cfg| -> Option<i64> {
            let k = (1..9).find(|m| get(c, &format!("ppp.{m}.status")) == Some("enabled"));
            if get(c, "ppp.status") == Some("enabled") {
                k
            } else {
                None
            }
        };
        let now = clock::now();
        let mut seen = &self.running;
        if self.version == 6
            && let Some(prev) = &self.prev_running
            && now < self.running_cfg_at
        {
            seen = prev;
        }
        if entry(seen).is_none() {
            return Ok(json!({"error": "PPPoE is not enabled."}));
        }
        let c = &self.running;
        let Some(k) = entry(c) else {
            return Ok(json!({"error": "Not connected"}));
        };
        if get(c, &format!("ppp.{k}.name")) != Some(tables::PPPOE_USER)
            || get(c, &format!("ppp.{k}.password")) != Some(tables::PPPOE_PASSWORD)
            || get(c, &format!("ppp.{k}.require.mppe128")) == Some("enabled")
            || now < self.ppp_up_at
        {
            return Ok(json!({"error": "Not connected"}));
        }
        let mut session: Map<String, Value> = tables::PPPOE_SESSION
            .iter()
            .map(|(k, v)| ((*k).to_owned(), json!(v)))
            .collect();
        session.insert(
            "duration".into(),
            json!(int_of_float(now - self.ppp_up_at)?),
        );
        Ok(Value::Object(session))
    }

    /// `interfaces()` (`device.py:774-797`).
    pub fn interfaces(&self) -> Result<Vec<Value>, String> {
        let c = &self.running;
        let mut items: Vec<(&String, &String)> = c.iter().collect();
        items.sort();
        let mut out = Vec::new();
        for (key, dev) in items {
            let Some(n) = numbered(key, "netconf.", ".devname") else {
                continue;
            };
            let ip = self.iface_ip(n);
            let mut status = json!({"plugged": 1});
            if self.version == 8 {
                status["ipaddr"] = json!(ip);
                if dev.starts_with("ath") {
                    let up = (clock::now() - self.boot).max(0.0);
                    status["rx_bytes"] = json!(int_of_float(up * 250_000.0)?);
                    status["tx_bytes"] = json!(int_of_float(up * 500_000.0)?);
                }
            }
            let on = dev != "ath0" || self.radio_up();
            out.push(
                json!({"ifname": dev, "hwaddr": "68:D7:9A:98:FB:FF", "enabled": on,
                            "status": status}),
            );
        }
        let ppp = self.pppoe_state()?;
        if ppp.get("error").is_none() {
            let mut status = json!({"plugged": 1, "tx_bytes": 15628, "rx_bytes": 10677});
            if self.version == 8 {
                status["ipaddr"] = ppp.get("iplocal").cloned().unwrap_or(Value::Null);
            }
            out.push(
                json!({"ifname": "ppp0", "hwaddr": "00:00:00:00:00:00", "enabled": true,
                            "status": status}),
            );
        }
        Ok(out)
    }

    /// `_dhcpd_entries()`.
    pub(crate) fn dhcpd_entries(&self) -> Vec<String> {
        let c = &self.running;
        if get(c, "dhcpd.status") == Some("disabled") {
            return Vec::new();
        }
        let mut keys: Vec<&String> = c.keys().collect();
        keys.sort();
        keys.into_iter()
            .filter_map(|k| numbered(k, "dhcpd.", ".devname"))
            .filter(|n| get(c, &format!("dhcpd.{n}.status")) != Some("disabled"))
            .map(str::to_owned)
            .collect()
    }

    /// `airview_state()`: 0 disabled, 3 while the management radio has it, 2 running.
    pub fn airview_state(&self) -> i64 {
        if get(&self.running, "airview.status") == Some("disabled") {
            return 0;
        }
        if self
            .provmode_until
            .is_some_and(|until| until != 0.0 && clock::now() < until)
        {
            return 3;
        }
        2
    }

    fn services(&self) -> Value {
        let c = &self.running;
        let router = get_or(c, "netmode", "bridge") != "bridge";
        let dhcpc = get(c, "dhcpc.status") == Some("enabled")
            && (1..9).any(|m| get(c, &format!("dhcpc.{m}.status")) == Some("enabled"));
        json!({"dhcpc": dhcpc, "dhcpd": router && !self.dhcpd_entries().is_empty(),
               "dhcp6d_stateful": false, "pppoe": get(c, "ppp.status") == Some("enabled"),
               "airview": self.airview_state()})
    }

    fn firewall(&self) -> Value {
        let c = &self.running;
        let bridge = get_or(c, "netmode", "bridge") == "bridge";
        let on = |key: &str| get(c, key) == Some("enabled");
        json!({"iptables": !bridge && on("iptables.sys.fw.status"),
               "ebtables": bridge && on("ebtables.sys.fw.status"),
               "ip6tables": !bridge && on("ip6tables.sys.fw6.status"),
               "eb6tables": bridge && on("ebtables.sys.fw6.status")})
    }

    fn polling(&self) -> Result<Value, String> {
        let c = &self.running;
        let flex = Int::parse(get_or(c, "radio.1.polling_ff_flex", "0"))?;
        let dur = Int::parse(get_or(c, "radio.1.polling_ff_dur", "0"))?;
        let fixed = !dur.is_zero() && flex.is_zero();
        let mut out = json!({"dl_capacity": 210000, "ul_capacity": 190000, "fixed_frame": fixed,
                             "gps_sync": false,
                             "ff_cap_rep": get(c, "radio.1.ff_cap_rep") == Some("1")});
        if get(c, "radio.1.ptpmode") == Some("0") {
            out["flex_mode"] = flex.json();
        }
        if fixed {
            out["ff_frame_dur"] = dur.floor_div_1000().json();
        }
        Ok(out)
    }

    /// `effective_power()` (`device.py:832-848`): capped by the hardware and the country.
    pub fn effective_power(&self) -> Result<i64, String> {
        let c = &self.running;
        let field = |key: &str| get(&self.board, key).unwrap_or("");
        let lo = Int::parse(field("radio.1.txpower.min"))?.saturated();
        let hi = Int::parse(field("radio.1.txpower.max"))?.saturated();
        let mut power = Int::parse(get_or(c, "radio.1.txpower", "0"))?
            .saturated()
            .min(hi);
        let obey = get(c, "radio.1.reg_obey") == Some("enabled")
            && (self.version == 8 || get(c, "radio.1.obey").unwrap_or("enabled") == "enabled");
        if obey {
            let bw = Int::parse(get_or(c, "radio.1.chanbw", "20"))?.saturated();
            let freq = Int::parse(get_or(c, "radio.1.freq", "0"))?.saturated();
            let cc = match get(c, "radio.countrycode").filter(|v| !v.is_empty()) {
                Some(text) => json!(text),
                None => json!(484),
            };
            let chans = tables::channels(tables::cc(&cc)?);
            let mut eirps: Vec<i128> = chans
                .iter()
                .filter(|&&(f, _, w, _)| i128::from(w) == bw && i128::from(f) == freq)
                .map(|&(_, _, _, e)| i128::from(e))
                .collect();
            if eirps.is_empty() {
                eirps = chans
                    .iter()
                    .filter(|&&(_, _, w, _)| i128::from(w) == bw)
                    .map(|&(_, _, _, e)| i128::from(e))
                    .collect();
            }
            if let Some(max) = eirps.iter().max() {
                let gain = Int::parse(get_or(c, "radio.1.antenna.gain", "0"))?.saturated();
                let loss = Int::parse(get_or(c, "radio.1.cable.loss", "0"))?.saturated();
                power = power.min(max.saturating_sub(gain).saturating_add(loss));
            }
        }
        Ok(lo
            .max(power)
            .clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64)
    }

    // -- what it tells its network -----------------------------------------------------------

    /// Its host name: `c.get("resolv.host.1.name") or "airOS"`.
    fn host_name(&self) -> &str {
        get_or(&self.running, "resolv.host.1.name", "airOS")
    }

    /// `discovery_reply()` (`device.py:799-814`): its answer to a v1 query of Ubiquiti
    /// discovery, `01 00`, the length of the rest, and its TLVs.
    pub fn discovery_reply(&self) -> Result<Vec<u8>, String> {
        let (c, mac) = (&self.running, mac_bytes());
        let mut ips = self.reachable_ips();
        if ips.is_empty() {
            ips.push("0.0.0.0".to_owned());
        }
        let up = int_of_float(clock::now() - self.boot)?.saturating_add(86400 * 3);
        let ap = get_or(c, "radio.1.mode", "").to_lowercase() == "master";
        let addresses: Vec<Vec<u8>> = ips
            .iter()
            .map(|ip| Ok([&mac[..], &ip_bytes(ip)?].concat()))
            .collect::<Result<_, String>>()?;
        if up < 0 {
            return Err("OverflowError: can't convert negative int to unsigned".to_owned());
        }
        let up = u32::try_from(up).map_err(too_big)?.to_be_bytes();
        let short_model = if self.version == 8 {
            "LBE-5AC-Gen2"
        } else {
            "NSM5"
        };
        let mut body = Vec::new();
        for address in &addresses {
            discovery_tlv(&mut body, 0x02, address)?;
        }
        for (kind, value) in [
            (0x01, &mac[..]),
            (0x0A, &up),
            (0x0B, self.host_name().as_bytes()),
            (0x0C, short_model.as_bytes()),
            (0x0D, get_or(c, "wireless.1.ssid", "").as_bytes()),
            (0x0E, &[if ap { 3 } else { 2 }]),
            (0x14, by_version(tables::MODEL, self.version).as_bytes()),
            (0x03, by_version(tables::FIRMWARE, self.version).as_bytes()),
        ] {
            discovery_tlv(&mut body, kind, value)?;
        }
        let length = u16::try_from(body.len()).map_err(too_big)?.to_be_bytes();
        Ok([&[1, 0], &length[..], &body].concat())
    }

    /// `announcements()` (`device.py:816-830`): the CDP and LLDP frames it would send now, as
    /// its configuration says: CDP if `discovery.cdp.status` is enabled; LLDP only on airOS 8,
    /// on unless `discovery.lldp.status` says otherwise.
    pub fn announcements(&self) -> Result<Vec<Vec<u8>>, String> {
        let (c, mac, name) = (&self.running, mac_bytes(), self.host_name());
        let (ips, port) = (self.reachable_ips(), "eth0".to_owned());
        let firmware = by_version(tables::FIRMWARE, self.version);
        let model = by_version(tables::MODEL, self.version);
        let mut out = Vec::new();
        if get(c, "discovery.cdp.status") == Some("enabled") {
            out.push(cdp_frame(
                mac.clone(),
                name.to_owned(),
                ips.clone(),
                port.clone(),
                firmware.to_owned(),
                model.to_owned(),
                180,
            )?);
        }
        let lldp = get(c, "discovery.lldp.status")
            .is_none_or(|status| LLDP_TRUE.contains(&status.to_lowercase().as_str()));
        if self.version == 8 && lldp {
            let description = format!("{model} {firmware}");
            out.push(lldp_frame(
                mac.clone(),
                mac,
                port,
                name.to_owned(),
                description,
                ips,
                240,
            )?);
        }
        Ok(out)
    }

    /// `status()` (`device.py:852-917`), each web's own.
    pub fn status(&self) -> Result<Value, String> {
        if self.version == 8 {
            self.status_v8()
        } else {
            self.status_v6()
        }
    }

    /// airOS 6's (`device.py:900-917`): its model ends in a space, its firmware is a constant,
    /// and its frequency a text (`None MHz` without `radio.1.freq`).
    fn status_v6(&self) -> Result<Value, String> {
        let c = &self.running;
        let ap = get(c, "radio.1.mode").unwrap_or("").to_lowercase() == "master";
        let up = uptime(clock::now() - self.boot)?;
        let host = json!({"hostname": self.host_name(),
                          "devmodel": "NanoStation M5 (simulated) ",
                          "fwversion": "v6.3.16", "fwprefix": "XW",
                          "netrole": get_or(c, "netmode", "bridge"), "uptime": up,
                          "cpuload": 100.0, "cputotal": 195292633, "cpubusy": 11092563,
                          "totalram": 63627264, "freeram": 42516480});
        let wireless = json!({
            "mode": if ap { "ap" } else { "sta" },
            "essid": get(c, "wireless.1.ssid"),
            "channel": 149,
            "frequency": format!("{} MHz", get(c, "radio.1.freq").unwrap_or("None")),
            "opmode": get_or(c, "radio.1.ieee_mode", "11naht20").to_uppercase(),
            "signal": -61, "rssi": 35, "noisef": -96, "rx_chainmask": 3,
            "chainrssi": [33, 31, 0],
            "txpower": self.effective_power()?, "distance": 750,
            "ccq": 987, "txrate": "130", "rxrate": "117", "security": "WPA2",
            "count": i64::from(self.radio_up()),
            "chanbw": Int::parse(get_or(c, "radio.1.chanbw", "20"))?.json(),
            "polling": {"quality": 86, "capacity": 62},
        });
        Ok(json!({"host": host, "wireless": wireless, "interfaces": self.interfaces()?}))
    }

    /// airOS 8's (`device.py:857-899`).
    fn status_v8(&self) -> Result<Value, String> {
        let c = &self.running;
        let now = clock::now();
        let ap = get(c, "radio.1.mode").unwrap_or("").to_lowercase() == "master";
        let up = uptime(now - self.boot)?;
        let name = self.host_name();
        let height = match get(c, "system.height").filter(|v| !v.is_empty()) {
            Some(text) => float_json(py_float(text)?),
            None => Value::Null,
        };
        let timestamp = (int_of_float(now * 1000.0)? as u64) & 0xFFFF_FFFF;
        let host = json!({"hostname": name, "devmodel": "LiteBeam 5AC (simulated)",
                          "fwversion": self.fw_version, "netrole": get_or(c, "netmode", "bridge"),
                          "uptime": up, "cpuload": 12.5, "totalram": 63447040,
                          "freeram": 19419136, "time": clock::local_time(now)?,
                          "timestamp": timestamp, "height": height});
        let ntpclient = if get(c, "ntpclient.status") == Some("enabled") {
            json!({"last_sync": clock::local_time(self.boot + 5.0)?})
        } else {
            json!({})
        };
        let portfw = get_or(c, "netmode", "bridge") != "bridge"
            && get(c, "iptables.sys.portfw.status") == Some("enabled");
        let unms = if self.unms_state == 2 {
            json!({"status": 2, "timestamp": "2026-11-08 10:00:00"})
        } else {
            json!({"status": self.unms_state})
        };
        let provmode = match self.provmode_until {
            Some(until) if until != 0.0 && now < until => {
                json!({"status": 2, "timeout": int_of_float(until - now)?})
            }
            _ => json!({}),
        };
        let mode = format!(
            "{}{}",
            if ap { "ap-" } else { "sta-" },
            if get(c, "radio.1.ptpmode") == Some("0") {
                "ptmp"
            } else {
                "ptp"
            }
        );
        let center = get(c, "radio.1.center.1.freq")
            .filter(|v| !v.is_empty())
            .or_else(|| get(c, "radio.1.freq").filter(|v| !v.is_empty()))
            .unwrap_or("0");
        let wireless = json!({
            "essid": get(c, "wireless.1.ssid"),
            "mode": mode,
            "hide_essid": i64::from(get(c, "wireless.1.hide_ssid") == Some("enabled")),
            "frequency": Int::parse(get_or(c, "radio.1.freq", "0"))?.json(),
            "center1_freq": Int::parse(center)?.json(),
            "chanbw": Int::parse(get_or(c, "radio.1.chanbw", "20"))?.json(),
            "ieeemode": get_or(c, "radio.1.ieee_mode", "11acvht20").to_uppercase(),
            "txpower": self.effective_power()?, "noisef": -92,
            "security": "WPA2", "distance": 1200, "rx_chainmask": 3,
            "count": self.v8_stations()?.len(),
            "polling": self.polling()?,
            "sta": self.v8_stations()?,
        });
        Ok(json!({
            "host": host,
            "ntpclient": ntpclient,
            "firewall": self.firewall(),
            "portfw": portfw,
            "services": self.services(),
            "unms": unms,
            "provmode": provmode,
            "wireless": wireless,
            "interfaces": self.interfaces()?,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_compiles() {
        assert!(PASSWORD_RE.is_some());
        assert!(BACKUP_PART_RE.is_some());
        assert!(FIRMWARE_LINE_RE.is_some());
        assert!(FIRMWARE_NAME_RE.is_some());
    }

    #[test]
    fn password_keys_as_the_regex_matches_them() {
        for key in [
            "users.1.password",
            "mac-telnetd.users.12.password",
            "users.\u{661}.password",
        ] {
            assert!(is_password_key(key), "{key}");
        }
        assert!(is_password_key("users.1.password\n"));
        for key in [
            "users.password",
            "users.1.password\n\n",
            "xusers.1.password",
            "users.1.name",
        ] {
            assert!(!is_password_key(key), "{key}");
        }
    }

    #[test]
    fn floor_division_of_big_ints() {
        let big = |t: &str| Int::Big(t.into());
        assert_eq!(
            big("123456789012345678901234").floor_div_1000(),
            big("123456789012345678901")
        );
        assert_eq!(
            big("-123456789012345678901001").floor_div_1000(),
            big("-123456789012345678902")
        );
        assert_eq!(Int::Small(-1).floor_div_1000(), Int::Small(-1));
        assert_eq!(increment("999"), "1000");
    }
}
