---
id: 12
type: story
title: "The suites pass against the Rust simulator"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-37, E01-REQ-43, E01-REQ-44, E01-REQ-45, E01-REQ-46, E01-REQ-47, E01-REQ-48]
okrs: []
invariants: [INV-1, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, tests/_common.py, tests/run.py, tests/e2e/e2e.py, tests/test_neighbors_netns.py, tests/bench/bench.py, .github/workflows/tests.yml]
after: [11]
refined: true
hitl: false
risk: high
---

# The suites pass against the Rust simulator

## Description

The control API and the shim let every in-process suite run against the Rust simulator with `AIROS_SIM=rust`, seven named cases excepted, with `SIM_PASSWORDS` shared through `--sim-passwords` (AD-29). `bench.py` and `test_neighbors_netns.py` take the binary, and CI's `suites-rust-sim` job runs the suites and the e2e scenarios; with it, the epic's done-when holds.

## Requirements

The control API (C3):

- **E01-REQ-43 — Endpoints:** WHEN started with `--control`, `airos-tui-simulator` shall answer `GET` and `POST /__sim/state`, `POST /__sim/call` and `POST /__sim/stop` as C3 defines.
- **E01-REQ-43.1 — Under the lock:** `airos-tui-simulator` shall run each control request under the device's lock, without ticking test mode.
- **E01-REQ-43.2 — State writes:** `POST /__sim/state` shall apply `replace`, `cfg`, `set`, `sessions`, `events` and `sim_passwords` in that order.
- **E01-REQ-43.5 — State answer:** `POST /__sim/state` shall answer the state after the change.
- **E01-REQ-43.3 — Calls:** `POST /__sim/call` shall run C3's named calls, `serve_discovery` included, and answer `{"result": …}`.
- **E01-REQ-43.4 — Without the flag:** WHEN started without `--control`, `airos-tui-simulator` shall treat a `/__sim/` path as an ordinary path.
- **E01-REQ-37 — Not journaled:** `airos-tui-simulator` shall leave control requests out of the journal.
- **E01-REQ-44 — Lifetime:** WHEN started with `--control` and its standard input reaches end of file, `airos-tui-simulator` shall exit.
- **E01-REQ-28 — Test flags:** `airos-tui-simulator` shall apply `--bind` as `make_server(bind=)` does, and `--sim-passwords FILE` as C1 defines.

The shim and the switch (C4):

- **E01-REQ-45 — The switch:** WHEN `AIROS_SIM=rust`, `tests/_common.py` shall give the suites `tests/sim_rust.py` as `S`.
- **E01-REQ-45.1 — `make_server`:** The shim's `make_server` shall start the binary with the matching flags, `--control`, the test process's `--sim-passwords` file and a piped standard input.
- **E01-REQ-45.2 — Ready:** The shim's `make_server` shall return only after the binary answers, with fields that have no flag, such as `flash_delay`, already set.
- **E01-REQ-45.3 — The server object:** The shim's server shall offer `dev`, `serve_forever`, `shutdown`, `server_close`, `server_address` and `cluster.shutdown()`.
- **E01-REQ-45.4 — Configurations:** The shim's `dev` shall write `running`, `saved` and `system` through to the binary, one key at a time.
- **E01-REQ-45.12 — Sessions and events:** The shim's `dev` shall send one request per `clear()`, `append()` or deletion of `sessions` and `events`.
- **E01-REQ-45.5 — Calls:** The shim's `dev` shall send its method calls to `/__sim/call`.
- **E01-REQ-45.13 — Lock:** The shim's `dev` shall treat `with dev.lock:` as a no-op.
- **E01-REQ-45.6 — `main`:** The shim's `main(args)` shall run the binary and copy its standard output and error to `sys.stdout` and `sys.stderr`.
- **E01-REQ-45.14 — Exit code:** The shim's `main(args)` shall raise `SystemExit` with the binary's exit code.
- **E01-REQ-45.15 (INV-3, INV-4) — Temporary files:** The shim shall create the `--sim-passwords` file and any journal inside the suite's temporary folder.
- **E01-REQ-45.16 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.
- **E01-REQ-45.7 — Shared passwords:** The shim shall write the Python registry's entries to the `--sim-passwords` file before each start and each control request.
- **E01-REQ-45.8 — Data without a server:** The shim shall take `BOARD`, `MAC`, `cfg_text`, the frames and `Device` as test data from the Python simulator.
- **E01-REQ-45.9 — Seven cases:** `tests/_common.py` shall name in `PYTHON_SIM_ONLY` the seven cases of C4, each with its reason, and skip them when `AIROS_SIM=rust`.
- **E01-REQ-45.10 — Everything else passes:** WHEN `AIROS_SIM=rust`, every suite and every e2e scenario shall pass, except those seven cases.
- **E01-REQ-46 — The seven on Python:** Each `PYTHON_SIM_ONLY` case shall pass against the Python simulator.
- **E01-REQ-45.11 — The netns suite:** `test_neighbors_netns.py` shall start the simulator through `SIM_CMD`.
- **E01-REQ-47 — bench.py:** `bench.py` shall read `AIROS_SIM` and `AIROS_SIM_BIN`, keeping the Python simulator as its default.
- **E01-REQ-48 — Suites in CI:** CI's `suites-rust-sim` job shall build the debug binary, then run the suites and the e2e scenarios with `AIROS_SIM=rust` on x86_64.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the suites keep checking the simulator's state), `INV-3` (127.0.0.x and namespaces only), `INV-4` (journals and the password file live only in a test's temporary folder), `INV-7` (what the compiler checks).
- Must not change: what each suite asserts; a suite changes only in how it reaches the simulator.
- Must not change: `bench.py`'s default, which E03 decides.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-43 to E01-REQ-43.3 | `POST /__sim/state` with `cfg` and `set`; `POST /__sim/call` `tick` | The state after the change; the call's result | `cargo test` |
| E01-REQ-43.4 | `GET /__sim/state` without `--control` | The webs' answer for an unknown path, journaled | `cargo test` |
| E01-REQ-37 | `--control --journal FILE`, control requests and one web request | One journal line, no `/__sim/` | `cargo test` |
| E01-REQ-44 | Close the binary's standard input | The process exits | Script |
| E01-REQ-45 to E01-REQ-45.10 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | Everything passes; seven cases skipped, each named with its reason | Battery |
| E01-REQ-46 | `python3 -u tests/run.py --e2e` | Everything passes, the seven cases included | Battery |
| E01-REQ-45.6, E01-REQ-45.14 | `test_i18n.py`'s, `test_firmware.py`'s and `test_neighbors.py`'s `S.main` cases with `AIROS_SIM=rust` | Exit codes 2, `usage:` and `uso:`, translated errors, the `--announce` privilege error | Suites |
| E01-REQ-45.15 | A run of the battery with `AIROS_SIM=rust` | No password file or journal left outside the suites' temporary folders | Shell |
| E01-REQ-45.16 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |
| E01-REQ-47 | `AIROS_SIM=rust` `bench.py`; then `bench.py` alone | The binary starts; then the Python simulator | Script |
| E01-REQ-48 | A push | `suites-rust-sim` green | CI |

Verify: `AIROS_SIM=rust python3 -u tests/run.py --e2e` passes with seven cases skipped, those seven pass without `AIROS_SIM`, and CI's `suites-rust-sim` job is green; the `--journal` file holds no `/__sim/` line; closing standard input ends the binary; `bench.py` with `AIROS_SIM=rust` starts the binary, and its default is unchanged.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-37, E01-REQ-43 to E01-REQ-48), Done when, Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding (how the tests use the simulator), Invariants and decisions (AD-29, AD-32)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections control_api (C3), suites_switch (C4), simulator_cli (C1)
- project rules — AGENTS.md, section Running and verifying

## Notes

- Decision: 2026-12-13 — AD-29's assumption on `with dev.lock:` holds: the seven blocks (`test_actions.py:1342`, `test_network.py:444` and `:485`, `test_neighbors_netns.py:40`, `:94`, `:102`, `:115`) send no request from airos-tui to the simulator inside; under the shim, their own writes and `reachable_ips()` become control requests, which the no-op lock allows. The maintainer left this call to the PO.
- Decision: 2026-12-13 — Extra check for this high-risk story: with `AIROS_SIM=rust` and `AIROS_SIM_BIN=/bin/false`, the battery fails, so no suite falls back to the Python simulator while it claims the Rust one.
- From story 1.4's walkthrough: tests/test_wireless.py:723-735 sets S.BOARD[8]['radio.1.ieee_modes'] to '15' while a simulator runs (dual band), and AD-29 routes BOARD only as server-less data, so with AIROS_SIM=rust that change never reaches the binary; it is not among the seven PYTHON_SIM_ONLY cases. deferred-work.md asks the architect for its route (C3, C4). PPPOE_SESSION's change (test_pppoe.py:162) sits in the Python-only S.Handler case.
- From story 1.7: Device's flash_delay and fw_download_seconds have no command-line flag (the Python's tests set them, test_firmware.py:233,353); in Rust they are Device fields, the flash timer is installed by make_server (Device::timer), and /api/fw/download reads fw_download_seconds once when it starts: the control API's set must reach them the same way.
- rust-anything 6.1.0 (2026-12-14) carries AD-21's two fixes (upstream #2357, #2358, issue #2356) and flags module-dict writes (#2375). Moving off 5.3.1 with rust/patches/ is its own story, planned with the PO at E01's end or E02's start: install 6.1.0 on the uConsole and in CI, retire rust/patches/rust-anything-5.3.1/, then per its 'Upgrading from 5.x' notes refresh every unit's bindings, re-record and rerun each gate (gate_input_id). Not done in parallel with unit work.
- From story 1.8: C3's speedtest field is a Python dict (ticket, start, duration, direction) or None, which tests/test_tools.py reads (d.speedtest is None; started.get('direction')); in Rust Device::speedtest is an Option of a typed struct whose duration is an Int, so the control API converts it both ways. Device also gained airview_cache (not in C3: derived, cleared when the frame advances). ui_lang and speedtest_speedup stay Device fields the API sets.
- From story 1.9: C3's sessions field is a Python dict of dicts, {'csrf': …} on airOS 8 and {'auth': …, 'token': …} on airOS 6; in Rust Device::sessions is an IndexMap of id to the Session enum (V8 {csrf}, V6 {auth, token}), so the control API writes each variant as its dict. C3 only clears sessions or deletes them by id, so it needs no reading back.
- From story 1.10: C3's serve_discovery call is airos_tui_sim::discovery::serve_discovery(&Arc<Shared>, bind, port), which takes 127.0.0.0/8 only and gives the address it listens at. --discovery, --announce and --announce-every are in effect, so test_neighbors_netns.py can start its simulators through SIM_CMD; tests/announce.rs already compares the frames with the Python's inside unshare -rn, and CI's rust job allows unprivileged user namespaces (a suites-rust-sim job needs the same step). Every datagram is a C2 udp entry.
