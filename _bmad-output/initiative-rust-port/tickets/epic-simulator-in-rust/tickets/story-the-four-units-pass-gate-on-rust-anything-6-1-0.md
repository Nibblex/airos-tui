---
id: 16
type: story
title: "The four units pass gate on rust-anything 6.1.0"
parent: epic-simulator-in-rust
covers: [E01-REQ-19, E01-REQ-20, E01-REQ-67, E01-REQ-68, E01-REQ-69, E01-REQ-70]
okrs: []
invariants: [INV-2, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, rust/RULES.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/deferred-work.md, .github/workflows/tests.yml]
after: [15]
refined: true
hitl: true
risk: high
---

# The four units pass gate on rust-anything 6.1.0

## Description

The units and CI move to the released rust-anything 6.1.0, which carries both of our fixes. The patches go, and each unit is refreshed, recorded and gated again after the ones it depends on, so E02's units start on the tool that everyone can install. A person takes part: the maintainer approves the download and puts the uConsole on its charger.

## Requirements

- **E01-REQ-67 — Released tool:** The uConsole and CI shall install rust-anything from tag `v6.1.0` with no patch.
- **E01-REQ-67.1 — Checked source:** IF tag `v6.1.0` no longer points at the commit that the repository records, THEN the installation shall stop.
- **E01-REQ-67.2 — Patches retired:** The repository shall hold no patch for rust-anything.
- **E01-REQ-68 — Gated again:** Each of `core-i18n`, `sim-data`, `sim-cfgfile` and `sim-frames` shall pass `gate` of 6.1.0, recorded in `rust/audit.jsonl` (INV-2).
- **E01-REQ-68.1 — In order:** The builder shall gate a unit after every unit that it depends on.
- **E01-REQ-68.2 — The rule:** `rust/RULES.md` and the spine's conventions shall say that a change in a unit's port gates its dependents again.
- **E01-REQ-20 — Size without patches:** The `size` check of 6.1.0 shall leave out each gated dependency of a unit.
- **E01-REQ-19, E01-REQ-69 — CI on the release:** CI's `rust` job shall run `diff` on each unit, `app replay` and `map --check` with 6.1.0.
- **E01-REQ-69.1 — `struct.error`:** WHEN `sim-frames`' bindings are refreshed, `diff` shall match every one of its cases.
- **E01-REQ-70 — Names, not lines:** The hand-written comments of the four units shall name the Python function they mirror, not its line.
- **E01-REQ-70.2 — Stale comment:** The comment of `core-i18n`'s catalog that finding F13 names shall describe the catalog as it is.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-7` (what the compiler checks).
- Must not change: what each unit answers; the recorded inputs, except where 6.1.0 asks for another form; the Python code.
- Never: a check of `gate` loosened to pass; an upstream issue or pull request sent without the maintainer's yes.
- Out: porting new units; features that 6.1.0 adds and this epic does not need.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-67 | `rust-anything --version` on the uConsole and in CI's log | 6.1.0 | CLI, CI |
| E01-REQ-67.1, E01-REQ-67.2 | Another commit written in the installer; `git ls-files rust/patches` | It stops; nothing | Script, CLI |
| E01-REQ-68, E01-REQ-68.1 | `rust/audit.jsonl` | Four passing 6.1.0 gates, each after its dependencies' | Review |
| E01-REQ-20 | The `size` line of `sim-data`, `sim-cfgfile` and `sim-frames` | Each dependency named as gated | CLI |
| E01-REQ-19, E01-REQ-69 | A push | `rust` green on both architectures: every case of each unit, 402 of 402 on both simulators | CI |
| E01-REQ-69.1 | `refresh`, then `diff`, on `sim-frames` | Every case, the `struct.error` ones included | CLI |
| E01-REQ-68.2 | `rust/RULES.md` and the spine | The same rule in both | Review |
| E01-REQ-70, E01-REQ-70.2 | `grep` for `.py:` and a number in each unit's `src/port.rs`, `src/port/` and `tests/`; `catalog.rs` | Only the `Port of` lines that rust-anything writes; a true comment | CLI, review |

Verify: `rust-anything --version` prints 6.1.0 on the uConsole and in CI; `rust/audit.jsonl` has a passing 6.1.0 gate for each unit, in dependency order; CI's `rust` job is green on both architectures.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-19, E01-REQ-20, E01-REQ-67 to E01-REQ-70), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, section Findings (F13, F14, F24)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections AD-21, AD-32
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, section Consistency conventions
- deferred — _bmad-output/initiative-rust-port/deferred-work.md
- upstream — https://github.com/erkamyaman/rust-anything/blob/v6.1.0/CHANGELOG.md, section Upgrading from 5.x

## Notes

- Extra check for this high-risk story: story 14's random comparison and both batteries pass after the last gate, since every unit's bindings were generated again.
- 6.1.0's own notes ask, coming from 5.x, for a new replay and gate, refreshed Python bridges, and exceptions recorded again (`OSError` with its file names).
- `sim-frames`' wrapper has an `import struct` written by hand, which `refresh` drops; without it 20 of its cases fail on 5.3.1. Whether 6.1.0 needs it is found out here.
- 6.1.0 also flags writes to a module's dict (upstream #2375), and `sim_hash` writes `SIM_PASSWORDS`: if its gate asks for a decision, it is the maintainer's.
- Installing rust-anything compiles it in release mode, which is long on the uConsole.
- Decision: 2026-12-15 — a change of `core-i18n`'s `es.json` alone does not gate its dependents again; CI's `diff` covers it.
