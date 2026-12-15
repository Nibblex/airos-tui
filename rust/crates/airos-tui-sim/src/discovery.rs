//! The Ubiquiti discovery responder (`serve_discovery`, `server.py:124-140`): a UDP socket and a
//! thread that answers each v1 query (`01 00 …`) with the device's `discovery_reply`, while its
//! configuration has discovery on. As the Python's, it takes the device's lock only to build the
//! reply, never ticks test mode, and answers while the device restarts. Each datagram is an entry
//! of the journal (C2), answered or not, once handled.
//!
//! One thing differs: where the reply fails (an address such as `999.1.1.1` in the
//! configuration), the Python's thread dies and nothing answers again. Here the failure is a
//! line on standard error, the datagram is journaled unanswered, and the responder goes on.

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::thread;

use airos_tui_core_i18n::port::catalog::{Arg, tr};

use crate::clock;
use crate::journal::UdpEntry;
use crate::server::{Shared, loopback, say};

/// `recvfrom`'s size: what a longer datagram has past it is lost.
const SIZE: usize = 2048;

/// Answers discovery at `bind:port`, within 127.0.0.0/8 only, on a thread of its own, until the
/// process ends; gives the address it listens at (port 0 takes a free one).
pub fn serve_discovery(shared: &Arc<Shared>, bind: &str, port: i64) -> Result<SocketAddr, String> {
    let socket = UdpSocket::bind(loopback(bind, port)?).map_err(|e| e.to_string())?;
    let at = socket.local_addr().map_err(|e| e.to_string())?;
    let shared = Arc::clone(shared);
    thread::Builder::new()
        .spawn(move || respond(&shared, &socket, at))
        .map_err(|e| e.to_string())?;
    Ok(at)
}

fn respond(shared: &Shared, socket: &UdpSocket, at: SocketAddr) {
    let mut buffer = [0; SIZE];
    loop {
        let Ok((size, peer)) = socket.recv_from(&mut buffer) else {
            continue;
        };
        let (t, data) = (clock::now(), &buffer[..size]);
        let peer_text = peer.to_string();
        let answered = answer(shared, socket, data, peer).unwrap_or_else(|e| {
            say(&tr(
                "The request from {peer} failed: {error}",
                &[("peer", Arg::Str(&peer_text)), ("error", Arg::Str(&e))],
            ));
            false
        });
        shared.record(|journal| {
            journal.udp(&UdpEntry {
                t,
                at: at.to_string(),
                peer: peer_text,
                data,
                answered,
            })
        });
    }
}

/// Answers a v1 query, unless discovery is off; whether it did.
fn answer(
    shared: &Shared,
    socket: &UdpSocket,
    data: &[u8],
    peer: SocketAddr,
) -> Result<bool, String> {
    if !data.starts_with(&[1, 0]) {
        return Ok(false);
    }
    let reply = {
        let dev = shared.device();
        match dev.running.get("discovery.status").map(String::as_str) {
            None | Some("enabled") => dev.discovery_reply()?,
            Some(_) => return Ok(false), // discovery turned off
        }
    };
    socket
        .send_to(&reply, peer)
        .map_err(|e| format!("OSError: {e}"))?;
    Ok(true)
}
