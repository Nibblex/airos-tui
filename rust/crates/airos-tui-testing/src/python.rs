//! The repository's Python: `python3 -I -c SCRIPT <repository root>`, given the test's text on its
//! standard input. No stored file stands in for it: a test fails when `python3` cannot start or
//! fails, and `without_python` shows it. It has to be 3.11 or newer: 3.10 words the error of
//! `int()`'s limit of digits in another way.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use serde_json::{Value, json};

/// `what` beside an error's text.
pub(crate) fn told<E: std::fmt::Display>(what: impl std::fmt::Display) -> impl FnOnce(E) -> String {
    move |error| format!("{what}: {error}")
}

/// Puts the repository first on `sys.path` (`-I` leaves out both the current folder and
/// `PYTHONPATH`), and gives every script what it reads and writes its lines with, and what the
/// scripts of two units or more do. A script may define any of these names again, for itself.
const PRELUDE: &str = r#"
import json, sys
sys.path.insert(0, sys.argv[1])

def attempt(f):
    try:
        return ["ok", f()]
    except Exception as e:
        return ["error", f"{type(e).__name__}: {e}"]

def lines():
    return map(json.loads, sys.stdin)

def say(x):
    print(json.dumps(x))

# (every NaN is one object, as `json.loads` gives them: a dict finds it by its identity)
NAN = json.loads("NaN")

def given(v):
    """A value as the bridge writes it, its markers read."""
    if isinstance(v, list):
        return [given(x) for x in v]
    if not isinstance(v, dict):
        return v
    key, inner = next(iter(v.items())) if len(v) == 1 else (None, None)
    if key == "$num" and inner in ("NaN", "Infinity", "-Infinity", "-0"):
        return NAN if inner == "NaN" else float(inner)
    if key == "$int" and isinstance(inner, str):
        return int(inner)
    if key == "$tuple":
        return tuple(given(x) for x in inner)
    if key == "$set":
        return {given(x) for x in inner}
    return {k: given(x) for k, x in (inner if key == "$object" else v).items()}

def number(x):
    """A value that is no list nor dict, as the bridge writes it."""
    if isinstance(x, float) and (x != x or x in (float("inf"), float("-inf"))):
        return {"$num": "NaN" if x != x else "Infinity" if x > 0 else "-Infinity"}
    if isinstance(x, int) and not -2 ** 63 <= x < 2 ** 63:
        return {"$int": str(x)}
    return {"$num": "-0"} if isinstance(x, float) and str(x) == "-0.0" else x

def back(v):
    """`given`'s inverse, but for the sets."""
    if isinstance(v, tuple):
        return {"$tuple": [back(x) for x in v]}
    if isinstance(v, list):
        return [back(x) for x in v]
    return {k: back(x) for k, x in v.items()} if isinstance(v, dict) else number(v)

def config(entries):
    """The `Config` of a dict of texts, its keys in their order."""
    from airos_tui.core.config import Config
    cfg = Config()
    for key, value in entries.items():
        cfg.set(key, value)
    return cfg

def pairs(cfg):
    """A `Config` as its pairs, in order."""
    return [[key, cfg.get(key)] for key in cfg.keys()]

def constants(module):
    """The names in capitals of its `__all__`, in order, each with its value: a dict as its pairs,
    a set sorted."""
    def plain(value):
        if isinstance(value, (set, frozenset)):
            return sorted(value)
        if isinstance(value, dict):
            return [[key, plain(inner)] for key, inner in value.items()]
        return [plain(x) for x in value] if isinstance(value, (list, tuple)) else value
    return [[name, plain(getattr(module, name))] for name in module.__all__ if name == name.upper()]

def spanish(module):
    """Sets the language, and gives a function: the texts that the module's code gives to `tr()` or
    `N_()`, but those that it has said since."""
    import ast
    from airos_tui.core.i18n import set_language
    assert set_language("es") == "es"
    said, tr = set(), module.tr
    def noted(text, **values):
        said.add(text)
        return tr(text, **values)
    module.tr = noted
    def never_said():
        with open(module.__file__, encoding="utf-8") as file:
            calls = [node for node in ast.walk(ast.parse(file.read()))
                     if isinstance(node, ast.Call) and getattr(node.func, "id", "") in ("tr", "N_")]
        texts = {call.args[0].value for call in calls if isinstance(call.args[0], ast.Constant)}
        return sorted(texts - said)
    return never_said

def watched(unit, missed):
    """Watches those lines of the module, `60-68, 321`, and gives a function: the ones that never ran,
    each with its text, or None where `sys.monitoring` is missing (before 3.12)."""
    import importlib, linecache
    module = importlib.import_module(unit.removesuffix(".py").replace("/", "."))
    if not hasattr(sys, "monitoring"):
        return lambda: None
    left, tool = set(), sys.monitoring
    for some in missed.split(", ") if missed else []:
        first, _, last = some.partition("-")
        left.update(range(int(first), int(last or first) + 1))
    def ran(code, line):
        if code.co_filename == module.__file__:
            left.discard(line)
        return tool.DISABLE
    tool.use_tool_id(tool.COVERAGE_ID, "live tests")
    tool.register_callback(tool.COVERAGE_ID, tool.events.LINE, ran)
    tool.set_events(tool.COVERAGE_ID, tool.events.LINE)
    return lambda: [[n, linecache.getline(module.__file__, n).strip()] for n in sorted(left)]
"#;

/// The repository's root.
pub(crate) fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The process that runs `script`.
pub fn command(script: &str) -> Command {
    let mut command = Command::new("python3");
    command
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(repository());
    command
}

/// What `command` answers to `inputs`: a JSON value a line, both ways.
pub fn run(mut command: Command, inputs: &[Value]) -> Result<Vec<Value>, String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(told("python3 does not start"))?;
    let mut stdin = child.stdin.take().ok_or("no standard input")?;
    let input: String = inputs.iter().map(|v| format!("{v}\n")).collect();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output().map_err(told("python3"))?;
    let sent = writer.join().map_err(|_| "the writer panicked")?;
    if !output.status.success() {
        return Err(format!("python3 ended with {}", output.status));
    }
    sent.map_err(told("python3 did not read it all"))?;
    let output = String::from_utf8(output.stdout).map_err(told("python3"))?;
    let answers = output
        .lines()
        .map(|line| serde_json::from_str(line).map_err(told(line)));
    answers.collect()
}

/// What `script` answers to each of `inputs`, one line each.
pub fn python(script: &str, inputs: &[Value]) -> Vec<Value> {
    let answers = run(command(script), inputs).expect("what python3 answers");
    assert_eq!(answers.len(), inputs.len(), "an answer for each input");
    answers
}

/// An `attempt` of the Python as the port gives it.
pub fn attempted(answer: &Value) -> Result<Value, String> {
    match answer[0].as_str() {
        Some("ok") => Ok(answer[1].clone()),
        _ => Err(answer[1].as_str().expect("an error's text").to_owned()),
    }
}

/// What the Python's `attempt` writes of a result: `attempted`'s inverse.
pub fn attempt(result: Result<Value, String>) -> Value {
    result.map_or_else(|e| json!(["error", e]), |v| json!(["ok", v]))
}

/// How the errors begin that a Python before 3.14 may raise with other words, or of another class (the
/// one of the slice, before 3.12).
const NEWER_ERRORS: [&str; 4] = [
    "KeyError: slice(",
    "TypeError: cannot use '",
    "ValueError: expected a finite input, got ",
    "ValueError: expected a nonnegative input, got ",
];

/// The port's `attempt`, to compare with the Python's. The port has the words of the newest Python: an
/// older one says `NEWER_ERRORS` in others, so there both only have to be errors, which is said once.
pub fn as_worded(rust: Value, pythons: &Value) -> Value {
    static NEWER: OnceLock<bool> = OnceLock::new();
    let is_newer = |error: &str| NEWER_ERRORS.iter().any(|begins| error.starts_with(begins));
    let both = rust[0] == "error" && pythons[0] == "error";
    if !both || !rust[1].as_str().is_some_and(is_newer) {
        return rust;
    }
    let newer = NEWER.get_or_init(|| {
        let script = "next(lines())\nsay(sys.version_info >= (3, 14))";
        let newer = python(script, &[Value::Null])[0] == true;
        if !newer {
            left_out("the words of the errors that Python 3.14 writes in another way");
        }
        newer
    });
    if *newer { rust } else { pythons.clone() }
}

/// Says that a test leaves out that part because of the Python that it found. Where the whole proof is
/// asked for, as in CI (`AIROS_WHOLE_PROOF`), the test fails (E02-REQ-67).
pub fn left_out(part: &str) {
    let said = format!("left out, for what this python3 is: {part}");
    assert!(std::env::var_os("AIROS_WHOLE_PROOF").is_none(), "{said}");
    // (not with `eprintln!`, which cargo hides in a test that passes)
    let _ = writeln!(std::io::stderr(), "{said}");
}

/// Runs this test binary again with an empty `PATH`: only the tests of `offline`, which compare
/// nothing with the Python, may pass (E02-REQ-16). `itself` is the test that calls it.
pub fn without_python(itself: &str, offline: &[&str]) {
    let binary = std::env::current_exe().expect("this binary's path");
    let output = Command::new(binary)
        .args(["--skip", itself])
        .env("PATH", "")
        .output()
        .expect("this binary starts");
    let output = String::from_utf8_lossy(&output.stdout);
    let ended = |how: &str| -> Vec<&str> {
        let mut names: Vec<&str> = (output.lines())
            .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(how))
            .collect();
        names.sort_unstable();
        names
    };
    assert_eq!(ended(" ... ok"), offline, "{output}");
    assert!(!ended(" ... FAILED").is_empty(), "{output}");
}
