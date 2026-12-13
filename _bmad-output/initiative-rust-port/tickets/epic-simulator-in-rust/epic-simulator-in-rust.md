---
type: epic
title: "Simulator in Rust"
parent: initiative-rust-port
covers: [E01, CAP-1]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: high
---

# Simulator in Rust

## Description

The simulator that every test runs against becomes `airos-tui-simulator` in Rust, for airOS 8 and airOS 6, proved against the Python simulator ([PRD, E01](../../prd-rust-port/prd-rust-port.md#e01-simulator-in-rust)). The epic also opens the Rust workspace: the port rules in `rust/RULES.md`, the CI jobs, and the first unit, `core-i18n`, which holds the one message catalog of both binaries. Its units are `core-i18n`, `sim-cfgfile`, `sim-frames`, `sim-data` and any simulator module that this epic makes a unit. `airos-tui-sim` holds the native server, and the `airos-tui` package builds the `airos-tui-simulator` binary ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

Anyone trying the program (UJ-5), and every later epic's tests, run `airos-tui-simulator` without Python, and it answers as the Python simulator does.

## OKRs

No key result of O1 moves here. The simulator is the bench on which `bench.py` measures Memory and Live CPU from E03 on.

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

- `__version__` lives in `airos_tui/core/version.py`, `airos_tui/__init__.py` re-exports it, `pyproject.toml` and AGENTS.md's release line point to it, and `analyze` runs again with AGENTS.md's excludes (AD-7).
- `core-i18n`, `sim-cfgfile`, `sim-frames`, `sim-data` and every simulator module that this epic makes a unit pass `rust-anything gate` against the Python version (INV-2).
- `airos-tui-simulator`, built from the `airos-tui` package with its `simulator` feature, answers `app replay` of an `app record --http` of the Python simulator at 100 %, and writes the request journal with `--journal` (AD-6, AD-12, AD-19).
- The Python suites pass against the Rust simulator.
- CI runs `cargo fmt --check`, clippy with `-D warnings` on the workspace and on every unit, `cargo test` and the rust-anything checks that this epic chooses; `rust/RULES.md` holds the spine's conventions (INV-7).
- The Rust catalog test fails on a msgid that the code uses with no Spanish entry (AD-17, INV-9).

## Boundaries

- Non-goal: the `airos-tui` binary's own command line, `--version` and `--discover` (E02).
- Non-goal: the `core/` units other than `core-i18n`, and every `device/` unit (E02, E03, E05).
- Non-goal: a front door, `app wire` or `app lift` for the simulator (AD-6).
- The simulator's `server.py` and `cli.py` become native code in `airos-tui-sim`; its `i18n.py` is no unit, and the simulator calls `airos-tui-core-i18n` (AD-1, AD-19).
- Touch point: `airos_tui/__init__.py`, `pyproject.toml` and AGENTS.md — AD-7's move of `__version__`; owner: this epic.
- Touch point: `airos_tui/locales/es.json` — seeds the catalog that `core-i18n` embeds (AD-17); owner: this epic.
- Touch point: `airos_simulator/` — the Python simulator stays the reference for gate and `app record --http` until E09.
- Touch point: `.github/workflows/tests.yml` — gets the Rust CI jobs; owner: this epic.
- Touch point: `airos-tui-simulator`, its `--journal`, the workspace and `rust/RULES.md` — consumed by every later epic, first epic-binary-and-discovery.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Epic map, E01
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-1 to AD-9, AD-12, AD-16, AD-17, AD-19)
- project rules — AGENTS.md

## Notes

- Decision: 2026-12-13 — E01's `arch-epic` (Winston) comes before this epic is sliced into stories: it defines the epic's three contracts and settles first the unit on top of another unit, the `size` budget, `--sandbox` on the uConsole and when to use `enable`.
- Decision: 2026-12-13 — The first change of this epic moves `__version__` to `airos_tui/core/version.py`, before any `bridge` and before `analyze` runs again (AD-7).
- Open question: A unit on top of another gated unit — does it record, diff and gate with the dependency's `default-features = false` (AD-3)? Among this epic's candidates, only the simulator's `device.py`, `web8.py` and `web6.py` import other simulator units; if all three stay native, the first case is E02's `core-debuglog` or `core-validation`. Owner: E01's `arch-epic`; settle first.
- Open question: The `size` budget (AD-4) — gate allows 3 times the Python module's lines plus 50, about 1,427 for `sim-data`; IF a port with its helpers exceeds it, THEN the builder stops and the maintainer decides a `[[size]]` decision. Owner: the maintainer; settle at `sim-data`'s first gate.
- Open question: `record --sandbox` on the uConsole (AD-8) — rust-anything has tested it only on macOS; IF it fails here, THEN `record` and `fuzz` of `client`, `discovery`, `firmware` and `debuglog` run inside `unshare -rn`. Owner: E01's `arch-epic`; settle first, before E02 records those units.
- Open question: When a gated unit uses `shadow` or stays enabled in the Python; `enable` edits Python files. Owner: the maintainer; settle first, at the first gated unit.
- Open question: How the Python suites run against the Rust simulator — `enable`, and an environment variable that names the binary for the suites that start it as a process; 22 suites run the simulator in-process and read its device state. Owner: E01's `arch-epic`; before this epic's done-when.
- Open question: Whether the simulator's `device.py`, `web8.py` and `web6.py` are units or native code. Owner: E01's `arch-epic`; before the first simulator unit.
- Open question: The simulator's command line, with `--journal` and a deterministic mode (seeded sessions and data); the journal's line format (AD-12's minimum fields); and multi-request cases for `app record --http` (Contract index). Owner: E01's `arch-epic`; before the first `app record --http`.
- Open question: How msgid literals and the embedded `es.json` pass gate's `literals` and `size` checks. Owner: E01's `arch-epic`; at `core-i18n`'s first gate.
- Open question: The CI jobs for rust-anything (`map --check`, gates). Owner: E01's `arch-epic`; at the first Rust commit.
- Open question: Packet sockets for CDP and LLDP, to send and to receive — nix's safe API or `pnet_datalink`; the choice binds E02. Owner: E01's `arch-epic`; when the simulator's announcements are ported.
- Open question: Local time and time zones — std only or a date crate; the choice binds E02. Owner: E01's `arch-epic`; at the first local timestamp.
- Assumption: "The Python suites" in the done-when includes the e2e scenarios of `tests/run.py --e2e`.
