---
type: epic
title: "Network"
parent: initiative-rust-port
covers: [E06, CAP-8]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: high
---

# Network

## Description

Network modes, management VLAN, LAN and DHCP, PPPoE, port forwarding, firewall, VLANs and bridges ([PRD, E06](../../prd-rust-port/prd-rust-port.md#e06-network)). It ports no unit: its flows and screens stand on units gated in E02, E03 and E05 ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

The maintainer changes the antenna's network, its management IP included, with test mode, and the program follows the antenna to its new address (UJ-2).

## OKRs

No key result of O1 moves here; INV-1 and the counter-metric "Nothing left out" check this epic. `bench.py` still measures Start, Memory, Live CPU and Size on its 0.x.

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6 over HTTP.
- **INV-2 — Done at the gate:** IF `rust-anything gate` has not passed on a unit, THEN the builder shall not mark that unit done.
- **INV-3 — No traffic to real devices:** IF the maintainer has not authorized it for the current task, THEN the agent shall not send traffic to a real device or network.
- **INV-4 — No secrets in files:**
  - Contributors and agents shall keep passwords, keys and other secrets out of the code, fixtures, documents and logs.
  - The Rust version shall create its backups, `debug.log` and `recent.json` readable only by their user.
- **INV-5 — Same data folder:** The Rust version shall read and write the files of `~/.local/share/airos-tui/` (or `$XDG_DATA_HOME/airos-tui/`) in the Python version's formats.
- **INV-6 — Nothing else to install:** The `airos-tui` executable shall run with no Python interpreter, `dialog` or `whiptail` on the host.
- **INV-7 — What the compiler checks:**
  - The released Rust code shall contain no `unsafe`.
  - The released Rust code shall pass `cargo clippy -- -D warnings`.
- **INV-8 — Nothing leaves the user's networks unasked:** IF the user has not asked for a firmware check, download or release notes, THEN the Rust version shall send nothing beyond the user's networks.
- **INV-9 — Two languages:** The Rust version shall show every user-facing text in the language the user chose, English or Spanish.

## Done when

- UJ-2 runs against the simulator with a change of the management IP, and the program follows the antenna to it.
- The journals of those runs by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Every other setting of this epic — network mode, management VLAN, LAN and DHCP, PPPoE, port forwarding, firewall, VLANs and bridges — runs against the simulator with matching journals.
- Its 0.x pre-release is on GitHub, with `bench.py` run on it.

## Boundaries

- Non-goal: porting units; any unit this epic needs is already gated.
- Touch point: `device-dhcp`, `device-firewall`, `device-advnet` and `device-radio` — consumed; owner: epic-wireless.
- Touch point: following the antenna when it moves — consumed; owner: epic-writing-with-test-mode.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants, Notes (E06 waits on E05)
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E06, Journeys (UJ-2)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Explicitly deferred decisions (AD-11, AD-12)

## Notes

- Open question: The spine sets no decision for this epic; E06's `arch-epic` covers its page flows and screens. Owner: E06's `arch-epic`; at this epic's start.
