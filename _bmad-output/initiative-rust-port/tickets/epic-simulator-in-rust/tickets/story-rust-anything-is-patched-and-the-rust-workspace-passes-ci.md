---
id: 2
type: story
title: "rust-anything is patched and the Rust workspace passes CI"
parent: epic-simulator-in-rust
covers: [E01-REQ-05, E01-REQ-06, E01-REQ-07, E01-REQ-08, E01-REQ-09, E01-REQ-10, E01-REQ-11, E01-REQ-12, E01-REQ-13, E01-REQ-14, E01-REQ-15, E01-REQ-16, E01-REQ-17, E01-REQ-18]
okrs: []
invariants: [INV-2, INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, .github/workflows/tests.yml]
after: []
refined: true
hitl: true
risk: high
---

# rust-anything is patched and the Rust workspace passes CI

## Description

rust-anything 5.3.1 gets our two fixes as patch files, each with its test and a review by a fresh agent, installed the same way on the uConsole and in CI (AD-21). The workspace, `rust/RULES.md` and CI's `rust` job stand up green on both architectures (AD-32). The person's step: the maintainer reads the drafted upstream issue and pull request, and only their yes sends them. Story 3 proves the `_` fix on `N_`, stories 4 and 5 prove the `size` fix, and stories 3 to 12 extend the CI job.

## Requirements

- **E01-REQ-05 — Patched install:** The uConsole and CI shall install rust-anything by cloning tag `v5.3.1`, applying `rust/patches/rust-anything-5.3.1/` with `git apply`, then `cargo install --path . --locked`.
- **E01-REQ-05.1 — One file per fix:** `rust/patches/rust-anything-5.3.1/` shall hold one patch file per fix.
- **E01-REQ-06 — Flattened stamp:** WHEN `last-gate.json` holds the flattened stamp that `GateOutcome` writes, the patched `gated_crate` shall recognize the dependency as gated.
- **E01-REQ-06.1 — Left out of size:** WHEN a unit imports a gated unit, the patched `gate` shall leave that dependency's files out of the unit's `size` check.
- **E01-REQ-07 — Trailing underscore:** WHEN an export's name ends in `_`, the patched `bridge` shall generate bindings that pass clippy with `-D warnings`.
- **E01-REQ-08 — Fails without:** Each patch shall add a test to rust-anything's suite that fails on stock `v5.3.1`.
- **E01-REQ-08.1 — Passes with:** Each patch's test shall pass with the patch applied.
- **E01-REQ-09 — Independent review:** A fresh agent other than the builder shall review each patch and its test before the commit.
- **E01-REQ-10 — Upstream only with a yes:** IF the maintainer has not approved the upstream issue and pull request, THEN no agent shall send them.
- **E01-REQ-10.1 — Drafts wait:** The builder shall leave the drafted issue and pull request in `rust/patches/rust-anything-5.3.1/`.
- **E01-REQ-11 — The bridge too:** The drafted issue shall also report that the bridge missed `sim_hash`'s write to `SIM_PASSWORDS`.
- **E01-REQ-12 — Workspace:** `rust/Cargo.toml` shall define the workspace with members `airos-tui` and `crates/*`, excluding `units/*`.
- **E01-REQ-12.1 — Empty package:** The workspace shall hold the `airos-tui` package with no binary yet.
- **E01-REQ-12.2 — Toolchain:** `rust/rust-toolchain.toml` shall pin the uConsole's Rust toolchain, edition 2024.
- **E01-REQ-12.3 — Clippy denies:** The workspace shall deny clippy's `unwrap_used`, `expect_used`, `panic`, `todo` and `unimplemented` outside tests.
- **E01-REQ-12.4 — No unsafe:** Each product crate shall carry `#![forbid(unsafe_code)]`.
- **E01-REQ-13 — Port rules:** `rust/RULES.md` shall hold every row of the spine's Consistency conventions, added with `rust-anything rules --add`.
- **E01-REQ-14 — Two architectures:** CI's `rust` job shall run on `ubuntu-24.04` and `ubuntu-24.04-arm` for each push and pull request.
- **E01-REQ-14.1 — Pinned actions:** CI's `rust` job shall pin each action to its commit.
- **E01-REQ-15 — Lints:** CI's `rust` job shall run `cargo fmt --check` and the spine's clippy commands on the workspace and on every unit.
- **E01-REQ-16 — Tests:** CI's `rust` job shall run `cargo test` on the workspace and on every unit.
- **E01-REQ-17 — Map:** CI's `rust` job shall run `rust-anything map --check`.
- **E01-REQ-18 — No enable committed:** IF `git grep ">>> rust-anything:"` finds a block in `airos_tui/` or `airos_simulator/`, THEN CI's `rust` job shall fail.
- **E01-REQ-18.1 — Gate stays local:** CI's `rust` job shall not run `gate`.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-7` (what the compiler checks).
- Must not change: the `suites` job of `.github/workflows/tests.yml`, and `publish.yml`, which E02 handles.
- Out: any unit, which stories 3 to 5 bring; sending anything upstream without the maintainer's yes.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-06, E01-REQ-08 | Stock `v5.3.1`, the size patch's test | The test fails | rust-anything's suite |
| E01-REQ-06.1, E01-REQ-08.1 | Patched, the size patch's test | The test passes | rust-anything's suite |
| E01-REQ-07, E01-REQ-08 | Stock `v5.3.1`, a module exporting `N_`, then clippy | The bindings fail clippy | rust-anything's suite |
| E01-REQ-07, E01-REQ-08.1 | Patched, the same module | The bindings pass clippy | rust-anything's suite |
| E01-REQ-05 | A clean clone, the install steps | `rust-anything --version` reports 5.3.1, with both patch tests passing | Shell, and CI |
| E01-REQ-09 | Each patch | A fresh agent's review, with its findings settled | Review record in the plan |
| E01-REQ-10, E01-REQ-10.1, E01-REQ-11 | The drafts | Issue and pull request in `rust/patches/rust-anything-5.3.1/`, nothing sent | Files |
| E01-REQ-12 to E01-REQ-16 | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test` in `rust/` | All pass | Shell |
| E01-REQ-05.1 | `ls rust/patches/rust-anything-5.3.1/` | Two patch files, one per fix, beside the drafts | Shell |
| E01-REQ-12, E01-REQ-12.1 | `cargo metadata` in `rust/` | Members `airos-tui` and `crates/*`; `units/*` excluded; `airos-tui` with no binary target | Shell |
| E01-REQ-12.2 | `rustup show` in `rust/` | The toolchain of `rust/rust-toolchain.toml` | Shell |
| E01-REQ-12.3 | An `unwrap()` planted outside tests in `airos-tui` | Workspace clippy fails | Shell |
| E01-REQ-12.4 | An `unsafe` block planted in `airos-tui` | The build fails | Shell |
| E01-REQ-13 | `rust/RULES.md` | Every row of the spine's Consistency conventions | Review |
| E01-REQ-14.1 | `git grep -n "uses:" .github/workflows/tests.yml` | Each action pinned to a 40-hex commit | CLI |
| E01-REQ-18.1 | The `rust` job's steps | No `gate` step | Review of the workflow |
| E01-REQ-14 to E01-REQ-17 | A push | The `rust` job is green on x86_64 and aarch64 | CI |
| E01-REQ-18 | A pull request with a planted `>>> rust-anything:` line in `airos_tui/` | The `rust` job fails | CI |

Verify: each patch's test fails on stock v5.3.1 and passes patched; CI's `rust` job is green on x86_64 and aarch64 and fails on a planted `>>> rust-anything:` block; the drafted issue and pull request wait in `rust/patches/rust-anything-5.3.1/` for the maintainer's yes.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-05 to E01-REQ-18), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Context and inherited spine, Invariants and decisions (AD-21, AD-23, AD-32)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Consistency conventions, Stack, Structural seed and operations (AD-2, AD-3)
- ci — .github/workflows/tests.yml

## Notes

- Decision: 2026-12-13 — Extra check for this high-risk story: on a scratch copy, a probe unit on top of a gated unit fails `size` with stock v5.3.1 and passes it patched, as the arch-epic measured (122.1 times against 0.9 times).
- Decision: 2026-12-13 — The story is done when the drafts wait for the maintainer, whatever their answer and whenever it comes.
