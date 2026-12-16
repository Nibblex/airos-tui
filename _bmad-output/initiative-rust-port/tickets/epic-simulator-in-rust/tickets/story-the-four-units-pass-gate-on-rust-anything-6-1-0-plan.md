---
title: 'The four units pass gate on rust-anything 6.1.0'
type: chore
ticket: '16'
created: '2026-12-16'
status: done
baseline_revision: 'dc7259366dd3b79fb85c0d53ca9b8b8ce20829db'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-the-four-units-pass-gate-on-rust-anything-6-1-0.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, rust/RULES.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/deferred-work.md, .github/workflows/tests.yml]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-19, E01-REQ-20, E01-REQ-67, E01-REQ-68, E01-REQ-69, E01-REQ-70, INV-2, INV-7

**Problem:** The units stand on a rust-anything 5.3.1 that only this repository has, patched by us and compiled from source. 6.1.0 carries both fixes, and E02's units should start on the tool that everyone can install.

**Approach:** Install 6.1.0's released binary on the uConsole and in CI, checked against what the repository records; drop the patches; refresh, record and gate the four units in the order of their dependencies.

## Boundaries & Constraints

**Always:** INV-2 — a unit is done when 6.1.0's `gate` has passed on its last code, after every unit it depends on. INV-7 — the spine's Lints. What each unit answers stays; so do the inputs of each recording. The simulator of before, kept outside the repository, is the reference. Debug builds; temporaries outside the repository, deleted at the end.

**Never:** loosen a check of `gate` (no `known-diffs`, no `--accept-…`); edit by hand what `refresh` writes; change the Python code, the HTTP recording, `tests/` or `rust/crates/`; port a unit; use `enable`; send anything upstream, or push, without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-16):** the released binary is installed, not compiled.

**Approved by the maintainer at the checkpoint (2026-12-16):**
1. **The installer, `rust/install-rust-anything.sh`**, records the commit of `v6.1.0` and the sha256 of its archive for aarch64 and x86_64. It stops when the tag points elsewhere or an archive differs. CI runs it at each push, with no cache.
2. **`struct.error`:** the port of `sim-frames` loads Python's `struct` itself, only when it is built as a Python module. `refresh` can then be run again with nothing to add by hand.
3. **CI's clippy also runs with `--features python-module`** on each unit. 6.1.0 turns that feature off by default, and CI would stop checking the bindings.
4. **On this uConsole:** `~/.local/bin/rust-anything` becomes 6.1.0, and `rust-anything setup --agent opencode` updates its skill in OpenCode. The MCP server takes the new version when OpenCode restarts.
5. **Dated notes in the architecture** (AD-2, AD-21, AD-32, both Stack rows, the open question it settles), and the new convention in the spine and in `RULES.md`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-67 | install | the uConsole; CI on both architectures | `rust-anything --version` prints 6.1.0 | another architecture: it stops |
| E01-REQ-67.1 | the tag moved | another commit written in a copy of the installer | it stops and installs nothing | — |
| E01-REQ-67.1 | another archive | another sha256 in a copy | it stops and installs nothing | — |
| E01-REQ-67.2 | patches | `git ls-files rust/patches` | nothing | — |
| E01-REQ-68, 68.1 | gates | `rust/audit.jsonl` | a passing 6.1.0 gate of each unit, after its dependencies', on its last code | — |
| E01-REQ-20 | size | `gate` of the three that depend on another | each dependency named as gated and not counted | — |
| E01-REQ-69.1 | `struct.error` | `refresh`, then `build` and `diff`, on `sim-frames` | 689 of 689 | — |
| E01-REQ-19, 69 | CI | a push | `rust` green on both: every case of each unit, 402 of 402 on both simulators, `map --check` | — |
| INV-2 | same simulator | seeds 0 to 199, the binary of before and the new one | no difference with the Python; the same journals | a difference stops the work |

</frozen-after-approval>

## Code Map

Tried on 2026-12-16 in a scratch clone of `dc72593`, with the released aarch64 binary. **[run]**: run there; **[read]**: read. The clone, the binary and the logs are in `/var/tmp/airos-tui-story16/`: a help, not code to copy blindly.

- **The release** **[run]**: `v6.1.0` is commit `489969b887e6b9d2fa78944a19869a4f7675db2a` (the tag object is another hash: ask for `refs/tags/v6.1.0^{}`). Archives `rust-anything-v6.1.0-<arch>-unknown-linux-gnu.tar.gz`, with the binary in a folder of that name; sha256 `8cc614d892c64188f751bdf020e65d5bd84c8f66f1b4e908cb8a89f331380dd5` (aarch64, checked on the file) and `c4977e905bc798a7cb33a76b256a806df1af1aa6632e75b84fc00cd600dad28c` (x86_64, as `SHA256SUMS` says; its file is `unverified`). The aarch64 binary needs glibc 2.34; `ubuntu-24.04` has a newer one.
- **`refresh`** **[run]** rewrites `src/lib.rs`, `src/js.rs`, `src/pyconv.rs`, `src/pynum.rs`, `python/…/__init__.py` and `Cargo.toml` (`default = []`, `python-module = ["global-allocator"]`, an empty `[workspace]`), and keeps the path dependencies. No `Cargo.lock` changes.
- **`record`** **[run]**, with the units' own command, `record <unit> --messages --inputs <unit>/inputs.jsonl`: three recordings come out byte for byte as they were. In `sim-frames`, 78 of 689 cases change, only from `error` to `struct.error` as the class.
- **`gate`** **[run]**, in order: 247, 594, 694 and 689 cases, 19 checks each, 1.5 to 3 minutes each. `size`: 151, 1,127, 89 and 105 lines, each dependency named as gated. `literals` notes 1 value of `sim-data`'s generated `js.rs` and passes.
- **`struct.error`** **[run]**: the bindings (`named_error`, `encoded_error` in `lib.rs`) look the class up in `sys.modules` and import nothing but the original's package; `diff`'s driver never loads `struct`. Without a fix, 611 of 689.
- **Around it** **[run]**: the workspace's clippy, fmt and clippy of each unit with and without `python-module`, `map --check`, both replays of `rust/app-cases/` at 402 of 402, and 12 seeds of `compare_sims.py` with the journals of before.
- **CI today** **[read]**: `.github/workflows/tests.yml`, job `rust`: three steps restore, install and save the patched 5.3.1, and one puts it on the `PATH`; then a loop for fmt, clippy and test, and one for `build` and `diff`.
- **Comments with Python's lines, or stale** **[run: `grep`; read]**: `sim-cfgfile/src/port/passwords.rs:2` and `tests/passwords.rs:2` (`device.py:219`, which is `Device.apply_backup`), `sim-frames/tests/announcements.rs:3` (`Device.announcements`), `sim-frames/src/port/frames.rs:18-20` (the line added by hand), `core-i18n/src/port/catalog.rs:3-6` ("a byte copy": the Rust copy also has the messages that only Rust uses). The `Port of` lines and the READMEs are rust-anything's: they stay.
- **On the uConsole** **[run]**: cargo installed 5.3.1 (`~/.local/.crates.toml`); OpenCode's MCP server runs `~/.local/bin/rust-anything`, so that file is replaced with a rename, never written over.
- **Documents that name 5.3.1 or the patches** **[run: `grep`]**: the spine (AD-2's note, Stack), the arch-epic (Context, build step 2, AD-21, AD-32, Stack, Spine impact, the settled questions, Open questions), `deferred-work.md` (`struct.error`). The epic, the tickets, the plans and the research are history: they stay.

## Tasks & Acceptance

**Execution:**
- [x] `rust/install-rust-anything.sh` (new); `rust/patches/` removed -- E01-REQ-67, 67.1, 67.2
- [x] the uConsole -- `cargo uninstall --root ~/.local rust-anything`, then the installer with `--root ~/.local` -- E01-REQ-67
- [x] the units' comments, and `sim-frames/src/port/frames.rs` (it loads `struct`), all before any gate -- E01-REQ-69.1, 70, 70.2
- [x] `core-i18n`, `sim-data`, `sim-cfgfile`, `sim-frames`, in this order -- `refresh`, `record`, `build`, `diff`, `gate` -- E01-REQ-20, 68, 68.1
- [x] `.github/workflows/tests.yml` -- the installer instead of the cache's steps; clippy with `python-module` too; the header comment -- E01-REQ-19, 69
- [x] `rust/RULES.md` (with `rust-anything rules --add`) and the spine's conventions -- the rule of Design Notes -- E01-REQ-68.2
- [x] the spine and the arch-epic -- the dated notes; their `version` and `updated`; `deferred-work.md` -- `struct.error` resolved
- [x] local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-68: WHEN a unit's code changes after its gate, that unit and its dependents shall be gated again, in order.
- E01-REQ-70: `grep` for `.py:` and a number in each unit's `src/port.rs`, `src/port/` and `tests/` shall find only `Port of` lines.
- INV-2: the recordings' inputs shall not change, and their cases only as the Code Map says.

## Implementation Notes

- **Installer:** tried with another commit, another sha256, a version with no tag and another architecture: exit 1 each, and no `--root` folder made. It installs over a binary that is running (a rename). The x86_64 archive was downloaded and hashed too: it is the sha256 recorded.
- **uConsole:** 6.1.0 in `~/.local/bin`, the same file as the trial's. The patched 5.3.1 is kept in `/var/tmp/airos-tui-story16/before/` until the story ends.
- **`refresh` and `record`**, on the four units: the recordings are the trial's, byte for byte. 78 of `sim-frames`' 689 cases change, only from `error` to `struct.error`; no `inputs.jsonl` and no `Cargo.lock` changes.
- **`struct.error`:** after `refresh`, with nothing added by hand, `build` and `diff` on `sim-frames` match 689 of 689.
- **After the review:** the "Lints" convention also says that clippy runs again with `--features python-module`, in the spine and in `RULES.md`.

- Orchestrator (2026-12-16, after the review's patches; without the charger, as the maintainer said for this run): the files that `refresh` and `record` wrote are the trial's, byte for byte. In order, `build`, `diff` and `gate` of 6.1.0: `core-i18n` 247 of 247, `sim-data` 594, `sim-cfgfile` 694, `sim-frames` 689, each `Gate passed.` with 19 checks; `size` 151, 1,127, 89 and 105 lines, each dependency named as gated. `sim-frames` refreshed again after its gate: nothing changes, 689 of 689. The installer refuses another commit and another sha256. fmt, both clippys and the tests of each unit, `map --check`; the workspace's fmt, clippy and tests, 139 passed. The recording, 402 of 402 on both simulators. `compare_sims.py`, seeds 0 to 199, with the binary of before and the new one: no difference, the digest of always, and the same journals (11,735 lines). `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2272 OK, 0 FAIL, 6 cases skipped, in 402 s; then without it: 2272 OK, 0 FAIL, 0 skipped, in 394 s.
- **Two notes that the checkpoint did not name,** told to the maintainer while they were being written, with no objection: the "Lints" convention says that clippy runs twice on each unit, and AD-3 and the pyo3 row name `struct_error`.
- Commit `461551a`, pushed to `rust-port` with the maintainer's yes (with `dc72593`). CI run 49911813500, green in its five jobs. In `rust`, on both architectures: the installer puts 6.1.0 in place and refuses another commit and another sha256; every case of each unit (247, 594, 694, 689), 402 of 402 on both simulators, `map --check`, and 13,009 random requests with no difference (246 s on x86_64, 250 s on aarch64). `suites-rust-sim` 2203 OK, 0 FAIL, 6 cases skipped; `suites` 2116 OK each.

## Plan Change Log

## Review Triage Log

Four lenses (quick Q, adversarial A, edge cases E, verification gaps G), 26 findings in 17 rows: 0 high, 3 medium, 13 low, 1 false, 0 maybe-false; 14 rows patched, 1 deferred, 2 rejected.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1, A1 | No 6.1.0 gate in `audit.jsonl` | false | true of the story's state, not of the code: the task is open, the gates wait for the charger and come after these patches | rejected |
| E1 | "Gated again" says that after a change of `es.json` only `core-i18n` is gated; 6.1.0 then finds the gate of `sim-data` stale | medium | reproduced in the scratch clone: with `core-i18n` alone gated again, `sim-cfgfile` fails `size` (166.0x, `sim-data` counted whole), and passes once `sim-data` is gated | patch: the rule says it |
| E2, A12 | The rule leaves out a unit's `Cargo.toml`, `Cargo.lock`, tests, recording, and another rust-anything | medium | true: 6.1.0 takes a gate as stale when any of them changes | patch: the rule names them |
| G1, A9 | Nothing automated sees the installer refuse | medium | true: CI runs only the good path, and they are the only barrier before a foreign binary runs | patch: a step in CI |
| Q2, A3 | The "Lints" convention gives one clippy per unit, and no longer covers the bindings | low | true: `RULES.md` goes into each port prompt, and a builder would see it first in CI | patch, in both places |
| Q3, A4 | The spine says that only generated code uses pyo3; E09 must also remove `struct_error`'s block | low | true: `frames.rs` is the only hand-written use | patch: AD-3's note, the Stack row and the comment |
| Q4, A2 | The arch-epic says in three places that the patches are needed | low | true (build step 2, Spine impact, the settled questions); the Code Map lists them | patch: dated notes |
| Q5 | E02's epic says "AD-21 (patched rust-anything)" | low | true; a ticket is the product owner's to change | deferred |
| Q6 | The installer's note on another version leaves out `refresh` and `record` | low | true: this story needed both | patch |
| A5, A13 (first half) | That a class of a module not loaded comes out as `ValueError` is written only in `sim-frames` and in an item marked resolved | low | true: E02's units will raise such classes | patch: an open item of its own in `deferred-work.md`, with the upstream report |
| A6 | `Python::attach` panics where there is no interpreter | low | true of the API (pyo3 0.30), in a build that nobody makes; `try_attach` exists and does not | patch |
| A7, E3, E4 | The download can stall, and one network failure in `git ls-remote` turns CI red | low | true: no time limit, no retry, and no cache is left behind | patch |
| A8 | A binary that does not run here ends the installer with the loader's bare error | low | true: that command has no `fail` | patch |
| A10 | The installer says nothing of a copy that cargo installed | low | only this uConsole had one, and it is gone | rejected: a new branch for a case that is over |
| A11, E6 | A hang-up leaves the temporary folder | low | true: `HUP` is not in the trap | patch |
| A13 (second half) | The Stack tables say that their versions were checked on crates.io | low | true: 6.1.0 comes from its GitHub release | patch: the rows say it |
| E5 | `--root DIR` fails with no `HOME` | low | true under `set -u` | patch: one expansion |

## Design Notes

- **The rule**, the same text in both places: "**Gated again:** A change in a unit (its port, tests, `Cargo.toml`, `Cargo.lock` or recording), a `refresh`, or another version of rust-anything gates that unit again and then every unit that depends on it, in dependency order, before the commit (INV-2). A change of `core-i18n`'s `es.json` alone gates only `core-i18n`, and CI's `diff` covers its dependents; but it makes the gates of all of them stale, so before one of them is gated again, the units that it depends on are."
- **`struct`** is loaded where the error is made, so a frame with no error costs nothing. It passed `gate` in the trial:

```rust
fn struct_error(text: &str) -> String {
    #[cfg(feature = "python-module")]
    pyo3::Python::try_attach(|py| {
        let _ = pyo3::types::PyModule::import(py, "struct");
    });
    format!("struct.error: {text}")
}
```

- The binary is the one that the project's CI built: the sha256 says that it is the published one, not that its source is the tag's. The maintainer took it over 29 minutes of compilation here (5.3.1's time) and a cache in CI.
- **Architecture:** AD-21 keeps its text and gains a dated note, "Superseded on 2026-12-16 (story 16)", that says what replaces it. AD-2's and AD-32's notes point there.

## Verification

**Commands:**
- in copies of the installer, another commit and another sha256 -- exit 1, and nothing in the `--root` folder
- `git ls-files rust/patches` -- nothing; `rust-anything --version` -- 6.1.0
- `refresh`, `build` and `diff` on `sim-frames` after its gate -- 689 of 689, and `git status` as before
- CI's two loops over the units, run by hand; `rust-anything map --check` -- pass
- in `rust/`: fmt, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `rust-anything app replay .`, against the Rust binary and against the Python one -- 402 of 402
- `compare_sims.py --journals DIR` with the binary of before (`/var/tmp/airos-tui-story16/before/`) and with the new one, then `diff -r` -- no difference, digest `27f38a54…ae73d`
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then without `AIROS_SIM` -- 0 FAIL; 6 and 0 cases skipped
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

`setup --agent opencode`, git, the batteries and CI are the orchestrator's. Long runs go one at a time, and only while `/sys/class/power_supply/axp22x-ac/online` is 1. IF something does not behave as this plan says, THEN stop at that point and report it.
