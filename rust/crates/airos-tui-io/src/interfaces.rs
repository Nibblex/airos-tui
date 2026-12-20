//! This computer's interfaces, and those of them with IPv4 (AD-41).

use std::net::Ipv4Addr;

use airos_tui_device_discovery::port::plans::Interface;
use nix::ifaddrs::getifaddrs;
use nix::net::if_::if_nameindex;

/// `socket.if_nameindex()`: the index and the name of each interface. No name holds a colon: one
/// that does is the label of an address, which musl's may list too.
pub(crate) fn if_names() -> nix::Result<Vec<(u32, String)>> {
    let names = if_nameindex()?;
    let names = names
        .iter()
        .map(|i| (i.index(), i.name().to_string_lossy().into_owned()));
    Ok(names.filter(|(_, name)| !name.contains(':')).collect())
}

/// `local_ipv4`: this computer's interfaces with IPv4, each with the first address that has its
/// name (one with a label has another), but for those where it is of 127.0.0.0/8.
pub fn local_ipv4() -> Vec<Interface> {
    let (Ok(names), Ok(addresses)) = (if_names(), getifaddrs()) else {
        return Vec::new();
    };
    let addresses: Vec<(String, Ipv4Addr, Ipv4Addr)> = addresses
        .filter_map(|a| {
            let ip = a.address.as_ref()?.as_sockaddr_in()?.ip();
            let mask = a.netmask.as_ref()?.as_sockaddr_in()?.ip();
            Some((a.interface_name, ip, mask))
        })
        .collect();
    let mut out = Vec::new();
    for (index, name) in names {
        let first = addresses.iter().find(|(of, _, _)| *of == name);
        if let Some((_, ip, mask)) = first.filter(|(_, ip, _)| !ip.is_loopback()) {
            out.push(Interface {
                index: index.into(),
                name,
                ip: ip.to_string(),
                mask: mask.to_string(),
            });
        }
    }
    out
}
