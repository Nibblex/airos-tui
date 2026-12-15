---
id: 14
type: story
title: "A difference between the two simulators fails CI"
parent: epic-simulator-in-rust
covers: [E01-REQ-56, E01-REQ-57, E01-REQ-61]
okrs: []
invariants: [INV-1, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/research/random-comparison.py, .github/workflows/tests.yml, airos_simulator/cli.py, airos_simulator/device.py]
after: [13]
refined: true
hitl: false
risk: medium
---

# A difference between the two simulators fails CI

## Description

The proof of the Rust simulator stays in the repository and can fail. CI compares both simulators on random request sequences, and the crate's tests that could only pass are corrected. Stories 15 and 16 lean on this comparison: they change the code and its bindings under it.

## Requirements

- **E01-REQ-56 — Random comparison:** IF the two simulators answer the same random request sequence differently, THEN CI's `rust` job shall fail.
- **E01-REQ-56.1 — What is compared:** The comparison shall leave out only `Date`, `Server`, values derived from the clock, each simulator's port and `/support.cgi`'s compressed bytes.
- **E01-REQ-56.2 — What is sent:** The sequences shall cover both airOS versions, each flag that changes an answer but `--restart` and `--airview-period`, odd configuration values, uploads and malformed HTTP.
- **E01-REQ-56.3 — Repeatable:** WHEN given a seed, the comparison shall send the same requests as before.
- **E01-REQ-56.4 — A failure to act on:** IF an answer differs, THEN the comparison shall print the seed, the flags and the request.
- **E01-REQ-56.5 — Same Python:** CI shall run the comparison and the goldens' check with Python 3.15, which the Rust simulator reproduces.
- **E01-REQ-56.6 — Lengths:** The comparison shall check each `Content-Length` against its own body.
- **E01-REQ-56.7 (INV-3, INV-4) — Where it runs:** The comparison shall use only 127.0.0.0/8 and the simulator's test credentials.
- **E01-REQ-57 — Power:** The tests shall compare `effective_power` with the Python's at a power over the limit and at one under it.
- **E01-REQ-57.1 — Local time:** The tests shall compare the status page's times with the Python's in two time zones, within 5 minutes.
- **E01-REQ-57.2 — Byte counters:** The tests shall check that `rx_bytes` and `tx_bytes` grow at the Python simulator's rates.
- **E01-REQ-57.3 — Defaults:** The tests shall compare the command line's defaults with the Python's.
- **E01-REQ-57.4 — Goldens:** IF the command line's golden file no longer matches `airos_simulator/cli.py`, THEN CI shall fail.
- **E01-REQ-57.5 — Uploads in the journal:** The tests shall check the name, size and sha256 of an uploaded file in its journal entry.
- **E01-REQ-61 — No tight limits:** `airos-tui-sim`'s tests shall give each request at least 5 seconds to arrive.
- **E01-REQ-61.1 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the simulator stays faithful), `INV-3` (127.0.0.x and namespaces only), `INV-4` (only the test credentials), `INV-7` (what the compiler checks).
- Must not change: the Python simulator; the recording.
- Out: the battery and the shim (story 17); the simulator's own behavior. IF the comparison finds a difference, THEN the builder reports it and asks before correcting it.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-56 to E01-REQ-56.2, E01-REQ-56.5, E01-REQ-56.6 | CI on a push | The comparison green on both architectures, with its count of requests and of devices per flag | CI |
| E01-REQ-56 | One simulator started with another password | The comparison fails | Script |
| E01-REQ-56.3, E01-REQ-56.4 | The same seed twice; a planted difference | The same requests; the seed, the flags and the request printed | Script |
| E01-REQ-56.7 | The comparison's addresses and passwords | Only those | Review |
| E01-REQ-57 to E01-REQ-57.2 | 99 and 5 dBm in use; `TZ` of Buenos Aires and Tokyo; `boot` a known time ago | The Python's values | `cargo test` |
| E01-REQ-57.3, E01-REQ-57.4 | No flag but `--port` and `--control`; a flag's default changed in a scratch copy of `cli.py` | The Python's restart, test time, addresses and airView period; CI's check fails | `cargo test`, script |
| E01-REQ-57.5 | A backup uploaded with `--journal` | Its name, size and sha256 | `cargo test` |
| E01-REQ-61 | The places that finding F19 names; the crate's tests three times with the four cores busy | No request needed in under 5 seconds; all pass | Review, script |
| E01-REQ-61.1 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |

Verify: CI's `rust` job runs the random comparison green on both architectures; the same comparison fails when one simulator starts with another password.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-56, E01-REQ-57, E01-REQ-61), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, sections Findings (F15 to F19), Behavior verification
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections simulator_cli (C1), journal (C2), control_api (C3), deterministic_mode (C5)
- previous comparison — _bmad-output/initiative-rust-port/research/random-comparison.py

## Notes

- The retrospective's comparison is the starting point: 150 devices and 12,000 requests, with no difference, took 170 seconds on the uConsole. It never gave `--user`, `--password`, `--test-time`, `--dhcp-ip` or `--web-follow`. Its script is kept as it was used in `_bmad-output/initiative-rust-port/research/random-comparison.py`. Both simulators need the same `--mgmt-ip` and different ports; its address, 127.0.0.151, and two of its ports are also `tests/test_services.py`'s.
- Story 13 comes first because the comparison sends multipart bodies, which it corrects.
