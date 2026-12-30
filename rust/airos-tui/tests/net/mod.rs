//! A network of the test, for the searches of the list (E03-REQ-101 to 107): this computer's addresses,
//! the names that resolve and what each search finds, with no socket (INV-3); and devices as each search
//! gives them. It takes `stage`.

#![allow(dead_code)] // (each test binary uses some of them)

use std::collections::{HashMap, VecDeque};
use std::net::Ipv4Addr;
use std::sync::{Arc, Condvar, Mutex};

use airos_tui::sections::searching::Network;
use airos_tui_device_discovery::port::device::{Device, active_entry};
use airos_tui_device_discovery::port::packets::parse_discovery;
use airos_tui_device_discovery::port::plans::Interface;
use airos_tui_io::active::Search;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use serde_json::json;

use crate::stage::locked;

/// What a search of the test does.
pub type Does = Box<dyn FnOnce(&mut Asked<'_>) -> Result<(), Error> + Send>;

/// What a search has, of either kind.
pub struct Asked<'a> {
    pub found: &'a Found,
    pub stop: &'a Stop,
    pub clock: &'a dyn Clock,
    /// Of the active one: how many addresses it asks, and its progress.
    pub addresses: usize,
    pub progress: &'a mut dyn FnMut(usize, usize, bool),
}

impl Asked<'_> {
    pub fn puts(&self, devices: &[Device]) {
        for device in devices {
            let mac = device["mac"].as_str().unwrap_or_default();
            self.found.put(mac, device.clone());
        }
    }
}

/// What a name says.
#[derive(Clone)]
pub enum Name {
    Is(&'static str),
    /// Nothing until the test opens its gate, and then that address.
    Waits(Arc<Gate>, &'static str),
}

/// What waits until the test says so.
#[derive(Default)]
pub struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    pub fn opens(&self) {
        *locked(&self.open) = true;
        self.changed.notify_all();
    }

    pub fn waits(&self) {
        let shut = self.changed.wait_while(locked(&self.open), |open| !*open);
        drop(shut);
    }
}

/// One of this computer's networks: `10.9.0.9/24` is its address there.
pub fn interface(name: &str, address: &str) -> Interface {
    let (ip, bits) = address.split_once('/').unwrap_or((address, "24"));
    let bits: u32 = bits.parse().unwrap_or(24);
    let mask = u32::MAX.checked_shl(32 - bits).unwrap_or(0);
    Interface {
        index: 2,
        name: name.to_owned(),
        ip: ip.to_owned(),
        mask: Ipv4Addr::from(mask).to_string(),
    }
}

/// The network of a test.
pub struct MadeUp {
    /// This computer's addresses; none if they cannot be read.
    pub addresses: Mutex<Option<Vec<Interface>>>,
    /// What each name says, one after another: the last one, from then on.
    names: Mutex<HashMap<String, VecDeque<Name>>>,
    does: Mutex<VecDeque<Does>>,
    asked: Mutex<Vec<String>>,
    resolved: Mutex<Vec<String>>,
}

impl MadeUp {
    /// This computer is `10.9.0.9`, no name resolves, and each search finds nobody.
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            addresses: Mutex::new(Some(vec![interface("eth0", "10.9.0.9/24")])),
            names: Mutex::default(),
            does: Mutex::default(),
            asked: Mutex::default(),
            resolved: Mutex::default(),
        })
    }

    pub fn has(&self, addresses: &[&str]) {
        let addresses = addresses.iter().map(|address| interface("eth0", address));
        *locked(&self.addresses) = Some(addresses.collect());
    }

    pub fn names(&self, name: &str, says: &[Name]) {
        let says = says.iter().cloned().collect();
        locked(&self.names).insert(name.to_owned(), says);
    }

    /// What the next search does.
    pub fn will(&self, does: impl FnOnce(&mut Asked<'_>) -> Result<(), Error> + Send + 'static) {
        locked(&self.does).push_back(Box::new(does));
    }

    /// The next search finds those, and is over.
    pub fn finds(&self, devices: &[Device]) {
        let devices = devices.to_vec();
        self.will(move |asked| {
            asked.puts(&devices);
            Ok(())
        });
    }

    /// The next search finds those, and goes on until it is stopped.
    pub fn finds_and_waits(&self, devices: &[Device]) {
        let devices = devices.to_vec();
        self.will(move |asked| {
            asked.puts(&devices);
            asked.clock.sleep(f64::INFINITY, asked.stop);
            Ok(())
        });
    }

    /// What was asked since the last time: `discover PLACE`, or `scan PORTS PLACES`.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut locked(&self.asked))
    }

    /// The names that were asked for so far.
    pub fn resolved(&self) -> Vec<String> {
        locked(&self.resolved).clone()
    }

    fn does(&self, asked: &mut Asked<'_>) -> Result<(), Error> {
        let does = locked(&self.does).pop_front();
        does.map_or(Ok(()), |does| does(asked))
    }
}

impl Network for MadeUp {
    fn interfaces(&self) -> Option<Vec<Interface>> {
        locked(&self.addresses).clone()
    }

    fn resolve(&self, name: &str) -> Result<Ipv4Addr, String> {
        if let Ok(ip) = name.parse() {
            return Ok(ip);
        }
        locked(&self.resolved).push(name.to_owned());
        let says = locked(&self.names).get_mut(name).and_then(|says| {
            let next = says.pop_front()?;
            if says.is_empty() {
                says.push_back(next.clone());
            }
            Some(next)
        });
        let ip = match says {
            Some(Name::Is(ip)) => ip,
            Some(Name::Waits(gate, ip)) => {
                gate.waits();
                ip
            }
            None => return Err("socket.gaierror: made-up name".to_owned()),
        };
        ip.parse().map_err(|_| format!("socket.gaierror: {ip}"))
    }

    fn discover(
        &self,
        place: &str,
        found: &Found,
        stop: &Stop,
        clock: &dyn Clock,
    ) -> Result<(), Error> {
        locked(&self.asked).push(format!("discover {place}"));
        self.does(&mut Asked {
            found,
            stop,
            clock,
            addresses: 0,
            progress: &mut |_, _, _| {},
        })
    }

    fn scan(
        &self,
        search: Search,
        addresses: Vec<String>,
        progress: &mut dyn FnMut(usize, usize, bool),
    ) -> Result<(), Error> {
        let ports: Vec<String> = search.ports.iter().map(u16::to_string).collect();
        let places = match addresses.as_slice() {
            [first, _, .., last] => format!("{first}-{last}"),
            few => few.join("-"),
        };
        locked(&self.asked).push(format!("scan {} {places}", ports.join(",")));
        self.does(&mut Asked {
            found: &search.found,
            stop: &search.stop,
            clock: &*search.clock,
            addresses: addresses.len(),
            progress,
        })
    }
}

// -- devices -------------------------------------------------------------------------------------

/// A device that answers discovery.
#[derive(Clone, Copy)]
pub struct Announces<'a> {
    pub ip: &'a str,
    pub name: &'a str,
    pub model: &'a str,
    /// 2, a station; 3, an access point.
    pub mode: Option<u8>,
    pub firmware: &'a str,
    pub ssid: &'a str,
    /// The end of its MAC, if it is not its address's.
    pub mac: Option<[u8; 2]>,
    /// How many more addresses it has.
    pub more: u8,
}

impl Announces<'_> {
    pub const AP: Self = Announces {
        ip: "10.9.0.20",
        name: "AP-North-Tower",
        model: "LiteBeam 5AC",
        mode: Some(3),
        firmware: "WA.ar934x.v8.7.19.48279",
        ssid: "North-Tower",
        mac: None,
        more: 0,
    };

    /// What it answers with.
    pub fn packet(&self) -> Vec<u8> {
        let ip: Ipv4Addr = self.ip.parse().unwrap_or(Ipv4Addr::UNSPECIFIED);
        let [.., c, d] = ip.octets();
        let [c, d] = self.mac.unwrap_or([c, d]);
        let mac = [0x68, 0xD7, 0x9A, 0, c, d];
        let mut body = Vec::new();
        let mut put = |kind: u8, value: &[u8]| {
            let length = u16::try_from(value.len()).unwrap_or(0).to_be_bytes();
            body.extend([&[kind][..], &length, value].concat());
        };
        put(0x02, &[&mac[..], &ip.octets()].concat());
        for i in 0..self.more {
            put(0x02, &[&mac[..], &[10, 8, 0, 1 + i]].concat());
        }
        put(0x01, &mac);
        put(0x0A, &273_129_u32.to_be_bytes());
        put(0x0B, self.name.as_bytes());
        put(0x0D, self.ssid.as_bytes());
        if let Some(mode) = self.mode {
            put(0x0E, &[mode]);
        }
        put(0x14, self.model.as_bytes());
        put(0x03, self.firmware.as_bytes());
        let length = u16::try_from(body.len()).unwrap_or(0).to_be_bytes();
        [&[1, 0], &length[..], &body].concat()
    }

    /// As discovery gives it.
    pub fn device(&self) -> Device {
        let mut device = parse_discovery(&self.packet(), self.ip).unwrap_or_default();
        device.insert("local".to_owned(), json!("eth0"));
        device
    }
}

/// An access point at that address, with that name.
pub fn ap(ip: &str, name: &str) -> Device {
    let of = Announces::AP;
    Announces { ip, name, ..of }.device()
}

/// A device that is no antenna.
pub fn unifi(ip: &str) -> Device {
    Announces {
        name: "Switch",
        model: "USW-24",
        mode: None,
        firmware: "US.6.5.59",
        ssid: "",
        ip,
        ..Announces::AP
    }
    .device()
}

/// An antenna that the active search finds by its web, with the MAC that `ap` has there.
#[derive(Clone, Copy)]
pub struct Web<'a> {
    pub ip: &'a str,
    pub url: &'a str,
    pub scheme: &'a str,
    pub port: u16,
    pub airos: &'a str,
    pub first_setup: bool,
    pub factory_password: bool,
}

impl Web<'_> {
    pub const AT_80: Self = Web {
        ip: "10.9.0.20",
        url: "http://10.9.0.20",
        scheme: "http",
        port: 80,
        airos: "8",
        first_setup: false,
        factory_password: false,
    };

    pub fn device(&self) -> Device {
        let ip: Ipv4Addr = self.ip.parse().unwrap_or(Ipv4Addr::UNSPECIFIED);
        let [.., c, d] = ip.octets();
        let web = json!({
            "url": self.url, "scheme": self.scheme, "port": self.port, "airos": self.airos,
            "model": "NanoBeam 5AC", "mac": format!("68:D7:9A:00:{c:02X}:{d:02X}"),
            "first_setup": self.first_setup, "factory_password": self.factory_password,
            "status": 200, "location": "",
        });
        active_entry(self.ip, "eth0", &web, "").unwrap_or_default()
    }
}

/// The antenna whose web is at port 80 of that address.
pub fn web(ip: &str) -> Device {
    let url = format!("http://{ip}");
    let of = Web::AT_80;
    Web {
        ip,
        url: &url,
        ..of
    }
    .device()
}
