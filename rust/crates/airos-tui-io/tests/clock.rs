//! The clock moves, and the stop flag ends a sleep (E02-REQ-27; C11).

use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use airos_tui_io::clock::{Clock, Stop, SystemClock, local_time};
use airos_tui_testing::{Rng, python};
use serde_json::{Value, json};

#[test]
fn the_flag_ends_every_sleep() {
    const SLEEPERS: usize = 4;
    let stop = Stop::new();
    let (say, heard) = channel();
    for _ in 0..SLEEPERS {
        let (stop, say) = (stop.clone(), say.clone());
        thread::spawn(move || {
            let start = SystemClock.monotonic();
            let stopped = SystemClock.sleep(600.0, &stop);
            say.send((stopped, SystemClock.monotonic() - start))
        });
    }
    // (time for them to fall asleep: none ends by itself)
    heard
        .recv_timeout(Duration::from_millis(200))
        .expect_err("a sleep ended with no flag set");
    assert!(!stop.is_set());
    stop.set();
    assert!(stop.is_set());
    for _ in 0..SLEEPERS {
        let (stopped, seconds) = heard.recv_timeout(Duration::from_secs(60)).unwrap();
        assert!(stopped);
        assert!((0.0..600.0).contains(&seconds), "{seconds} s");
    }
    // Once set, it stays set: no sleep waits any more.
    assert!(SystemClock.sleep(600.0, &stop));
    assert!(SystemClock.sleep(f64::INFINITY, &stop));
    assert!(SystemClock.sleep(0.0, &stop));
}

#[test]
fn a_sleep_with_no_flag_lasts_its_time() {
    let stop = Stop::new();
    let start = SystemClock.monotonic();
    assert!(!SystemClock.sleep(0.1, &stop));
    let slept = SystemClock.monotonic() - start;
    assert!(slept >= 0.1, "{slept} s");
    for seconds in [0.0, -5.0, f64::NEG_INFINITY, f64::NAN] {
        assert!(!SystemClock.sleep(seconds, &stop), "{seconds}");
    }
}

/// E03-REQ-53.1: what waits for an answer ends with its command too.
#[test]
fn a_child_is_set_with_its_parent_or_alone() {
    let parent = Stop::new();
    let (one, other) = (parent.child(), parent.child());
    let grandchild = one.child();
    other.set();
    assert!(other.is_set());
    assert!(!parent.is_set() && !one.is_set() && !grandchild.is_set());

    let (say, heard) = channel();
    let sleeper = grandchild.clone();
    thread::spawn(move || say.send(SystemClock.sleep(600.0, &sleeper)));
    // (time for it to fall asleep)
    heard
        .recv_timeout(Duration::from_millis(100))
        .expect_err("the sleep ended with no flag set");
    parent.set();
    assert!(heard.recv_timeout(Duration::from_secs(60)).unwrap());
    assert!(one.is_set() && grandchild.is_set());
    assert!(parent.child().is_set(), "one made too late is set at once");

    // (a child that nobody keeps is no more)
    let parent = Stop::new();
    drop(parent.child());
    let kept = parent.child();
    parent.set();
    assert!(kept.is_set());
}

#[test]
fn now_is_the_computers_and_monotonic_does_not_go_back() {
    let unix = || {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        since.unwrap().as_secs_f64()
    };
    let (before, now, after) = (unix(), SystemClock.now(), unix());
    assert!(before <= now && now <= after, "{before} {now} {after}");
    let times: Vec<f64> = (0..1000).map(|_| SystemClock.monotonic()).collect();
    assert!(times.is_sorted());
    assert!(times.first() < times.last(), "it moves");
}

/// Tells `child_reads_the_local_time` that the test below started it.
const ZONE: &str = "AIROS_TUI_IO_TEST_ZONE";

const LOCAL: &str = r#"
import time
for second in lines():
    local = time.localtime(second)
    say([local.tm_hour, local.tm_min])
"#;

#[test]
#[ignore = "run in a process of its own by the test below: each one has one time zone"]
fn child_reads_the_local_time() {
    if std::env::var_os(ZONE).is_none() {
        return;
    }
    // (2026-12-31, and both changes of the hour of 2026 in Madrid and in Lord Howe)
    let mut seconds = vec![
        0,
        -1,
        1_798_700_000,
        1_774_745_999,
        1_774_746_000,
        1_792_889_999,
        1_792_890_000,
        1_775_314_799,
        1_775_314_800,
        1_791_041_399,
        1_791_041_400,
    ];
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    seconds.extend((0..200).map(|_| rng.below(2_000_000_000) as i64));
    let inputs: Vec<Value> = seconds.iter().map(|&second| json!(second)).collect();
    for (second, pythons) in seconds.iter().zip(python(LOCAL, &inputs)) {
        let (hour, minute) = local_time(*second).unwrap();
        assert_eq!(json!([hour, minute]), pythons, "{second}");
    }
    local_time(i64::MAX).unwrap_err();
}

/// E03-REQ-128.4: airView's noise has the hours of the computer's clock.
#[test]
fn the_local_time_is_the_pythons() {
    for zone in [
        "UTC",
        "Europe/Madrid",
        "America/Argentina/Buenos_Aires",
        "Asia/Kolkata",
        "Australia/Lord_Howe",
    ] {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "child_reads_the_local_time"])
            .env("TZ", zone)
            .env(ZONE, zone)
            .output()
            .unwrap();
        let output = [child.stdout, child.stderr].concat();
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("1 passed"), "{zone}: {output}");
    }
}
