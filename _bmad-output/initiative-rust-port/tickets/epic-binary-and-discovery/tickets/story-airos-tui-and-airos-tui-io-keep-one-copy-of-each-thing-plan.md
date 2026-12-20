---
title: 'airos-tui and airos-tui-io keep one copy of each thing'
type: refactor
ticket: '12'
created: '2026-12-19'
status: done
baseline_revision: 'f696c0a41b99ecb20b7b6497faa56b23a92270d0'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-airos-tui-and-airos-tui-io-keep-one-copy-of-each-thing.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-76, E02-REQ-77, E02-REQ-78, E02-REQ-79, E02-REQ-80, E02-REQ-81; INV-1, INV-2, INV-3, INV-7

**Problem:** `discover::run` does ten things, modules import each other in two cycles, and requests, addresses and test helpers are written several times. E03 would build its screens on that.

**Approach:** Give each thing one module that others import downwards, and let CI keep it so. The test helpers go to a crate that no program links. Nothing that the program does changes.

## Boundaries & Constraints

**Always:** INV-1: what the program sends and writes stays the same, compared with the build of before. INV-2: each changed unit and its dependents pass `gate`. INV-3: only 127.0.0.0/8, in namespaces. INV-7. In `discover::run`: the active plan before `target_problem`, Ctrl+C before anything offers it, `old_tls` read before `webs`.

**Never:** Change a unit's port or recording, a name of C8 to C15, the Python program, or an expected value of a test. Touch the helpers of `sim-data`, `sim-frames` and `airos-tui-sim`, the cycle inside `device-discovery` (F5), or F7 and F8 (E03). Correct the searches' differences of stories 2.13 and 2.14.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-76 | Before and after | `compare_random.py --rust OLD --rust NEW`, 200 searches and 200 command lines | Exit 0 | By hand, once |
| E02-REQ-76 | With the Python | `compare_programs.py`, `compare_journals.py`, `compare_random.py`, the namespace suite | Exit 0 | CI |
| E02-REQ-76.1 | The tests | `git diff` | Moves, paths and how a helper is called | Review |
| E02-REQ-77 | Long function | One over 100 lines in `src/` | Clippy fails; only `help` is excepted | CI |
| E02-REQ-79 | Cycle | One planted between two modules, one through the crate's root | Each is named | `airos-tui/tests/modules.rs` |
| E02-REQ-79 | Today's workspace | Every member of `rust/Cargo.toml` | No cycle | Same test |
| E02-REQ-80, 80.1 | Debug log, `Host`, list, recent devices | The tests of today | Pass unchanged | `airos-tui-io/tests/{airos,active,http,recent}.rs` |
| E02-REQ-81.1 | The helpers' crate | Every `Cargo.toml` under `rust/` | Named only in `[dev-dependencies]` | `airos-tui/tests/modules.rs` |
| E02-REQ-81.2 | Units | `rust/audit.jsonl` | A passing gate for seven units | By hand |

</frozen-after-approval>

## Code Map

`A` = `rust/airos-tui`, `IO` = `rust/crates/airos-tui-io`. All read on 2026-12-19 at `c6d5361`.

- `A/src/discover.rs:59-199` -- `run`: target and plan (63-93), Ctrl+C and sockets (95-102), what it will do (103-140), the searches (142-176), wait (177-185), join and show (186-198). `antennas` (328) filters by hand what `device-discovery`'s `port::airos_only(Vec<Value>)` filters, in the same order.
- `A/src/lib.rs` -- root: `LOG`, `close_log`, `write`, `say` are used by `discover`, which the root calls: a cycle.
- `A/src/cli.rs:244` -- `help`, 133 lines of code. No other function but `run` has more than 79 (counted by script).
- `IO/src/http.rs` with `tls.rs` -- cycle: `tls` takes `Failure` and `Source`; `Failure::from_io` takes `rustls_error` and `failed`.
- `IO/src/discovery.rs:43-158` -- `Found`, `if_names`, `local_ipv4`, `resolve`, `ready`: the base of `neighbors` and `active`.
- `IO/src/airos.rs` `raw`, `IO/src/active.rs` `get` -- the two exchanges. `raw` does not log a `Bug`, and logs its message to the user; `get` logs fixed words for a timeout and a refusal (`told`).
- Addresses: `recent.rs` `device_address`; `http.rs` `head` (no zone; leaves out `host_default_port`); `active.rs` `to_value` (leaves out the scheme's) and `get` (always shows it); `airos.rs` `base` and `unsupported_tls`.
- `rust/units/{core-config,core-validation,device-client,device-discovery,device-limits,device-network}/tests/common/mod.rs` -- three identical; two add `attempted`, one `left_out`. `core-debuglog` depends on `core-config`, so it is gated too.
- `rust/crates/airos-tui-sim/tests/modules.rs` -- reads imports and finds cycles, for the simulator alone and without its root: reuse.
- `rust-anything` 6.1.0's source (`gate.rs`, `state.rs`, read): a dev-dependency is not counted in `size` nor `literals`, but every `.rs` of its crate is in the unit's fingerprint; fewer assertions than in the baseline fails `tests`.
- Tried in a scratch clone: a unit resolves the new crate by path, offline, and neither its dependents nor the program have it among their normal dependencies.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-testing/` -- new: `command`, `run`, `python`, `attempt`, `attempted`, `left_out`, `without_python`, `Rng`, `Scratch` -- REQ-81
- [x] The six units -- `tests/common/mod.rs` goes; the dev-dependency, `Cargo.lock` -- REQ-81
- [x] `IO/tests/`, `A/tests/{cli,catalog}.rs` -- use it; `journal` and `get` once, in `IO/tests/common` -- REQ-81
- [x] `A/src/{output,log,interrupt,version}.rs` -- new: `write`, `say`, `failed`; the debug log's start and end; Ctrl+C; `USER_AGENT` -- REQ-78, 79
- [x] `A/src/discover.rs` -- `run` in its stages; `airos_only` -- REQ-77, 80.2
- [x] `IO/src/{found,interfaces,resolver}.rs` -- new, out of `discovery`; `ready` to `clock` (C11's limit) -- REQ-78.1
- [x] `IO/src/failure.rs` -- new: `Failure`, `Source` and rustls's errors; `http` exports the first two again (C8) -- REQ-79
- [x] `IO/src/address.rs` -- new: `Scheme` (`airos` exports it again), brackets, zone and port -- REQ-80.1
- [x] `IO/src/exchange.rs` -- new: the request and its entry; each caller gives the address and its words, or none to leave it out -- REQ-80
- [x] `A/tests/modules.rs` -- moved from the simulator's: every member, its root included; where the helpers' crate is named -- REQ-79, 81.1
- [x] `too_many_lines` denied in the root of both libraries and of the binaries; `#[expect]` on `help` -- REQ-77
- [x] `rust/RULES.md`, the spine's product crates, both `lib.rs` headers -- the new crate and modules
- [x] Seven gates, in order: `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-client`, `device-limits`, `device-discovery` -- REQ-81.2

**Acceptance Criteria:**
- E02-REQ-78: `discover` shall hold only the search, its constants and its wait; `discovery` only Ubiquiti's.
- E02-REQ-81: `grep` shall find one definition of each helper that F11 and F15 name.

## Implementation Notes

From the planning, before the first change (2026-12-19):

- **The charger.** Look at `/sys/class/power_supply/axp22x-ac/online` before each long run: a gate, `cargo test` on the whole workspace, a `tests/compare_*.py`, the namespace suite, the battery. At 0, do not start it: go on with the code and with the short checks (`cargo check`, clippy, the tests of one file), and report the long ones as not run. At 1, run them one at a time, with nothing else beside, and edit nothing meanwhile.
- Work in this order, so that each part compiles and passes before the next: `airos-tui-io`, `airos-tui`, the helpers' crate with the product crates' tests, the units, the test of the cycles, the documents.
- No commit, no push, no `release` build (20 minutes here). Temporary files go under `/tmp/opencode/story2-12`, whose `before/` holds the binaries of before: never write there.
- Never write to the ticket files. A difference that a comparison finds is told, not passed.
- **Who imports whom.** `airos-tui`: root → `cli`, `discover`, `log`, `output`; `discover` → `cli`, `interrupt`, `output`, `version`; `interrupt` → `log` → `output`. `airos-tui-io`: `http` → `tls`, `address`, `failure`; `tls` → `failure` → `error`; `exchange` → `http`, `debug`; `active` and `airos` → `exchange`, `address`; `recent` → `address`; `neighbors`, `discovery` → `found`, `interfaces`, `clock`.
- **`exchange`.** Both callers map a `Failure` afterwards (`raw` to its `Error`, `get` to `Failure::error`), so it returns the `Failure`, and takes the URL and what gives the failure's words, with `None` for what is not logged (`raw`'s `Error::Bug`). The time is taken as the request returns.
- **The helpers' crate.** `run` returns `Result<Vec<Value>, String>`, which `airos-tui-io`'s `python` needs (it sets `XDG_DATA_HOME` on `command`'s process first); `python` panics, so that the units' tests stay as they are. `Scratch::new(name)` returns `Result<Self, String>` and empties the folder first; dropped, it gives itself mode 0700 and goes; it has `path` and `write`, and its path is public. `left_out` asserts. It has `[lints] workspace = true`, so its `expect` needs an allowance in the crate, with its reason. `serde_json` goes with `preserve_order`, as in the units.
- In each unit's `Cargo.lock` only the new package is added: use `--offline`, and look at the diff.
- `catalog.rs` fails if a manifest that it does not expect names `airos-tui-catalog`, and `tests/test_release.py` if a package lacks `publish = false`.
- The simulator's `src/lib.rs` names `tests/modules.rs` in a comment.

From the build (2026-12-19):

- The charger was off in the whole build (`online` at 0), so none of the long runs is done: `cargo test` on the workspace, the seven gates, the comparisons, the namespace suite and the battery. The review, which only reads, goes before them, so that they run once, on the final code.
- Run and clean, by the implementer: fmt and clippy on the workspace and on the seven units (also with `python-module`), and the tests of `airos-tui`, `airos-tui-io` and the seven units, with nothing left out. A function of 101 lines in each binary makes clippy fail, and the planted cycles are found.
- One expected value of a test changes, in what was the simulator's `modules.rs`: `use crate::nothing;` was an error, and is now an import of the root, which E02-REQ-79 makes one more module. No other does.
- The assertions that leave each unit are the helper's, counted with gate's own patterns: 5 in `core-config` and `device-client`, 4 in the other four. The number of tests is the same in all.
- Story 11's plan, between the baseline and this diff, is that story's closing commit, `f1020cf`: no part of this one.

Verified on the final code (2026-12-19), one run at a time, on battery with the maintainer's leave for this one time:

- **The same program (E02-REQ-76):** the build of `c6d5361` and today's, with `compare_random.py --rust` twice: 0 of 200 searches differ (100 of webs, 50 of datagrams, 50 of both; 273 antennas listed) and 0 of 200 command lines. With the Python: `compare_programs.py`, 53 cases, `compare_journals.py`, 12, and `compare_random.py`, 270 seeds: no difference. The namespace suite, with no failure.
- **The seven gates**, 19 of 19 checks each, with every recorded case equal. The baselines of the six units lost the helper's assertions and nothing else, compared field by field: `core-config` 51 to 46, `core-validation` 12 to 8, `device-network` 23 to 19, `device-client` 25 to 20, `device-limits` 20 to 16, `device-discovery` 28 to 24.
- `cargo test --workspace --locked` with `AIROS_WHOLE_PROOF`: 218 passed, 8 ignored (each is run by another test), nothing left out. Every test of before is there: the simulator's two of `modules.rs` are now `airos-tui`'s four.
- The simulator: its goldens, and `compare_sims.py`, 13,009 requests with no difference. The battery with `--e2e`: 2729 OK, 0 FAIL, 0 skipped.
- `cargo tree -e normal,build` of `airos-tui`, with and without its default feature, has no `airos-tui-testing`.

On GitHub (2026-12-20), after the push of `368e1ec` with the maintainer's yes:

- **CI run 50572661980, green in its five jobs.** Both `Rust` jobs, x86_64 and aarch64, ran the tests of the circles and of who takes `airos-tui-testing`, and `compare_random.py`: 0 of 270 seeds differ and 0 could not be run, in 98 s on each.
- **The release workflow's run 50572661977**, with no tag: it built and proved the binaries on both architectures, and left no draft.

## Plan Change Log

## Review Triage Log

**Pass 1, quick (2026-12-19), before the long runs:** high 0, medium 5, low 3, false 0, maybe-false 0. None is in what the programs do.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | `modules.rs`: a glob from the root hides a circle (E02-REQ-79) | medium | patch | `use crate::*;` gives the name `*`, which `imported_by` counts as the root's, and `a::b` is read only in the root; the simulator's test refused it. `crate::{self as root}` leaves the same hole, so it goes with it. No module of `src/` has either today: the ten `use super::*;` are inside inner modules |
| 2 | Two expected values changed in `modules.rs` (E02-REQ-76.1) | low | patch, with 1 | `use crate::*;` goes back to an error. `use crate::nothing;` stays with no problem: with the root as one more module, which E02-REQ-79 asks for, a name that is no module's is one of the root |
| 3 | No unit has a gate of this change (E02-REQ-81.2, INV-2) | medium | the long runs | Known: the charger was off. The story is not built until the seven pass |
| 4 | Nothing proves yet that the program does the same (E02-REQ-76, INV-1) | medium | the long runs | The same. The reviewer and the orchestrator each read `run`, `send`, `address` and `airos_only`, and found no difference |
| 5 | C8 says that each caller writes its exchanges | medium | patch | `contract.yaml:41`; E08 is a consumer of C8, and would write the copy again |
| 6 | `attempt` is written in four units (E02-REQ-81) | medium | patch | The epic asks for one copy of each test helper that two crates use; the story's text names only F11's and F15's. Moved now, as later it would gate the same units again |
| 7 | Two `fn get` in `airos-tui-io`'s tests, and a `python` in two crates | low | patch for `get` | The second `get` is the first one over TLS, so it gets its own name. `common::python` is no copy: it runs the shared one with a Data folder |
| 8 | `PATIENT` twice | low | patch | `airos.rs:21`, with `common`'s value |

**After the patches (2026-12-19):** the implementer told of one more way round the test of the circles, `use super as root;`, closed here with its case (low, patch). Run again on the patched code, all clean: fmt and clippy on the workspace, and on the six units that take `airos-tui-testing`, as they are and with `python-module`; the tests of `modules.rs`, `tls.rs` and `airos.rs`. Findings 3 and 4 are closed by the long runs (Implementation Notes).

## Design Notes

- **The helpers' crate stays small.** A change in any `.rs` of it makes the units that use it stale, and they are gated again. So it has only what a unit needs, or what two crates share, and the test of the cycles lives in `airos-tui`.
- **The baseline of six units is renewed.** The helper's 4 assertions (5 in `device-client`, and one more in `core-config`'s `py.rs`) leave each unit's `tests/`, and gate reads that as tests removed. They still run, from the new crate. The tool's way is to delete `.rust-anything/tests.json` and give `--accept-missing-baseline "<reason>"`, which `rust/audit.jsonl` keeps. `unit.sh` passes no options: that one gate is run with `CARGO_TARGET_DIR` at the unit's `target/`, as it does.
- **`Scratch` always goes under the system's temporary folder**, as `catalog.rs` needs: a scratch tree under `rust/` would be read by its real-tree test.
- **`left_out` stays written twice:** `sim-data`'s copy is out, as touching it gates E01's units again.
- **A cycle through the root:** an import that is no module's name counts as one of the root. What the root imports is each of its modules that its code names; a `mod` line alone is none.

## Verification

Long runs one at a time, with the charger on; nothing is edited meanwhile. OLD is `/tmp/opencode/story2-12/before/airos-tui` (built from `c6d5361`, sha256 `99d24afd…`).

**Commands:**
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `AIROS_WHOLE_PROOF=1 cargo test --workspace --locked` in `rust/` -- expected: clean
- `cargo fmt`, `clippy` (twice, with `python-module`) and `cargo test --locked` on each of the seven units -- expected: clean
- `python3 tests/compare_random.py --rust OLD --rust rust/target/debug/airos-tui`, with `--count` for 200 searches and 200 command lines -- expected: exit 0
- `compare_programs.py`, `compare_journals.py`, `compare_random.py`, `test_neighbors_netns.py` -- expected: exit 0
- `cargo tree -e normal` of `airos-tui`, with and without its default feature -- expected: no `airos-tui-testing`
- `python3 -u tests/run.py --e2e`, once at the end -- expected: no FAIL
