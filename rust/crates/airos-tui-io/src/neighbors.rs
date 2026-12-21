//! CDP and LLDP (`airos_tui/device/discovery.py`; AD-40): the raw sockets that hear what the devices
//! of the link announce of themselves. Nobody can ask for it: each one does it about once a minute.
//! They join the multicast groups of both on every interface but `lo`, with no promiscuous mode.
//! What a frame says is `device-discovery`'s.

use std::io;
use std::os::fd::{AsRawFd, OwnedFd};

use airos_tui_device_discovery::port::packets::parse_neighbor_frame;
use nix::libc;
use nix::net::if_::if_indextoname;
use nix::sys::socket::{LinkAddr, recvfrom, setsockopt};
use rustix::net::{AddressFamily, SocketFlags, SocketType, eth, socket_with};

use crate::clock::{Clock, Stop, ready};
use crate::found::Found;
use crate::interfaces::if_names;

/// `NEIGHBOR_LISTEN`: the seconds of a whole period of announcements, with some margin.
pub const NEIGHBOR_LISTEN: f64 = 65.0;
/// `LLDP_MACS` and `CDP_MAC`, where LLDP's and CDP's frames go.
const GROUPS: [[u8; 6]; 4] = [
    [0x01, 0x80, 0xc2, 0x00, 0x00, 0x0e],
    [0x01, 0x80, 0xc2, 0x00, 0x00, 0x03],
    [0x01, 0x80, 0xc2, 0x00, 0x00, 0x00],
    [0x01, 0x00, 0x0c, 0xcc, 0xcc, 0xcc],
];
/// The longest frame that it reads.
const FRAME: usize = 65535;
/// The seconds between two looks at the stop flag.
const STEP: f64 = 0.2;

mod option {
    use nix::{libc, setsockopt_impl, sockopt_impl};

    sockopt_impl!(
        /// `PACKET_ADD_MEMBERSHIP`: hears what goes to a group on an interface.
        AddMembership,
        SetOnly,
        libc::SOL_PACKET,
        libc::PACKET_ADD_MEMBERSHIP,
        libc::packet_mreq
    );
}

/// `neighbor_sockets`: the raw sockets of LLDP and of CDP, which hear every interface but `lo`, and
/// the names of those. `PermissionDenied` without root or `CAP_NET_RAW`.
pub fn neighbor_sockets() -> io::Result<(Vec<OwnedFd>, Vec<String>)> {
    let mut sockets = Vec::new();
    for protocol in [eth::LLDP, eth::P_802_2] {
        let flags = SocketFlags::CLOEXEC | SocketFlags::NONBLOCK;
        let family = AddressFamily::PACKET;
        sockets.push(socket_with(family, SocketType::RAW, flags, Some(protocol))?);
    }
    let mut names = Vec::new();
    for (index, name) in if_names()? {
        if name == "lo" {
            continue;
        }
        names.push(name);
        for group in GROUPS {
            let mut address = [0; 8];
            address[..group.len()].copy_from_slice(&group);
            let group = libc::packet_mreq {
                mr_ifindex: index as libc::c_int,
                mr_type: libc::PACKET_MR_MULTICAST as libc::c_ushort,
                mr_alen: group.len() as libc::c_ushort,
                mr_address: address,
            };
            for socket in &sockets {
                // (an interface without multicast, or gone: as the Python)
                let _ = setsockopt(socket, option::AddMembership, &group);
            }
        }
    }
    Ok((sockets, names))
}

/// `listen_neighbors`: puts in `heard` what CDP and LLDP announce for those seconds by `clock`, or
/// until `stop` is set: the last announcement of each device and protocol. What this computer
/// itself sends is left out.
pub fn listen_neighbors(
    seconds: f64,
    sockets: &[OwnedFd],
    heard: &Found,
    stop: &Stop,
    clock: &dyn Clock,
) -> io::Result<()> {
    let end = clock.monotonic() + seconds;
    let mut buffer = vec![0; FRAME];
    while !stop.is_set() {
        let left = end - clock.monotonic();
        if left <= 0.0 {
            break;
        }
        let ready = ready(sockets, left.min(STEP))?;
        for (socket, _) in sockets.iter().zip(ready).filter(|(_, ready)| *ready) {
            let Ok((size, Some(from))) = recvfrom::<LinkAddr>(socket.as_raw_fd(), &mut buffer)
            else {
                continue;
            };
            if from.pkttype() == libc::PACKET_OUTGOING {
                continue;
            }
            let Some(mut device) = parse_neighbor_frame(&buffer[..size]) else {
                continue;
            };
            let local = if_indextoname(from.ifindex() as libc::c_uint).unwrap_or_default();
            let local = local.to_string_lossy().into_owned();
            device.insert("local".to_owned(), local.into());
            let protocol = &device["protocols"][0];
            let key = format!("{protocol} {}", device["mac"]);
            heard.put(&key, device);
        }
    }
    Ok(())
}
