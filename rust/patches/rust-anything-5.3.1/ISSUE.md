# Upstream issue

**Sent** on 2026-12-14, with the maintainer's yes, as [erkamyaman/rust-anything#2356](https://github.com/erkamyaman/rust-anything/issues/2356); the pull requests are #2357 and #2358. The text below is what was sent.

**Upstream's answer** (2026-12-14): the maintainer merged #2357 and #2358 through #2379 and closed
the issue as completed; #2375 (another contributor) flags subscript writes to module dicts, the
third problem, and #2378 covers other generated helpers of names ending in `_`. `main` changed both
fixes on the way: `gated_crate` prefers the flattened stamp and now checks a `gate_input_id` of the
dependency's complete inputs (rerun a dependency's gate once if its old `last-gate.json` has none),
and the Python bindings name `N_`'s helpers `n_0inner` and `n_0py` instead of allowing
`non_snake_case`. No release carries them yet (latest: 6.0.0). Until one does, these patches stay
(AD-21); moving to it means regenerating the bindings of units bridged here (`refresh`) and
rerunning their gates.

- **Template:** Bug report (`.github/ISSUE_TEMPLATE/bug_report.yml`); its fields below.
- **Title:** `A Python unit on top of another: size never leaves the gated one out, N_ fails clippy, and a module dict written by an export is not noticed`
- **Checked on** `main` at `3ae0b7b8` (6.0.0 and two commits, 2026-12-14): the code of the
  first two is unchanged there (the tests that fail without each fix were run on 5.3.1), and both
  fixes pass their tests on it. The third was seen with 5.3.1 only.

---

### What happened

Three problems met while porting a Python package one module at a time, each module a unit, a
unit on top of another taking it as a path dependency with `default-features = false`.

1. **`size` never leaves a gated dependency out.** `gated_crate` (`src/gate.rs`) reads
   `last["stamp"]["port"]` and `last["stamp"]["at"]` from the dependency's `last-gate.json`, but
   `gate` saves `GateOutcome`, whose `stamp` is `#[serde(flatten)]`: the file has `port` and
   `at` at the top level. So a dependency whose own gate passed is never recognized, and the
   upper unit's `size` counts it whole, its generated bindings included. Expected: the dependency
   named "gated rust-anything crate ... not counted", as `a_gated_rust_anything_crate_is_named_and_left_out_of_size_while_its_gate_holds`
   describes; that test writes the file by hand with a nested `stamp`, so it passes.
2. **The bindings of an export whose name ends in `_` fail clippy.** gettext's `N_` is `n_` in
   Rust, and `lib_rs` (`src/codegen_py.rs`) generates `n__inner` and `n__py`. rustc's
   `non_snake_case` lint rejects them, so `cargo clippy --all-targets -- -D warnings`, which
   `gate` runs, fails on generated code. Expected: the generated `lib.rs` passes clippy. The
   Wasm, C-ABI and FFI bindings in `src/codegen.rs` also write `{name}_inner`, so a TypeScript
   `N_` probably fails the same way (read in the code, not run); `src/codegen_c.rs` already
   allows `non_snake_case` on the C structs it generates, a precedent.
3. **A module-level dict that an export writes is not noticed.** An export that does
   `REGISTRY[key] = value` on a module-level dict, with no `global` statement, is bridged like a
   pure function: nothing in `rust-anything.json`, `README.md` or `port.rs` mentions the dict.
   After `enable`, Python callers that read the dict no longer see what the export put there;
   the recorded cases hold no trace of the dict, so `gate` passes. Python's scan flags `global`
   statements and `os.environ` as shared state, but not a subscript assignment or a mutating
   method (`.append`, `.update`, `.setdefault`, `del d[k]`) on a module-level name. Expected:
   such an export flagged as shared state, or kept in the original, as with `global`. We met it
   in airos-tui's simulator: `sim_hash` in `airos_simulator/cfgfile.py` writes the module-level
   `SIM_PASSWORDS` dict, which the bridge did not flag, and with `enable` the simulator lost a
   password although the unit's gate had passed.

Pull requests for 1 and 2 follow, one each. No fix for 3 is proposed.

### How to reproduce

```shell
# 1: a unit on top of a gated unit
mkdir probe && cd probe && git init -q
printf '[project]\nname = "pa"\nversion = "0.1.0"\n' > pyproject.toml
mkdir pa && : > pa/__init__.py
cat > pa/alpha.py <<'EOF'
"""The lower module."""
from __future__ import annotations


def wrap(text: str) -> str:
    return "<" + text + ">"
EOF
cat > pa/beta.py <<'EOF'
"""The upper module: calls the lower one."""
from __future__ import annotations

from pa.alpha import wrap


def greet(name: str) -> str:
    return wrap("hello " + name)
EOF
git add -A && git commit -qm probe
rust-anything bridge . pa/alpha.py --name pa-alpha -o rust/units/pa-alpha --end-state scaffold
rust-anything bridge . pa/beta.py --name pa-beta -o rust/units/pa-beta --end-state scaffold
# port: pa-alpha's `wrap` returns Ok(format!("<{text}>")); pa-beta's `greet` returns
# pa_alpha::port::wrap(format!("hello {name}")), with in pa-beta's Cargo.toml:
#   pa-alpha = { path = "../pa-alpha", default-features = false }
rust-anything record rust/units/pa-alpha && rust-anything build rust/units/pa-alpha
rust-anything gate rust/units/pa-alpha        # passes
rust-anything record rust/units/pa-beta && rust-anything build rust/units/pa-beta
rust-anything gate rust/units/pa-beta         # size fails, counting pa-alpha
cat rust/units/pa-alpha/.rust-anything/last-gate.json   # "at" and "port" at the top level

# 2: an export named N_
printf 'def N_(message: str) -> str:\n    return message\n' > pa/gettext.py
rust-anything bridge . pa/gettext.py --name pa-gettext -o rust/units/pa-gettext
# port: N_ returns Ok(message)
cd rust/units/pa-gettext && cargo clippy --all-targets -- -D warnings

# 3: a module dict written by an export
printf 'REGISTRY: dict[str, str] = {}\n\n\ndef remember(key: str, value: str) -> str:\n    REGISTRY[key] = value\n    return key.upper()\n' > pa/registry.py
rust-anything bridge . pa/registry.py --name pa-registry -o rust/units/pa-registry
# `remember` is bridged; rust-anything.json, README.md and port.rs say nothing of REGISTRY
```

### Output

1, `rust-anything gate rust/units/pa-beta`:

```text
FAIL  size        365 lines of Rust in 4 files, 3 of them in path dependency `pa-alpha` for 5 lines of Python in 1 file (the unit) (73.0x); over 3x usually means code a crate already provides, or a case handled one by one
pass  runtime     no program started, no library loaded, no file included from outside the crate or from the recording; path dependency `pa-alpha` (../pa-alpha) is read like the port: 3 files (build.rs, src/lib.rs, src/port.rs)
Gate failed.
```

`pa-alpha`'s `.rust-anything/last-gate.json` (abridged):

```json
{"schema": "rust-anything/gate@1", "at": "2026-12-13T20:26:42Z", "port": "6b6b9dfa59e7eeac", "passed": true, ...}
```

With `gated_crate` reading that top level (pull request 1), the same gate passes:

```text
pass  size        4 lines of Rust in 1 file for 5 lines of Python in 1 file (the unit) (0.8x); gated rust-anything crate `pa-alpha` not counted
```

2, `cargo clippy --all-targets -- -D warnings` on a crate bridged from a module with `N_`
beside two other functions (rust-anything's own `a_bridged_pyo3_crate_passes_clippy` in
`tests/native.rs`, with `N_` added):

```text
error: function `n__inner` should have a snake case name
   --> src/lib.rs:420:4
    |
420 | fn n__inner(message: String) -> Result<String, String> {
    |    ^^^^^^^^ help: convert the identifier to snake case: `n_inner`
    |
    = note: `-D non-snake-case` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(non_snake_case)]`

error: function `n__py` should have a snake case name
   --> src/lib.rs:428:4
    |
428 | fn n__py(#[pyo3(from_py_with = crate::py_str::one_message)] message: String) -> PyResult<String> {
    |    ^^^^^ help: convert the identifier to snake case: `n_py`

error: module `n__py` should have a snake case name
   --> src/lib.rs:428:4
    |
428 | fn n__py(#[pyo3(from_py_with = crate::py_str::one_message)] message: String) -> PyResult<String> {
    |    ^^^^^ help: convert the identifier to snake case: `n_py`

error: could not compile `lint-pyo3-rs` (lib) due to 3 previous errors
```

### rust-anything version

rust-anything 5.3.1

### Language being ported

Python

### Environment

```text
Linux aarch64 (Debian), rustc and cargo 1.99.1, Python 3.15.3
```
