---
type: epic
title: "Wireless"
parent: initiative-rust-port
covers: [E05, CAP-7]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: medium
---

# Wireless

## Description

The Wireless section: mode, SSID, country, frequency, power, security, MAC ACL and the radio on or off, on airOS 8 and on airOS 6 over HTTP ([PRD, E05](../../prd-rust-port/prd-rust-port.md#e05-wireless)). It gates `device-firewall`, `device-dhcp`, `device-advnet` and `device-radio`: the radio row imports them ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

The maintainer changes the frequency and the power of an antenna with test mode, on airOS 8 and on airOS 6 over HTTP (UJ-2).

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

- UJ-2 runs against the simulator with a change of frequency and of power, on airOS 8 and on airOS 6 over HTTP.
- The journals of those runs by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Every other setting of the Wireless section — mode, SSID, country, security, MAC ACL and the radio on or off — runs against the simulator with matching journals.
- Choosing an access point of the site survey, with "Select" or "Lock to AP", prepares its settings as Pending changes, and runs against the simulator with matching journals.
- `device-firewall`, `device-dhcp`, `device-advnet` and `device-radio` pass `rust-anything gate` (INV-2).
- Its 0.x pre-release is on GitHub, with `bench.py` run on it.

## Boundaries

- Non-goal: the Network page's LAN and DHCP, port forwarding, firewall, VLANs and bridges, which use this epic's units (E06).
- Touch point: `device-dhcp`, `device-firewall`, `device-advnet` and `device-radio` — gated here, consumed by epic-network.
- Touch point: Pending changes, safe write and Test mode in flows, and their screens — consumed; owner: epic-writing-with-test-mode.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E05, Journeys (UJ-2)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Explicitly deferred decisions (AD-11, AD-12)
- wiki — .wiki/pages/conceptos/apagar-radio.md

## Notes

- Decision: 2026-12-20 (the maintainer) — This epic owns choosing an access point of the site survey (`_survey_use`, `airos_tui/screens/tools.py`), as it prepares the settings of the Wireless page. No ticket had it, and E03, which builds the list, only reads.
- Open question: The spine sets no decision for this epic; E05's `arch-epic` covers its page flows and screens. Owner: E05's `arch-epic`; at this epic's start.
- From E02: its four modules have no `__all__` yet. Each needs one before its `bridge`, which drops a `_name` with no message, and its `_names` in this epic's `contract.yaml` (E02's AD-37).
