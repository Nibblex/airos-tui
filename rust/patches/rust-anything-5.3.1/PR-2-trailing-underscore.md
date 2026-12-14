# Upstream pull request 2 of 2, bindings of a name that ends in `_` pass clippy

**Sent** on 2026-12-14, with the maintainer's yes, as [erkamyaman/rust-anything#2358](https://github.com/erkamyaman/rust-anything/pull/2358), from `Nibblex/rust-anything`'s branch `bindings-allow-non-snake-case` (`0cbecfec`), `#N` being #2356. The text below is what was sent.

- **Base:** `main` at `3ae0b7b8` (6.0.0 and two commits, on 2026-12-14), which still has the
  bug. The branch is that `main`, [0002-bindings-allow-non-snake-case.patch](0002-bindings-allow-non-snake-case.patch) applied with
  `git apply` as it is, and the CHANGELOG entry below, in one commit; it waits in a local clone,
  not pushed.
- **Branch:** `bindings-allow-non-snake-case`
- **Title:** `Python bindings: allow non_snake_case, so an export whose name ends in _ passes clippy`
- **One change:** the `gate` stamp fix is the other pull request ([PR-1](PR-1-gate-stamp.md)).
- **CHANGELOG.md**, under `## Unreleased`, in the pull request (not in the patch file, so that
  both patches apply alone and together):

  ```markdown
  - Fixed the Python bindings of an export whose name ends in `_` (gettext's `N_`)
    failing `cargo clippy -- -D warnings`, and so `gate`. `N_` is `n_` in Rust, and
    its generated `n__inner` and `n__py` broke rustc's `non_snake_case` lint.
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

On `main` at `3ae0b7b8` (6.0.0 and two commits), Linux aarch64 (Debian, rustc 1.99.1, Python 3.15):

- `cargo fmt --check` passes; `cargo test --lib -- codegen_py::`: 22 passed, 0 failed; and, with
  `RUST_ANYTHING_REQUIRE=python3,cargo`, `cargo test --test native -- --exact
  a_bridged_pyo3_crate_passes_clippy` passes.
- The whole suite, with both pull requests' branches merged, `cargo test --no-fail-fast`: the
  library's 2,585 tests pass but `anneal::tests::refused_code_is_not_supported`, which failed once
  with "Text file busy (os error 26)" and passed three times alone. Ten integration tests fail,
  each the same way, at the same line, on unpatched `main` on this machine:
  `php_cli_records_and_replays`, `php_cli_lifts_to_pure_rust` (`tests/app.rs`), `php_server`
  (`tests/http.rs`), `pointer_arguments_cross_the_c_bridge` (`tests/c_pointers.rs`),
  `python_modules_bridge_record_and_diff`, `classes_are_bridged_recorded_and_replayed`
  (`tests/loop.rs`), `unported_stubs_never_match_a_java_runtime_exception`,
  `unported_stubs_never_match_in_typescript` (`tests/native.rs:1296`),
  `generated_go_java_python_templates_include_safety_guards` (`tests/security_regressions.rs:353`)
  and `selftest_catches_what_it_claims_and_names_what_it_does_not` (`tests/selftest.rs:121`).
- `cargo clippy --all-targets -- -D warnings` stops, on `main` as it is too, on two
  `needless_range_loop` of rustc 1.99.1's clippy (`src/analyze/scope.rs:685`,
  `src/explore.rs:953`); with `-A clippy::needless_range_loop` added, it passes.

## Not verified

- The ten integration tests above, which fail on this machine with or without the change.
- macOS and Windows: the change is one line of generated Rust, the same on every platform.

## Checklist

- [ ] `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
  (`cargo fmt --check` passes; clippy and `cargo test` fail here only where `main` fails too,
  as listed under Verified)
- [x] A test that fails without this change
- [x] Docs and `CHANGELOG.md` updated if users will notice the change
- [x] Anything I couldn't test is listed under Not verified
