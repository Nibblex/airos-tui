# Draft: upstream pull request 2 of 2, bindings of a name that ends in `_` pass clippy

**Not sent.** An agent opens this pull request on erkamyaman/rust-anything only after the
maintainer says yes (AD-21, E01-REQ-10), after the issue in [ISSUE.md](ISSUE.md), whose number
replaces `#N` below.

- **Base:** `main` (`4698e459`, 6.0.0, on 2026-12-13, which still has the bug). The same change
  on `v5.3.1` is [0002-bindings-allow-non-snake-case.patch](0002-bindings-allow-non-snake-case.patch),
  which `git apply` also applies to that `main` as it is (the lines move); its tests must still be
  run there before the pull request.
- **Branch:** `bindings-allow-non-snake-case`
- **Title:** `Python bindings: allow non_snake_case, so an export whose name ends in _ passes clippy`
- **One change:** the `gate` stamp fix is the other pull request ([PR-1](PR-1-gate-stamp.md)).
- **CHANGELOG.md**, under `## Unreleased`, in the pull request (not in the patch file, so that
  both patches apply alone and together):

  ```markdown
  - Python: the bindings of an export whose name ends in `_` (gettext's `N_`) pass
    `cargo clippy -- -D warnings`, so `gate` no longer fails them. `N_` is `n_` in Rust, and its
    generated `n__inner` and `n__py` broke rustc's `non_snake_case` lint.
  ```

The body, in the shape of `.github/pull_request_template.md`:

---

## What and why

Part of #N: its second bug.

A Python export whose name ends in `_` becomes a Rust name that ends in `_`: gettext's `N_` is
`n_`, and `rust_ident` turns `self` into `self_`. `lib_rs` in `src/codegen_py.rs` then writes
`{name}_inner` and `{name}_py`, that is `n__inner` and `n__py`, and PyO3's `#[pyfunction]` adds a
hidden module named after the wrapper. rustc's `non_snake_case` lint rejects a double underscore
inside a name, so `cargo clippy --all-targets -- -D warnings`, which `gate` runs, fails on the
generated `lib.rs`, with nothing in `port.rs` to fix.

The fix adds `#![allow(non_snake_case)]` to the header of the generated `lib.rs`, beside
`#![allow(clippy::too_many_arguments)]`, and `#[warn(non_snake_case)]` on its `pub mod port;`,
so the hand-written port (`src/port.rs` and `src/port/`) keeps the lint, which `-D warnings`
still turns into an error. An allow on each generated item would not do: PyO3 0.30 writes the
hidden module without the item's attributes (`pyo3-macros-backend` 0.30.1,
`src/pyfunction.rs:461`). Renaming the generated items instead (`n_inner`) can collide with the
items of an export named `n`, and would need collision logic for every generated name. One edge:
the `#[warn]` on `mod port` also beats a `non_snake_case = "allow"` that a crate sets in
`[lints.rust]` of its `Cargo.toml`; a `#![allow(non_snake_case)]` inside `port.rs` still works.

Tests:

- `codegen_py::tests::the_bindings_of_a_name_ending_in_an_underscore_pass_the_snake_case_lint`
  generates `lib.rs` for an export `N_` and checks both attributes.
- `a_bridged_pyo3_crate_passes_clippy` in `tests/native.rs` gets a third function,
  `def N_(message: str) -> str`, so the real `cargo clippy` run covers it. Extended rather than a
  new file, so CONTRIBUTING's list and `scripts/test-area.sh` stay as they are. Like the rest of
  that test, it returns early without python3 or cargo: it proves the fix where CI requires
  Python (macOS), and the unit test guards it elsewhere.

Wasm, C-ABI and FFI bindings (`src/codegen.rs`) also write `{name}_inner`, so a TypeScript `N_`
probably meets the same lint (read in the code, not run). This pull request leaves them alone:
one change per pull request.

## Verified

On Linux aarch64 (Debian, rustc 1.99.1, Python 3.15), at `v5.3.1`, with
`RUST_ANYTHING_REQUIRE=python3,cargo` so that neither test can skip:

- Without the fix, both fail. The native test:

  ```text
  test a_bridged_pyo3_crate_passes_clippy ... FAILED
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

- With the fix, both pass: `cargo test --lib -- --exact
  codegen_py::tests::the_bindings_of_a_name_ending_in_an_underscore_pass_the_snake_case_lint` and
  `cargo test --test native -- --exact a_bridged_pyo3_crate_passes_clippy`.
- `cargo test --lib -- gate:: codegen_py::`, both patches applied: 106 passed, 0 failed (22 of
  them in `codegen_py::`).
- The lint still reaches the hand-written port: a crate generated for `N_`, with
  `pub fn badName() {}` added to `port.rs`, fails `cargo clippy --all-targets -- -D warnings`
  with only ``function `badName` should have a snake case name``, and passes without it.

## Not verified

- The whole `cargo test` and `cargo clippy --all-targets -- -D warnings`: they were not run on
  this 4-core aarch64 machine, where a debug build of the whole suite and its language runs takes
  hours. The run covered the `codegen_py::` unit tests and the native clippy test above. Both
  still to run on `main` before opening.
- macOS and Windows: the change is one line of generated Rust, the same on every platform.

## Checklist

- [ ] `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
  (`cargo fmt --check` passes on `v5.3.1`; clippy and the whole `cargo test` still to run on
  `main` before opening, as listed under Not verified)
- [x] A test that fails without this change
- [x] Docs and `CHANGELOG.md` updated if users will notice the change
- [x] Anything I couldn't test is listed under Not verified
