//! `airview_payload` proved by fingerprints (AD-26, E01-REQ-25 to 26): for each combination of
//! frame, frequency and width, the sha256 of the port's payload, written as `json.dumps(payload,
//! separators=(",", ":"))` writes it, equals the sha256 of the Python's, which one `python3 -I`
//! run on the repository's `airos_simulator` computes. Without `python3` it fails.

mod common;

use std::path::PathBuf;
use std::process::Command;

use airos_tui_sim_data::port::airview::airview_payload;
use airos_tui_sim_data::port::py;
use sha2::{Digest, Sha256};

const SCRIPT: &str = r#"
import hashlib, json
from airos_simulator.data import airview_payload
for line in sys.stdin:
    frame, own, bw = json.loads(line)
    text = json.dumps(airview_payload(frame, own, bw), separators=(",", ":"))
    print(hashlib.sha256(text.encode()).hexdigest())
"#;

/// 61 combinations: every control frequency the three countries serve, DFS included, at 20, 40
/// and 80 MHz, then 10, 30, 50 and 60 MHz at five of them, the simulator's first read with its
/// defaults, and `i64::MIN`; the frames cover every `frame % 4`, large ones up to `i64::MAX`
/// (whose histogram counts pass `i64`) and negative ones.
fn combinations() -> Vec<(i64, i64, i64)> {
    let frames = [
        0,
        1,
        2,
        3,
        5,
        6,
        7,
        1000,
        123_457,
        2_147_483_650,
        i64::MAX,
        -3,
    ];
    let served = [
        5180, 5200, 5220, 5240, 5500, 5520, 5540, 5560, 5745, 5765, 5785, 5805, 5825,
    ];
    let mut widths: Vec<(i64, i64)> = served
        .iter()
        .flat_map(|&own| [20, 40, 80].map(|bw| (own, bw)))
        .collect();
    widths.extend(
        [5180, 5240, 5500, 5745, 5825]
            .iter()
            .flat_map(|&own| [10, 30, 50, 60].map(|bw| (own, bw))),
    );
    let mut combinations: Vec<(i64, i64, i64)> = (widths.iter().enumerate())
        .map(|(i, &(own, bw))| (frames[i % frames.len()], own, bw))
        .collect();
    combinations.push((0, 5745, 20));
    combinations.push((i64::MIN, 5500, 40));
    combinations
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn airview_fingerprints_match_python() {
    let combinations = combinations();
    assert_eq!(combinations.len(), 61);
    let input: String = combinations
        .iter()
        .map(|(frame, own, bw)| format!("[{frame}, {own}, {bw}]\n"))
        .collect();
    let output = common::python(SCRIPT, &input).unwrap();
    assert_eq!(output.lines().count(), combinations.len());
    for (&(frame, own, bw), python) in combinations.iter().zip(output.lines()) {
        let text = py::dumps(&airview_payload(frame, own, bw), (",", ":")).unwrap();
        let rust = sha256_hex(&text);
        println!("frame {frame:>13}, {own} MHz, {bw:>2} MHz: {rust}");
        assert_eq!(rust, python, "frame {frame}, {own} MHz, {bw} MHz");
    }
}

/// E01-REQ-26: this binary, run again on the test above only, with `PATH` on an empty folder,
/// fails because `python3` cannot start.
#[test]
fn without_python3_the_fingerprint_test_fails() {
    let empty = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sim-data-no-python");
    std::fs::create_dir_all(&empty).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "airview_fingerprints_match_python",
            "--exact",
            "--test-threads=1",
        ])
        .env("PATH", &empty)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!output.status.success(), "{stdout}");
    assert!(stdout.contains("python3 could not start"), "{stdout}");
    assert!(stdout.contains("1 failed"), "{stdout}");
}
