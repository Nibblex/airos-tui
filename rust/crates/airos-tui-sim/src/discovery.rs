//! The Ubiquiti discovery responder (`server.py`'s `serve_discovery`): a UDP socket and a thread
//! that answers each v1 query (`01 00 …`) with the device's `discovery_reply`, while its
//! configuration has discovery on. As the Python's, it takes the device's lock only to build the
//! reply, never ticks test mode, and answers while the device restarts. Each datagram is an entry
//! of the journal (C2), answered or not, written before its reply goes.
//!
//! One thing differs: where the reply fails (an address such as `999.1.1.1` in the
//! configuration, or more bytes than a datagram takes), the Python's thread dies and nothing
//! answers again. Here the failure is a line on standard error, the datagram is journaled
//! unanswered, and the responder goes on.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::thread;

use crate::clock;
use crate::journal::UdpEntry;
use crate::loopback::loopback;
use crate::shared::Shared;
use crate::stderr::request_failed;

/// `recvfrom`'s size: what a longer datagram has past it is lost.
const SIZE: usize = 2048;
/// The most bytes that a UDP datagram takes over IPv4.
const MAX_REPLY: usize = 65_507;
/// `errno.EMSGSIZE`, what `sendto` gives for more than that.
const EMSGSIZE: i32 = 90;

/// A responder's socket, open and with nobody at it yet.
pub(crate) struct Responder {
    socket: UdpSocket,
    at: SocketAddr,
}

impl Responder {
    /// Opens it at `bind:port`, within 127.0.0.0/8 only (port 0 takes a free one).
    pub(crate) fn open(bind: &str, port: i64) -> Result<Responder, String> {
        let socket = UdpSocket::bind(loopback(bind, port)?).map_err(|e| e.to_string())?;
        let at = socket.local_addr().map_err(|e| e.to_string())?;
        Ok(Responder { socket, at })
    }

    /// Answers on a thread of its own, until the process ends; gives the address it listens at.
    pub(crate) fn start(self, shared: &Arc<Shared>) -> Result<SocketAddr, String> {
        let shared = Arc::clone(shared);
        let Responder { socket, at } = self;
        thread::Builder::new()
            .spawn(move || respond(&shared, &socket, at))
            .map_err(|e| e.to_string())?;
        Ok(at)
    }
}

/// Answers discovery at `bind:port` from now on; gives the address it listens at.
pub fn serve_discovery(shared: &Arc<Shared>, bind: &str, port: i64) -> Result<SocketAddr, String> {
    Responder::open(bind, port)?.start(shared)
}

fn respond(shared: &Shared, socket: &UdpSocket, at: SocketAddr) {
    let mut buffer = [0; SIZE];
    loop {
        let Ok((size, peer)) = socket.recv_from(&mut buffer) else {
            continue;
        };
        let (t, data) = (clock::now(), &buffer[..size]);
        let reply = reply(shared, data).unwrap_or_else(|e| {
            request_failed(&peer.to_string(), &e);
            None
        });
        shared.record(|journal| {
            journal.udp(&UdpEntry {
                t,
                at: at.to_string(),
                peer: peer.to_string(),
                data,
                answered: reply.is_some(),
            })
        });
        // (by now its line says that it was answered: the size, which is what a system refuses on
        // loopback, has been checked)
        if let Some(reply) = reply
            && let Err(e) = socket.send_to(&reply, peer)
        {
            request_failed(&peer.to_string(), &os_error(&e));
        }
    }
}

/// The reply to a datagram: none to what is not a v1 query, nor while discovery is off. The
/// error of one that cannot be made, or that no datagram takes.
fn reply(shared: &Shared, data: &[u8]) -> Result<Option<Vec<u8>>, String> {
    if !data.starts_with(&[1, 0]) {
        return Ok(None);
    }
    let reply = {
        let dev = shared.device();
        match dev.running.get("discovery.status").map(String::as_str) {
            None | Some("enabled") => dev.discovery_reply()?,
            Some(_) => return Ok(None), // discovery turned off
        }
    };
    if reply.len() > MAX_REPLY {
        return Err(os_error(&io::Error::from_raw_os_error(EMSGSIZE)));
    }
    Ok(Some(reply))
}

fn os_error(error: &io::Error) -> String {
    format!("OSError: {error}")
}
