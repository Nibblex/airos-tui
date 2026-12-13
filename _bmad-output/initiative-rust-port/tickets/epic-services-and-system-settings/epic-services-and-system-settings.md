---
type: epic
title: "Services and System settings"
parent: initiative-rust-port
covers: [E07, CAP-9]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: medium
---

# Services and System settings

## Description

The Services page, UISP, and the System page's device, date, accounts and location ([PRD, E07](../../prd-rust-port/prd-rust-port.md#e07-services-and-system-settings)). It ports no unit: its flows and screens stand on `device-services` and `device-system`, gated in E03 ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

The maintainer changes the antenna's services and system settings, each applied as its web applies it.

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

- Each setting is applied with test mode against the simulator, or at once where its web saves at once.
- The journals of those runs by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Its 0.x pre-release is on GitHub, with `bench.py` run on it.

## Boundaries

- Non-goal: the System page's Device Maintenance — firmware, backups, reboot, reset and the support file (E08).
- Touch point: `device-services` and `device-system` — consumed; owner: epic-read-only-connection.
- Touch point: Pending changes, safe write and Test mode in flows, and their screens — consumed; owner: epic-writing-with-test-mode.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Epic map E07
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Explicitly deferred decisions (AD-11, AD-12)

## Notes

- Open question: The spine sets no decision for this epic; E07's `arch-epic` covers its page flows and screens. Owner: E07's `arch-epic`; at this epic's start.
