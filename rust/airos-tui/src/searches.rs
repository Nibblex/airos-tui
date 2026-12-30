//! What the searches of the command line (`discover`) and those of the list before connecting
//! (`sections`) share: where one looks, what the active search asks, and what is said when nobody can
//! answer, when nobody did, and of a TLS that is too old. Each one says it in its own place.

use std::net::Ipv4Addr;

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_discovery::port;
use airos_tui_device_discovery::port::device::Device;
use airos_tui_device_discovery::port::plans::{
    BROADCAST, Interface, discovery_host, on_loopback, scan_addresses, scan_ranges,
};
use airos_tui_io::error::Error;
use serde_json::Value;

/// `NOBODY_HINT`.
pub const NOBODY_HINT: &str = n_(concat!(
    "No answer may be because:\n",
    "  · the antenna has discovery turned off (in its web: Services → ",
    "Discovery);\n",
    "  · it is on another network behind a router: search for it by its IP or ",
    "by that network's range (for example 10.3.0.0/24);\n",
    "  · a firewall on your PC blocks UDP 10001."
));
/// `NO_IPV4`: said instead of the hints when this computer has no IPv4 address.
pub const NO_IPV4: &str = n_(concat!(
    "This computer has no IPv4 address, so it cannot search a network: connect it to one ",
    "and give it an address (by DHCP or by hand)."
));

/// What the active search asks.
#[derive(Default)]
pub struct Plan {
    pub addresses: Vec<String>,
    /// On the networks left out.
    pub notes: Vec<String>,
}

/// Where to look, from what was given: of an `IP:port` or a URL, its host.
pub fn place_of(given: &str) -> String {
    discovery_host(given).unwrap_or_else(|| py_strip(given).to_owned())
}

/// `_where`: a place, as it is named.
pub fn named(place: &str) -> String {
    if place == BROADCAST {
        tr("your networks", &[])
    } else {
        place.to_owned()
    }
}

/// `no_address_for`: whether this computer cannot search `target` because it has no IPv4 address
/// other than loopback's, with which it does search loopback. `read` is what `read_ipv4` gave: one
/// whose addresses cannot be read may have some.
pub fn no_address_for(
    target: &str,
    read: Option<&[Interface]>,
    resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> bool {
    read.is_some_and(<[_]>::is_empty) && !on_loopback(target, resolve)
}

/// What the active search asks. A target that it cannot ask is an `Error::AirOS`, with what to say.
pub fn active_plan(
    target: &str,
    ifaces: &[Interface],
    resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> Result<Plan, Error> {
    let ranges = scan_ranges(target, ifaces, resolve);
    let (ranges, notes) = ranges.map_err(|error| Error::from_unit(&error))?;
    Ok(Plan {
        addresses: scan_addresses(&ranges, ifaces),
        notes,
    })
}

/// `airos_only`: the airOS antennas among what was found.
pub fn airos_only(found: Vec<Device>) -> Result<Vec<Device>, String> {
    let antennas = port::airos_only(found.into_iter().map(Value::Object).collect())?;
    let device = |found: Value| match found {
        Value::Object(device) => Some(device),
        _ => None,
    };
    Ok(antennas.into_iter().filter_map(device).collect())
}

/// What to say of the addresses that answered with a TLS that this version does not support, but for
/// those of the antennas found (AD-39), if any is left. Nobody can tell what they are.
pub fn old_tls_note<'a>(
    mut addresses: Vec<String>,
    found: impl Iterator<Item = &'a Device>,
) -> Option<String> {
    for device in found {
        let one = ["ip", "src"].iter().filter_map(|key| device.get(*key));
        let more = device.get("addrs").and_then(Value::as_array);
        let its = one.chain(more.into_iter().flatten());
        let its: Vec<&str> = its.filter_map(Value::as_str).collect();
        addresses.retain(|ip| !its.contains(&ip.as_str()));
    }
    if addresses.is_empty() {
        return None;
    }
    let values = [
        ("count", Arg::Num(addresses.len().to_string())),
        ("addresses", Arg::Str(&addresses.join(", "))),
    ];
    Some(tr(
        concat!(
            "{count} address(es) answer over HTTPS with a TLS that this version does not support: ",
            "{addresses}. airos-tui 2.x (the Python version, on PyPI) can open them."
        ),
        &values,
    ))
}
