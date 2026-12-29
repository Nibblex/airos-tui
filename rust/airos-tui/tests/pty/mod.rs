//! What the tests with a pseudo-terminal share: this test binary run again on an ignored test, as a
//! program with a terminal of the test, which reads what it writes there, writes its keys, sends it
//! signals and looks at the terminal's settings.
//!
//! CI's `rust` job has no tmux: the terminal is the test's own.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fmt::Display;
use std::fs::{self, File};
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use airos_tui_io::data::DataDir;
use airos_tui_io::panic;
use airos_tui_testing::Scratch;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags};
use rustix::process::{Pid, Signal, kill_process};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Action, LocalModes, Winsize, tcflow, tcgetattr, tcsetwinsize};

pub type R<T> = Result<T, String>;

/// Tells a test that runs as a process of its own where its Data folder is.
const CHILD: &str = "AIROS_TUI_TEST_HOME";
/// What the screen sends to enter the alternate screen, and to leave it.
pub const ENTER: &str = "\x1b[?1049h";
pub const LEAVE: &str = "\x1b[?1049l";
/// The longest that a test waits for its program.
pub const WAIT: Duration = Duration::from_secs(30);

/// An error, with what was being done.
pub fn told<E: Display>(doing: &str) -> impl FnOnce(E) -> String + '_ {
    move |error| format!("{doing}: {error}")
}

/// `process` with the environment of a program of the tests: its Data folder in `home`, in English.
fn environment(mut process: Command, home: &Path) -> Command {
    for variable in ["LC_ALL", "LC_MESSAGES", "LANG", "COLORTERM", "TMUX"] {
        process.env_remove(variable);
    }
    process
        .env("AIROS_LANG", "en")
        .env("XDG_DATA_HOME", home)
        .env(CHILD, home);
    process
}

/// This binary, on the ignored test `name`, as a line of `sh` runs it in its place: `script` has it as
/// `"$@"`.
pub fn by_sh(script: &str, name: &str, home: &Path) -> R<Command> {
    let this = std::env::current_exe().map_err(told("this binary"))?;
    let mut process = Command::new("sh");
    process.args(["-c", script, "sh"]).arg(this);
    process.args(arguments(name));
    Ok(environment(process, home))
}

/// This binary, run on the ignored test `name`, with its Data folder in `home`, in English.
pub fn child(name: &str, home: &Path) -> R<Command> {
    let this = std::env::current_exe().map_err(told("this binary"))?;
    let mut process = Command::new(this);
    process.args(arguments(name));
    Ok(environment(process, home))
}

/// `airos-tui` itself with those arguments, with its Data folder in `home`, in English.
pub fn program(args: &[&str], home: &Path) -> Command {
    let mut process = Command::new(env!("CARGO_BIN_EXE_airos-tui"));
    process.args(args).env("TERM", "xterm-256color");
    process.env_remove("AIROS_PASSWORD");
    environment(process, home)
}

fn arguments(name: &str) -> [&str; 5] {
    [
        "--ignored",
        "--exact",
        "--nocapture",
        "--test-threads=1",
        name,
    ]
}

/// The child's Data folder; `None` in a process that `child` did not start.
pub fn in_child() -> Option<DataDir> {
    std::env::var_os(CHILD).map(|_| DataDir::from_env())
}

/// Waits for `process`, `WAIT` at most.
pub fn ended(process: &mut Child) -> R<ExitStatus> {
    let until = Instant::now() + WAIT;
    loop {
        if let Some(status) = process.try_wait().map_err(told("waiting"))? {
            return Ok(status);
        }
        if Instant::now() > until {
            let _ = process.kill();
            let _ = process.wait();
            return Err("the program of the test did not end".to_owned());
        }
        thread::sleep(Duration::from_millis(5));
    }
}

/// A pseudo-terminal of 98×30: its master, which the test reads and writes, and its slave, the
/// program's terminal, whose settings the test reads.
pub struct Pty {
    master: File,
    slave: File,
    /// What the program wrote on it, read as it comes.
    said: Arc<Mutex<Vec<u8>>>,
    closes: Arc<AtomicBool>,
    reader: Option<JoinHandle<()>>,
    /// The program's process.
    pid: Option<Pid>,
}

fn window((columns, rows): (u16, u16)) -> Winsize {
    Winsize {
        ws_row: rows,
        ws_col: columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

impl Pty {
    pub fn new() -> R<Self> {
        let flags = OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC;
        let master = openpt(flags).map_err(told("openpt"))?;
        grantpt(&master).map_err(told("grantpt"))?;
        unlockpt(&master).map_err(told("unlockpt"))?;
        let name = ptsname(&master, Vec::new()).map_err(told("ptsname"))?;
        let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
        let slave =
            rustix::fs::open(name.as_c_str(), flags, Mode::empty()).map_err(told("slave"))?;
        tcsetwinsize(&master, window((98, 30))).map_err(told("tcsetwinsize"))?;
        let master = File::from(master);
        let (said, closes) = (Arc::default(), Arc::default());
        let (from, into, over) = (
            master.try_clone().map_err(told("master"))?,
            Arc::clone(&said),
            Arc::clone(&closes),
        );
        let reader = thread::spawn(move || reads(from, &into, &over));
        Ok(Self {
            master,
            slave: File::from(slave),
            said,
            closes,
            reader: Some(reader),
            pid: None,
        })
    }

    /// The program's end of it.
    pub fn slave(&self) -> R<File> {
        self.slave.try_clone().map_err(told("slave"))
    }

    /// Runs a program on it, whose standard error is this terminal too, or the test's.
    pub fn spawn(&mut self, mut process: Command, errors_here: bool) -> R<Child> {
        let errors = if errors_here {
            Stdio::from(self.slave()?)
        } else {
            Stdio::piped()
        };
        let process = process
            .stdin(self.slave()?)
            .stdout(self.slave()?)
            .stderr(errors)
            .spawn()
            .map_err(told("the program of the test"))?;
        self.pid = Some(Pid::from_child(&process));
        Ok(process)
    }

    /// The keys that it types.
    pub fn write(&mut self, keys: &str) {
        let typed = self.master.write_all(keys.as_bytes());
        assert!(typed.is_ok(), "typing {keys:?}: {typed:?}");
    }

    pub fn signal(&self, signal: Signal) -> R<()> {
        let pid = self.pid.ok_or("no program")?;
        kill_process(pid, signal).map_err(told("a signal"))
    }

    /// Its window has now that size, of 98×30 at most: the program sees it at its next drawing.
    pub fn resizes(&self, size: (u16, u16)) -> R<()> {
        tcsetwinsize(&self.master, window(size)).map_err(told("tcsetwinsize"))
    }

    /// Holds what the program writes, as a terminal that stopped.
    pub fn hold(&self, holds: bool) -> R<()> {
        let action = if holds { Action::OOff } else { Action::OOn };
        tcflow(&self.slave, action).map_err(told("tcflow"))
    }

    /// The terminal goes away.
    pub fn close(&mut self) -> R<()> {
        self.closes.store(true, Ordering::SeqCst);
        let reader = self.reader.take().ok_or("closed twice")?;
        reader.join().map_err(|_| "the reader failed")?;
        // (another file in its place: this one was the last master)
        self.master = File::open("/dev/null").map_err(told("/dev/null"))?;
        Ok(())
    }

    /// What it wrote so far.
    pub fn text(&self) -> String {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&said).into_owned()
    }

    /// Waits until `text` is on its screen.
    pub fn wait_for(&self, text: &str) {
        self.wait_until(text, true);
    }

    /// Waits until `text` is on its screen, or until it is not.
    pub fn wait_until(&self, text: &str, there: bool) {
        let until = Instant::now() + WAIT;
        loop {
            let screen = screen(&self.text());
            if screen.contains(text) == there {
                return;
            }
            assert!(Instant::now() < until, "{text:?}, {there}:\n{screen}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Waits until a box that opens by itself is on its screen with `text`, and takes keys. (Those that
    /// come before the program has drawn it and read them are not for it, so a test that types at once
    /// would lose its own: it waits for a moment when all of the program's threads sleep, as they do
    /// once the interface waits for a key.)
    pub fn wait_for_box(&self, text: &str) {
        self.wait_for(text);
        let until = Instant::now() + WAIT;
        while !self.sleeps() {
            assert!(Instant::now() < until, "{text:?}: it never rests");
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// Whether every thread of the program sleeps now, as Linux tells it.
    fn sleeps(&self) -> bool {
        let pid = self.pid.map_or(0, |pid| pid.as_raw_nonzero().get());
        let Ok(threads) = fs::read_dir(format!("/proc/{pid}/task")) else {
            return false;
        };
        let state = |thread: std::io::Result<fs::DirEntry>| {
            let stat = fs::read_to_string(thread.ok()?.path().join("stat")).ok()?;
            stat.rsplit(") ").next()?.chars().next()
        };
        threads.map(state).all(|state| state == Some('S'))
    }

    /// Types those keys, and waits until `text` is on its screen.
    pub fn shows(&mut self, keys: &str, text: &str) {
        self.write(keys);
        self.wait_for(text);
    }

    /// The terminal's settings.
    pub fn settings(&self) -> R<String> {
        let settings = tcgetattr(&self.slave).map_err(told("tcgetattr"))?;
        Ok(format!("{settings:?}"))
    }

    /// All that the program wrote, once it ended.
    pub fn finished(mut self) -> R<String> {
        self.closes.store(true, Ordering::SeqCst);
        let reader = self.reader.take();
        if let Some(reader) = reader {
            reader.join().map_err(|_| "the reader failed")?;
        }
        Ok(self.text())
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        self.closes.store(true, Ordering::SeqCst); // (its reader has a master too)
    }
}

/// A program of the tests, which ends with its test, also one that fails.
struct Program(Child);

impl Drop for Program {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What stands on the alternate screen after `said`, by rows: what the program writes there is where to
/// write, with which colors, and the text.
fn screen(said: &str) -> String {
    let Some((_, mut said)) = said.rsplit_once(ENTER) else {
        return String::new();
    };
    let mut cells = vec![vec![' '; 98]; 30];
    let (mut row, mut column) = (0, 0);
    while let Some(c) = said.chars().next() {
        said = &said[c.len_utf8()..];
        if c != '\x1b' {
            if let Some(cell) = cells.get_mut(row).and_then(|cells| cells.get_mut(column)) {
                *cell = c;
            }
            column += 1;
            continue;
        }
        let Some(end) = said.find(|c: char| c.is_ascii_alphabetic()) else {
            break; // (the rest of it is on its way)
        };
        let (order, rest) = said.split_at(end + 1);
        said = rest;
        if let Some(place) = order.strip_prefix('[').and_then(|o| o.strip_suffix('H')) {
            let mut place = place.split(';').map(|n| n.parse().unwrap_or(1_usize) - 1);
            (row, column) = (place.next().unwrap_or(0), place.next().unwrap_or(0));
        } else if order == "[2J" {
            cells = vec![vec![' '; 98]; 30];
        }
    }
    let rows = cells.into_iter().map(String::from_iter);
    rows.collect::<Vec<String>>().join("\n")
}

/// Reads the terminal until it closes, and then what is left.
fn reads(mut from: File, into: &Mutex<Vec<u8>>, closes: &AtomicBool) {
    let mut chunk = [0; 4096];
    let wait = Timespec {
        tv_sec: 0,
        tv_nsec: 20_000_000,
    };
    loop {
        let over = closes.load(Ordering::SeqCst);
        let mut waits = [PollFd::new(&from, PollFlags::IN)];
        let there = poll(&mut waits, Some(&wait)).is_ok_and(|ready| ready > 0);
        if !there && over {
            return;
        }
        if there {
            let Ok(read @ 1..) = from.read(&mut chunk) else {
                return;
            };
            let mut into = into.lock().unwrap_or_else(PoisonError::into_inner);
            into.extend_from_slice(&chunk[..read]);
        }
    }
}

/// Whether the terminal is in raw mode: no line to edit, no echo.
pub fn raw(pty: &Pty) -> R<bool> {
    let modes = tcgetattr(&pty.slave)
        .map_err(told("tcgetattr"))?
        .local_modes;
    Ok(!modes.intersects(LocalModes::ICANON | LocalModes::ECHO))
}

/// What a program of the tests did in its pseudo-terminal.
pub struct Run {
    pub status: ExitStatus,
    /// What it wrote on its terminal, and on its standard error.
    pub text: String,
    pub errors: String,
    /// The terminal's settings before and after.
    before: String,
    after: String,
    /// Its panic's report, if it has one.
    pub report: Option<String>,
    /// How long it took to end, once `meanwhile` was done.
    pub took: Duration,
}

/// Runs `name` in a pseudo-terminal; `meanwhile` looks at it while the program runs.
pub fn in_a_pty(name: &str, meanwhile: impl FnOnce(&mut Pty)) -> R<Run> {
    let scratch = Scratch::new(name)?;
    let process = child(name, &scratch.0)?;
    runs(process, &scratch, false, meanwhile)
}

/// Runs `process`, whose Data folder is in `scratch`, in a pseudo-terminal, which is its standard error
/// too if `errors_here`.
pub fn runs(
    process: Command,
    scratch: &Scratch,
    errors_here: bool,
    meanwhile: impl FnOnce(&mut Pty),
) -> R<Run> {
    let mut pty = Pty::new()?;
    let before = pty.settings()?;
    let mut process = Program(pty.spawn(process, errors_here)?);
    let errors = process.0.stderr.take().map(|mut errors| {
        thread::spawn(move || {
            let mut said = String::new();
            let _ = errors.read_to_string(&mut said);
            said
        })
    });
    meanwhile(&mut pty);
    let since = Instant::now();
    let status = ended(&mut process.0)?;
    let took = since.elapsed();
    let after = pty.settings().unwrap_or_default(); // (none, if it went away)
    let text = pty.finished()?;
    let errors = errors.map(JoinHandle::join).transpose();
    let errors = errors.map_err(|_| "the reader of standard error failed")?;
    // (the report, read before the scratch folder goes)
    let report = scratch.0.join("airos-tui").join(panic::ERROR_FILE);
    let report = fs::read_to_string(report).ok();
    Ok(Run {
        status,
        text,
        errors: errors.unwrap_or_default(),
        before,
        after,
        report,
        took,
    })
}

impl Run {
    /// E03-REQ-69, 94.1: its settings as before, and the alternate screen entered and left.
    pub fn restored(&self) {
        let Self { text, .. } = self;
        assert_eq!(self.after, self.before, "the terminal's settings");
        let (entered, left) = (text.find(ENTER), text.rfind(LEAVE));
        assert!(entered.is_some(), "{text:?}");
        assert!(left > entered, "{text:?}");
    }

    /// E03-REQ-71: the same, and nothing on standard error.
    pub fn left(&self) {
        self.restored();
        assert_eq!(self.errors, "", "standard error");
    }

    /// What it wrote after leaving the screen.
    pub fn after_the_screen(&self) -> &str {
        self.text.rsplit(LEAVE).next().unwrap_or_default()
    }
}
