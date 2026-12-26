//! What the web's tools were given (`airos_tui/screens/nettools.py`, `_tool_settings`), for as long as
//! a `Session` lasts, and only in memory (INV-4).

use airos_tui_device_tools::port::network::{PING_COUNT, PING_SIZE};
use airos_tui_device_tools::port::speedtest::{SPEEDTEST_DURATION, SPEEDTEST_PORT};

/// The settings of each tool. One of them is a password, so it has no `Debug`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Tools {
    pub ping: Ping,
    pub traceroute: Traceroute,
    pub speed_test: SpeedTest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ping {
    pub ip: String,
    pub count: i64,
    pub size: i64,
}

impl Default for Ping {
    fn default() -> Self {
        Self {
            ip: String::new(),
            count: PING_COUNT,
            size: PING_SIZE,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Traceroute {
    pub host: String,
    /// Whether it gives the names of the addresses.
    pub resolve: bool,
}

/// The speed test's, with the user and the password of the other antenna: it has no `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct SpeedTest {
    pub ip: String,
    pub port: String,
    pub user: String,
    pub password: String,
    /// A key of `SPEEDTEST_DIRECTIONS`.
    pub direction: String,
    /// In seconds.
    pub duration: i64,
    /// Whether its user and its password are kept once it is left.
    pub remember: bool,
}

impl Default for SpeedTest {
    fn default() -> Self {
        Self {
            ip: String::new(),
            port: SPEEDTEST_PORT.to_owned(),
            user: String::new(),
            password: String::new(),
            direction: "dx".to_owned(),
            duration: SPEEDTEST_DURATION,
            remember: false,
        }
    }
}

impl SpeedTest {
    /// When the user leaves it: its user and its password are forgotten, unless they asked for them to
    /// be kept, as its web does.
    pub fn leave(&mut self) {
        if !self.remember {
            self.user.clear();
            self.password.clear();
        }
    }
}
