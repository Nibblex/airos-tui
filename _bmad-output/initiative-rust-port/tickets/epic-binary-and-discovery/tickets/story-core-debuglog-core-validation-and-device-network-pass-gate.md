---
id: 2
type: story
title: "core-debuglog, core-validation and device-network pass gate"
parent: epic-binary-and-discovery
covers: [E02-REQ-10, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19]
invariants: [INV-2, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/core/debuglog.py, airos_tui/core/validation.py, airos_tui/device/network.py]
after: [1]
refined: true
hitl: false
risk: medium
---

# core-debuglog, core-validation and device-network pass gate

## Description

The debug log's redaction, the validation of values and the network page's model pass gate on top of `core-config`. `device-network` is the first unit that takes whole configurations, where a recording can hold wrong answers with no message. It gives story 4 the type of a network.

## Requirements

- **E02-REQ-10 — Gated units:** `core-debuglog`, `core-validation` and `device-network` shall pass gate, each after the units it imports, recorded in `rust/audit.jsonl` (INV-2).
- **E02-REQ-10.1 — Recorded apart:** The builder shall record `core-debuglog` with `--sandbox` and with `XDG_DATA_HOME` in a scratch folder (AD-8).
- **E02-REQ-10.2 — Each kind of secret:** The recording of `core-debuglog` shall hold each kind of secret that the module hides, with made-up values (INV-4).
- **E02-REQ-12 — Over the budget:** IF a port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E02-REQ-13 — Configurations recorded:** The recording of `device-network` shall hold every configuration as a plain `dict` from a `domain`.
- **E02-REQ-13.1 — Right answers:** The recording of `device-network` shall hold `router` as the `net_mode` of a router's configuration.
- **E02-REQ-13.2 — Something left to try:** That `domain` shall leave out some values of its parameters, for gate's held-out step.
- **E02-REQ-14 — What the bridge drops:** The plan shall list every function and class of the three modules that `bridge` left out.
- **E02-REQ-15 — Quick settings compared:** A live test shall compare `QuickSetting` and `QUICK_SETTINGS` with the Python's: `current`, `updates` and `apply`.
- **E02-REQ-15.1 — Networks compared:** A live test shall compare `network` with the Python's `_network`, and each export that AD-36 keeps in Python.
- **E02-REQ-16 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.
- **E02-REQ-18 — No I/O in a unit:** `core-debuglog` shall write no file: `start_debug`, `stop_debug`, `debugging` and `debug_request` stay in the Python.
- **E02-REQ-19 — One network type:** `device-network` shall give the other units one Rust type for a network, with its address and its prefix length (C15).

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-7` (what the compiler checks).
- Must not change: what any Python function answers; `core-config`'s recorded cases.
- Out: opening `debug.log`, its 20 MB limit and its lock (story 5); the network screens (E06).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-10 | `rust/audit.jsonl` | The three gates passed, in order | Review |
| E02-REQ-10.1 | `debug.log` of the real Data folder before and after recording | Untouched | CLI |
| E02-REQ-10.2 | A made-up secret in a configuration line, a JSON body, a form, a query, a hash, a cookie, `X-CSRF-ID` and `Authorization`; an uploaded file | `***` in place of each one, and only the file's size, as the Python | Gate |
| E02-REQ-12 | The `size` lines | At most 464, 392 and 1,229 lines | Gate |
| E02-REQ-13, E02-REQ-13.1 | The recorded inputs, and `netmode=router` | No `$object`; `net_mode` says `router` | `cargo test` |
| E02-REQ-13.2 | gate's held-out step | It tries inputs that the recording does not have, and passes | Gate |
| E02-REQ-14 | The modules' functions beside each `rust-anything.json` | Exports plus the plan's list make each whole module | Review |
| E02-REQ-15 | A new SSID on configurations with and without `aaa.1.ssid`; the WPA2 key on an access point and on a station | The Python's keys and values, in its order | Live test |
| E02-REQ-15.1 | `10.3.0.5` with `255.255.255.0`, with `255.0.255.0`, and text that is no address | `10.3.0.0/24`; none; none; as the Python | Live test |
| E02-REQ-16 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E02-REQ-18 | `src/port.rs` and `src/port/` of `core-debuglog` | Nothing opens a file | Review |
| E02-REQ-19 | `network` called from a test of another crate | It gives that type, with its address and prefix length | `cargo test` |

Verify: `rust-anything gate` passes on the three units, and the recording of `device-network` says `router` for a router's configuration.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-10, E02-REQ-12 to E02-REQ-16, E02-REQ-18, E02-REQ-19), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Context and inherited spine, Codebase grounding, AD-36, AD-37
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, section discovery_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- project rules — rust/RULES.md

## Notes

- Why REQ-13.1 is its own line: the design recorded real `Config` objects and the original was handed another `dict`, so a router's `net_mode` was kept as `bridge`, with no message.
- With a `domain`, the design's trial of `device-network` went from 36 % to 78 % of coverage, and no case was a text of CPython's own.
- `validate_value` returns eight texts of the catalog: it passes gate's `runtime` only because story 1 takes the catalog out of the units.
- Story 1 signed no [[size]] for core-config: it passed gate with 735 lines and its budget is 785 (3 x 245 + 50). Helpers that this story adds to its src/port/py.rs (tuples, sets and bytes are not read yet) count there: over 785, stop and ask the maintainer. After any change there, gate core-config again before the units on top of it.
