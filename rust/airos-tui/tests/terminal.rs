//! The program's own screen (AD-53): a program of the tests, this binary run again on an ignored
//! test, enters it in a pseudo-terminal of the test, and the terminal is left as it was at each end,
//! a panic included, with nothing on standard error (E03-REQ-69, 69.1, 71). And how the terminal
//! of an environment is told: the text console's fallback and the depth (E03-REQ-75 to 75.3, 76),
//! each environment given to a process of its own, as no test changes its own (INV-7).
//!
//! CI's `rust` job has no tmux: the terminal is the test's own, and tmux one that a test writes.

use std::fmt::Display;
use std::fs::{self, File};
use std::io::{Read as _, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use airos_tui::ui::terminal::Screen;
use airos_tui::ui::theme::Look;
use airos_tui_io::data::DataDir;
use airos_tui_io::panic;
use airos_tui_io::settings::Colors;
use airos_tui_testing::Scratch;
use ratatui::style::Style;
use rustix::fs::{Mode, OFlags};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, Winsize, tcgetattr, tcsetwinsize};

type R<T> = Result<T, String>;

/// Tells a test that runs as a process of its own where its Data folder is.
const CHILD: &str = "AIROS_TUI_TEST_HOME";
/// What the screen sends to enter the alternate screen, and to leave it.
const ENTER: &str = "\x1b[?1049h";
const LEAVE: &str = "\x1b[?1049l";
/// The longest that a test waits for its program.
const WAIT: Duration = Duration::from_secs(30);

/// An error, with what was being done.
fn told<E: Display>(doing: &str) -> impl FnOnce(E) -> String + '_ {
    move |error| format!("{doing}: {error}")
}

/// This binary, run on the ignored test `name`, with its Data folder in `home`, in English.
fn child(name: &str, home: &Path) -> R<Command> {
    let this = std::env::current_exe().map_err(told("this binary"))?;
    let mut process = Command::new(this);
    process.args([
        "--ignored",
        "--exact",
        "--nocapture",
        "--test-threads=1",
        name,
    ]);
    for variable in ["LC_ALL", "LC_MESSAGES", "LANG", "COLORTERM", "TMUX"] {
        process.env_remove(variable);
    }
    process
        .env("AIROS_LANG", "en")
        .env("XDG_DATA_HOME", home)
        .env(CHILD, home);
    Ok(process)
}

/// The child's Data folder; `None` in a process that `child` did not start.
fn in_child() -> Option<DataDir> {
    std::env::var_os(CHILD).map(|_| DataDir::from_env())
}

/// Waits for `process`, `WAIT` at most.
fn ended(process: &mut Child) -> R<ExitStatus> {
    let until = Instant::now() + WAIT;
    loop {
        if let Some(status) = process.try_wait().map_err(told("waiting"))? {
            return Ok(status);
        }
        if Instant::now() > until {
            let _ = process.kill();
            return Err("the program of the test did not end".to_owned());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

// -- the screen, in a pseudo-terminal ------------------------------------------------------------

/// A pseudo-terminal of 98×30: its master, which the test reads and writes, and its slave, the
/// program's terminal, whose settings the test reads.
struct Pty {
    master: File,
    slave: File,
}

fn pty() -> R<Pty> {
    let flags = OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC;
    let master = openpt(flags).map_err(told("openpt"))?;
    grantpt(&master).map_err(told("grantpt"))?;
    unlockpt(&master).map_err(told("unlockpt"))?;
    let name = ptsname(&master, Vec::new()).map_err(told("ptsname"))?;
    let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
    let slave = rustix::fs::open(name.as_c_str(), flags, Mode::empty()).map_err(told("slave"))?;
    let size = Winsize {
        ws_row: 30,
        ws_col: 98,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    tcsetwinsize(&master, size).map_err(told("tcsetwinsize"))?;
    Ok(Pty {
        master: File::from(master),
        slave: File::from(slave),
    })
}

/// What a terminal's settings are.
fn settings(slave: &File) -> R<String> {
    Ok(format!(
        "{:?}",
        tcgetattr(slave).map_err(told("tcgetattr"))?
    ))
}

/// Whether a terminal is in raw mode: no line to edit, no echo.
fn raw(slave: &File) -> R<bool> {
    let modes = tcgetattr(slave).map_err(told("tcgetattr"))?.local_modes;
    Ok(!modes.intersects(LocalModes::ICANON | LocalModes::ECHO))
}

/// What the program writes on its terminal, read as it comes.
struct Output {
    said: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Output {
    fn reading(master: &File) -> R<Self> {
        let said = Arc::new(Mutex::new(Vec::new()));
        let mut master = master.try_clone().map_err(told("master"))?;
        let into = Arc::clone(&said);
        let reader = thread::spawn(move || {
            let mut chunk = [0; 4096];
            // (until the last slave is closed)
            while let Ok(read @ 1..) = master.read(&mut chunk) {
                let mut into = into.lock().unwrap_or_else(PoisonError::into_inner);
                into.extend_from_slice(&chunk[..read]);
            }
        });
        Ok(Self { said, reader })
    }

    fn text(&self) -> String {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&said).into_owned()
    }

    /// All that it wrote, once its terminal is closed.
    fn finished(self) -> R<String> {
        let Self { said, reader } = self;
        reader
            .join()
            .map_err(|_| "the reader of the terminal failed")?;
        let said = said.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(String::from_utf8_lossy(&said).into_owned())
    }

    /// Waits until the program has written `text`.
    fn wait_for(&self, text: &str) {
        let until = Instant::now() + WAIT;
        while !self.text().contains(text) {
            assert!(Instant::now() < until, "no {text:?} in {:?}", self.text());
            thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Enters the screen, and writes `text` in its first row.
fn entered(text: &str) -> R<Screen> {
    let mut screen = Screen::enter().map_err(told("entering"))?;
    show(&mut screen, 0, text)?;
    Ok(screen)
}

/// Writes `text` in row `y` of the screen.
fn show(screen: &mut Screen, y: u16, text: &str) -> R<()> {
    let draw = |frame: &mut ratatui::Frame<'_>| {
        frame.buffer_mut().set_string(0, y, text, Style::new());
    };
    screen.terminal().draw(draw).map_err(told("drawing"))?;
    Ok(())
}

#[test]
#[ignore = "run in a pseudo-terminal by the test below"]
fn child_enters_and_ends() {
    let Some(dir) = in_child() else {
        return;
    };
    panic::install(dir);
    drop(entered("entered").unwrap());
}

#[test]
#[ignore = "run in a pseudo-terminal by the test below"]
fn child_catches_a_panic() {
    let Some(dir) = in_child() else {
        return;
    };
    panic::install(dir);
    let mut screen = entered("entered").unwrap();
    let caught = std::panic::catch_unwind(|| panic!("caught trouble"));
    assert!(caught.is_err());
    show(&mut screen, 1, "caught").unwrap();
    // (until the test has looked at the terminal)
    let mut key = [0];
    std::io::stdin().read_exact(&mut key).unwrap();
    drop(screen);
}

#[test]
#[ignore = "run in a pseudo-terminal by the test below"]
fn child_panics() {
    let Some(dir) = in_child() else {
        return;
    };
    panic::install(dir);
    let _screen = entered("entered").unwrap();
    panic!("uncaught trouble");
}

/// What a program of the tests did in its pseudo-terminal.
struct Run {
    status: ExitStatus,
    /// What it wrote on its terminal, and on its standard error.
    text: String,
    errors: String,
    /// The terminal's settings before and after.
    before: String,
    after: String,
    /// Its panic's report, if it has one.
    report: Option<String>,
}

/// Runs `name` in a pseudo-terminal; `meanwhile` looks at it while the program runs.
fn in_a_pty(name: &str, meanwhile: impl FnOnce(&Pty, &Output)) -> R<Run> {
    let scratch = Scratch::new(name)?;
    let pty = pty()?;
    let before = settings(&pty.slave)?;
    let screen = Output::reading(&pty.master)?;
    let slave = || pty.slave.try_clone().map_err(told("slave"));
    let mut process = child(name, &scratch.0)?
        .stdin(slave()?)
        .stdout(slave()?)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(told(name))?;
    let mut errors = process.stderr.take().ok_or("no standard error")?;
    let errors = thread::spawn(move || {
        let mut said = String::new();
        let _ = errors.read_to_string(&mut said);
        said
    });
    meanwhile(&pty, &screen);
    let status = ended(&mut process)?;
    let after = settings(&pty.slave)?;
    drop(pty);
    let text = screen.finished()?;
    let errors = errors
        .join()
        .map_err(|_| "the reader of standard error failed")?;
    // (the report, read before the scratch folder goes)
    let report = scratch.0.join("airos-tui").join(panic::ERROR_FILE);
    let report = fs::read_to_string(report).ok();
    Ok(Run {
        status,
        text,
        errors,
        before,
        after,
        report,
    })
}

impl Run {
    /// E03-REQ-69, E03-REQ-71: its settings as before, the alternate screen entered and left, and
    /// nothing on standard error.
    fn left(&self) {
        let Self { text, .. } = self;
        assert_eq!(self.after, self.before, "the terminal's settings");
        assert_eq!(self.errors, "", "standard error");
        let (entered, left) = (text.find(ENTER), text.rfind(LEAVE));
        assert!(entered.is_some(), "{text:?}");
        assert!(left > entered, "{text:?}");
    }
}

/// E03-REQ-69, E03-REQ-71: entered and left, its settings as before, nothing on standard error.
#[test]
fn the_screen_is_left_at_its_end() {
    let run = in_a_pty("child_enters_and_ends", |_, _| {}).unwrap();
    run.left();
    assert!(run.status.success(), "{:?}", run.text);
    assert!(run.text.contains("entered"), "{:?}", run.text);
    assert_eq!(run.report, None);
}

/// E03-REQ-69.1, E03-REQ-70: after a caught panic, the screen stays, raw and alternate, and the panic
/// is reported in `last-error.txt` alone; then it is left as at any end.
#[test]
fn a_caught_panic_leaves_the_screen_on() {
    let looked = |pty: &Pty, screen: &Output| {
        screen.wait_for("caught");
        assert!(raw(&pty.slave).unwrap(), "not raw after a caught panic");
        let text = screen.text();
        assert!(text.contains(ENTER) && !text.contains(LEAVE), "{text:?}");
        (&pty.master).write_all(b"x").unwrap();
    };
    let run = in_a_pty("child_catches_a_panic", looked).unwrap();
    run.left();
    assert!(run.status.success(), "{:?}", run.text);
    let report = run.report.unwrap();
    assert!(report.ends_with("\ncaught trouble\n"), "{report}");
    assert!(!run.text.contains("caught trouble"), "{:?}", run.text);
}

/// E03-REQ-69, E03-REQ-70: a panic that nothing catches unwinds through the guard, which leaves the
/// screen; the report says it, and the screen does not.
#[test]
fn an_uncaught_panic_leaves_the_screen() {
    let run = in_a_pty("child_panics", |_, _| {}).unwrap();
    run.left();
    assert!(!run.status.success(), "{:?}", run.text);
    let report = run.report.unwrap();
    assert!(report.ends_with("\nuncaught trouble\n"), "{report}");
    assert!(!run.text.contains("uncaught trouble"), "{:?}", run.text);
}

// -- how a terminal is told ----------------------------------------------------------------------

#[test]
#[ignore = "run with an environment of its own by the test below"]
fn child_tells_its_terminal() {
    if in_child().is_none() {
        return;
    }
    let look = Look::detect(Colors::Dark);
    println!("look: fallback={} depth={:?}", look.fallback, look.depth);
}

/// A tmux that does `does`, in a folder of its own, which it marks when it runs.
fn tmux(scratch: &Scratch, name: &str, does: &str) -> R<String> {
    let folder = scratch.path(name);
    let path = folder.join("tmux");
    scratch.write(
        &format!("{name}/tmux"),
        &format!("#!/bin/sh\n: > \"$0.asked\"\n{does}\n"),
    )?;
    let executable = fs::Permissions::from_mode(0o755);
    fs::set_permissions(&path, executable).map_err(told("tmux"))?;
    Ok(folder.display().to_string())
}

/// What the program of the tests tells of the terminal of `environment`, and how long it took.
fn tell(scratch: &Scratch, environment: &[(&str, &str)]) -> R<(String, Duration)> {
    let mut process = child("child_tells_its_terminal", &scratch.0)?;
    process
        .envs(environment.iter().copied())
        .stdin(Stdio::null());
    let start = Instant::now();
    let out = process.output().map_err(told("child_tells_its_terminal"))?;
    let took = start.elapsed();
    let text = String::from_utf8_lossy(&out.stdout);
    let errors = String::from_utf8_lossy(&out.stderr);
    if !errors.is_empty() {
        return Err(format!("{environment:?}: {errors}"));
    }
    // (after libtest's `test child_tells_its_terminal ... `)
    let line = text
        .split_once("look: ")
        .and_then(|(_, rest)| rest.lines().next());
    let line = line.ok_or_else(|| format!("{environment:?}: {text}"))?;
    Ok((line.to_owned(), took))
}

/// E03-REQ-75 to E03-REQ-75.3, E03-REQ-76: `TERM`, `COLORTERM` and tmux, through the real
/// `available_color_count()` and a tmux of the test.
#[test]
fn the_terminal_is_told_by_its_environment() {
    let scratch = Scratch::new("told").unwrap();
    let says_linux = tmux(&scratch, "linux", "echo linux").unwrap();
    let says_xterm = tmux(&scratch, "xterm", "echo xterm-256color").unwrap();
    let silent = tmux(&scratch, "silent", "exec /bin/sleep 10").unwrap();
    let none = scratch.path("none").display().to_string();
    fs::create_dir_all(&none).unwrap();
    let path = |folder: &str| format!("{folder}:/usr/bin:/bin");
    let (linux_path, xterm_path, silent_path) =
        (path(&says_linux), path(&says_xterm), path(&silent));
    let tmux_on = "/tmp/tmux-1000/default,1,0";
    let cases: [(&[(&str, &str)], &str); 9] = [
        (
            &[("TERM", "xterm"), ("PATH", &linux_path)],
            "fallback=false depth=Sixteen",
        ),
        (&[("TERM", "xterm-256color")], "fallback=false depth=Full"),
        (&[("TERM", "tmux-256color")], "fallback=false depth=Full"),
        (
            &[("TERM", "linux"), ("PATH", &linux_path)],
            "fallback=true depth=Sixteen",
        ),
        (
            &[("TERM", "linux"), ("COLORTERM", "truecolor")],
            "fallback=true depth=Sixteen",
        ),
        (
            &[
                ("TERM", "tmux-256color"),
                ("TMUX", tmux_on),
                ("PATH", &linux_path),
            ],
            "fallback=true depth=Sixteen",
        ),
        (
            &[
                ("TERM", "tmux-256color"),
                ("TMUX", tmux_on),
                ("PATH", &xterm_path),
            ],
            "fallback=false depth=Full",
        ),
        (
            &[
                ("TERM", "tmux-256color"),
                ("TMUX", tmux_on),
                ("PATH", &none),
            ],
            "fallback=false depth=Full",
        ),
        (
            &[
                ("TERM", "tmux-256color"),
                ("TMUX", tmux_on),
                ("PATH", &silent_path),
            ],
            "fallback=false depth=Full",
        ),
    ];
    let asked = |folder: &str| Path::new(folder).join("tmux.asked").exists();
    for (i, (environment, expected)) in cases.iter().enumerate() {
        let (said, took) = tell(&scratch, environment).unwrap();
        assert_eq!(said, *expected, "{environment:?}");
        if i == 3 {
            // (E03-REQ-75.1: with no TMUX, tmux is never asked)
            assert!(!asked(&says_linux), "{environment:?}");
        }
        if i == 5 {
            assert!(asked(&says_linux), "{environment:?}");
        }
        if i == 8 {
            // (E03-REQ-75.3: 3 s, then no answer)
            assert!(asked(&silent), "{environment:?}");
            let wait = Duration::from_secs(3);
            assert!(took >= wait && took < Duration::from_secs(9), "{took:?}");
        }
    }
}
