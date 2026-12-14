---
id: 5
type: story
title: "sim-cfgfile and sim-frames pass gate on top of sim-data"
parent: epic-simulator-in-rust
covers: [E01-REQ-06, E01-REQ-19, E01-REQ-20, E01-REQ-21]
okrs: []
invariants: [INV-2, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, airos_simulator/cfgfile.py, airos_simulator/frames.py]
after: [4]
refined: true
hitl: false
risk: medium
---

# sim-cfgfile and sim-frames pass gate on top of sim-data

## Description

`sim-cfgfile` and `sim-frames` pass gate on top of `sim-data`, a second proof of story 2's `size` patch (AD-21, AD-25). `SIM_PASSWORDS` serves story 12's shared password file, and the frames serve story 10's announcements.

## Requirements

- **E01-REQ-20.1 — Bridged:** The builder shall bridge `airos_simulator/cfgfile.py` as `airos-tui-sim-cfgfile` and `airos_simulator/frames.py` as `airos-tui-sim-frames`, end state `scaffold`, recording with `--messages`.
- **E01-REQ-20.2 — Non-ASCII recorded:** The recordings shall include non-ASCII inputs for every export that takes text (AD-9).
- **E01-REQ-20 — Gate:** `rust-anything gate` shall pass on `sim-cfgfile` and on `sim-frames`, recorded in `rust/audit.jsonl`, before the builder marks this story done.
- **E01-REQ-06 — `sim-data` left out:** Each unit's `size` check shall name `sim-data` as gated and leave its files out.
- **E01-REQ-06.1 — Dependency without bindings:** Each unit shall take `sim-data` as a path dependency with `default-features = false`.
- **E01-REQ-20.4 — `SIM_PASSWORDS`:** `sim-cfgfile`'s port shall keep `SIM_PASSWORDS` as a static map that `sim_hash` fills as the Python's does.
- **E01-REQ-20.5 — `sim-cfgfile`'s exports:** `sim-cfgfile` shall export `parse_cfg`, `cfg_text` and `sim_hash` (C7).
- **E01-REQ-20.6 — `sim-frames`' exports:** `sim-frames` shall export `cdp_frame` and `lldp_frame` (C7).
- **E01-REQ-21 — Size budget:** IF either port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer for a `[[size]]` decision.
- **E01-REQ-19 — Diff in CI:** CI's `rust` job shall run `rust-anything diff` on `sim-cfgfile` and `sim-frames`.
- **E01-REQ-20.7 (INV-7) — Lints:** CI's `rust` job shall run the spine's Lints convention on `sim-cfgfile` and `sim-frames`.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-7` (what the compiler checks).
- Must not change: `airos_simulator/cfgfile.py`, `airos_simulator/frames.py`, and the Python simulator's own `SIM_PASSWORDS`.
- Must not change: `src/port.rs` holds only the recorded exports; `SIM_PASSWORDS` and other native code live under `src/port/` (AD-24).
- Out: `enable` and `shadow`: with `sim-cfgfile` enabled, the Python simulator lost a password while gate passed (AD-23).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-20, E01-REQ-20.1, E01-REQ-20.2 | `rust-anything gate` on each unit | Both pass; `rust/audit.jsonl` holds both results | Gate |
| E01-REQ-06, E01-REQ-06.1, E01-REQ-21 | Gate's `size` check on each | `sim-data` named gated; each port within its budget | Gate output |
| E01-REQ-20.4 | `sim_hash` of two passwords, then a lookup of each hash | Both passwords, as the Python's registry gives them | `cargo test` |
| E01-REQ-20.6 | `cdp_frame` and `lldp_frame` with the arguments that `Device.announcements()` passes | Bytes equal to the Python's | Recorded cases |
| E01-REQ-19 | A push | `diff` on both units green | CI |
| E01-REQ-20.7 | `cargo clippy --manifest-path rust/units/<unit>/Cargo.toml --all-targets -- -D warnings` on each | Passes | Shell, and CI |

Verify: `rust-anything gate` passes on `sim-cfgfile` and `sim-frames`, and their `size` check names `sim-data` as gated.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-06, E01-REQ-19 to E01-REQ-21)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Context and inherited spine (`enable`, a unit on top of a gated unit), Story seam contracts (C7), Invariants and decisions (AD-21, AD-23, AD-25)

## Notes

- Decision: 2026-12-13 — Each unit calls `sim-data`'s helpers instead of holding a copy (AD-25); review checks it, and `size` would show a copy.
- From story 1.4: gate counts data.py as 387 lines, so sim-data's size budget is about 1,211 lines, not 1,427; the gated port takes 1,051, leaving about 160 lines for helpers a story adds to sim-data's py.rs, after which sim-data's gate runs again (deferred-work.md asks the architect to correct AD-25's numbers).
- From story 1.4's walkthrough: sim-data's port grew to 1,063 lines in size (py_int reads up to a NUL as CPython; docs), so about 148 lines are left under the ~1,211 budget, not 160.
