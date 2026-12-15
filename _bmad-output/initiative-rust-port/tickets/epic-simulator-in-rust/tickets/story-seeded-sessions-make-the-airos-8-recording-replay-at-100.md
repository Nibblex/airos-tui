---
id: 11
type: story
title: "Seeded sessions make the airOS 8 recording replay at 100 %"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-39, E01-REQ-40, E01-REQ-41, E01-REQ-42]
okrs: []
invariants: [INV-1, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/web8.py, airos_simulator/web6.py, airos_simulator/cli.py, airos_simulator/device.py]
after: [10]
refined: true
hitl: false
risk: medium
---

# Seeded sessions make the airOS 8 recording replay at 100 %

## Description

`--seed` makes both simulators' sessions repeatable, airOS 6's included, and the airOS 8 recording of the Python simulator, over the paths of stories 6 to 8, replays at 100 % against the Rust one, locally and in CI (AD-27, AD-28).

## Requirements

- **E01-REQ-39 — Seeded draws:** WHEN started with `--seed N`, each simulator shall draw every session id and token from `random.Random(N).getrandbits(128)`, written as 32 lowercase hex digits.
- **E01-REQ-39.1 — airOS 8 order:** At airOS 8's login, each simulator shall draw the session id, then the CSRF token.
- **E01-REQ-39.2 — airOS 6 order:** At airOS 6's new session, each simulator shall draw the session id, then the form token.
- **E01-REQ-39.3 — Python without the flag:** WHEN started without `--seed`, the Python simulator shall keep drawing with `secrets.token_hex(16)`.
- **E01-REQ-39.4 — Rust without the flag:** WHEN started without `--seed`, the Rust simulator shall draw 16 bytes of `/dev/urandom`, written in hex.
- **E01-REQ-39.5 — CPython's generator:** The Rust simulator shall draw through `sim-data`'s CPython `Random`.
- **E01-REQ-28 — `--seed` on both command lines:** Both simulators shall accept `--seed N` as an integer, with its help in English and Spanish.
- **E01-REQ-40 — Outside the units:** The Python simulator shall hold the seed as a `Device` attribute, with `data.py`, `cfgfile.py` and `frames.py` unchanged.
- **E01-REQ-40.1 — The catalogs:** `--seed`'s help shall have its Spanish entry in `airos_tui/locales/es.json` and in `core-i18n`'s copy.
- **E01-REQ-40.2 — Gate again:** WHEN `core-i18n`'s `es.json` changes, `rust-anything gate` shall pass on `core-i18n` again.
- **E01-REQ-41.4 (INV-4) — Test credentials only:** The inputs shall log in only with the simulator's default test credentials.
- **E01-REQ-41.5 — Server and Date:** The replay shall not depend on the `Date` and `Server` headers, which `rust-anything` neither records nor compares; `airos-tui-sim`'s tests shall check both.
- **E01-REQ-42.1 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.
- **E01-REQ-41 — The inputs:** `tests/sim-cases/airos8.jsonl` shall hold hand-written request sequences: login, each airOS 8 path that airos-tui uses, writes with test mode, and error answers, without `/support.cgi`.
- **E01-REQ-41.1 — The recording:** `app record --http` shall run `python3 airos_simulator/__main__.py --airos 8 --port {port} --seed 1 --restart 0 --airview-period 0`, with those inputs, the traps on and `--error-bodies exact`.
- **E01-REQ-41.2 — The clock:** The recording shall hold values that depend on the wall clock as `[..]` wildcards.
- **E01-REQ-41.3 — Replay:** `airos-tui-simulator` shall pass `app replay` of that recording at 100 %.
- **E01-REQ-42 — Replay in CI:** CI's `rust` job shall run `app replay` against the debug `airos-tui-simulator`.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the simulators stay faithful, so journals compare what airos-tui sends), `INV-4` (the recording holds only the simulator's own test credentials), `INV-7` (what the compiler checks).
- Must not change: the Python simulator's behavior without `--seed`; the three `sim-*` units' recordings.
- Out: a recording of airOS 6, which the suites prove (AD-28); the wall clock, which stays real.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-39, E01-REQ-39.1, E01-REQ-39.5 | `--seed 1 --airos 8`, a login, on both simulators | The same session cookie and CSRF token | Script |
| E01-REQ-39, E01-REQ-39.2 | `--seed 1 --airos 6`, a first request, on both | The same first session cookie | Script |
| E01-REQ-39.3, E01-REQ-39.4 | Two runs without `--seed` | Different tokens | Script |
| E01-REQ-40 | `git diff --exit-code <story base> -- airos_simulator/data.py airos_simulator/cfgfile.py airos_simulator/frames.py` | No change | CLI |
| E01-REQ-40 | `python3 -u tests/run.py`; `rust-anything diff` on the three `sim-*` units | All pass | Battery, CLI |
| E01-REQ-28 | `--seed x` on both simulators; `--help` with `--lang en` and `--lang es` | Exit 2 on both; `--seed` listed in both languages | Shell |
| E01-REQ-41.4 | `tests/sim-cases/airos8.jsonl` | Only the simulator's default user and password | Review |
| E01-REQ-42.1 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |
| E01-REQ-40.1, E01-REQ-40.2 | `python3 -u tests/test_i18n.py`; the catalog test; `core-i18n`'s gate | All pass | Suites, `cargo test`, gate |
| E01-REQ-41 to E01-REQ-41.3 | `app replay` against the debug binary | 100 % | CLI |
| E01-REQ-42 | A push | The `rust` job's `app replay` green on both architectures | CI |

Verify: `app replay` of the airOS 8 recording passes at 100 % against the debug `airos-tui-simulator`, locally and in CI; `--seed 1 --airos 6` gives both simulators the same first session cookie; `python3 -u tests/run.py` and `rust-anything diff` on the three `sim-*` units still pass.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-39 to E01-REQ-42), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding (randomness), Invariants and decisions (AD-27, AD-28, AD-32)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections simulator_cli (C1), deterministic_mode (C5)

## Notes

- Decision: 2026-12-13 — The `Server` header's version and `Date` are wildcards in the recording (story 6's Decision), so the replay does not depend on which Python made it.
