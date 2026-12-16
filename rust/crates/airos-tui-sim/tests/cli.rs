//! The command line against Python 3.15.3's (E01-REQ-29): every case of `golden/cli.json`, which
//! `golden/capture.py` captured from the Python `airos-tui-simulator` with the Rust binary's own
//! flags added, gives the same exit code, standard output and standard error in Rust.
//!
//! One test runs every case in order, then the Rust-only checks: the language is process-wide,
//! as in Python.

use std::collections::HashMap;

use airos_tui_sim::cli::run;
use serde_json::Value;

struct Case {
    args: Vec<String>,
    env: HashMap<String, String>,
    code: u8,
    stdout: String,
    stderr: String,
}

fn golden() -> Result<Value, String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/cli.json");
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn cases(golden: &Value) -> Result<Vec<Case>, String> {
    let texts = |v: &Value| -> Vec<String> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let cases = golden["cases"].as_array().ok_or("no cases")?;
    Ok(cases
        .iter()
        .map(|case| Case {
            args: texts(&case["args"]),
            env: case["env"]
                .as_object()
                .map(|env| {
                    env.iter()
                        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                        .collect()
                })
                .unwrap_or_default(),
            code: case["code"].as_u64().unwrap_or(255) as u8,
            stdout: case["stdout"].as_str().unwrap_or_default().to_owned(),
            stderr: case["stderr"].as_str().unwrap_or_default().to_owned(),
        })
        .collect())
}

#[test]
fn every_golden_command_line_answers_as_python() {
    let golden = golden().unwrap();
    let cases = cases(&golden).unwrap();
    assert!(cases.len() > 80, "the goldens are missing cases");
    let mut wrong = Vec::new();
    for case in &cases {
        let env = |name: &str| case.env.get(name).cloned();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run("airos-tui-simulator", &case.args, &env, &mut out, &mut err);
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        if (code, &out, &err) != (case.code, &case.stdout, &case.stderr) {
            wrong.push(format!(
                "{:?} {:?}\n  code {code} (Python {})\n--- stdout\n{out}--- Python's\n{}--- \
                 stderr\n{err}--- Python's\n{}",
                case.args, case.env, case.code, case.stdout, case.stderr
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
    the_rust_only_checks_answer_as_argparse_errors(&golden["defaults"]["port"]);
}

/// `--bind`, the journal and the listener, which the Python lacks, and with them the default
/// `--port`, which must be the Python's (E01-REQ-57.3); in the same test as the goldens, since the
/// language is process-wide.
fn the_rust_only_checks_answer_as_argparse_errors(default_port: &Value) {
    let env = |name: &str| (name == "COLUMNS").then(|| "80".to_owned());
    let line = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run("airos-tui-simulator", &args, &env, &mut out, &mut err);
        let err = String::from_utf8_lossy(&err).into_owned();
        (code, err.lines().last().unwrap_or_default().to_owned())
    };
    assert_eq!(
        line(&["--lang", "en", "--bind", "10.0.0.1"]),
        (
            2,
            "airos-tui-simulator: error: --bind must be within 127.0.0.0/8".into()
        )
    );
    assert_eq!(
        line(&["--lang", "es", "--bind", "0.0.0.0"]),
        (
            2,
            "airos-tui-simulator: error: --bind debe estar en 127.0.0.0/8".into()
        )
    );
    assert_eq!(
        line(&["--lang", "en", "--journal", "/nonexistent/dir/j.jsonl"]),
        (
            2,
            "airos-tui-simulator: error: --journal: cannot write /nonexistent/dir/j.jsonl (No \
             such file or directory (os error 2))"
                .into()
        )
    );
    for port in ["70000", "99999999999999999999", "-99999999999999999999"] {
        assert_eq!(
            line(&["--lang", "en", "--port", port, "--bind", "127.0.0.170"]),
            (
                1,
                format!("Cannot listen at 127.0.0.170:{port}: bind(): port must be 0-65535.")
            )
        );
    }
    // (an address that cannot be: it tells its default port, and opens none)
    assert_eq!(
        line(&["--lang", "en", "--bind", "127.0.0.256"]),
        (
            1,
            format!(
                "Cannot listen at 127.0.0.256:{default_port}: [Errno -2] Name or service not known"
            )
        )
    );
}
