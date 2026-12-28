//! The program's own screen (AD-53): a program of the tests, this binary run again on an ignored
//! test, enters it in a pseudo-terminal of the test, and the terminal is left as it was at each end,
//! a panic included, with nothing on standard error (E03-REQ-69, 69.1, 71). And how the terminal
//! of an environment is told: the text console's fallback and the depth (E03-REQ-75 to 75.3, 76),
//! each environment given to a process of its own, as no test changes its own (INV-7).
//!
//! CI's `rust` job has no tmux: the terminal is the test's own, and tmux one that a test writes.

mod pty;

use std::fs;
use std::io::Read as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use airos_tui::ui::terminal::{Screen, leave_for_good};
use airos_tui::ui::theme::Look;
use airos_tui_io::panic;
use airos_tui_io::settings::Colors;
use airos_tui_testing::Scratch;
use pty::{ENTER, LEAVE, Pty, R, child, in_a_pty, in_child, raw, told};
use ratatui::style::Style;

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
    screen.draw(draw).map_err(told("drawing"))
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

#[test]
#[ignore = "run in a pseudo-terminal by the test below"]
fn child_ends_from_another_thread() {
    let Some(dir) = in_child() else {
        return;
    };
    panic::install(dir);
    let mut screen = entered("entered").unwrap();
    thread::spawn(leave_for_good).join().unwrap();
    show(&mut screen, 1, "drawn late").unwrap();
    // (it waits for ever)
    thread::spawn(|| entered("entered again").map(drop));
    thread::sleep(Duration::from_millis(500));
    std::process::exit(7);
}

/// E03-REQ-69, E03-REQ-71: entered and left, its settings as before, nothing on standard error.
#[test]
fn the_screen_is_left_at_its_end() {
    let run = in_a_pty("child_enters_and_ends", |_| {}).unwrap();
    run.left();
    assert!(run.status.success(), "{:?}", run.text);
    assert!(run.text.contains("entered"), "{:?}", run.text);
    assert_eq!(run.report, None);
}

/// E03-REQ-69.1, E03-REQ-70: after a caught panic, the screen stays, raw and alternate, and the panic
/// is reported in `last-error.txt` alone; then it is left as at any end.
#[test]
fn a_caught_panic_leaves_the_screen_on() {
    let looked = |pty: &mut Pty| {
        pty.wait_for("caught");
        assert!(raw(pty).unwrap(), "not raw after a caught panic");
        let text = pty.text();
        assert!(text.contains(ENTER) && !text.contains(LEAVE), "{text:?}");
        pty.write("x");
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
    let run = in_a_pty("child_panics", |_| {}).unwrap();
    run.left();
    assert!(!run.status.success(), "{:?}", run.text);
    let report = run.report.unwrap();
    assert!(report.ends_with("\nuncaught trouble\n"), "{report}");
    assert!(!run.text.contains("uncaught trouble"), "{:?}", run.text);
}

/// E03-REQ-94.1: once another thread ends the program, a drawing does nothing, and does not wait, and
/// nobody enters the screen again.
#[test]
fn the_screen_is_left_for_good() {
    let run = in_a_pty("child_ends_from_another_thread", |_| {}).unwrap();
    run.left();
    assert_eq!(run.status.code(), Some(7), "{:?}", run.text);
    assert_eq!(run.text.matches(ENTER).count(), 1, "{:?}", run.text);
    assert!(!run.text.contains("drawn late"), "{:?}", run.text);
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
