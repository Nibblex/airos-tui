//! Ubiquiti discovery's search (`airos_tui/device/discovery.py`; AD-41): its socket and the query,
//! through each interface or address by address. What is asked and what an answer says is
//! `device-discovery`'s (C15).

use std::collections::HashSet;
use std::io::{ErrorKind, IoSlice};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::os::fd::AsRawFd;
use std::time::Duration;

use airos_tui_device_discovery::port::packets::parse_discovery;
use airos_tui_device_discovery::port::plans::{
    BROADCAST, Interface, in_range, local_iface_for, once_per_network, query_plan,
};
use nix::libc;
use nix::sys::socket::{ControlMessage, MsgFlags, SockaddrIn, sendmsg};

use crate::clock::{Clock, LONGEST, Stop, ready};
use crate::error::Error;
use crate::found::Found;
use crate::interfaces::local_ipv4;

pub use crate::resolver::DISCOVERY_PORT;

/// `DISCOVERY_QUERY`: the v1 query, the one of the official tool.
const QUERY: [u8; 4] = [1, 0, 0, 0];
/// The seconds between two queries to the same place.
const AGAIN: f64 = 0.8;
/// The part of the time over which a range is asked.
const SWEEP: f64 = 0.8;

/// `discover`: looks for Ubiquiti devices at `target` for that long by `clock`, or until `stop` is
/// set, and puts each one in `found` by its MAC. What it asks, through which interfaces and whose
/// answers count is `query_plan`'s: a range of no local network is asked address by address, each
/// one twice (a query can get lost; not again once it answered), over the first 80 % of the time.
/// Each query leaves once through each network of an interface, from this computer's first address
/// there. `resolve` gives the address of a name, as for `target_problem`: it is asked before each
/// query, and nothing leaves once `stop` is set, also while it answered.
pub fn discover(
    seconds: f64,
    target: &str,
    found: &Found,
    stop: &Stop,
    clock: &dyn Clock,
    mut resolve: impl FnMut(&str) -> Result<Ipv4Addr, String>,
) -> Result<(), Error> {
    let from_unit = |error: String| Error::from_unit(&error);
    let ifaces = local_ipv4();
    let (dests, through, within) = query_plan(target, &ifaces).map_err(from_unit)?;
    let through = once_per_network(&through);
    let one = dests.len() == 1;
    let sweep: Vec<&String> = if one {
        Vec::new()
    } else {
        dests.iter().chain(&dests).collect()
    };
    let socket = open().map_err(|error| Error::from_io(&error))?;
    let mut ask = |dest: &str, through: &[Interface], general: bool| {
        if let Ok(ip) = resolve(dest)
            && !stop.is_set()
        {
            ask(&socket, ip, through, general);
        }
    };
    let (mut answered, mut buffer) = (HashSet::new(), [0; 4096]);
    let start = clock.monotonic();
    let (end, mut next, mut swept) = (start + seconds, start, 0);
    while clock.monotonic() < end && !stop.is_set() {
        let now = clock.monotonic();
        if !sweep.is_empty() {
            let part = sweep.len() as f64 * (now - start) / (seconds * SWEEP);
            let due = sweep.len().min((part as usize).saturating_add(1));
            for dest in sweep.iter().take(due).skip(swept) {
                if !answered.contains(dest.as_str()) {
                    ask(dest, &[], false);
                }
            }
            swept = swept.max(due);
        } else if now >= next {
            for dest in &dests {
                ask(dest, &through, target == BROADCAST);
            }
            next = now + AGAIN;
        }
        // (the Python's 0.02 s and 0.25 s: the second in two halves, which look at the flag)
        let waits: &[f64] = if swept < sweep.len() {
            &[0.02]
        } else {
            &[0.125, 0.125]
        };
        let mut came = false;
        for &wait in waits {
            if came || stop.is_set() {
                break;
            }
            match ready(&[&socket], wait) {
                Ok(which) => came = which.contains(&true),
                Err(_) => return Ok(()),
            }
        }
        if !came {
            continue;
        }
        let (size, src) = match socket.recv_from(&mut buffer) {
            Ok((size, from)) => (size, from.ip().to_string()),
            Err(error) => match error.kind() {
                // (nothing after all, or an ICMP "unreachable" that some systems hand over)
                ErrorKind::WouldBlock
                | ErrorKind::TimedOut
                | ErrorKind::Interrupted
                | ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset => continue,
                _ => return Ok(()),
            },
        };
        let Some(mut device) = parse_discovery(&buffer[..size], &src) else {
            continue;
        };
        if let Some(range) = &within
            && !in_range(&device, range).map_err(from_unit)?
        {
            continue;
        }
        answered.insert(src);
        let text = |key: &str| device.get(key).and_then(|value| value.as_str());
        let local = local_iface_for(text("ip").unwrap_or_default(), &ifaces);
        let mac = text("mac").unwrap_or_default().to_owned();
        device.insert("local".to_owned(), local.into());
        found.put(&mac, device);
    }
    Ok(())
}

/// The socket of a search. It sends to a broadcast address too, and neither a send nor a read that
/// has nothing after all holds its worker (C11).
fn open() -> std::io::Result<UdpSocket> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    let longest = Duration::from_millis(LONGEST.into());
    socket.set_write_timeout(Some(longest))?;
    socket.set_read_timeout(Some(longest))?;
    Ok(socket)
}

/// `discover`'s `send`: one query, through each of those interfaces or, with none, as it is. When
/// they all failed, it goes as it is only in the `general` search: one meant for some networks would
/// leave through the default route, to another network. One that cannot be sent is lost, as on the
/// way.
fn ask(socket: &UdpSocket, ip: Ipv4Addr, through: &[Interface], general: bool) {
    let to = SocketAddrV4::new(ip, DISCOVERY_PORT);
    let mut sent = false;
    for iface in through {
        sent |= ask_through(socket, to, iface).is_some();
    }
    if !sent && (through.is_empty() || general) {
        let _ = socket.send_to(&QUERY, to);
    }
}

/// One query that leaves through that interface, from its address (`IP_PKTINFO`).
fn ask_through(socket: &UdpSocket, to: SocketAddrV4, iface: &Interface) -> Option<usize> {
    let from: Ipv4Addr = iface.ip.parse().ok()?;
    let info = libc::in_pktinfo {
        ipi_ifindex: iface.index.try_into().ok()?,
        ipi_spec_dst: libc::in_addr {
            s_addr: u32::from_ne_bytes(from.octets()),
        },
        ipi_addr: libc::in_addr { s_addr: 0 },
    };
    let sent = sendmsg(
        socket.as_raw_fd(),
        &[IoSlice::new(&QUERY)],
        &[ControlMessage::Ipv4PacketInfo(&info)],
        MsgFlags::empty(),
        Some(&SockaddrIn::from(to)),
    );
    sent.ok()
}
