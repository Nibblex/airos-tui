---
id: 3
type: story
title: "device-limits and device-client pass gate and confirm the design"
parent: epic-binary-and-discovery
covers: [E02-REQ-10, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-17, E02-REQ-18]
invariants: [INV-2, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/limits.py, airos_tui/device/client.py]
after: [2]
refined: true
hitl: false
risk: medium
---

# device-limits and device-client pass gate and confirm the design

## Description

The device's limits and the client's parsers pass gate. The design only read these two modules and never bridged them: this story confirms or corrects its two rows before it ports anything. Stories 4 and 6 use `device-client`.

## Requirements

- **E02-REQ-17 — Two assumptions:** WHEN `device-limits` and `device-client` are first bridged, the builder shall check the design's table against what `bridge` exports.
- **E02-REQ-17.1 — If the design was wrong:** IF `bridge` exports something else, THEN the builder shall show the maintainer the difference before porting.
- **E02-REQ-17.2 — Settled in the design:** The design's table shall say what `bridge` gave for both units, with no assumption left.
- **E02-REQ-10 — Gated units:** `device-limits` and `device-client` shall pass gate, in that order, recorded in `rust/audit.jsonl` (INV-2).
- **E02-REQ-10.1 — Recorded apart:** The builder shall record `device-client` with `--sandbox` and with `XDG_DATA_HOME` in a scratch folder (AD-8).
- **E02-REQ-12 — Over the budget:** IF a port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E02-REQ-13 — Configurations recorded:** The recording of `device-limits` shall hold every configuration as a plain `dict` from a `domain`.
- **E02-REQ-13.1 — Without limits:** The recording of `check_config` and `new_problems` shall give them no limits.
- **E02-REQ-14 — What the bridge drops:** The plan shall list every function and class of both modules that `bridge` left out.
- **E02-REQ-15 — Limits compared:** A live test shall compare each method of `DeviceLimits` with the Python's, on airOS 8 and 6.
- **E02-REQ-15.1 — With limits:** A live test shall compare `check_config` and `new_problems` with the Python's when they are given limits.
- **E02-REQ-15.2 — Channels not known:** IF the country's channels cannot be read, THEN `DeviceLimits` shall answer as the Python's does after an `AirOSError`.
- **E02-REQ-16 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.
- **E02-REQ-18 — No I/O in a unit:** `device-client` shall open no socket: `AirOS`, `reachable`, `_tls_context` and `_multipart` stay in the Python.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-7` (what the compiler checks).
- Must not change: what any Python function answers; the rows of the design's table for the other five units.
- Out: `AirOS` in Rust (story 6); the multipart body (the first epic that uploads a file).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-17, E02-REQ-17.1 | `bridge` on each module, before any port | The plan has its exports beside the design's row: equal, or the maintainer's answer | Review |
| E02-REQ-17.2 | `grep ASSUMPTION` in the design's "Codebase grounding" | Nothing | CLI |
| E02-REQ-10 | `rust/audit.jsonl` | Both gates passed, `device-limits` first | Review |
| E02-REQ-10.1 | The recording's command, in the plan | `--sandbox` and the scratch folder | Review |
| E02-REQ-12 | The `size` lines | At most 1,157 and 3,359 lines | Gate |
| E02-REQ-13, E02-REQ-13.1 | The recorded inputs | No `$object`; no limits given | `cargo test` |
| E02-REQ-14 | The modules' functions beside each `rust-anything.json` | Exports plus the plan's list make each whole module | Review |
| E02-REQ-15 | An access point and a station on both versions, with the country's channels, a licensed country and a 2.4 GHz FCC one | The Python's `power_limit`, `freq_problems` and `freq_hint`, texts included | Live test |
| E02-REQ-15.1 | A power over the legal limit, one under the device's minimum, and two services on one port | The Python's problems, in its order | Live test |
| E02-REQ-15.2 | A callback that raises `AirOSError` | The Python's answer, and the callback called once | Live test |
| E02-REQ-16 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E02-REQ-18 | `src/port.rs` and `src/port/` of `device-client` | Nothing opens a connection | Review |

Verify: `rust-anything gate` passes on both units, and the design's table says what `bridge` gave, with no assumption left in it.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-10, E02-REQ-12 to E02-REQ-18), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Codebase grounding, AD-36, AD-37
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, section discovery_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- project rules — rust/RULES.md

## Notes

- Assumption: `device-limits` leaves out only the class `DeviceLimits`, and `device-client` only `AirOS`, `reachable`, `_tls_context` and `_multipart` (the design's table: read, not bridged). REQ-17 settles it.
- `device-client`'s budget comes from the whole module, 1,103 lines, though most of it is `AirOS`, which stays in the Python: a port near 3,359 lines would be a warning, not a success.
- Story 2 learned two things for these units. A msgid that the Python writes in pieces, one a line, goes in the port as a concat! of the same pieces: whole, gate's literals takes it for a recorded value (8 of network.py's 10 failed it); catalog.rs reads concat! as a msgid. And a unit's regexes go through core-config's Pattern, which makes \d, \s and \w Python's (\D, \S, \W and \b are not rewritten yet).
