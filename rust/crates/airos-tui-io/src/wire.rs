//! An open connection, and how long what reads it waits (C8). A request reads its answer through it,
//! and so does the TLS that goes over it.

use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// A connection where each read and each write waits for a time at most, and no read goes past the
/// end of the whole, if it has one.
#[derive(Clone, Copy)]
pub struct Wire<'a> {
    stream: &'a TcpStream,
    each: Duration,
    end: Option<Instant>,
}

impl<'a> Wire<'a> {
    /// `each` is the time of one read or one write, and `whole`, that of all that is read from now on.
    pub fn new(stream: &'a TcpStream, each: Duration, whole: Option<Duration>) -> io::Result<Self> {
        stream.set_write_timeout(Some(each))?;
        // (one too far to count is none)
        let end = whole.and_then(|whole| Instant::now().checked_add(whole));
        Ok(Self { stream, each, end })
    }

    /// The same connection, for a step that has the time of one read for all of its own.
    pub fn for_one_step(self) -> Self {
        let step = Instant::now().checked_add(self.each);
        Self {
            end: self.end.into_iter().chain(step).min(),
            ..self
        }
    }
}

impl Read for Wire<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = |end: Instant| end.saturating_duration_since(Instant::now());
        let wait = self.end.map_or(self.each, |end| left(end).min(self.each));
        if wait.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(wait))?;
        self.stream.read(buffer)
    }
}

impl Write for Wire<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
