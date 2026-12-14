# Upstream pull request 1 of 2, `gate` reads the stamp it writes

**Sent** on 2026-12-14, with the maintainer's yes, as [erkamyaman/rust-anything#2357](https://github.com/erkamyaman/rust-anything/pull/2357), from `Nibblex/rust-anything`'s branch `gate-reads-the-flattened-stamp` (`cba8b314`), `#N` being #2356. The text below is what was sent.

- **Base:** `main` at `3ae0b7b8` (6.0.0 and two commits, on 2026-12-14), which still has the
  bug. The branch is that `main`, [0001-gate-reads-the-flattened-stamp.patch](0001-gate-reads-the-flattened-stamp.patch) applied with
  `git apply` as it is, and the CHANGELOG entry below, in one commit; it waits in a local clone,
  not pushed.
- **Branch:** `gate-reads-the-flattened-stamp`
- **Title:** `gate: read the stamp that last-gate.json holds flattened, so a gated path dependency is left out of size`
- **One change:** the trailing-underscore fix is the other pull request ([PR-2](PR-2-trailing-underscore.md)).
- **CHANGELOG.md**, under `## Unreleased`, in the pull request (not in the patch file, so that
  both patches apply alone and together):

  ```markdown
  - Fixed `gate` counting a gated rust-anything path dependency in `size`. It
    looked for the dependency's port version and time under `stamp` in its
    `last-gate.json`, but `gate` writes them at the top level, so such a
    dependency was never recognized and was counted whole, generated bindings
    included.
  ```

The body, in the shape of `.github/pull_request_template.md`:

---

## What and why

Part of #N: its first bug.

`size` leaves out a path dependency that is a rust-anything crate whose own gate passed on its
current code (`gated_crate` in `src/gate.rs`). It never does: `gated_crate` reads
`last["stamp"]["port"]` and `last["stamp"]["at"]`, but `gate` saves its `GateOutcome`, whose
`stamp` field is `#[serde(flatten)]`. So `last-gate.json` has `port` and `at` beside `passed`,
with no `stamp` object, the `?` returns `None`, and every such dependency is counted in `size`
whole, its generated `lib.rs` and `pyconv.rs` included. `map` already reads the flattened shape
(`port_map::LastGate`).

The existing test, `a_gated_rust_anything_crate_is_named_and_left_out_of_size_while_its_gate_holds`,
writes `last-gate.json` by hand with a nested `stamp`, so it passed. `GateOutcome`'s stamp was
already flattened (#953) when `gated_crate` came in (#1905), so no `gate` has ever written the
nested shape and the check has never worked.

The fix reads `last["stamp"]` when it is an object and the top level otherwise, so the existing
test and any file written by hand in that shape keep working. If you prefer one schema, the
alternative is to read the file as `port_map::LastGate`, as `map` does, and to flatten the old
test's fixture; a file without `at` would then not count as gated, instead of showing "an
unknown time". Say which you want, and I will change it. The new test,
`a_crate_whose_last_gate_file_was_written_by_gate_is_left_out_of_size`, saves a real
`GateOutcome` with `state::save`, as `gate` does, checks that the file has no `stamp` object, and
then checks that `size` leaves the dependency out and that `runtime` names it gated.

## Verified

On Linux aarch64 (Debian, rustc 1.99.1, Python 3.15), at `v5.3.1`:

- The new test fails without the fix:

  ```text
  test gate::guard_tests::a_crate_whose_last_gate_file_was_written_by_gate_is_left_out_of_size ... FAILED
  Check { name: "size", passed: false, detail: "1202 lines of Rust in 2 files, 1 of them in path dependency `core-lib` for 1 line of TypeScript/JavaScript in 1 file (the unit and what it imports; `record` saved no V8 coverage) (1202.0x); over 3x usually means code a crate already provides, or a case handled one by one", fix: None }
  ```

- With the fix, it passes, and so does the existing test with the nested shape:
  `cargo test --lib -- gate::guard_tests::a_crate_whose_last_gate_file_was_written_by_gate_is_left_out_of_size gate::guard_tests::a_gated_rust_anything_crate_is_named_and_left_out_of_size_while_its_gate_holds`.
- `cargo test --lib -- gate:: codegen_py::`, both patches applied: 106 passed, 0 failed (84 of
  them in `gate::`).
- End to end, the reproduction in #N (two Python modules, the upper one calling the lower one's
  port): the upper unit's `gate` fails `size` without the fix and passes with it:

  ```text
  FAIL  size        365 lines of Rust in 4 files, 3 of them in path dependency `pa-alpha` for 5 lines of Python in 1 file (the unit) (73.0x); ...
  pass  size        4 lines of Rust in 1 file for 5 lines of Python in 1 file (the unit) (0.8x); gated rust-anything crate `pa-alpha` not counted
  ```

On `main` at `3ae0b7b8` (6.0.0 and two commits), Linux aarch64 (Debian, rustc 1.99.1, Python 3.15):

- `cargo fmt --check` passes, and `cargo test --lib -- gate::`: 95 passed, 0 failed.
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
- macOS and Windows: the change reads a JSON value and touches no path or process code.

## Checklist

- [ ] `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
  (`cargo fmt --check` passes; clippy and `cargo test` fail here only where `main` fails too,
  as listed under Verified)
- [x] A test that fails without this change
- [x] Docs and `CHANGELOG.md` updated if users will notice the change
- [x] Anything I couldn't test is listed under Not verified
