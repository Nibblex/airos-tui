---
id: 10
type: story
title: "The first 0.x is on GitHub"
parent: epic-binary-and-discovery
covers: [E02-REQ-55, E02-REQ-56, E02-REQ-57, E02-REQ-58, E02-REQ-59, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-63, E02-REQ-64, E02-REQ-65]
okrs: [OKR-1, OKR-4]
invariants: [INV-3, INV-4, INV-6, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, .github/workflows/publish.yml, tests/bench/bench.py, rust/Cargo.toml, rust/airos-tui/Cargo.toml, README.md]
after: [9]
refined: true
hitl: true
risk: medium
---

# The first 0.x is on GitHub

## Description

Anyone with an aarch64 or x86_64 Linux downloads one file and runs `airos-tui --discover`, with nothing else to install. A person takes part: the maintainer pushes the tag, measures the released binary on the uConsole and publishes the draft.

## Requirements

- **E02-REQ-55 — Release build:** WHEN the maintainer pushes a `rust-v<version>` tag, the release workflow shall build static musl binaries of both programs for aarch64 and x86_64.
- **E02-REQ-55.1 — Built in CI:** The released binaries shall come from GitHub's runners, each architecture on its own, never from a local build.
- **E02-REQ-55.2 — Release profile:** The release build shall use AD-20's profile, kept in `rust/Cargo.toml`.
- **E02-REQ-56 — Draft:** The release workflow shall leave the binaries and their `SHA256SUMS` in a draft release.
- **E02-REQ-57 — Wrong tag:** IF the tag's version is not that of `rust/airos-tui/Cargo.toml`, THEN the release workflow shall fail before it builds.
- **E02-REQ-58 — Bad binary:** IF a binary is not static, or `airos-tui --version` prints another version, THEN the release workflow shall fail.
- **E02-REQ-58.1 — The simulator runs:** IF `airos-tui-simulator --help` does not end with status 0, THEN the release workflow shall fail.
- **E02-REQ-59 — PyPI untouched:** IF a release's tag does not start with `v`, THEN `publish.yml` shall build nothing.
- **E02-REQ-60 — Python stays the latest:** WHEN the maintainer publishes the 0.x, GitHub shall still show the Python's last release as the latest.
- **E02-REQ-61 — Not on crates.io:** Every crate under `rust/` shall keep `publish = false`.
- **E02-REQ-62 (OKR-1) — Start measured:** `bench.py --only start,size` shall measure Start on the released aarch64 binary, on the uConsole.
- **E02-REQ-63 (OKR-4) — Size measured:** `bench.py --only start,size` shall measure Size on the released aarch64 binary.
- **E02-REQ-63.1 — No simulator:** WHERE it is given `--only start,size`, `bench.py` shall start no simulator and no screen.
- **E02-REQ-64 — Measures published:** The release's notes shall give both measures, with their date and computer.
- **E02-REQ-65 — How to install:** README.md shall tell how to install the binary with `sha256sum -c`, and how to install with `cargo install --git`.
- **E02-REQ-65.1 — What it does:** The release's notes and README.md shall say that this version only searches, and that 2.x has the screens.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no real network without the maintainer), `INV-4` (no path of a person's home in the binaries), `INV-6` (nothing else to install), `INV-7` (the released code has no `unsafe`).
- Must not change: how the Python is released (a `v<version>` tag, `publish.yml`, PyPI at 2.1.2); `bench.py` without `--only`; `main`.
- Never: a tag, a push or a published release without the maintainer's yes just before it.
- Out: crates.io and the crates' names (E09); `bench.py`'s steps through the new screens (E03).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-55, E02-REQ-55.1, E02-REQ-56 | The tag of the first 0.x | A draft with four binaries and `SHA256SUMS`, and no release published | CI, the maintainer |
| E02-REQ-55.2 | `rust/Cargo.toml` beside AD-20 | The same five values | Review |
| E02-REQ-57 | A throwaway tag with another version, with the maintainer's yes, deleted afterwards | The workflow fails, with no build and no draft | CI |
| E02-REQ-58, E02-REQ-58.1 | The workflow's check on a dynamic debug binary, on an `airos-tui` of another version, and on a simulator that does not start | It fails the three | CLI |
| E02-REQ-59, E02-REQ-60 | `gh release list` and `publish.yml`'s run, once the 0.x is published | The Python's last release is the latest; the PyPI job is skipped | CLI |
| E02-REQ-61 | `publish` in every `Cargo.toml` under `rust/` | `false` in all | `cargo test` or CI |
| E02-REQ-62, E02-REQ-63, E02-REQ-63.1 | `bench.py --only start,size --program` with the downloaded binary, on the charger | Both measures; no simulator started | The maintainer |
| E02-REQ-64, E02-REQ-65, E02-REQ-65.1 | The release's notes and README.md | Both measures; both ways to install; what it does not do yet | Review |
| E02-REQ-65 | README's two ways, followed to the letter in empty folders | `airos-tui --version` and `airos-tui-simulator --help` run from both | The maintainer, CLI |
| INV-4, INV-6 | The downloaded binaries: their texts, and a run where only the file is visible | No path of a person's home (`/home/runner` is GitHub's); it prints its version | CLI (`bwrap`) |

Verify: The maintainer downloads the aarch64 binary on the uConsole, checks its sum, sees its version and lists the simulator's antenna; GitHub still shows the Python's release as the latest.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-55 to E02-REQ-65), OKRs, Done when
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, section AD-45
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-19, AD-20
- github — https://docs.github.com/en/rest/releases/releases, section Update a release (`make_latest`)
- project rules — AGENTS.md, section Where things are (Releases)

## Notes

- The maintainer's steps: say yes to the push of the tag; run `bench.py` on the uConsole with its charger; put both measures in the notes; publish the draft.
- A draft does not keep `--latest=false`: GitHub makes a newly published release the latest unless told otherwise. The draft is published with `gh release edit rust-v<version> --draft=false --latest=false`.
- Rust keeps in the binary the paths of the dependencies that can panic, also after `strip`: 397 of the uConsole's home in today's debug simulator. Built by GitHub they are its runner's.
- A result below Passable does not hold this story: it is measured and published, and OQ-1 decides at 3.0.0.
- After this story, the maintainer uses this 0.x in the field (UJ-1's first step), on their own networks and by their own decision (INV-3).
- Decision: 2026-12-17 — The first version is 0.1.0, with the tag `rust-v0.1.0` (the maintainer).
- Decision: 2026-12-17 — README.md changes on `rust-port` only, since `main` takes only fixes during the port (the maintainer). Whoever opens the repository's page sees `main`'s; the release's notes tell the same.
- From 2.7: not tried with musl yet. Look at two things on the static binary, in a namespace: that an address with a label (ip addr add 10.2.0.7/30 dev w0 label w0:x) adds no interface to the search (airos_tui_io::discovery::if_names leaves out the names with a colon, as musl's if_nameindex may list labels), and that CDP and LLDP are heard (AIROS_TUI_BIN with tests/test_neighbors_netns.py, which asks for a list of sources beside the binary or the debug build's).
