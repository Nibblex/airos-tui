//! Ubiquiti discovery's sockets (`airos_tui/device/discovery.py`; AD-41): this computer's
//! interfaces, the address of a name, and the query, through each interface or address by address.
//! What is asked and what an answer says is `device-discovery`'s (C15).

use std::collections::HashSet;
use std::io::{ErrorKind, IoSlice};
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4, UdpSocket};
use std::os::fd::{AsFd, AsRawFd};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use airos_tui_device_discovery::port::device::Device;
use airos_tui_device_discovery::port::packets::parse_discovery;
use airos_tui_device_discovery::port::plans::{
    BROADCAST, Interface, in_range, ip_key, local_iface_for, query_plan,
};
use dns_lookup::{AddrInfoHints, getaddrinfo};
use indexmap::IndexMap;
use nix::ifaddrs::getifaddrs;
use nix::libc;
use nix::net::if_::if_nameindex;
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sys::socket::{ControlMessage, MsgFlags, SockaddrIn, sendmsg};

use crate::clock::{Clock as _, Stop, SystemClock};
use crate::error::{Error, strerror};
use crate::idna;

/// `DISCOVERY_PORT`.
pub const DISCOVERY_PORT: u16 = 10001;
/// `DISCOVERY_QUERY`: the v1 query, the one of the official tool.
const QUERY: [u8; 4] = [1, 0, 0, 0];
/// The seconds between two queries to the same place.
const AGAIN: f64 = 0.8;
/// The part of the time over which a range is asked.
const SWEEP: f64 = 0.8;
/// The most milliseconds that a worker waits before it looks at the stop flag (C11).
const LONGEST: u8 = 200;

/// What a search has found so far. It puts there each device as it finds it, and who waits for the
/// search takes them when it wants (AD-41). Its clones share one list.
#[derive(Clone, Debug, Default)]
pub struct Found(Arc<Mutex<IndexMap<String, Device>>>);

impl Found {
    pub fn new() -> Self {
        Self::default()
    }

    /// `found[key] = device`: one that was there keeps its place.
    pub fn put(&self, key: &str, device: Device) {
        self.lock().insert(key.to_owned(), device);
    }

    /// Leaves none.
    pub fn clear(&self) {
        self.lock().clear();
    }

    /// The devices in the order in which each one came first.
    pub fn devices(&self) -> Vec<Device> {
        self.lock().values().cloned().collect()
    }

    /// The devices by their address and their MAC, as `discover` gives them.
    pub fn by_address(&self) -> Vec<Device> {
        let text = |d: &Device, key: &str| {
            let value = d.get(key).and_then(|value| value.as_str());
            value.unwrap_or_default().to_owned()
        };
        let mut devices = self.devices();
        devices.sort_by_cached_key(|d| (ip_key(&text(d, "ip")), text(d, "mac")));
        devices
    }

    /// The list. A thread that panicked while it had it leaves it as it was.
    fn lock(&self) -> MutexGuard<'_, IndexMap<String, Device>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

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

/// Which of `sockets` have something to read, once one has or `seconds` have passed: 0.2 at most
/// (C11). None, at once, when a signal comes.
pub(crate) fn ready(sockets: &[impl AsFd], seconds: f64) -> nix::Result<Vec<bool>> {
    // (rounded up, as Python does; `as` takes what is past its ends to them)
    let wait = ((seconds * 1000.0).ceil() as u8).min(LONGEST);
    let mut polled: Vec<PollFd<'_>> = (sockets.iter())
        .map(|socket| PollFd::new(socket.as_fd(), PollFlags::POLLIN))
        .collect();
    match poll(&mut polled, PollTimeout::from(wait)) {
        Ok(_) | Err(nix::Error::EINTR) => {}
        Err(error) => return Err(error),
    }
    Ok(polled.iter().map(|p| p.any().unwrap_or(false)).collect())
}

/// `discover`: looks for Ubiquiti devices at `target` for that long, or until `stop` is set, and
/// puts each one in `found` by its MAC. What it asks, through which interfaces and whose answers
/// count is `query_plan`'s: a range of no local network is asked address by address, each one twice
/// (a query can get lost; not again once it answered), over the first 80 % of the time.
pub fn discover(seconds: f64, target: &str, found: &Found, stop: &Stop) -> Result<(), Error> {
    let from_unit = |error: String| Error::from_unit(&error);
    let ifaces = local_ipv4();
    let (dests, through, within) = query_plan(target, &ifaces).map_err(from_unit)?;
    let one = dests.len() == 1;
    let sweep: Vec<&String> = if one {
        Vec::new()
    } else {
        dests.iter().chain(&dests).collect()
    };
    let socket = open().map_err(|error| Error::from_io(&error))?;
    let (mut answered, mut buffer) = (HashSet::new(), [0; 4096]);
    let start = SystemClock.monotonic();
    let (end, mut next, mut swept) = (start + seconds, start, 0);
    while SystemClock.monotonic() < end && !stop.is_set() {
        let now = SystemClock.monotonic();
        if !sweep.is_empty() {
            let part = sweep.len() as f64 * (now - start) / (seconds * SWEEP);
            let due = sweep.len().min((part as usize).saturating_add(1));
            for dest in sweep.iter().take(due).skip(swept) {
                if !answered.contains(dest.as_str()) {
                    ask(&socket, dest, &[], false);
                }
            }
            swept = swept.max(due);
        } else if now >= next {
            for dest in &dests {
                ask(&socket, dest, &through, target == BROADCAST);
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
fn ask(socket: &UdpSocket, dest: &str, through: &[Interface], general: bool) {
    let Ok(ip) = resolve(dest) else {
        return;
    };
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
