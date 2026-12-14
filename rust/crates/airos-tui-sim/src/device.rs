//! The simulated device (`device.py`): its three configurations (flash, `/tmp/system.cfg` and
//! the one in use), its restarts and test mode, its sessions, the addresses it answers at, and
//! what `status.cgi` tells. This story ports what airOS 8's login, configuration and test mode
//! read and change; the fields of later stories keep the Python's defaults, so `status()` answers
//! as the Python's does by default.
//!
//! A configuration is an `IndexMap`, as a Python dict: a key set again keeps its place, a new
//! key goes last. Where the Python raises (an `int()` of a bad value, a listener that cannot
//! open), a method returns `Err` with the exception's text.

use airos_tui_sim_cfgfile::port::{cfg, passwords, sim_hash};
use airos_tui_sim_data::port::py;
use airos_tui_sim_data::port::tables;
use indexmap::IndexMap;
use serde_json::{Map, Value, json};

use crate::argparse::int_text;
use crate::clock;
use crate::pyfloat::py_float;

/// A configuration: `key=value`, in the dict's order.
pub type Cfg = IndexMap<String, String>;

/// `on_address`: tells the servers an address and port the device answers at.
pub type OnAddress = Box<dyn Fn(&str, i64) -> Result<(), String> + Send + Sync>;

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

/// `PASSWORD_RE.match(key)` (`data.py:16`): `users.N.password` or `mac-telnetd.users.N.password`,
/// `N` Unicode decimal digits, `$` allowing one final newline.
pub fn is_password_key(key: &str) -> bool {
    let key = key.strip_suffix('\n').unwrap_or(key);
    let key = key.strip_prefix("mac-telnetd.").unwrap_or(key);
    numbered(key, "users.", ".password").is_some()
}

/// `re.fullmatch(rf"{prefix}(\d+){suffix}", key)`'s group: the Unicode decimal digits between.
fn numbered<'a>(key: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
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
fn get<'a>(c: &'a Cfg, key: &str) -> Option<&'a str> {
    c.get(key).map(String::as_str)
}

/// `c.get(key) or default`: the value when it is not empty.
fn get_or<'a>(c: &'a Cfg, key: &str, default: &'a str) -> &'a str {
    get(c, key).filter(|v| !v.is_empty()).unwrap_or(default)
}

/// `_netconf_by_role(c, role)` (`device.py:23`).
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
    pub saved: Cfg,
    pub system: Cfg,
    pub running: Cfg,
    pub modified: bool,
    /// Each session's id and its CSRF token, in their order.
    pub sessions: IndexMap<String, String>,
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
    pub speedtest_speedup: f64,
    pub airview_period: f64,
    pub airview_frame: i64,
    pub airview_at: f64,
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
    /// `Device.__init__` (`device.py:31-109`).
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
        let pw_hash = sim_hash(setup.password.to_owned())?;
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
            saved: c.clone(),
            system: c.clone(),
            running: c,
            modified: false,
            sessions: IndexMap::new(),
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
            speedtest_speedup: 1.0,
            airview_period: 1.0,
            airview_frame: 0,
            airview_at: now,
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
            ppp_up_at: now,
            ui_lang: "en".into(),
            prev_running: None,
            running_cfg_at: 0.0,
        })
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

    /// `apply_backup()` (`device.py:208-221`): a backup waiting is used and saved.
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

    /// `first_setup(form)`'s first three checks (`device.py:416-430`), which answer while
    /// neither `setup_pending` nor `factory_password` is set: the setup's error.
    pub fn first_setup(&mut self, form: impl Fn(&str) -> Option<String>) -> Option<String> {
        let kind = form("device_setup");
        let first = kind.as_deref() == Some("first");
        if first && form("new_ccode").is_none_or(|cc| cc.is_empty()) {
            return Some("Missing device setup params.".into());
        }
        if first && !self.setup_pending {
            return Some("Device setup is already complete.".into());
        }
        if !first && !(self.setup_pending || self.factory_password) {
            return Some(if kind.as_deref() == Some("cfg") {
                "Cannot upload backup config because device is already setup.".into()
            } else {
                "Cannot create new username & password because they are already setup.".into()
            });
        }
        // The rest of the first setup (setup_pending, factory_password) is story 1.7's.
        Some("Device setup is already complete.".into())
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

    /// `reachable_ips()` (`device.py:518-535`).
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

    /// `v8_stations()` (`device.py:258-276`).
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

    /// `pppoe_state()` (`device.py:118-136`): `{"error": …}` or the session.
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

    /// `interfaces()` (`device.py:763-786`).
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
    fn dhcpd_entries(&self) -> Vec<String> {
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

    /// `effective_power()` (`device.py:821-837`): capped by the hardware and the country.
    pub fn effective_power(&self) -> Result<i64, String> {
        let c = &self.running;
        let board = tables::BOARD.iter().find(|(v, _)| *v == self.version);
        let board = board.map_or(&[][..], |(_, pairs)| pairs);
        let field = |key: &str| {
            board
                .iter()
                .find(|(k, _)| *k == key)
                .map_or("", |(_, v)| *v)
        };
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

    /// `status()` of airOS 8 (`device.py:841-888`).
    pub fn status(&self) -> Result<Value, String> {
        let c = &self.running;
        let now = clock::now();
        let ap = get(c, "radio.1.mode").unwrap_or("").to_lowercase() == "master";
        let up = int_of_float(now - self.boot)? + 86400 * 3;
        let name = get_or(c, "resolv.host.1.name", "airOS");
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
