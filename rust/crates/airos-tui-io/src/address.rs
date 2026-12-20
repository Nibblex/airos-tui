//! The address of a web: its protocol, its host and its port. Who writes one says which port it
//! leaves out, and whether it has the zone of an IPv6 host.

/// The protocol of a web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Http,
    Https,
}

impl Scheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }

    /// Its usual port, which an address leaves out.
    pub fn port(self) -> u16 {
        match self {
            Self::Http => 80,
            Self::Https => 443,
        }
    }
}

/// Whether an address has the zone of its IPv6 host, as in `fe80::1%eth0`. It names an interface of
/// this computer, so a web is not told of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Kept,
    LeftOut,
}

/// The port that an address shows: none if it is the `usual` one.
pub fn unless(usual: u16, port: u16) -> Option<u16> {
    Some(port).filter(|&port| port != usual)
}

/// `host[:port]`, with an IPv6 host in brackets.
pub fn host_port(host: &str, zone: Zone, port: Option<u16>) -> String {
    let mut address = if host.contains(':') {
        let bare = match host.split_once('%') {
            Some((bare, _)) if zone == Zone::LeftOut => bare,
            _ => host,
        };
        format!("[{bare}]")
    } else {
        host.to_owned()
    };
    if let Some(port) = port {
        address.push_str(&format!(":{port}"));
    }
    address
}

/// `scheme://host[:port]`.
pub fn url(scheme: Scheme, host: &str, port: Option<u16>) -> String {
    let address = host_port(host, Zone::Kept, port);
    format!("{}://{address}", scheme.as_str())
}
