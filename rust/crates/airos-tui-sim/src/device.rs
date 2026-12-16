//! The simulated device (`device.py`): its three configurations (flash, `/tmp/system.cfg` and
//! the one in use), its restarts and test mode, and its sessions. airOS 6 shares it, with its own
//! `apply_running`.
//!
//! What else it does is in more `impl Device` blocks: where it answers, in `addresses.rs`; what
//! `status.cgi` tells, each web's own, in `status.rs`; its answer to Ubiquiti discovery and its CDP
//! and LLDP announcements, in `advertise.rs`; and, of airOS 8, the maintenance in `maintenance.rs`,
//! the tools and live data in `tools.rs`, and the firewall, port forwarding and DHCP listings in
//! `listings.rs`.
//!
//! Where the Python raises (an `int()` of a bad value, a listener that cannot open), a method
//! returns `Err` with the exception's text.

use std::fs::File;
use std::io::Read;

use airos_tui_sim_data::port::py;
use airos_tui_sim_data::port::pyrandom::Random;
use airos_tui_sim_data::port::tables;
use indexmap::IndexMap;

use crate::clock;
use crate::config::{Cfg, get, get_or, numbered, parse_cfg};
use crate::passwords;
use crate::pyint::Int;
use crate::pytext::hex;

/// `on_address`: tells the servers an address and port the device answers at.
pub type OnAddress = Box<dyn Fn(&str, i64) -> Result<(), String> + Send + Sync>;

/// What a timer runs on the device, under its lock.
pub type Task = fn(&mut Device) -> Result<(), String>;

/// `threading.Timer(delay, task).start()`: the server runs `task` on the device after `delay`
/// seconds, in a thread of its own, taking the device's lock as the Python's `with self.lock`.
pub type Timer = Box<dyn Fn(f64, Task) -> Result<(), String> + Send + Sync>;

/// `BOARD[version]`, copied: each device has its own (`Device::board`).
pub(crate) fn board(version: i64) -> Cfg {
    let pairs = tables::BOARD.iter().find(|(v, _)| *v == version);
    pairs
        .map_or(&[][..], |(_, pairs)| pairs)
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// `device.py`'s `_netconf_by_role(c, role)`.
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

/// `Device.speedtest`: the speed test `start` began (its dict's four keys).
#[derive(Clone, Debug, PartialEq)]
pub struct Speedtest {
    pub ticket: i64,
    pub start: f64,
    pub duration: Int,
    pub direction: String,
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
    /// `Device.__init__`.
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
        Ok(hex(&bytes))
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

    /// `apply_running(new)`: airOS 6 starts using `new` (`rc.softrestart`); until
    /// `running_cfg_at`, `pppinfo.cgi` reads the one of before.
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

    /// When the test mode that is on ends: `test_until`, where Python calls it true (not `None`,
    /// nor 0).
    pub(crate) fn testing(&self) -> Option<f64> {
        self.test_until.filter(|&until| until != 0.0)
    }

    /// `server.py`'s `Handler._reboot()`.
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

    /// The three configurations, to change each alike.
    pub(crate) fn configs(&mut self) -> [&mut Cfg; 3] {
        [&mut self.saved, &mut self.system, &mut self.running]
    }
}
