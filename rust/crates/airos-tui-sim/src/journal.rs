//! The request journal (C2, AD-12): one JSON line per HTTP request and per discovery datagram the
//! simulator received, answered or not, so that what airos-tui sends compares between runs and
//! simulators.
//!
//! The file is emptied once per start, when all that the simulator opens is open (`empty`): one
//! that cannot start leaves it as it was. It has mode 0600, as it holds what clients sent,
//! passwords included, and lives only in a test's temporary folder (INV-4). Each line is written
//! whole with one write at the end of an unbuffered file, so it can be read at once and, were
//! the file emptied meanwhile, goes at its start; `seq` counts the lines under the journal's own
//! lock.
//!
//! Who writes an entry does it before its client can see the outcome (`server.rs`,
//! `discovery.rs`), so the lines of what one client does are in the order it did it.

use std::fs::{File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use airos_tui_sim_data::port::py;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::http::{Field, File as Upload};

/// The journal's file and its last `seq`.
pub struct Journal {
    inner: Mutex<(File, u64)>,
}

/// Why a connection closed with no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The device restarts.
    Restarting,
    /// The device no longer has the address or the port that received the request.
    Moved,
    /// The request could not be handled: where the Python's handler raises.
    Failed,
}

impl Cause {
    /// C2's name for it.
    fn name(self) -> &'static str {
        match self {
            Cause::Restarting => "restarting",
            Cause::Moved => "moved",
            Cause::Failed => "failed",
        }
    }
}

/// An HTTP request, as C2's `http` entry tells it.
pub struct HttpEntry<'a> {
    /// When the request head was read (UNIX seconds).
    pub t: f64,
    /// `IP:PORT` of the listener that received it.
    pub at: String,
    /// `IP:PORT` of the client.
    pub peer: String,
    pub method: &'a str,
    pub path: &'a str,
    pub query: &'a [(String, String)],
    pub headers: &'a [(String, String)],
    pub form: &'a [Field],
    pub files: &'a [Upload],
    /// The body read, if it was.
    pub body: Option<&'a [u8]>,
    /// The declared `Content-Length` (`int()` of it), for a body never read.
    pub declared: Option<i64>,
    /// The answer's status, or why the connection closed with no answer.
    pub status: Result<u16, Cause>,
}

/// A datagram, as C2's `udp` entry tells it.
pub struct UdpEntry<'a> {
    /// When it arrived (UNIX seconds).
    pub t: f64,
    /// `IP:PORT` of the responder that received it.
    pub at: String,
    /// `IP:PORT` of the client.
    pub peer: String,
    pub data: &'a [u8],
    pub answered: bool,
}

/// `data.hex()`.
fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

fn pairs(list: &[(String, String)]) -> Value {
    Value::Array(list.iter().map(|(k, v)| json!([k, v])).collect())
}

impl Journal {
    /// The journal at `path`, created with mode 0600 if there is none. A file that existed stays
    /// as it was until `empty`.
    pub fn create(path: &Path) -> io::Result<Journal> {
        let file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(path)?;
        Ok(Journal {
            inner: Mutex::new((file, 0)),
        })
    }

    /// Leaves the file private (mode 0600) and with nothing in it, before the first entry. What
    /// is not a regular file, such as a FIFO, has nothing to empty.
    pub fn empty(&self) -> io::Result<()> {
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let file = &inner.0;
        file.set_permissions(Permissions::from_mode(0o600))?;
        if file.metadata()?.is_file() {
            file.set_len(0)?;
        }
        Ok(())
    }

    /// The entry's line, in C2's field order.
    fn http_line(seq: u64, entry: &HttpEntry<'_>) -> Result<String, String> {
        let answered = entry.status.is_ok();
        let (form, files) = if answered {
            (entry.form, entry.files)
        } else {
            (&[][..], &[][..])
        };
        // answered: the body read (0 and no hash when none was); unanswered: the declared
        // Content-Length or null, and no hash, whatever was read
        let (body_size, body_sha256) = if answered {
            (
                json!(entry.body.map_or(0, <[u8]>::len)),
                json!(entry.body.map(sha256)),
            )
        } else {
            (json!(entry.declared), Value::Null)
        };
        let line = json!({
            "v": 1,
            "seq": seq,
            "kind": "http",
            "t": entry.t,
            "at": entry.at,
            "peer": entry.peer,
            "method": entry.method,
            "path": entry.path,
            "query": pairs(entry.query),
            "headers": pairs(entry.headers),
            "form": Value::Array(form.iter().map(|(k, v)| json!([k, v])).collect()),
            "files": Value::Array(files.iter().map(|f| json!({
                "name": f.name, "filename": f.filename, "content_type": f.content_type,
                "size": f.data.len(), "sha256": sha256(&f.data),
            })).collect()),
            "body_size": body_size,
            "body_sha256": body_sha256,
            "answered": answered,
            "status": entry.status.ok(),
            "cause": entry.status.err().map(Cause::name),
        });
        py::dumps(&line, (",", ":"))
    }

    /// The entry's line, in C2's field order.
    fn udp_line(seq: u64, entry: &UdpEntry<'_>) -> Result<String, String> {
        let line = json!({
            "v": 1,
            "seq": seq,
            "kind": "udp",
            "t": entry.t,
            "at": entry.at,
            "peer": entry.peer,
            "data": hex(entry.data),
            "answered": entry.answered,
        });
        py::dumps(&line, (",", ":"))
    }

    /// Writes an HTTP request's line.
    pub fn http(&self, entry: &HttpEntry<'_>) -> Result<(), String> {
        self.write(|seq| Self::http_line(seq, entry))
    }

    /// Writes a datagram's line.
    pub fn udp(&self, entry: &UdpEntry<'_>) -> Result<(), String> {
        self.write(|seq| Self::udp_line(seq, entry))
    }

    /// Writes the line that `line` makes of its number, which counts the entries of every kind;
    /// a write that fails is reported once to the caller.
    fn write(&self, line: impl FnOnce(u64) -> Result<String, String>) -> Result<(), String> {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let seq = inner.1 + 1;
        let mut line = line(seq)?;
        line.push('\n');
        inner
            .0
            .write_all(line.as_bytes())
            .map_err(|e| e.to_string())?;
        inner.1 = seq;
        Ok(())
    }
}
