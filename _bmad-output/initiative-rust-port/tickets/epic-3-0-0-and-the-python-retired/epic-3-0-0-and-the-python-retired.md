---
type: epic
title: "3.0.0 and the Python retired"
parent: initiative-rust-port
covers: [E09, CAP-2, CAP-12]
okrs: [OKR-1, OKR-2, OKR-3, OKR-4]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: [epic-wireless, epic-network, epic-services-and-system-settings, epic-maintenance]
refined: false
risk: medium
---

# 3.0.0 and the Python retired

## Description

airos-tui 3.0.0: the bindings removed from every unit (the `scaffold` end state), every crate published on crates.io in dependency order, the binaries on GitHub, and the last Python release on PyPI with its notice of the Rust version ([PRD, E09](../../prd-rust-port/prd-rust-port.md#e09-300-and-the-python-retired)). O1 is graded on 3.0.0 ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

A user of airos-tui 2.x moves to the Rust version with their recent devices and backups intact (UJ-4), and the maintainer grades O1 on 3.0.0.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 — Start | `airos-tui --version`, median of 20 runs | 593 ms (490 ms on 2026-11-16) | < 50 ms | < 20 ms | < 10 ms | `bench.py` on the uConsole, at each 0.x release and at 3.0.0 | — |
| OKR-2 — Memory | Peak resident memory (VmHWM) of the program's process in the session | 34 MB (31 MB once connected) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py` on the uConsole, at each release from E03 on | — |
| OKR-3 — Live CPU | Mean CPU of the program's process over each 60 s airView window (waveform, then waterfall), as a share of the Python version's; each window must meet the band | Waveform 14.7 %, waterfall 14.8 % of one core | ≤ 50 % of the Python's (about 7.4 % of one core) | ≤ 20 % of the Python's (about 2.9 %) | ≤ 10 % of the Python's (about 1.5 %) | `bench.py` on the uConsole, at each release from E03 on; the graphs (0.6 % today) are reported, not graded | — |
| OKR-4 — Size | The stripped aarch64 `airos-tui` binary (the simulator's binary not counted), against Python 3.10+, `dialog` and the 2.9 MB package | Python 3.10+, `dialog` and the package | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py`, at each release | — |

The counter-metrics are graded here too: the same refresh rate, nothing of 2.1.1 left out except HTTPS toward a web with no TLS that rustls speaks, and the time to the connection screen no slower than the Python's 600 ms.

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6.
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

- UJ-4 works: the notice in the last PyPI release leads to the binaries or `cargo install airos-tui`, which install `airos-tui` and `airos-tui-simulator` and read the same Data folder (INV-5).
- `emu6` and `emu8` pass against the Rust version.
- UJ-1 to UJ-5 run against `airos-tui-simulator` with request journals that match the Python version's (INV-1).
- Every unit is in the `scaffold` end state, no binary links libpython, and every crate has no `unsafe` and passes clippy with `-D warnings` (AD-3, INV-6, INV-7).
- The catalog test also fails on an entry that no code uses (AD-17).
- `bench.py` grades OKR-1 to OKR-4 and the counter-metrics on the released 3.0.0 aarch64 binary; below Passable, the maintainer decides per OQ-1.

## Boundaries

- Non-goal: Windows, macOS and new features toward the antennas (after v1).
- Non-goal: the Rust version on PyPI; PyPI keeps the last Python release.
- Touch point: PyPI — the last Python release with its notice; the maintainer publishes.
- Touch point: README.md — its install instructions point to 3.0.0 and drop PyPI; owner: this epic.
- Touch point: `tests/emu/` (`emu6`, `emu8`) — run against the Rust version, with no real device.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections OKRs, Capabilities, Invariants, Done when
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections OKRs, Epic map E09, Journeys (UJ-4), Deferred decisions and risks (OQ-1)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Explicitly deferred decisions (AD-3, AD-17, AD-20)

## Notes

- Decision: 2026-12-13 — When the Python is retired, the airView fingerprints of `sim-data` become fixtures, one file per architecture (E01's AD-26).
- Open question: OQ-1 — whether 3.0.0 is held when a key result of O1 is below Passable. Owner: the maintainer; at the 3.0.0 release.
- Decision: 2026-12-17 — 3.0.0 is the first version on crates.io: the 0.x go to GitHub only (spine AD-20, E02's AD-45). The name `airos-tui` was free there that day, and the maintainer accepted the risk that somebody takes it first.
- Open question: Removing the bindings, whether the units are joined into fewer crates, which crates go to crates.io with which names and in which order, and the last PyPI release's notice. Owner: E09's `arch-epic`; at this epic's start.
