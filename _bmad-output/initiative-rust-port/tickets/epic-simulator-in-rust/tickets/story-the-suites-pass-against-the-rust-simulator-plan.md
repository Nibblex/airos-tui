---
title: 'The suites pass against the Rust simulator'
type: feature
ticket: '12'
created: '2026-12-15'
status: done
baseline_revision: '56733c575809d375dc020895cb015707576752db'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-the-suites-pass-against-the-rust-simulator.md, tests/_common.py, tests/run.py, airos_simulator/server.py, airos_simulator/device.py, rust/crates/airos-tui-sim/src/server.rs, rust/crates/airos-tui-sim/src/device.rs, rust/crates/airos-tui-sim/src/cli.rs, .github/workflows/tests.yml, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-37, E01-REQ-43, E01-REQ-44, E01-REQ-45, E01-REQ-46, E01-REQ-47, E01-REQ-48, INV-1, INV-3, INV-4, INV-7

**Problem:** Only the e2e scenarios run against the Rust simulator. The in-process suites reach into the Python `Device` (153 simulators in 22 suites), so nothing proves that the Rust one keeps the state they check, and the epic's done-when does not hold.

**Approach:** Give the binary the control API of C3 (`--control`) and the shared password file (`--sim-passwords`), write `tests/sim_rust.py` (C4) to stand in for `S` when `AIROS_SIM=rust`, name the cases that only the Python simulator can serve, let `bench.py` and `test_neighbors_netns.py` take the binary, and add CI's `suites-rust-sim` job.

## Boundaries & Constraints

**Always:** INV-1 — what each suite asserts stays; a suite changes only in how it reaches the simulator. INV-3 — everything on 127.0.0.0/8 or inside `unshare -rn`; the control API exists only with `--control`. INV-4 — the password file and any journal live in the run's temporary folder, mode 0600, and are deleted. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. Without `AIROS_SIM`, every suite runs as today, on the Python simulator. The Python code runs on 3.10 and adds no dependency. A suite never falls back to the Python simulator unseen: the shim refuses the names only the Python has, and an unknown field or method is an error. Debug builds; battery checked before long runs; one test battery at a time; temporaries under `/var/tmp/airos-tui-story12/`, deleted at the end.

**Never:** change the Python simulator; change any unit but `core-i18n`'s `es.json` (and only if a message needs it); change `bench.py`'s default; skip a check outside `PYTHON_SIM_ONLY`; widen a suite's time limits to make the Rust pass; move to rust-anything 6.1.0; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network; install anything on the uConsole.

**Decided at planning, approved by the maintainer (2026-12-15)** (where the code does not fit C3, C4 and AD-29, which were written before it):
1. **`board` joins C3's writable fields.** `tests/test_wireless.py:723` changes `S.BOARD[8]` to make a dual-band device before it starts it. In Rust each `Device` holds its own copy of the board's table; the shim sends what differs from the original.
2. **`test_tools.py` patches the client, not the device, for two checks** (`:996`, `:1006`): they replace `d.discovered`, which no separate process allows. They will replace `app.dev.device_discovery`, as the same test does for its next check (`:1016`), with the same lists and the same assertions, on both simulators.
3. **`test_discovery.py`'s HTTPS simulator stays the Python one, and nothing is skipped there.** It is one of four devices that six checks look at together: with `AIROS_SIM=rust` the other three are Rust. It stays named in `PYTHON_SIM_ONLY` with its reason. The other six cases are skipped, as C4 says.
4. **C3 gains an error answer:** `400 {"error": …}` for a field, method or argument it does not know, `500 {"error": …}` where the method raises. The shim raises.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-43, 43.2, 43.5 | state | `POST /__sim/state` with several parts | applied in C3's order; the state after it | an unknown field or a wrong type: 400, nothing applied |
| E01-REQ-43.1 | lock and test mode | a control request with the test mode over, or while restarting | answered; the test mode not expired by it | — |
| E01-REQ-43.3 | calls | each of C3's names | `{"result": …}`, bytes as `{"$hex": …}` | 400 or 500 |
| E01-REQ-43.4 | no `--control` | `GET /__sim/state` | the web's answer for any unknown path, journaled | — |
| E01-REQ-37 | journal | control requests and one web request | one line | — |
| E01-REQ-44 | lifetime | standard input closed; `POST /__sim/stop` | the process exits, its ports free | — |
| E01-REQ-28, 45.7 | passwords | a backup from a simulator that is gone, applied on another process | it logs in with the first one's password | a hash no simulator made: nobody can log in |
| E01-REQ-45.2 | start | a busy port; `/bin/false` as the binary | `make_server` raises, with the exit code | no suite goes on |
| E01-REQ-45.3 | end | `shutdown()` alone, twice, or after `cluster.shutdown()` | the process is gone and its port free; fields read later give its last state | — |
| E01-REQ-45.6, 45.14 | `S.main` | `--help`, bad flags, `--announce` as a user | its output on `sys.stdout` and `sys.stderr`, `SystemExit` with its code | a time limit ends it |

</frozen-after-approval>

## Code Map

- **The inventory of uses** (made for this plan; line numbers of 56733c5). `S.make_server`: 38 sites; `S.main`: `test_firmware.py:277`, `test_neighbors.py:178`, `test_i18n.py:143-149`; `S.serve_discovery`: `test_actions.py:1259`. Everything else taken from `S` is data.
- **Server object:** `serve_forever` always in a daemon thread, after writes to the device in `test_netmode.py:258`, `test_radio.py:149`, `test_wireless.py:477`, and never called in `test_firmware.py:285-291`. Most suites call only `shutdown()`, and `test_tools.py:336` and `:887` use port 19210 one after the other. `cluster.shutdown()` in eight suites; `hasattr(srv, "cluster")` in `test_access.py:336`; a double stop in `test_airview.py:304-306`. `test_client.py:383-389` and `test_app.py:158` never stop theirs. `test_actions.py:915`, `:923`, `:991` read the device after `shutdown()`.
- **Device object:** read as `in`, iteration, `.get`, `items`, `len`, `dict(…)`, `cfg_text(…)`; written by key, `update`, `pop(k, None)`, `del` (order kept: `shift_remove`). `events`: `in`, `count`, slices, `==` with a list, truth, `clear()`. `sessions`: `len`, truth, `str`, `clear()`. Integers are written into float fields (`airview_period = 0`), `password is None` and `speedtest is None` are checked, `speedtest.get("duration") == 10`.
- **Methods called on a live device:** `tick`, `reachable_ips`, `discovery_reply` (bytes), `backup_file`, `set_password`. C3's others are unused by the suites but are in the contract.
- **`make_server` arguments with no flag or another shape:** `flash_delay` (none: set after the start), `setup_wizard=False` (`--no-setup-wizard`), `emergency` (omit it when −1), `fw_update` already as `WA.v8.7.21`, which the flag takes.
- **Rust:** `server.rs` — `connection()` (`:441`) is where control requests part from `handle()`, which ticks and checks the restart; it holds `&Shared`, and `serve_discovery` needs `&Arc<Shared>`. `device.rs:116` `board(version)`, a static table read at `device.rs:754`, `:1021`, `:1382`, `web6.rs:84`, `web8.rs:204`, `:264`. `cli.rs:313`, `:327` accept `--control` and `--sim-passwords` and do nothing yet. `sim_cfgfile::port::passwords::{remember, password_of}` is the registry of one process.
- **The Python-only cases today:** `test_app.py:153-183`; `test_discovery.py:567-571` (kept, see above); `test_limits.py:271`, `:274-280`, for both versions; `test_pppoe.py:144-171`; `test_i18n.py:88-89`; `test_firmware.py:262-271`; `test_neighbors_netns.py:131-175`. Their neighbours need no Python simulator and stay.
- **Others:** `test_neighbors_netns.py:117` starts `[sys.executable, SIM]`; `tests/bench/bench.py:157-166` starts the simulator and goes on in silence if it does not answer; `tests/run.py` passes its environment to each suite. The binary takes 6 MB of memory, the Python simulator 25.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-sim/src/control.rs` (new), `server.rs`, `cli.rs` -- the four endpoints, the exit at the end of standard input; intercepted before the journal, the tick and the restart check -- E01-REQ-43 to 43.5, 37, 44
- [x] `src/device.rs`, `web6.rs`, `web8.rs` -- a board per device -- Decided 1
- [x] `src/passwords.rs` (new) and the callers of `sim_hash` and `password_of` -- `--sim-passwords` -- E01-REQ-28
- [x] `rust/crates/airos-tui-sim/tests/control.rs` -- the matrix's control rows; every C3 field written and read back; each call compared with the Python's method through `python3 -I` where its answer does not depend on the clock -- matrix
- [x] `tests/sim_rust.py` (new) -- the shim -- E01-REQ-45.1 to 45.8, 45.12 to 45.15
- [x] `tests/_common.py` -- `S` by `AIROS_SIM`; `PYTHON_SIM_ONLY` with each reason, and the one function that skips a case and says so -- E01-REQ-45, 45.9
- [x] the six suites with a Python-only case, `test_tools.py` and `test_neighbors_netns.py` -- as Decided 2 and 3 and the Code Map say -- E01-REQ-45.9 to 45.11, 46
- [x] `tests/bench/bench.py` -- `AIROS_SIM`, `AIROS_SIM_BIN`; it stops if the simulator does not answer -- E01-REQ-47
- [x] `.github/workflows/tests.yml` -- the `suites-rust-sim` job; the header comment -- E01-REQ-48
- [x] `docs/design.md` -- a paragraph: `AIROS_SIM`, the control API, the shim, the Python-only cases
- [x] local checks below; git, the two batteries and CI are the orchestrator's

**Acceptance Criteria:**
- E01-REQ-45.10: WHEN the battery runs with `AIROS_SIM=rust` and without it, the names of the checks that pass, suite by suite, shall differ only in those of the six skipped cases.
- E01-REQ-45.10: WHEN `AIROS_SIM=rust AIROS_SIM_BIN=/bin/false python3 -u tests/run.py` runs, every suite that starts a simulator shall fail.
- E01-REQ-45.15: after a battery with `AIROS_SIM=rust`, no `airos-tui-simulator` process and no password file shall be left.
- E01-REQ-46: WHEN the battery runs without `AIROS_SIM`, the seven cases shall pass.

## Implementation Notes

- **What was built.** Rust: `control.rs` (C3), `passwords.rs` (`--sim-passwords`), a board per `Device`. Python: `tests/sim_rust.py` (C4's shim), `tests/_common.py` (`PYTHON_SIM_ONLY`, `python_sim_only` to skip a case saying so, `python_sim` for the one kept in `test_discovery.py`), the suites with a Python-only case, `test_tools.py`'s two checks through the client, `bench.py`, CI's `suites-rust-sim` job, `docs/design.md`. No unit and no catalog changed.
- **A port taken by another simulator.** That one answers the control API while the new process is still finding its port busy, so the shim takes only a simulator whose `boot` is not older than the start.
- **The password file** is made by the shim, never by the binary: a simulator started as its suite was killed made it again after it was deleted (2 of 50 tries; 0 of 50 since). `run.py` deletes what a killed suite leaves.
- Orchestrator (2026-12-15, after the review's patches): workspace fmt, clippy and `cargo test --locked` pass (control 13 among them); the recording, before the patches: 402 of 402 on both simulators. `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2248 OK, 0 FAIL in 380 s; then without it: 2262 OK, 0 FAIL in 395 s. Compared by name, suite by suite: the 14 checks that only the Python one passes are those of the six skipped cases, and none is only the Rust's. No process, listener or password file left. With `AIROS_SIM_BIN=/bin/false`, the 23 suites run that use the simulator fail and the two that do not (`test_layers`, `test_ui`) pass; the QEMU ones were left out of that run (the uConsole was at 23 % of battery). CI waits for the push.
- Commit `3864b38`, pushed to `rust-port` with the maintainer's yes (with `56733c5`). CI run 49613250874: `suites-rust-sim` green at its first run (2179 OK, 0 FAIL: the 2248 of the uConsole less the 69 of the QEMU suites, which skip themselves there; e2e 87 OK, in CI for the first time); `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`; `suites` green on Python 3.10 and 3.x.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 7 findings: 0 high, 1 medium, 6 low, 0 false, 0 maybe-false; 5 patched, 1 documented, 1 for the maintainer.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `bench.py` may measure a simulator left at its port | medium | the first connection can reach the old one before the new process finds its port taken | patch: it refuses to start when something answers there |
| Q2 | The password file outlives a killed suite (INV-4, E01-REQ-45.15) | low | `atexit` does not run on SIGKILL, which `run.py` sends past its limit; mode 0600, test passwords | patch: `run.py` deletes what is left |
| Q3 | `d.running[k] = None` deletes the key | low | C3's null; `update()` refuses it already; no suite does it | patch: `TypeError` |
| Q4 | `dict(d.running)` is a request per key, not one read | low | `dict()` calls `keys()`, then each item; no suite does it on a live device | documented in the shim |
| Q5 | `AGENTS.md` says that CI does not run the e2e scenarios | low | `suites-rust-sim` does now | the maintainer agreed (2026-12-15): that line corrected |
| Q6 | C4 calls all seven cases skipped | low | `test_discovery.py`'s is not (Decided 3) | patch: `contract.yaml` |
| Q7 | Nothing checks that the shim refuses a busy port (E01-REQ-45.2) | low | `control.rs` tests only the binary | patch: a check that holds on both simulators |

## Design Notes

- **Control requests.** With `--control`, a GET or POST whose path starts with `/__sim/` never reaches the webs: no tick, no restart check, no `follow` check, no journal line, no `-v` line. It runs under the device's lock. An unknown one is `404 {"error": …}`. Its texts are for the tests, not for a user: plain English, no `tr()`.
- **State.** Parse and check the whole request, then apply it: a 400 leaves the device as it was. Field by field, the JSON is the Python's value (`setup_before_backup` a list of two, `sessions` a dict of dicts, `speedtest` its four keys or null, `kicked_until` by MAC); a float field takes an integer. `board` is read whole and written by key.
- **Calls.** `serve_discovery` as `S.serve_discovery`. `airview_data` and `discovery_reply` answer bytes.
- **Passwords.** Each hash the crate makes is appended to the file as one `hash\tpassword` line, in one write; a lookup that the process's registry misses reads the file. A password with a line break is not written (no suite has one). The shim creates the file with `tempfile` under the run's work folder, not in the suite's XDG folder, which suites delete, and removes it with `atexit`.
- **Shim, the server.** `make_server` starts the binary with standard input on a pipe, standard output to nowhere and standard error to the suite's, so a failure shows in its log; it waits until the first listener answers `/__sim/state`, or raises if the process ends first. It connects with `socket.socket().connect()` and its own small HTTP: three checks replace `socket.create_connection`, `getaddrinfo` or `subprocess.Popen` while a simulator runs. `serve_forever()` returns at once. `shutdown()`, `server_close()` and `cluster.shutdown()` each keep the last state, end the process and wait for it; any of them, any number of times. A list in the module keeps every server alive until the end, and `atexit` ends what is left.
- **Shim, the device.** Each read is a request: a cached value could hide that the Rust changed it. `running`, `saved` and `system` are `MutableMapping`s; `update` and `pop` send one request each. An attribute that C3 does not name raises `AttributeError`, on reading and on writing.
- **Shim, the data.** A module `__getattr__` hands out the Python simulator's own objects, so `S.BOARD` is the same one, and refuses `Handler`, `detect_language`, `fw_update_arg` and whatever else only makes sense inside the Python process.
- **`AIROS_SIM=rust` for a skipped case** prints `  SKIP name [reason]`, which `run.py` counts neither as OK nor as FAIL.
- **CI's job** runs on `ubuntu-24.04` with the latest Python: the pinned toolchain, `cargo build -p airos-tui --bin airos-tui-simulator --locked`, `apt-get install tmux dialog`, the user-namespace step, `AIROS_SIM=rust python -u tests/run.py --e2e`, the logs kept on failure. The e2e scenarios have never run in CI: what fails there first may be the runner's terminal or locale, not the simulator.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `rust-anything app replay .`, against the Rust binary and the Python -- 402 of 402 each
- each suite alone with `AIROS_SIM=rust` while iterating; then `AIROS_SIM=rust python3 -u tests/run.py --e2e` and `python3 -u tests/run.py --e2e`, one after the other, tree untouched -- 0 FAIL each, and the comparison of their checks' names
- `AIROS_SIM=rust AIROS_SIM_BIN=/bin/false python3 -u tests/run.py` -- fails in every suite that starts a simulator
- `AIROS_SIM=rust python3 tests/bench/bench.py --seconds 5`, then without it -- each starts its simulator
- `python3.10` on the suites the change touches, if it is installed -- pass
- CI after the push -- `suites`, `rust` and `suites-rust-sim` green
