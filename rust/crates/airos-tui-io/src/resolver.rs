//! The address of a name, as discovery asks it: IPv4 alone (AD-41).

use std::net::{IpAddr, Ipv4Addr};

use dns_lookup::{AddrInfoHints, getaddrinfo};
use nix::libc;

use crate::error::strerror;
use crate::idna;

/// `DISCOVERY_PORT`: Ubiquiti discovery's, with which the Python asks for a name too.
pub const DISCOVERY_PORT: u16 = 10001;

/// The first IPv4 address of a host, as `getaddrinfo(host, port, AF_INET)` gives it, or its error
/// with the Python's class, as `target_problem` takes it: `UnicodeError` for what is no name, and
/// `socket.gaierror` for one that does not resolve.
pub fn resolve(host: &str) -> Result<Ipv4Addr, String> {
    // (the empty one is no error of its encoding: it does not resolve)
    let name = idna::encode(host).or_else(|| host.is_empty().then(String::new));
    let name = name.ok_or_else(|| format!("UnicodeError: {host}"))?;
    let hints = AddrInfoHints {
        address: libc::AF_INET,
        ..AddrInfoHints::default()
    };
    let port = DISCOVERY_PORT.to_string();
    let found = getaddrinfo(Some(&name), Some(&port), Some(hints));
    let found = found.map_err(|error| format!("socket.gaierror: {}", strerror(&error.into())))?;
    let first = found.flatten().find_map(|found| match found.sockaddr.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    });
    first.ok_or_else(|| format!("socket.gaierror: {host} has no IPv4 address"))
}
