---
id: 1
type: story
title: "The airos-tui version lives in core"
parent: epic-simulator-in-rust
covers: [E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04]
okrs: []
invariants: [INV-1]
context: [AGENTS.md, pyproject.toml, airos_tui/__init__.py, airos_tui/device/client.py, airos_tui/device/firmware.py, .github/workflows/publish.yml, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md]
after: []
refined: true
hitl: false
risk: low
---

# The airos-tui version lives in core

## Description

`__version__` moves to `airos_tui/core/version.py` at 2.1.1, and the rest of the package reads it from there, so `device/` stops importing the package root and `analyze` no longer sees a false cycle (AD-7). It is the epic's first change: no `bridge` runs before it.

## Requirements

- **E01-REQ-01.1 — The 2.1.1 bump first:** Before the move, the builder shall bring `main`'s commit `e82ab70` (airos-tui 2.1.1) to `rust-port`.
- **E01-REQ-01 — Version in core:** `airos_tui/core/version.py` shall define `__version__` with the value `"2.1.1"`.
- **E01-REQ-01.2 — One definition:** No other module of `airos_tui/` shall assign `__version__`.
- **E01-REQ-01.3 — Device reads core:** The modules of `airos_tui/device/` shall import `__version__` from `airos_tui/core/version.py`.
- **E01-REQ-02 — Re-export:** `airos_tui/__init__.py` shall re-export `__version__` from `airos_tui/core/version.py`.
- **E01-REQ-03 — Build path:** `pyproject.toml`'s `[tool.hatch.version] path` shall name `airos_tui/core/version.py`.
- **E01-REQ-03.1 — Release line:** AGENTS.md's release line shall say to bump `__version__` in `airos_tui/core/version.py`.
- **E01-REQ-03.2 — Publish message:** `publish.yml`'s header comment and its tag-mismatch error shall name `airos_tui/core/version.py`.
- **E01-REQ-03.3 (INV-1) — Same User-Agent:** The User-Agent that airos-tui sends to an antenna and to Ubiquiti shall still carry `__version__`, unchanged in form.
- **E01-REQ-04 — No false cycle:** WHEN the move is done, `rust-anything analyze` with AGENTS.md's excludes shall show no import cycle through the package root.
- **E01-REQ-04.1 — Report kept:** The builder shall save the new `analyze` report as `_bmad-output/initiative-rust-port/research/rust-anything-analyze-after-ad7.md`.
- **E01-REQ-04.2 — Nothing else moves:** WHEN the move is done, `python3 -u tests/run.py --e2e` shall pass.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna).
- Must not change: `airos_tui.__version__` as the package's public name, which `publish.yml` still imports.
- Must not change: any Rust code, and the `main` branch; only `e82ab70` comes over from it.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-01, E01-REQ-01.1, E01-REQ-02 | `python3 -c 'import airos_tui; print(airos_tui.__version__)'` | `2.1.1` | CLI |
| E01-REQ-01.2 | `git grep -n "__version__ =" airos_tui/` | One line, in `airos_tui/core/version.py` | CLI |
| E01-REQ-01.3 | `git grep -n "from .. import __version__" airos_tui/` | No line | CLI |
| E01-REQ-03 | `python3 -c "import tomllib; print(tomllib.load(open('pyproject.toml','rb'))['tool']['hatch']['version']['path'])"` | `airos_tui/core/version.py` | CLI, offline |
| E01-REQ-03.1, E01-REQ-03.2 | `git grep -n "airos_tui/__init__.py" AGENTS.md .github/workflows/publish.yml` | No line | CLI |
| E01-REQ-03.3 | `python3 -c 'from airos_tui.device import client, firmware; print(client.USER_AGENT, firmware._HEADERS["User-Agent"])'` | `airos-tui/2.1.1 airos-tui/2.1.1` | CLI |
| E01-REQ-04, E01-REQ-04.1 | `rust-anything analyze` with `--exclude '_bmad/**' --exclude '.agents/**' --exclude 'tests/**'` | No cycle through `airos_tui/__init__.py`; the report saved | CLI, report |
| E01-REQ-04.2 | `python3 -u tests/run.py --e2e` | Every suite and scenario passes | Battery |

Verify: `python3 -c 'import airos_tui; print(airos_tui.__version__)'` prints `2.1.1`, the full battery passes, and the new `analyze` report shows no cycle through the package root.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-01 to E01-REQ-04), Notes
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, section Invariants and decisions (AD-7)
- research — _bmad-output/initiative-rust-port/research/rust-anything-analyze.md
- project rules — AGENTS.md, sections Where things are, Running and verifying

## Notes

- Decision: 2026-12-13 — The story first brings `e82ab70` from `main`; it changes only `airos_tui/__init__.py`. A later merge of `main` may conflict on that file; resolve it toward `airos_tui/core/version.py`.
- Decision: 2026-12-13 — AGENTS.md's release line sits inside the block that bmad-project-context manages; edit it in place, and a later refresh keeps it, since it derives from the code.
