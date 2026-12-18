---
id: 4
type: story
title: "device-discovery passes gate with its I/O as a parameter"
parent: epic-binary-and-discovery
covers: [E02-REQ-10, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19]
invariants: [INV-2, INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/discovery.py]
after: [3]
refined: true
hitl: false
risk: medium
---

# device-discovery passes gate with its I/O as a parameter

## Description

Everything discovery decides without a socket passes gate: reading answers and announcements, what to ask and where, merging what was found, the list and its JSON. Stories 7 and 8 open the sockets and call it, so nothing is parsed or merged twice.

## Requirements

- **E02-REQ-10 — Gated unit:** `device-discovery` shall pass gate after every unit that it imports, recorded in `rust/audit.jsonl` (INV-2).
- **E02-REQ-10.1 — Recorded apart:** The builder shall record `device-discovery` with `--sandbox` and with `XDG_DATA_HOME` in a scratch folder (AD-8).
- **E02-REQ-12 — Over the budget:** IF the port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E02-REQ-13 — Inputs from a domain:** The `domain` of `device-discovery` shall give sets as `{"$set": […]}`, and packets that are whole, cut and oversized.
- **E02-REQ-13.1 — Bad packets:** IF a datagram or a frame is malformed, THEN the port shall answer as the Python does.
- **E02-REQ-14 — What the bridge drops:** The plan shall list every function and class of `device/discovery.py` that `bridge` left out.
- **E02-REQ-15 — The seam compared:** A live test shall compare `target_problem`, `scan_ranges`, `parse_arp` and `airos6_mac` with the Python's.
- **E02-REQ-15.1 — Networks compared:** A live test shall compare each function that takes or returns an `IPv4Network` with the Python's.
- **E02-REQ-16 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.
- **E02-REQ-18 — No I/O in a unit:** `device-discovery` shall open no socket and no file.
- **E02-REQ-19 — Discovery's seam:** `device-discovery` shall take the resolver, the interfaces and the text of the ARP table as parameters, as C15 lists them.
- **E02-REQ-19.1 — One network type:** `device-discovery` shall take the network type of `device-network`, and define none.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-7` (what the compiler checks).
- Must not change: what any Python function answers.
- Out: the sockets, the threads and the pace (stories 7 and 8); the port's state `tls`, which `airos-tui-io` adds (story 8); the discovery screen (E03).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-10 | `rust/audit.jsonl` | The gate passed, after `device-client`'s | Review |
| E02-REQ-10.1 | The recording's command, in the plan | `--sandbox` and the scratch folder | Review |
| E02-REQ-12 | The `size` line | At most 2,762 lines | Gate |
| E02-REQ-13 | Two devices with the same MAC, two MACs at one address, found by several protocols | Merged as the Python, the protocols in its order | Gate |
| E02-REQ-13.1 | A v1 answer cut inside a field; LLDP with no TTL; CDP with a length of 3; an empty frame | What was read before the cut, or none, as the Python; no panic | Gate |
| E02-REQ-14 | The module's functions beside `rust-anything.json` | Exports plus the plan's list make the whole module | Review |
| E02-REQ-15, E02-REQ-19 | With the resolver replaced on both sides: a name that resolves and one that does not; `10.0.0.0/8`; an interface with a /16; an ARP table with an incomplete entry; airOS 6's cookie with and without a MAC | The Python's answers and texts | Live test |
| E02-REQ-15.1 | A range inside, equal to and outside a local network; a /31 and a /32 | The Python's plan and addresses | Live test |
| E02-REQ-16 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E02-REQ-18 | `src/port.rs` and `src/port/` | Nothing opens a socket or a file | Review |
| E02-REQ-19.1 | The types that `src/port/` defines | None for a network | Review |

Verify: `rust-anything gate` passes on `device-discovery`, and its live tests match the Python on targets, ranges, ARP tables and airOS 6's cookie.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-10, E02-REQ-12 to E02-REQ-16, E02-REQ-18, E02-REQ-19), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Codebase grounding, AD-36, AD-37, AD-41
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, section discovery_seam (C15)
- project rules — rust/RULES.md

## Notes

- The design's trial of sets and bytes matched 702 of 702 cases. The generator never makes a set by itself: the `domain` gives them.
- The Python's `target_problem` and `scan_ranges` call `getaddrinfo`: a live test that did not replace it would send a DNS query to the network (INV-3).
- The MACs, names and addresses of the `domain` are made up (INV-4's policy for fixtures, AGENTS.md).
- From 2.3: device-client's port gives discovery json::decode (Python's json.loads; past 1,000 levels RecursionError), url::urlsplit with SplitResult::port, and html::unescape. Gate's literals also reads the dependencies' literals, gated ones too: keep out of the domain recorded values that device-network or device-client write and discovery.py only imports (device-limits failed on six).
