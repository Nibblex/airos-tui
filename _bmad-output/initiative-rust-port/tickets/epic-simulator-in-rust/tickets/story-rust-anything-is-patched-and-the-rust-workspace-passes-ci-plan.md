---
title: 'rust-anything is patched and the Rust workspace passes CI'
type: feature
ticket: '2'
created: '2026-12-13'
status: built
baseline_revision: 'b19b27dc0933987a93128224741669f73bef9b56'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, .github/workflows/tests.yml]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-05, E01-REQ-06, E01-REQ-07, E01-REQ-08, E01-REQ-09, E01-REQ-10, E01-REQ-11, E01-REQ-12, E01-REQ-13, E01-REQ-14, E01-REQ-15, E01-REQ-16, E01-REQ-17, E01-REQ-18, INV-2, INV-3, INV-7

**Problem:** rust-anything 5.3.1 never leaves a gated path dependency out of `size` (it reads a nested stamp that `gate` writes flattened), and the PyO3 bindings of an export ending in `_` fail `clippy -D warnings`; and the Rust side has no workspace, port rules or CI yet (AD-21, AD-32).

**Approach:** Fix both bugs in a scratch clone of tag `v5.3.1`, each with a test that fails stock and passes patched, reviewed by a fresh agent; keep them as two patch files plus one install script used by the uConsole and CI, and the upstream drafts, in `rust/patches/rust-anything-5.3.1/`. Stand up `rust/` (workspace, toolchain, lints, empty `airos-tui` package, `RULES.md`) and a `rust` job in `tests.yml` on x86_64 and aarch64.

**Decisions (maintainer, 2026-12-13):**
- Toolchain check: here `rustc --version` against the pinned 1.99.1 (the uConsole has Debian's rustc, no rustup); `rustup show` runs in CI.
- The patched rust-anything replaces the stock one at `~/.local/bin` (`install.sh --root ~/.local`); the stock binary waits in /var/tmp until the story is done.
- The agent pushes `rust-port` and a throwaway branch with a planted `>>> rust-anything:` line, then deletes that branch; each push is confirmed with the maintainer right before it.
- Upstream drafts: one issue and two pull requests, one per fix (upstream's one change per pull request).

## Boundaries & Constraints

**Always:** INV-2 — CI never runs `gate`; INV-3 — no traffic to an antenna or the user's network (GitHub and crates.io only, for the clone, crates and CI); INV-7 — `#![forbid(unsafe_code)]` in every product crate, clippy `-D warnings`. Every action pinned to a 40-hex commit. No secret or private identity in a committed file (patches carry no author header).

**Never:** send anything upstream without the maintainer's yes (E01-REQ-10); change the `suites` job of `tests.yml` or `publish.yml`; add any unit, `crates/*` crate or binary (stories 3 to 6); run `enable` or `shadow` (AD-23); a `[[size]]` mark; touch `airos_tui/` or `airos_simulator/`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-06, E01-REQ-08 | stamp test, stock | a gated dependency whose `last-gate.json` is a serialized `GateOutcome` | the test fails (dependency counted in `size`) | — |
| E01-REQ-06.1, E01-REQ-08.1 | stamp test, patched | same | passes: dependency named gated, left out of `size` | the nested shape still accepted |
| E01-REQ-07, E01-REQ-08 | `N_` export, stock | bridged module with `def N_(s: str) -> str`, clippy `-D warnings` | fails (`non_snake_case` on `n__inner`) | — |
| E01-REQ-07, E01-REQ-08.1 | `N_` export, patched | same | clippy passes | — |
| E01-REQ-06.1 | probe, scratch | unit B importing gated unit A | `size` fails stock, passes patched | — |
| E01-REQ-12.3 | planted `unwrap()` | outside tests in `airos-tui` | workspace clippy fails | — |
| E01-REQ-12.4 | planted `unsafe {}` | in `airos-tui` | build fails | — |
| E01-REQ-18 | planted `>>> rust-anything:` | a line in `airos_tui/` on a throwaway branch | the `rust` job fails | — |

</frozen-after-approval>

## Code Map

- A scratch clone of rust-anything `v5.3.1` (`78a9f97d`), outside the repository; deleted when the story's work ended.
- `src/gate.rs:3397-3416` `gated_crate` reads `last["stamp"]["port"]` and `["at"]`; `:2082-2105` `GateOutcome` has `#[serde(flatten)] stamp: Stamp` (`src/state.rs:136-143`), saved at `:2283`. Users: `size_check` `:463-486`, runtime note `:3584`. The existing test `:6596-6663` (fixture `bridge_over_library` `:6514`) writes the nested shape by hand, which hid the bug. Fix: read `last["stamp"]` when it is an object, else `last`.
- `src/codegen_py.rs:875-877` (also `:696-699`, `:768`, `:956-959`, `:1000-1001`) build `{base}_inner`/`{base}_py`: `N_` → `n__inner`, `n__py`, and PyO3's hidden `mod n__py`; rustc's `non_snake_case` fires. Fix: `#![allow(non_snake_case)]` beside `#![allow(clippy::too_many_arguments)]` in `lib_rs`'s header (`:832`). Text tests live at `:2316+` (pattern: `:3002`); the real clippy test is `tests/native.rs:3089` `a_bridged_pyo3_crate_passes_clippy` (needs python, cargo, crates.io; minutes).
- Upstream rules: `CONTRIBUTING.md:86` (a test that fails without the fix), `:282-285` (PR shape, one change per PR, `Fixes #N`); `.github/pull_request_template.md`; `.github/ISSUE_TEMPLATE/bug_report.yml`; `CHANGELOG.md` `## Unreleased`. A new `tests/*.rs` file must be listed in CONTRIBUTING and `scripts/test-area.sh`: extend existing tests instead.
- `rules [ROOT] --add TEXT` (repeatable) creates/appends `rust/RULES.md`, one `- {rule}` per line. `map --check` exits 0 with no units and needs no file.
- `.github/workflows/tests.yml`: `suites` job stays; pins `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1  # v7.0.1`; `actions/cache` v6.1.0 is `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`.
- Spine `## Consistency conventions` (21 rows) and its "Lints" row: the clippy commands. Spine `## Structural seed`: `rust/` layout.
- Machine: the uConsole (CM4, 4 cores, 3.8 GB RAM). Read `/sys/class/power_supply/axp20x-battery/capacity` before each long build and stop below 30 % unless it is charging; iterate with debug builds (a release build of a large crate takes 20 minutes or more; `-j 2` if memory runs short); temporaries in the session scratchpad or `/var/tmp`, deleted at the end; nothing system-level (sudo, apt, services); never touch the tmux session "main", `wlan0` or the default route.
- uConsole: Debian's rustc/cargo 1.99.1 with clippy and rustfmt, no rustup; stock `~/.local/bin/rust-anything` 5.3.1 (also OpenCode's MCP server). `rust/target/` must be ignored.

## Tasks & Acceptance

**Execution:**
- [x] scratch clone -- stamp test in `src/gate.rs` tests serializing a real `GateOutcome`; run stock (fails), add the fix (passes) -- E01-REQ-06, 08
- [x] scratch clone -- text test in `src/codegen_py.rs` tests and a `N_` case in `tests/native.rs:3089`; run stock (fail), add the allow (pass) -- E01-REQ-07, 08
- [x] `rust/patches/rust-anything-5.3.1/0001-gate-reads-the-flattened-stamp.patch`, `0002-bindings-allow-non-snake-case.patch` -- each a `git diff` (fix plus test) with a short header, no author line; each applies alone and both in order on a fresh `v5.3.1` -- E01-REQ-05.1
- [x] fresh-agent review of each patch and its test; findings settled and recorded here -- E01-REQ-09
- [x] `rust/patches/rust-anything-5.3.1/install.sh` -- clone `v5.3.1` into a temp dir, `git apply` each patch in order, `--test` runs both patch tests, then `cargo install --path . --locked` (`--root` passed through) -- E01-REQ-05
- [x] uConsole -- keep the stock binary in /var/tmp, `install.sh --root ~/.local`, `rust-anything --version` -- E01-REQ-05
- [x] scratch probe -- two tiny Python modules, B importing A; bridge, record, port and gate A, then B; `size` fails with stock and passes patched -- story Notes
- [x] `rust/patches/rust-anything-5.3.1/ISSUE.md`, `PR-1-gate-stamp.md`, `PR-2-trailing-underscore.md` -- both bugs, reproduction, the fixes, and the bridge missing `sim_hash`'s write to `SIM_PASSWORDS`; nothing sent -- E01-REQ-10, 10.1, 11
- [x] `rust/Cargo.toml`, `rust/rust-toolchain.toml`, `rust/clippy.toml`, `rust/airos-tui/{Cargo.toml,src/lib.rs}`, `.gitignore` -- workspace (members `airos-tui`, `crates/*`; exclude `units/*`), channel 1.99.1 with clippy and rustfmt, edition 2024, `rust-version` 1.97, workspace lints, lib only -- E01-REQ-12 to 12.4
- [x] `rust/RULES.md` -- one `rules . --add` per convention row -- E01-REQ-13
- [x] `.github/workflows/tests.yml` -- `rust` job, matrix `ubuntu-24.04`/`ubuntu-24.04-arm`: checkout, `rustup toolchain install` in `rust/`, cache the patched binary (key: arch, patches, toolchain), install with `--test` on a miss, fmt, workspace clippy and test, the same per unit, `map --check`, AD-23's grep; no `gate` -- E01-REQ-14 to 18.1
- [x] CI -- a push of `rust-port`, and a throwaway branch with a planted line, deleted after; each push confirmed first. Not the implementer's: the orchestrator does it after review; implementation makes no push and no other remote write -- E01-REQ-14 to 18

**Acceptance Criteria:**
- E01-REQ-05: WHEN `install.sh` runs on a clean machine, the system shall install rust-anything reporting 5.3.1 with both patch tests passing.
- E01-REQ-12.2: WHEN cargo runs in `rust/` under rustup, the system shall use the toolchain `rust/rust-toolchain.toml` pins.
- E01-REQ-13: `rust/RULES.md` shall hold every row of the spine's Consistency conventions.
- E01-REQ-14.1: `git grep -n "uses:" .github/workflows/tests.yml` shall show only 40-hex pins.

## Design Notes

- The stamp fix keeps accepting the nested shape, so the existing test stays valid; the new test writes what `gate` writes.
- `allow(non_snake_case)` in the generated header, not renamed identifiers: renaming to `n_inner` collides with an export `n` and needs the collision logic of `binding_name`. It also covers the latent `self_` case.
- Patch tests in CI run only on a cache miss (a new patch, toolchain or arch): the native clippy test takes minutes and needs crates.io.
- The probe uses two throwaway modules, not `sim-cfgfile`: the story needs a gated unit under another, not a real port.
- `airos-tui` gets `version = "0.0.0"` and `publish = false` until E02's first 0.x.

## Implementation Notes

- **Scratch clone:** the Code Map's clone, copied to `/var/tmp/airos-tui-story2/ra` at `v5.3.1`: `/tmp` is a 1.9 GB tmpfs, too small for a build. Builds there used `CARGO_TARGET_DIR` and `TMPDIR` under `/var/tmp/airos-tui-story2/`, `-j 3`. On the CM4: the first debug test build took 18 min 37 s, the first native test build 9 min 26 s, later incremental ones 5 to 7 min. All of `/var/tmp/airos-tui-story2/` (clone, builds, probes, logs, review outputs) was deleted at the end; the patch files hold the change, and this plan the results.
- **Upstream moved:** rust-anything 6.0.0 came out on 2026-12-13; `main` is `4698e459` and still has both bugs (same code in `gated_crate` and in `lib_rs`'s header). Both patch files apply to it with `git apply` as they are; the drafts target `main`.
- **Deviation, workspace `exclude`:** `exclude = ["units"]`, not `["units/*"]`. Cargo reads `exclude` as a path prefix, not a glob: with `units/*`, a crate in `units/u1/` failed with "current package believes it's in a workspace when it's not"; with `units` it resolves as its own root (both tried in a scratch workspace). Same intent: every unit crate stays out.
- **Deviation, `crates/.gitkeep`:** cargo fails on the member glob `crates/*` when `crates/` does not exist ("failed to read `crates/*/Cargo.toml`"); the empty file keeps the folder in git until the first product crate.
- **Lints:** `#![forbid(unsafe_code)]` in `airos-tui`'s `lib.rs` (INV-7) and also `unsafe_code = "forbid"` in `[workspace.lints.rust]`. Workspace lints reach only a member whose manifest declares `[lints] workspace = true`, as `airos-tui`'s does; each new member must declare it too. `rust/clippy.toml` sets `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests`; clippy has no such option for `todo` and `unimplemented`, which stay denied in tests too.
- **`airos-tui`:** lib only, no `src/main.rs`, `version = "0.0.0"`, `publish = false`; license `GPL-3.0-only` and repository from `pyproject.toml`; no authors field. `rust/Cargo.lock` is committed (CI runs cargo with `--locked`).
- **`rust/RULES.md`:** 21 `rust-anything rules . --add` runs, one per row, each `**Concern:** convention` copied by a script from the spine's table; a second script found the 21 lines equal to the table.
- **`install.sh`:** checks that the cloned tag is still `78a9f97d` before applying; works under `$TMPDIR`, else `/var/tmp`; resolves a relative `--root` before it changes folder; with `--test`, each `cargo test` run must print its own count of passed tests (a filter that matches nothing passes), and `RUST_ANYTHING_REQUIRE=python3,cargo` makes the native test fail instead of skipping without them.
- **CI job:** the toolchain step also fails when `rustc --version` in `rust/` is not the pinned channel, and exports it as `RUST_CHANNEL`; `install.sh` runs with `RUSTUP_TOOLCHAIN` set to it, because rustup finds `rust-toolchain.toml` from the current folder and the clone lives elsewhere. The cache key holds the OS, the architecture, the channel and the hashes of `*.patch` and `install.sh` (not of the drafts). Every cargo step runs in `rust/` (units through `--manifest-path`), so rustup reads the file there. The AD-23 step runs right after checkout and tells `git grep`'s exit 1 (none found) from its own failure. The cache is `actions/cache/restore` before the install and `actions/cache/save` right after it, on a miss only, so a later failing step still keeps the built binary (`actions/cache` saves only when the job succeeds).
- **Fix 0002 grew after review (R2-1):** `lib_rs` also writes `#[warn(non_snake_case)]` on `pub mod port;`, so the crate-level allow does not reach the hand-written port. Checked by hand: a crate generated for `N_` with `pub fn badName() {}` in `port.rs` failed `cargo clippy --all-targets -- -D warnings` with only that name; without it, clippy passed.
- **Probe** (`/var/tmp/airos-tui-story2/probe`): `pa/alpha.py` (`wrap`) and `pa/beta.py` (`greet`, calling `wrap`), bridged with `--end-state scaffold`, 211 recorded cases each, `pa-alpha` as `pa-beta`'s path dependency with `default-features = false`. `pa-alpha`'s gate passed (stock). `pa-beta`'s gate with stock 5.3.1: `FAIL size 365 lines of Rust in 4 files, 3 of them in path dependency pa-alpha ... (73.0x)`; with the patched build: `pass size ... (0.8x); gated rust-anything crate pa-alpha not counted`, and `Gate passed.` `pa-alpha`'s `last-gate.json` has `at` and `port` at the top level and no `stamp`.
- **Drafts:** the third problem was reproduced with the stock binary as the issue writes it: `bridge` of a module whose `remember` writes a module-level `REGISTRY` dict bridges it with no word of `REGISTRY` in `rust-anything.json`, `README.md` or `port.rs`. The drafts leave `cargo clippy --all-targets` and the whole `cargo test` of rust-anything to run on `main` before opening, and say so; `cargo fmt --check` passes on the patched clone.
- **Stock binary:** moved to `/var/tmp/rust-anything-5.3.1-stock` (sha256 `f0cef492…b25f`); it waits there until the story is done.
- **uConsole install:** `sh rust/patches/rust-anything-5.3.1/install.sh --test --root ~/.local`, with no `CARGO_TARGET_DIR` or `TMPDIR`: 58 min (lib tests built in 17 min 39 s, 2 passed; native test built in 9 min 20 s, 1 passed in 100 s; release build 29 min 28 s). `rust-anything --version` says `rust-anything 5.3.1`; the binary at `~/.local/bin/rust-anything` leaves the probe's `pa-alpha` out of `size` and writes both attributes in a new crate's `lib.rs`. `cargo install` also wrote its own `~/.local/.crates.toml` and `.crates2.json`. The clone's temporary folder was gone afterwards. `git clone --depth 1 --branch v5.3.1` warns `refs/tags/v5.3.1 … is not a commit!` (an annotated tag in a shallow clone); the commit check after it passed.
- **Remote traffic:** clones and fetches from GitHub (the rust-anything tag and `main`, two `git ls-remote` of the actions' tags), crates.io for the builds, and a GitHub page on the ARM runner image's software. No push, no other remote write, nothing sent upstream.

## Plan Change Log

## Review Triage Log

Reviewer (E01-REQ-09): a fresh OpenCode session, agent `plan` (read-only), that had not written the patches: "airos-tui story 2: fresh review of the rust-anything patches". It read the patches, the patched clone and CONTRIBUTING.md, and ran nothing. Verdicts: 0001 approve with changes, 0002 approve with changes. A second fresh session ("… second review …") re-read both after the changes: 0001 approve, 0002 approve, no should-fix finding left.

| ID | Patch | Severity | Finding | Settled |
|----|-------|----------|---------|---------|
| R1-1 | 0001 | should-fix | Drop the nested-stamp branch, read the file as `port_map::LastGate`, flatten the old test's fixture. | Kept as is: Design Notes keep the nested shape so the existing upstream test stays valid, and the patch on 5.3.1 stays smallest. PR-1 offers the typed read to upstream. |
| R1-2 | 0001 | nit | The new test repeats about 20 lines of the old one's setup. | Declined: a helper would touch the existing test too. |
| R1-3 | 0001 | nit | Say that `gated_crate` (#1905) came after the flatten (#953), so no gate ever wrote the nested shape. | Applied in PR-1, after `git log -S` confirmed both. |
| R2-1 | 0002 | should-fix | The crate-level allow also silences the lint in the hand-written `port.rs`. | Applied: `#[warn(non_snake_case)]` on `pub mod port;`; unit test asserts it; checked by hand (Implementation Notes). |
| R2-2 | 0002 | should-fix, follow-up | Wasm, C-ABI and FFI bindings (`src/codegen.rs`) also write `{name}_inner`. | Out of this patch (Python only; one change per pull request). Reported in ISSUE.md and PR-2, as read in the code, not run. |
| R2-3 | 0002 | should-fix | The unit test pinned `fn n__inner(` and `fn n__py(`. | Applied: dropped; the test checks both attributes, and the native test runs clippy. |
| R2-4 | 0002 | nit | The native test returns early without python3 or cargo. | Said in PR-2; `install.sh` sets `RUST_ANYTHING_REQUIRE=python3,cargo`. |
| R2-5 | 0002 | nit | The header comment should name PyO3's hidden module. | Applied. |
| R2-6 | both | nit (second pass) | The `#[warn]` beats a crate's `[lints.rust] non_snake_case = "allow"`; cite `codegen_c.rs`'s per-struct allow as a precedent. | Both sentences added to PR-2 and ISSUE.md. |

### Story review (quick lens, 2026-12-13)

One context-free reviewer on the diff since `b19b27d`: 7 findings.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `[workspace.lints]` reach only members with `[lints] workspace = true`; a new `crates/*` member gets neither `unsafe_code` nor the five denies, and Implementation Notes claim the opposite | medium | Cargo applies workspace lints by opt-in; only `airos-tui` opts in. Fine today, a trap for story 6's `airos-tui-sim` | patched: note and comment corrected; ticket note added to story 6 |
| Q2 | `ISSUE.md` does not name `sim_hash` or `SIM_PASSWORDS` (E01-REQ-11) | medium | problem 3 is generalized to `REGISTRY`; grep finds neither name in the drafts | patched |
| Q3 | `install.sh --help` prints `set -eu` | low | the header ends at line 14, `sed -n '2,15p'` | patched |
| Q4 | CI: a failing run never saves the cache, any new branch misses it, and AD-23's check runs last, after the whole install | medium | `actions/cache` saves on success only; caches are branch-scoped and `main` has no `rust` job; the throwaway branch would build everything before failing | patched: AD-23's step right after checkout; restore and save split, save right after the install |
| Q5 | Results say `git grep` cannot see `tests.yml` before a commit | false | about the plan's prose only, no code defect; `git grep` was run since and lists 5 pinned lines | rejected |
| Q6 | The plan's Code Map holds the session scratchpad path (home folder, session id) | low | a committed file; a direct deletion | patched |
| Q7 | `exclude = ["units"]` deviates from the spine's `exclude: units/*`, recorded only here | low | the spine's structural seed predates this change; cargo reads `exclude` as a path prefix | deferred (deferred-work.md): the architect amends the spine |

## Verification

**Commands:**
- in the scratch clone: `cargo test --lib gate::tests::<new test>` and `cargo test --test native a_bridged_pyo3_crate_passes_clippy` -- expected: fail stock, pass patched
- `ls rust/patches/rust-anything-5.3.1/` -- expected: two patch files, `install.sh`, the drafts
- `rust-anything --version` -- expected: 5.3.1, the patched build
- in `rust/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` -- expected: all pass
- in `rust/`: `cargo metadata --no-deps --format-version 1` -- expected: member `airos-tui` with a lib target only; `units/*` excluded
- `rustc --version` in `rust/` -- expected: the channel of `rust/rust-toolchain.toml` (`rustup show` in CI)
- planted `unwrap()` and `unsafe {}` in a scratch copy of `rust/` -- expected: clippy fails; the build fails
- `rust-anything map --check` -- expected: exit 0
- `git grep -n "uses:" .github/workflows/tests.yml` -- expected: 40-hex pins only
- CI on a push -- expected: `rust` green on both architectures; on the throwaway branch, `rust` fails at AD-23's check

**Results (2026-12-13, on the uConsole):**
- Patch tests: stock `v5.3.1` with the new tests, both lib tests and the native test failed (size 1202.0x; no allow in the header; `n__inner`, `n__py` and module `n__py`); patched, `cargo test --lib -- gate:: codegen_py::` 106 passed and the native test passed; again inside `install.sh --test`.
- `ls rust/patches/rust-anything-5.3.1/`: `0001-…patch`, `0002-…patch`, `install.sh`, `ISSUE.md`, `PR-1-gate-stamp.md`, `PR-2-trailing-underscore.md`. Each patch applies alone, both in order (and reversed), on a fresh `v5.3.1`; the result equals the tested clone; both also apply to upstream `main`.
- `rust-anything --version`: `rust-anything 5.3.1`, the patched build.
- In `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass; `cargo metadata`: member `airos-tui` only, one `lib` target; a crate under `units/` resolves as its own workspace (checked in a scratch workspace).
- `rustc --version` in `rust/`: `rustc 1.99.1` (Debian's; no rustup here, so `rustup show` is CI's).
- Planted in a scratch copy of `rust/`: `unwrap()`, `expect()`, `panic!`, `todo!` and `unimplemented!` outside tests each failed workspace clippy; `unwrap`, `expect` and `panic!` inside a `#[cfg(test)]` test passed it; an `unsafe {}` block failed `cargo build`, also with `#![forbid(unsafe_code)]` removed (the workspace lint).
- `rust-anything map --check`: exit 0, with the stock and with the patched binary.
- `grep -n "uses:" .github/workflows/tests.yml`: five lines, each pinned to 40 hex with its version (`git grep` sees the file only once it is committed); the `actions/cache` and `actions/checkout` pins match their tags upstream (`git ls-remote`). The workflow parses as YAML; `suites` and `publish.yml` are unchanged.
- `rust/RULES.md`: 21 rules, equal to the spine's 21 rows (script). No private identity or home path in the new files.
- CI, after the maintainer's yes to each push: `rust-port` at `dcf1481`, run 49168422359: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm` (about 5 min each, a cache miss: both patches applied, the two lib tests and the native clippy test passed, release build, `rust-anything 5.3.1`; then fmt, clippy, test and `map --check`), `suites` green. The throwaway branch `ci-probe-ad23` (`8a7be9f`, a `# >>> rust-anything:` line in `airos_tui/__init__.py`), run 49169099401: `rust` failed on both architectures at AD-23's step, naming `airos_tui/__init__.py:13`; `suites` green. The branch was deleted from GitHub and locally.

**Manual checks:**
- `rust/RULES.md` against the spine's 21 convention rows; the drafts against upstream's templates; no private identity in any new file.
