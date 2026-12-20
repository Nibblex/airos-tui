//! A panic leaves its report in the Data folder (E02-REQ-31; AD-18, AD-44).

mod common;

use std::fs;

use airos_tui_io::panic;
use airos_tui_testing::Scratch;
use common::{data_dir, in_child, mode, run_child, set_mode};

#[test]
#[ignore = "run in a process of its own by the test below: it panics"]
fn child_panics() {
    let Some(dir) = in_child().unwrap() else {
        return;
    };
    panic::install(dir);
    let worker = std::thread::spawn(|| panic!("made-up trouble of a worker, the first one"));
    worker.join().unwrap_err();
    panic!("made-up trouble, at line {}", line!());
}

#[test]
fn a_panic_writes_what_happened_and_where() {
    let scratch = Scratch::new("panic").unwrap();
    let home = scratch.path("");
    let path = data_dir(&home).path().join("last-error.txt");
    data_dir(&home).create().unwrap();
    fs::write(&path, "what was there\n".repeat(100)).unwrap();
    set_mode(&path, 0o644).unwrap();

    let child = run_child("child_panics", "022", &home).unwrap();
    let output = [child.stdout, child.stderr].concat();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("1 failed"), "{output}");
    // (the hook writes the report and nothing else: the screen is another's)
    assert!(!output.contains("made-up trouble"), "{output}");

    assert_eq!(mode(&path).unwrap(), 0o600);
    let report = fs::read_to_string(&path).unwrap();
    let (place, message) = report.split_once('\n').unwrap();
    let line = message.strip_prefix("made-up trouble, at line ").unwrap();
    let place = place.split_once(": thread 'child_panics' panicked at ");
    let (_, place) = place.unwrap();
    let here = format!("tests/panic.rs:{}:", line.strip_suffix('\n').unwrap());
    assert!(place.contains(&here), "{report}");
}
