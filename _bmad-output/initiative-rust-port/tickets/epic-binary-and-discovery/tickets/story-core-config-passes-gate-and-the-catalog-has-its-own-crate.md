---
id: 1
type: story
title: "core-config passes gate and the catalog has its own crate"
parent: epic-binary-and-discovery
covers: [E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18]
invariants: [INV-2, INV-3, INV-4, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/core/config.py, tests/_common.py, .github/workflows/tests.yml, AGENTS.md]
after: ['1.16', '1.18']
refined: true
hitl: true
risk: high
---

# core-config passes gate and the catalog has its own crate

## Description

`core-config`, the unit that every other one of the program stands on, passes gate, and `Config` is compared with the Python where gate does not look. It lays the ground that stories 2 to 4 build on: a target folder per unit, the catalog in a crate of its own, and `__all__` in the seven modules. A person takes part: the maintainer confirms the `[[size]]` decision of `core-config` at its first gate.

## Requirements

- **E02-REQ-01 — Own target folder:** `rust/unit.sh UNIT COMMAND…` shall run `build`, `diff` and `gate` with `CARGO_TARGET_DIR` set to that unit's own `target/`.
- **E02-REQ-02 — First failure:** IF a command of `rust/unit.sh` fails, THEN the script shall exit with an error before the next command.
- **E02-REQ-03 — CI's builds:** CI's `rust` job shall build and diff every unit through `rust/unit.sh`.
- **E02-REQ-03.1 — Room on the runner:** CI's `rust` job shall keep the target folder of one unit at a time, tests included.
- **E02-REQ-04 — One catalog:** `airos-tui-catalog` shall hold the only `es.json` under `rust/`.
- **E02-REQ-04.1 — Who takes it:** Only `airos-tui` and `airos-tui-sim` shall depend on `airos-tui-catalog`.
- **E02-REQ-04.2 — Who reads it follows:** `rust/airos-tui/tests/catalog.rs` and the goldens' `capture.py` shall read the `es.json` of `airos-tui-catalog`.
- **E02-REQ-05 — Installed, not embedded:** `airos-tui-core-i18n` shall translate only with the catalog that its `install` was given.
- **E02-REQ-05.1 — A broken catalog:** IF no catalog is in place and the text given does not parse, THEN `install` shall return false.
- **E02-REQ-06 — No catalog:** IF no catalog is installed, THEN `tr` shall return the English msgid.
- **E02-REQ-07 — Simulator's texts:** `airos-tui-simulator` shall keep every text that it shows today, in English and in Spanish.
- **E02-REQ-08 — Public names:** Each of the seven Python modules shall list in `__all__` its public names and those that C15 gives it.
- **E02-REQ-08.1 — The suites' names:** `tests/_common.py` shall leave `__all__` out of the names that it gathers from each module.
- **E02-REQ-08.2 — A name forgotten:** IF a module's `__all__` lacks a public name or one that C15 gives it, THEN the battery shall fail.
- **E02-REQ-09 — Rules for the next units:** `rust/RULES.md` shall hold the rules of AD-33, AD-35, AD-36 and AD-37.
- **E02-REQ-09.1 — Gated again:** `rust/RULES.md` shall say that a change of `es.json` gates no unit.
- **E02-REQ-09.2 — For whoever builds:** AGENTS.md shall say that units are built, compared and gated through `rust/unit.sh`.
- **E02-REQ-09.3 — Texts of the Rust alone:** AGENTS.md shall say that a text that only the Rust uses goes only in `airos-tui-catalog`'s `es.json`.
- **E02-REQ-10 — Gated units:** `core-i18n`, `sim-data`, `sim-cfgfile`, `sim-frames` and `core-config` shall pass gate in that order, recorded in `rust/audit.jsonl` (INV-2).
- **E02-REQ-11 — One signed size:** `core-config` shall pass gate's `size` with a `[[size]]` decision of `max = 4` in `rust/obligations-decisions.toml`.
- **E02-REQ-11.1 — Not without the maintainer:** IF the maintainer has not confirmed that decision, THEN the builder shall not mark this story done.
- **E02-REQ-11.2 — Its reason:** `rust/DECISIONS.md` shall hold the decision as `ADR-001`, with the lines that gate counted.
- **E02-REQ-12 — Over 1,002 lines:** IF `core-config`'s port exceeds 1,002 lines, THEN the builder shall stop and ask the maintainer.
- **E02-REQ-13 — Configurations recorded:** The recording of `core-config` shall hold every configuration as a plain `dict` from a `domain`.
- **E02-REQ-13.1 — From the recording to a `Config`:** `core-config` shall give the later units `Config::from_value`, which makes a `Config` of that `dict`.
- **E02-REQ-14 — What the bridge drops:** The plan shall list every function and class of `core/config.py` that `bridge` left out.
- **E02-REQ-15 — `Config` compared:** A live test shall compare `Config` with the Python's on both flavors: parsing, `repeated`, `text`, `diff`, `set` and `delete`.
- **E02-REQ-15.1 — The other two compared:** A live test shall compare `find` and `merge` with the Python's `_find` and `_merge`.
- **E02-REQ-15.2 — The helpers compared:** Each helper of `core-config` that reproduces Python shall have a test that compares it with CPython.
- **E02-REQ-16 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.
- **E02-REQ-18 — No I/O in a unit:** `core-config` shall give the Data folder's path without opening or creating anything.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (made-up values in the recordings), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: what any Python function answers; the answers and the journal of the simulator; the recorded cases of E01's four units.
- Never: another check of gate loosened; a value of `core-config`'s `[[size]]` other than 4.
- Out: a JSON writer in `core-config` (AD-34); `__all__` in `core/i18n.py` and in the simulator's modules; any change on `main`.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-01 | `core-i18n`, `sim-data` and `core-i18n` again, each built and compared through `rust/unit.sh`, the folders already full | All pass, and each module is in its own unit's `target/` | CLI |
| E02-REQ-02 | `rust/unit.sh` with a first command that fails | An error, and the second command never starts | CLI |
| E02-REQ-03, E02-REQ-03.1 | A push | The `rust` job is green on both architectures, and its log shows one unit's `target/` at a time | CI |
| E02-REQ-04, E02-REQ-04.1, E02-REQ-04.2 | `git ls-files 'rust/*es.json'`; the crates that depend on `airos-tui-catalog` | One file; `airos-tui` and `airos-tui-sim` only; the catalog test and `capture.py --check` pass | CLI, `cargo test` |
| E02-REQ-05, E02-REQ-05.1, E02-REQ-06 | `set_language("es")` and a msgid with Spanish, before and after `install`; `install("{")` first | The msgid, then the Spanish; false | `cargo test` |
| E02-REQ-07 | The command line's goldens in both languages; CI's 200 devices with the binary of before and the new one, `--journals` | No expected value changed; the same journals | `cargo test`, `tests/compare_sims.py` |
| E02-REQ-08.1 | Both batteries with `--e2e` | The checks of before, by name, all OK | Battery |
| E02-REQ-08, E02-REQ-08.2 | The seven modules, and a copy of one whose `__all__` lacks a name | It passes; it fails | Battery |
| E02-REQ-09, E02-REQ-09.1, E02-REQ-09.2, E02-REQ-09.3 | `rust/RULES.md`, AGENTS.md | The four rules, "Gated again" corrected, `rust/unit.sh` and the Rust's own texts | Review |
| E02-REQ-10 | `rust/audit.jsonl` | Five gates of 6.1.0 passed, each after its dependencies' | Review |
| E02-REQ-11, E02-REQ-11.1, E02-REQ-11.2 | `core-config`'s gate without the decision, then with the one that the maintainer confirms | `size` alone fails; then every check passes | Gate, the maintainer |
| E02-REQ-12 | The `size` line of that gate | 1,002 lines or fewer | Gate |
| E02-REQ-13, E02-REQ-13.1 | `core-config`'s recorded inputs, each made into a `Config` | No `$object` in them; the Python's keys and values, in order | Live test |
| E02-REQ-14 | The module's functions beside `rust-anything.json` | Exports plus the plan's list make the whole module | Review |
| E02-REQ-15 | `a=1`, `b=2`, `a=3` as airOS 8 and as airOS 6 | `a` is `3`, then `1`; `repeated` has `a`; all as the Python's | Live test |
| E02-REQ-15.1, E02-REQ-15.2 | Made-up configurations; numbers and texts with odd whitespace, signs and non-ASCII digits | The Python's answers | Live test |
| E02-REQ-16 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E02-REQ-18 | The path with `XDG_DATA_HOME` set, empty and unset | The Python's `DATA_DIR`, and no folder created | Live test |

Verify: `rust-anything gate` passes on `core-config` after the maintainer's yes, and on E01's four units again; `airos-tui-simulator --help --lang es` is in Spanish as before; both batteries and CI's `rust` job are green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-01 to E02-REQ-16, E02-REQ-18), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Codebase grounding, AD-33, AD-34, AD-35, AD-36, AD-37
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections catalog (C13), discovery_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-4, Consistency conventions
- project rules — AGENTS.md; rust/RULES.md

## Notes

- Extra check for this high-risk story: a fault planted in how a copy of `Config` reads a repeated key passes gate and fails the live test. It shows that the live test sees what gate does not.
- The maintainer's step: at `core-config`'s first gate, read what `size` counted and confirm the entry of `rust/obligations-decisions.toml`, which rust-anything reserves for a person. They accepted the 4 times (1,002 lines) on 2026-12-17.
- The design measured a draft: 856 lines, and 1,627 of 1,627 cases. That clone was not kept. The later units need about 90 lines more of helpers.
- `js_to_fixed` with a generated `digits` takes 10 s a case: its values go in the `domain` (AD-36).
- A target folder takes 0.5 to 1.1 GB. On 2026-12-17 the uConsole had 61 GB free, and its shared cache held 2.3 GB that `rust/unit.sh` no longer uses.
