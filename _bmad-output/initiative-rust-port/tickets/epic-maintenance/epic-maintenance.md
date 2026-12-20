---
type: epic
title: "Maintenance"
parent: initiative-rust-port
covers: [E08, CAP-10, CAP-11]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: high
---

# Maintenance

## Description

Firmware update, with the firmware also downloaded on the uConsole; the antenna's backups; reboot; reset; the support file; and first setup, both of an airOS 8.7.x just reset and of airOS 6.3's first login ([PRD, E08](../../prd-rust-port/prd-rust-port.md#e08-maintenance)). It adds the Ubiquiti client and the firmware download to `airos-tui-io`, and ports no unit ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

The maintainer readies a freshly reset antenna for installation, even without internet at the site (UJ-3).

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

- UJ-3 runs against the simulator with `--first-setup` and `--fw-update`.
- The journals of those runs by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Every other action of this epic — reboot, reset, the support file, the antenna's backups, airOS 6.3's first login, and airos-tui's and airOS 6's backups loaded as Pending changes — runs against the simulator with matching journals.
- The program reaches Ubiquiti only when the user starts a firmware check, download or release notes, and there checks the chain against `webpki-roots` and the host name (INV-8, AD-13, AD-14).
- Backups and downloaded firmware land in the Data folder in the Python's formats, the backups with mode 0600 (INV-4, INV-5).
- Its 0.x pre-release is on GitHub, with `bench.py` run on it.

## Boundaries

- Non-goal: pinning each antenna's certificate (after v1).
- Touch point: Ubiquiti's update server and downloads — reached only when the user asks (INV-8); the tests do not reach it (INV-3).
- Touch point: Pending changes, safe write, Test mode and following the antenna (its backup plan included) — consumed; owner: epic-writing-with-test-mode. This epic loads backups into Pending changes.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E08, Journeys (UJ-3)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Explicitly deferred decisions (AD-13, AD-14)

## Notes

- From the UX system: what the antenna says [just after connecting](../../ux-system-rust-port/EXPERIENCE.md#just-connected) about a backup or a firmware waiting gets its buttons here, and so does the emergency notice (`emergency_notice`, `airos_tui/screens/system.py`), which no ticket named. The daily check for a firmware is here too (`firmware_startup`, `airos_tui/screens/firmware.py`).
- Open question: Proxy variables (`HTTPS_PROXY`) toward Ubiquiti, which the Python's `urllib` honors. Owner: E08's `arch-epic`; at the firmware download.
