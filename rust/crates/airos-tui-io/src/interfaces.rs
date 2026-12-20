//! This computer's interfaces, and every IPv4 address of theirs (AD-41).

use std::collections::HashSet;
use std::net::Ipv4Addr;

use airos_tui_device_discovery::port::plans::Interface;
use nix::ifaddrs::getifaddrs;
use nix::net::if_::if_nameindex;

/// `socket.if_nameindex()`: the index and the name of each interface. Musl's has the labels of the
/// addresses too, after the names and each with the index of its interface.
pub(crate) fn if_names() -> nix::Result<Vec<(u32, String)>> {
    let names = if_nameindex()?;
    let names = names
        .iter()
        .map(|i| (i.index(), i.name().to_string_lossy().into_owned()));
    let mut seen = HashSet::new();
    Ok(names.filter(|(index, _)| seen.insert(*index)).collect())
}

/// `_read_ipv4`: `local_ipv4`, or `None` where the addresses cannot be read, or when there are some
/// and none of them has its interface's name in its label.
pub fn read_ipv4() -> Option<Vec<Interface>> {
    let (names, addresses) = (if_names().ok()?, getifaddrs().ok()?);
    let mut labelled: Vec<(String, Ipv4Addr, Ipv4Addr)> = Vec::new();
    for found in addresses {
        let ip = found.address.as_ref().and_then(|a| a.as_sockaddr_in());
        let mask = found.netmask.as_ref().and_then(|a| a.as_sockaddr_in());
        let (Some(ip), Some(mask)) = (ip, mask) else {
            continue;
        };
        if ip.ip().is_loopback() {
            continue;
        }
        let (label, ip) = (found.interface_name, ip.ip());
        // (the kernel gives the Python the netmask of the first one with that label and that IP)
        let mut same = labelled.iter().filter(|(l, i, _)| *l == label && *i == ip);
        let mask = same.next().map_or(mask.ip(), |(_, _, mask)| *mask);
        labelled.push((label, ip, mask));
    }
    let mut out = Vec::new();
    for (index, name) in names {
        // (its label: the interface's name, maybe with ":" and something else)
        let of = |label: &str| label.split(':').next() == Some(&name);
        for (_, ip, mask) in labelled.iter().filter(|(label, _, _)| of(label)) {
            out.push(Interface {
                index: index.into(),
                name: name.clone(),
                ip: ip.to_string(),
                mask: mask.to_string(),
            });
        }
    }
    (!out.is_empty() || labelled.is_empty()).then_some(out)
}

/// `local_ipv4`: every IPv4 address of this computer's interfaces, without loopback's
/// (127.0.0.0/8): by interface, and in each one in the kernel's order. None where they cannot be
/// read.
pub fn local_ipv4() -> Vec<Interface> {
    read_ipv4().unwrap_or_default()
}
