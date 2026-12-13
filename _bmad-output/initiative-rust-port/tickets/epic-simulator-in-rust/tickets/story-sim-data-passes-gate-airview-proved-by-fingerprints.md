---
id: 4
type: story
title: "sim-data passes gate, airView proved by fingerprints"
parent: epic-simulator-in-rust
covers: [E01-REQ-06, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-25, E01-REQ-26]
okrs: []
invariants: [INV-2, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, airos_simulator/data.py]
after: [3]
refined: true
hitl: false
risk: medium
---

# sim-data passes gate, airView proved by fingerprints

## Description

`sim-data`, the first unit on top of a gated unit (`core-i18n`), passes gate with the simulator's helpers, CPython's `Random` and the tables, and `airview_payload` matches the Python's by sha256 fingerprints (AD-25, AD-26). Its helpers and JSON writer serve stories 5 onward.

## Requirements

- **E01-REQ-20.1 — Bridged with airView kept:** The builder shall bridge `airos_simulator/data.py` as `airos-tui-sim-data` into `rust/units/sim-data/`, end state `scaffold`, with `--keep "airview_payload: 190 KB per case; proved by fingerprints and app replay"`.
- **E01-REQ-20.2 — Non-ASCII recorded:** The recording shall include non-ASCII inputs for every export that takes text, with `--messages` (AD-5, AD-9).
- **E01-REQ-20 — Gate:** `rust-anything gate` shall pass on `sim-data`, recorded in `rust/audit.jsonl`, before the builder marks this story done.
- **E01-REQ-06 — First unit on a gated unit:** `sim-data`'s `size` check shall name `core-i18n` as gated and leave its files out.
- **E01-REQ-06.1 — Dependency without bindings:** `sim-data` shall take `core-i18n` as a path dependency with `default-features = false` (AD-3).
- **E01-REQ-21 — Size budget:** IF `sim-data`'s port exceeds its `size` budget of 1,427 lines, THEN the builder shall stop and ask the maintainer for a `[[size]]` decision.
- **E01-REQ-20.3 — Helpers:** `src/port/py.rs` shall hold `py_type`, `py_str`, `py_repr`, `py_int`, the `str.isspace` test and a JSON writer with `json.dumps`' defaults (C7).
- **E01-REQ-20.5 — Python's `int()`:** `py_int` shall read a text as Python's `int()` does, Unicode digits included.
- **E01-REQ-20.6 — CPython's `Random`:** `src/port/pyrandom.rs` shall give, for a seed, the same `random()`, `getrandbits()` and `gauss()` values as CPython's `random.Random`.
- **E01-REQ-20.7 — Tables:** `src/port/tables.rs` shall hold `MAC`, `BOARD`, `COMMON_CFG`, `COUNTRIES` and the templates with the Python's values and order.
- **E01-REQ-20.8 — Parameters:** Each port shall keep the bridge's parameter types, and answer a value of the wrong shape as the original does (AD-24).
- **E01-REQ-25 — airView fingerprints:** A test in `rust/units/sim-data/tests/` shall compare, for about 60 frame, frequency and width combinations, the sha256 of both `airview_payload`s.
- **E01-REQ-25.1 — How the payload is written:** The fingerprint test shall hash each payload written as `json.dumps(payload, separators=(",", ":"))` writes it.
- **E01-REQ-25.2 — Where the Python's comes from:** The fingerprint test shall run `python3 -I` on the repository's `airos_simulator`, never on a stored file.
- **E01-REQ-25.3 — Which combinations:** The combinations shall cover the frequencies and widths that the simulator serves.
- **E01-REQ-26 — No Python, no pass:** IF `python3` is missing, THEN the fingerprint test shall fail.
- **E01-REQ-19 — Diff in CI:** CI's `rust` job shall run `rust-anything diff` on `sim-data`, and its `cargo test` the fingerprint test on both architectures.
- **E01-REQ-20.9 (INV-7) — Lints:** CI's `rust` job shall run the spine's Lints convention on `sim-data`.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-7` (what the compiler checks).
- Must not change: `airos_simulator/data.py`; `core-i18n`, except through its own story and gate.
- Must not change: `src/port.rs` holds only the recorded exports; the helpers, `Random`, the tables and `airview.rs` live under `src/port/` (AD-24).
- Out: `enable` and `shadow` (AD-23).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-20, E01-REQ-20.1, E01-REQ-20.2 | `rust-anything gate` on `sim-data` | Passes; `rust/audit.jsonl` holds the result | Gate |
| E01-REQ-06, E01-REQ-06.1, E01-REQ-21 | Gate's `size` check | `core-i18n` named gated; the port within its budget | Gate output |
| E01-REQ-20.6 | Seeds 0, 7 and 2^40; 1,000 draws of each function | Equal to CPython's | `cargo test` against `python3 -I` |
| E01-REQ-20.5 | `py_int("٣")`, `py_int(" 12 ")`, `py_int("1_0")`, `py_int("x")` | 3, 12, 10, the original's `ValueError` text | Recorded cases or `cargo test` |
| E01-REQ-25 to E01-REQ-25.3 | About 60 combinations | Every sha256 equal | `cargo test` |
| E01-REQ-26 | `PATH` without `python3` | The fingerprint test fails | `cargo test` |
| E01-REQ-19 | A push | `diff` on `sim-data` and the fingerprint test green on both architectures | CI |
| E01-REQ-20.9 | `cargo clippy --manifest-path rust/units/sim-data/Cargo.toml --all-targets -- -D warnings` | Passes | Shell, and CI |

Verify: `rust-anything gate` passes on `sim-data` with `core-i18n` named gated in its `size` check, and its fingerprint test matches about 60 airView payloads against `python3 -I`.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-06, E01-REQ-19 to E01-REQ-21, E01-REQ-25, E01-REQ-26)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Context and inherited spine (the `size` budget, airView's recording size), Story seam contracts (C7), Invariants and decisions (AD-24, AD-25, AD-26)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Invariants and decisions (AD-3, AD-4, AD-9), Consistency conventions

## Notes

- Decision: 2026-12-13 — `py_repr` of a text calls `core-i18n`'s `repr.rs` rather than a copy (spine AD-4, amended in 1.1.0); review checks it, as no test can.
- Decision: 2026-12-13 — `airview_payload` uses `libm::erf` and the standard library's `sin`, `cos`, `ln` and `sqrt`; a static musl build may differ in the last bit, and no test checks it (AD-26).
