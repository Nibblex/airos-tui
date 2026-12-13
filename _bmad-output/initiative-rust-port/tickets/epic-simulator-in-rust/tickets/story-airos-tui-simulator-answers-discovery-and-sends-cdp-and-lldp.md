---
id: 10
type: story
title: "airos-tui-simulator answers discovery and sends CDP and LLDP"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-34, E01-REQ-35, E01-REQ-36, E01-REQ-37]
okrs: []
invariants: [INV-3, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/server.py, airos_simulator/frames.py, airos_simulator/cli.py, airos_simulator/device.py, tests/test_neighbors_netns.py]
after: [9]
refined: true
hitl: false
risk: medium
---

# airos-tui-simulator answers discovery and sends CDP and LLDP

## Description

The Rust simulator answers Ubiquiti discovery on any address and port, journals its datagrams and sends CDP and LLDP through `pnet_datalink` (AD-30). With it, every e2e scenario runs against the Rust simulator; story 12's `serve_discovery` call starts the same responder.

## Requirements

- **E01-REQ-28 — Their flags take effect:** `airos-tui-simulator` shall apply `--discovery`, `--announce` and `--announce-every` as the Python simulator does.
- **E01-REQ-34 — Discovery:** WHEN started with `--discovery PORT`, `airos-tui-simulator` shall answer Ubiquiti discovery queries on 127.0.0.1:PORT with the Python simulator's reply.
- **E01-REQ-34.1 — Only v1 queries:** IF a datagram is not a v1 query (`01 00 …`), THEN `airos-tui-simulator` shall not answer it.
- **E01-REQ-34.4 — Discovery off:** IF the device's `discovery.status` is not `enabled`, THEN `airos-tui-simulator` shall not answer a v1 query.
- **E01-REQ-34.2 — Any address:** The discovery responder shall start on any address and port it is given, for story 12's `serve_discovery`.
- **E01-REQ-35 — Announcements:** WHEN started with `--announce IFACE`, `airos-tui-simulator` shall send `sim-frames`' CDP and LLDP frames through a `pnet_datalink` channel on IFACE.
- **E01-REQ-35.1 — Period:** `airos-tui-simulator` shall send its announcements every `--announce-every` seconds.
- **E01-REQ-35.2 — As configured:** `airos-tui-simulator` shall send CDP and LLDP only while the device's configuration enables each, as the Python simulator does.
- **E01-REQ-35.3 — Not while restarting:** WHILE the device restarts, `airos-tui-simulator` shall send no announcement.
- **E01-REQ-35.4 — LLDP on airOS 8:** `airos-tui-simulator` shall send LLDP only for an airOS 8 device.
- **E01-REQ-35.5 (INV-3) — In a namespace:** The tests shall run `--announce` only inside a network namespace.
- **E01-REQ-36 — No privilege:** IF `--announce` lacks root or `CAP_NET_RAW`, THEN `airos-tui-simulator` shall exit with code 2 and C1's message, translated.
- **E01-REQ-37 — Datagrams journaled:** WHEN started with `--journal FILE`, `airos-tui-simulator` shall write one C2 `udp` line per datagram that the responder receives.
- **E01-REQ-37.1 — Unanswered datagrams:** `airos-tui-simulator` shall journal `answered: false` for a datagram it does not answer.
- **E01-REQ-34.3 — Every scenario:** WHEN `AIROS_SIM=rust`, every e2e scenario shall pass.

## Invariants & Boundaries

- Binding invariants: `INV-3` (frames only inside a network namespace in tests), `INV-7` (no `unsafe` in the project's code), `INV-9` (the translated `--announce` error).
- Must not change: the HTTP paths of stories 6 to 9.
- Out: receiving CDP and LLDP, which E02 decides (AD-30); the library simulator at 10.77.0.5 of `test_neighbors_netns.py`, which stays Python-only (story 12).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-28, E01-REQ-34, E01-REQ-37 | `--discovery 10001 --journal FILE`, a v1 query | The Python simulator's reply; one `udp` line, `answered: true` | `cargo test` |
| E01-REQ-34.1, E01-REQ-37.1 | A datagram `02 00` | No reply; one `udp` line, `answered: false` | `cargo test` |
| E01-REQ-34.4, E01-REQ-37.1 | `discovery.status=disabled`, a v1 query | No reply; one `udp` line, `answered: false` | `cargo test` |
| E01-REQ-34.2 | The responder started on 127.0.0.170:10002 | It answers there | `cargo test` |
| E01-REQ-28, E01-REQ-35, E01-REQ-35.2, E01-REQ-35.5 | Inside `unshare -rn` with a veth pair: `--announce` on airOS 8, then `discovery.cdp.status=enabled` applied through its web | LLDP at once; CDP after the change | Python `airos-tui --discover` in the namespace |
| E01-REQ-28, E01-REQ-35.1 | `--announce-every 1` | One announcement per second | Packet count in the namespace |
| E01-REQ-35.3 | Apply a change, count during the restart | No announcement until it answers again | Packet count in the namespace |
| E01-REQ-35.4 | `--airos 6` with CDP enabled | CDP only, no LLDP | Packet count in the namespace |
| E01-REQ-36 | As a non-root user, outside any namespace: `--announce lo --lang es` | Exit 2 and the Spanish message | Shell |
| E01-REQ-34.3 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | Every e2e scenario passes | Battery |

Verify: with `AIROS_SIM=rust`, every e2e scenario passes; inside a network namespace, the Python `airos-tui --discover` finds `airos-tui-simulator` by Ubiquiti discovery and LLDP, and by CDP once `discovery.cdp.status=enabled` is applied; without privilege `--announce` exits 2 with C1's message; the journal holds one `udp` line per datagram.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-34 to E01-REQ-37)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Invariants and decisions (AD-30), Stack (pnet_datalink)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections simulator_cli (C1), journal (C2, udp entries)
- project rules — AGENTS.md, section Policy (the simulator in a network namespace)

## Notes

- Decision: 2026-12-13 — `unshare -rn` gives the namespace; the uConsole's own interfaces, `wlan0` and the default route stay untouched.
