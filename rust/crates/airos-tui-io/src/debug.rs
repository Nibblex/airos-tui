//! `--debug` (`airos_tui/core/debuglog.py`): what the program sends to the device and what it
//! answers, in `debug.log`, which only its user can read. The text of the headers and of the
//! bodies, without what is secret, is `core-debuglog`'s (INV-4); the file, its limit and its lock
//! are this module's (AD-44).
//!
//! The program has one log, behind `start`, `stop`, `debugging` and `request`.

use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use airos_tui_core_debuglog::port::debuglog::{HIDDEN, body, headers, hide_secrets};
use jiff::ZonedDateTime;

use crate::data::DataDir;

/// `DEBUG_FILE`'s name in the Data folder.
pub const DEBUG_FILE: &str = "debug.log";
/// Past these characters, it stops writing, and says so: the Python counts them, not the bytes.
pub const DEBUG_MAX: usize = 20 * 1024 * 1024;

/// The program's own log.
static LOG: DebugLog = DebugLog::new();

/// `start_debug`: writes from now on what goes to the device and what it answers in the Data
/// folder's `debug.log`, anew. It gives the file's path, or why it could not be opened.
pub fn start(dir: &DataDir) -> io::Result<PathBuf> {
    LOG.start(dir)
}

/// `stop_debug`.
pub fn stop() {
    LOG.stop();
}

/// `debugging`: whether it is writing.
pub fn debugging() -> bool {
    LOG.debugging()
}

/// `debug_request`: one request and its answer, or what went wrong.
pub fn request(exchange: &Exchange<'_>) {
    LOG.request(exchange);
}

/// A request, and what came of it.
#[derive(Clone, Copy, Debug)]
pub struct Exchange<'a> {
    pub method: &'a str,
    pub url: &'a str,
    /// The headers that were sent, in their order.
    pub headers: &'a [(String, String)],
    /// What was sent, or nothing.
    pub body: &'a [u8],
    /// How long it took.
    pub seconds: f64,
    pub outcome: Outcome<'a>,
}

/// What came of a request.
#[derive(Clone, Copy, Debug)]
pub enum Outcome<'a> {
    Answer {
        status: u16,
        /// The headers that came, in their order, the repeated ones too.
        headers: &'a [(String, String)],
        data: &'a [u8],
        /// The bytes of an answer that is not in `data` (a firmware downloaded to a file).
        size: Option<u64>,
    },
    /// What went wrong.
    Failed(&'a str),
}

/// A debug log: closed, or open on a file, or on anything else in the tests.
#[derive(Default)]
pub struct DebugLog(Mutex<Option<Open>>);

struct Open {
    to: Box<dyn Write + Send>,
    /// The characters written.
    written: usize,
}

impl DebugLog {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub fn start(&self, dir: &DataDir) -> io::Result<PathBuf> {
        self.start_on(dir.private_file(DEBUG_FILE)?);
        Ok(dir.path().join(DEBUG_FILE))
    }

    /// Starts on `to`, with the line that says what the log is.
    pub fn start_on(&self, to: impl Write + Send + 'static) {
        let now = ZonedDateTime::now()
            .strftime("%Y-%m-%d %H:%M:%S")
            .to_string();
        let mut log = self.lock();
        let to = Box::new(to);
        *log = Some(Open { to, written: 0 });
        write(
            &mut log,
            &format!(
                "airos-tui --debug, {now}: passwords, keys, hashes and session cookies shown as \
                 {HIDDEN}\n\n"
            ),
        );
    }

    pub fn stop(&self) {
        *self.lock() = None;
    }

    pub fn debugging(&self) -> bool {
        self.lock().is_some()
    }

    pub fn request(&self, exchange: &Exchange<'_>) {
        if self.debugging() {
            let text = entry(exchange);
            write(&mut self.lock(), &text);
        }
    }

    /// What the log is now. A thread that panicked while it wrote leaves it as it was.
    fn lock(&self) -> MutexGuard<'_, Option<Open>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `_write`: writes `text` whole, while there is room for it and it can be written. Past the limit,
/// or on a full disk, the log closes, and the program goes on as without `--debug`.
fn write(log: &mut Option<Open>, text: &str) {
    let Some(open) = log else {
        return;
    };
    let length = text.chars().count();
    let room = open.written + length <= DEBUG_MAX;
    let last = format!(
        "(the file reached {} MB: the rest is not saved)\n",
        DEBUG_MAX / (1024 * 1024)
    );
    let text = if room { text } else { &last };
    let written = open.to.write_all(text.as_bytes());
    if room && written.and_then(|()| open.to.flush()).is_ok() {
        open.written += length;
    } else {
        *log = None;
    }
}

/// `_CONTROLS`: each control character but the tab.
fn is_control(c: char) -> bool {
    c.is_control() && c != '\t'
}

/// An exchange as the file shows it: each control character of a line, a space.
fn entry(exchange: &Exchange<'_>) -> String {
    let Exchange {
        method,
        url,
        seconds,
        ..
    } = exchange;
    let when = ZonedDateTime::now().strftime("%H:%M:%S%.3f").to_string();
    let how = match exchange.outcome {
        Outcome::Answer {
            status, data, size, ..
        } => {
            let got = size.unwrap_or(data.len() as u64);
            format!("{status} ({seconds:.2} s, {got} bytes)")
        }
        Outcome::Failed(error) => format!("{error} ({seconds:.2} s)"),
    };
    let mut lines = vec![format!("{when} {method} {} → {how}", hide_secrets(url))];
    // (the request's headers are a dict in the Python: their name is matched in its case)
    let sent = exchange.headers.iter().find(|(k, _)| k == "Content-Type");
    show(&mut lines, "  > ", exchange.headers, exchange.body, sent);
    if let Outcome::Answer { headers, data, .. } = exchange.outcome {
        let is_type = |name: &str| name.eq_ignore_ascii_case("Content-Type");
        let came = headers.iter().find(|(k, _)| is_type(k));
        show(&mut lines, "  < ", headers, data, came);
    }
    let lines: Vec<String> = (lines.iter())
        .map(|line| line.replace(is_control, " "))
        .collect();
    lines.join("\n") + "\n\n"
}

/// Adds the headers and the body of one way, each line after `mark`.
fn show(
    lines: &mut Vec<String>,
    mark: &str,
    items: &[(String, String)],
    data: &[u8],
    content_type: Option<&(String, String)>,
) {
    let pairs = items.iter().map(|(k, v)| (k.as_str(), v.as_str()));
    lines.extend(headers(pairs).iter().map(|line| format!("{mark}{line}")));
    let text = body(data, content_type.map_or("", |(_, value)| value));
    if !text.is_empty() {
        lines.extend(text.split('\n').map(|line| format!("{mark}{line}")));
    }
}
