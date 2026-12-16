---
title: 'A battery says which simulator it proved'
type: chore
ticket: '17'
created: '2026-12-16'
status: done
baseline_revision: 'bcffaecd7c970d39dce23cf6205c36d29c4d4275'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-a-battery-says-which-simulator-it-proved.md, tests/_common.py, tests/run.py, tests/sim_rust.py, docs/decisions/adr-suites-drive-the-rust-simulator.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-58, E01-REQ-59, E01-REQ-60, INV-1

**Problem:** A battery that forgot `AIROS_SIM=rust` looks like proof for the Rust simulator, and so does one whose simulator died, whose change never reached the binary, or that ran another binary than the one named. Today each of these ends with exit code 0.

**Approach:** `tests/run.py` names its simulator, counts what it skips and fails when that is not what it should be. With `AIROS_SIM=rust`, the Python simulator refuses to start unless a named case asks for it, a simulator that ended by itself fails its suite, and the shim refuses what it cannot carry. A new suite keeps all of it checked.

## Boundaries & Constraints

**Always:** INV-1 — what each existing suite asserts stays, and so does what a battery on the Python simulator checks. The tests run on Python 3.10 with the standard library only. Everything on 127.0.0.0/8. Temporaries outside the repository, deleted at the end.

**Never:** change `airos_simulator/`, the binary or its control API; change `tests/compare_sims.py` or anything under `rust/` (stories 14 and 15); edit an existing suite's checks; push without the maintainer's yes right before it.

**Approved by the maintainer at the checkpoint (2026-12-16):**
1. **C4's new text** (Design Notes, "The contract").
2. **The skips are checked in a partial run too**, not only in a full battery: the cases expected are those of the suites that run.
3. **A new suite, `tests/test_harness.py`**, in both batteries. On the Python simulator it checks only `run.py`'s own counting.
4. **One line of `AGENTS.md`**, which asks to read the QEMU suites' output because the total hides that they were skipped: the total will say it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-58 | the simulator named | any run | before the first suite: which simulator and, for the Rust one, its absolute path and when it was built | — |
| E01-REQ-58.1 | skips counted | `AIROS_SIM=rust`; without it | the total says 6 cases skipped; 0 | a case skipped twice (`test_limits`, once per version) is one |
| E01-REQ-58.2 | unexpected skips | one more case skipped, or one of the six not skipped | exit 1, and which | a skip on the Python simulator too |
| E01-REQ-58.3 | QEMU missing | the three `test_emu*` skip themselves | counted apart in the total, with what is missing; exit 0 | — |
| E01-REQ-59 | wrong simulator | `AIROS_SIM=rust` and a suite calls the Python one's `make_server` or `main` | a FAIL line and an error there; exit 1 even if the suite catches it | the case `test_discovery` keeps still runs |
| E01-REQ-59.1 | relative binary | `AIROS_SIM_BIN=airos-tui-simulator` in its folder, another on `PATH` | the folder's one runs | not there: today's error |
| E01-REQ-59.2 | dead simulator | killed after the suite's last request; or noticed by a request whose error the suite catches | a FAIL line with its exit code; exit 1 | one that the suite stopped is no failure |
| E01-REQ-60 | session written | `d.sessions[sid]["csrf"] = "x"`, also through `values()`, `items()` and `get()` | `TypeError` at that line | reading and comparing them stays as it is |
| E01-REQ-60.1 | table changed | `S.PPPOE_SESSION["dns2"] = ""`, `S.SURVEY_APS.clear()`, or `S.SURVEY_APS = []` | an error at the next `make_server`, naming it | put back before it: no error |
| E01-REQ-60.1 | board changed | `S.BOARD[8][…] = …` | the binary gets it, as today | — |

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-16 at `bcffaec`. **[read]**: read there.

- **The faults today** **[run]**, with `AIROS_SIM=rust` and a five-line suite: the simulator killed after the last request, a line on standard error and exit 0; a write inside a session, no error and nothing changed; `PPPOE_SESSION` and `SURVEY_APS` changed, no error at the start; the Python's `make_server`, it starts; `AIROS_SIM_BIN=airos-tui-simulator` in the binary's folder, the one on `PATH` runs.
- `tests/_common.py` **[read]**: `SIM_BIN` is taken as given, and `Popen` looks a bare name up in `PATH`. `python_sim_only(case)` prints `  SKIP case [reason]`; `python_sim(case)` prints `  PYTHON …` and returns the module. `suite()` picks `S` in its last lines. `PYTHON_SIM_ONLY` has seven cases, each named `suite: …`; only `test_discovery`'s is kept.
- `tests/run.py` **[read]**: counts `OK` and `FAIL` lines, and a suite fails by its exit code. It imports `_common`, so it already knows `RUST_SIM` and `SIM_CMD`. `HEAVY` is the three QEMU suites, which print `skipped: missing …` and exit 0.
- **The skips of a battery** **[run]**: the five suites tried print six lines for five cases, as `test_limits` prints its own once per version. The sixth case is `test_neighbors_netns`'s.
- `tests/sim_rust.py` **[read]**: `_end()`, at exit, stops what is left and only prints a `SimError`. `_Sessions` hands out copies. `make_server` sends `BOARD`'s changes; it compares no other table. Its tables come from `airos_simulator/data.py`.
- **Callers** **[run: `grep`]**: every suite starts its simulators through `S`, but for `test_discovery`'s HTTPS one (`python_sim`), and the processes of `test_client` and `test_neighbors_netns` (`SIM_CMD`). No suite writes inside a session. `test_pppoe` changes `PPPOE_SESSION` and puts it back, with no start between. `test_wireless` changes `BOARD` before a start.
- `python_sim`'s callers use only `make_server` of what it returns **[read: `test_discovery.py:565-569`]**.
- Every suite ends with `sys.exit(1 if fails else 0)`, before `atexit` runs **[run: `grep`]**. With `--coverage`, `_cov/sitecustomize.py` saves its data in an `atexit` registered earlier, so it runs later **[read]**.
- Ports 19800 to 19899 are used by no suite, scenario or crate test **[run: `grep`]**.

## Tasks & Acceptance

**Execution:**
- [x] `tests/_common.py` -- the absolute path of the binary; the case that is kept, named apart from the six; with `AIROS_SIM=rust`, the Python simulator's `make_server` and `main` refuse -- E01-REQ-59, 59.1
- [x] `tests/sim_rust.py` -- sessions read only; the tables compared at each start; a simulator that ended by itself fails the suite -- E01-REQ-59.2, 60, 60.1
- [x] `tests/run.py` -- the simulator named; the skips counted and compared; the QEMU suites apart; its docstring -- E01-REQ-58 to 58.3
- [x] `tests/test_harness.py` (new), in `SUITES` -- the matrix, in suites of a few lines that it runs as processes; ports 19800 to 19819
- [x] `docs/design.md` (The suites on the Rust simulator), `contract.yaml` (C4), `AGENTS.md`'s line -- as approved
- [x] local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-59: WHEN `suite()` in a scratch copy returns the Python simulator with `AIROS_SIM=rust`, every suite that calls `make_server` or `main` shall fail.
- INV-1: WHEN both batteries run, the names of their checks shall be those of before plus `test_harness`'s.

## Implementation Notes

- **A start that fails is not "ended by itself".** `make_server` already raises there, and `test_client`'s "its port taken" catches that error on purpose. A simulator is noted only once it has answered.
- **Noted, not only at the end.** `_Server._look()` runs after each failed request, under the same lock as `shutdown()` (now an `RLock`), so a read of another thread that `shutdown()` cuts is not taken for a death. It waits up to 5 s for the process to end: in 1 of 40 kills the request failed before the process had ended.
- **A request to a simulator whose process has ended is refused before it is sent** (added): another one may have its port by now, and would have answered for it. `test_harness` checks it.
- **One that hangs is as before:** the suite gets the `SimError` or, at exit, a line on standard error. It did not end by itself, and the plan does not ask for it.
- **The case that is kept** has its own name, `PYTHON_SIM_KEPT`, and stays in `PYTHON_SIM_ONLY` with its reason, as C4 says. `python_sim` hands out the real `main` too, but what that one starts goes through `cli.make_server`, which refuses; nobody calls it.
- **Sessions** are `MappingProxyType`, as the device's other dicts: an item written is a `TypeError`; `update()` and `pop()`, which it lacks, an `AttributeError`. So that a session that was read can still be given back (`d.sessions = …`), the shim's JSON takes them.
- **The tables** are compared with `==`, and only at a start, as planned: one changed with no start after it goes unseen.
- **`test_harness` checks `run.py`'s counting for both simulators in both batteries**, with a binary that nobody starts, so CI's Python jobs check it too. Checks: 10 on the Python simulator, 24 on the Rust one (22 before the review).
- **Checked** (2026-12-16, on the charger): `test_harness` in both modes on 3.15 and 3.10; 30 guards taken away one at a time in a copy, 28 seen by `test_harness`. The other two only matter in a race: waiting for the end of the process (seen, 1 of 40) and leaving out what `shutdown()` cuts (not seen in 40 stops).
- **`suite()` returning the Python simulator**, in a copy with `AIROS_SIM=rust`: 25 of 29 suites fail; `test_ui`, `test_layers`, `test_emu6` and `test_emu6_pages`, which call neither function, pass. The three QEMU suites run on this machine, so only CI shows them counted apart.
- **The suites without e2e**, `AIROS_SIM=rust`: 2,183 OK, 0 FAIL, 6 skipped. The names of the checks of the nine suites compared (those of `PYTHON_SIM_ONLY`, `test_client`, `test_neighbors`) are those of before in both modes.

- Orchestrator (2026-12-16, after the review's patches): `test_harness` in both modes, with Python 3.10 and with a relative work folder. Six guards taken away one at a time in a copy, before the patches: the refusal of the Python simulator, the absolute path, the tables, the sessions, the exit code of a dead simulator and the comparison of the skips. `test_harness` failed with each. `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2272 OK, 0 FAIL, 6 cases skipped, in 449 s; then without it: 2272 OK, 0 FAIL, 0 skipped, in 395 s (2,248 and 2,262 before, plus the new suite's 24 and 10). Compared by name, suite by suite: the 14 checks that only the Python one passes are those of the six skipped cases, and the rest differ in `test_harness` alone. No process or password file left. CI waits for the push.
- Commit `68c9e40`, pushed to `rust-port` with the maintainer's yes (with `bcffaec`). CI run 49745164222, green in its five jobs: `suites-rust-sim` names the binary, 2203 OK, 0 FAIL, 6 cases skipped and 3 QEMU suites apart; `suites` names the Python simulator, 2116 OK each, no case skipped and the same 3 apart; `rust` with the recording at 402 of 402 and the random comparison with no difference, on both architectures.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 3 findings: 0 high, 0 medium, 3 low, 0 false, 0 maybe-false; 3 patched, the first in part.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | A Rust simulator that a suite starts as a process (`SIM_CMD`) may end by itself after its last request, and the suite passes (E01-REQ-59.2) | low | `test_client` kills its process and `test_neighbors_netns` ends its own, and neither looks whether it still ran; the same in the e2e scenarios, whose checks see a death only before their last request | patch for the two suites, with no new check name. The scenarios are not suites, and their simulators' last answers are checked: `docs/design.md` says that they are left out |
| Q2 | `test_harness` fails with an `AIROS_TEST_WORK` that is relative or goes through a symbolic link | low | reproduced both | patch: the real path of its folder |
| Q3 | `python_sim` gives the real `make_server` for any case of `PYTHON_SIM_ONLY`, and its error text and `docs/design.md` say that only the kept one has it | low | reproduced: `test_limits`' case starts the Python simulator and exits 0 | patch: any other is an error, and `test_harness` checks it |

## Design Notes

- **The Python simulator refuses** where it is reached: `suite()` replaces `make_server` and `main` in `airos_simulator`, its `server` and its `cli`, whatever `S` is. The replacement records a failed `check` and raises, so a suite that catches the error fails too. `python_sim(case)` hands out the module's names with the real functions. `Device`, the tables and the rest stay: they are data for the shim.
- **A dead simulator.** Each time the shim finds that a process of its own ended without being asked, it notes it. `_end()` looks at every simulator, prints `  FAIL …` for each one noted and, as an exit code cannot change inside `atexit`, flushes and leaves with `os._exit(1)`. With `--coverage`, that suite's lines are lost: it has failed.
- **The tables.** A copy of every plain value of `airos_simulator.data` (numbers, texts, lists, tuples and dicts) when the shim is imported, compared at each `make_server`; `BOARD` apart, as today. A name of `S` given another value (`S.SURVEY_APS = []`) is refused too, as it would only exist in the shim.
- **The skips.** `run.py` takes them from the suites' output, as it does with `OK` and `FAIL`, as a set of names. Expected, with `AIROS_SIM=rust`: the six of `PYTHON_SIM_ONLY` whose suite is in this run; without it, none.
- **The output**, whose `total: N OK, N FAIL` stays as it is:

```text
simulator: the Rust one, /home/…/rust/target/debug/airos-tui-simulator (built 2026-12-16 03:05)
…
test_emu6              skipped: missing qemu-arm-static
…
total: 2179 OK, 0 FAIL, 6 cases skipped (only the Python simulator serves them), 3 QEMU suites skipped  (in 275 s, up to 4 at a time)
```

**The contract.** C4 (`suites_switch`), what changes:

```yaml
    AIROS_SIM_BIN: "path of the binary, a relative one from the current folder, never looked up in PATH; default rust/target/debug/airos-tui-simulator"
  tests/run.py: >-
    names the simulator (and the binary) before the first suite; its total counts the skipped cases
    of PYTHON_SIM_ONLY, and apart the QEMU suites that skip themselves; it fails when the cases
    skipped are not those of the suites it ran (none, on the Python simulator)
  refusals: >-
    with AIROS_SIM=rust a suite fails when it calls the Python simulator's make_server or main
    outside PYTHON_SIM_ONLY, and when a simulator of its own ended by itself. The shim raises when
    a suite writes inside a session, and at the next start when it has changed a table of the
    Python simulator other than BOARD
```

## Verification

**Commands:**
- `python3 tests/test_harness.py`, with `AIROS_SIM=rust` and without it, and with Python 3.10 -- pass
- each guard taken away in a scratch copy -- `test_harness` fails
- `suite()` made to return the Python simulator in a scratch copy, then `AIROS_SIM=rust python3 -u tests/run.py` there -- every suite that calls `make_server` or `main` fails, and the rest pass
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then without it, one after the other, on the charger, tree untouched -- 0 FAIL; the simulator named; 6 skipped, then none; the names of the checks as before plus the new suite's
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- its CI run green, with the three QEMU suites counted apart

The implementer runs all but the two batteries, git and CI, which are the orchestrator's. Temporaries go under `/var/tmp/airos-tui-story17/`, deleted at the end. One battery or scratch run at a time: they share ports. IF the code does not behave as this plan says, THEN stop at that point and report it.
