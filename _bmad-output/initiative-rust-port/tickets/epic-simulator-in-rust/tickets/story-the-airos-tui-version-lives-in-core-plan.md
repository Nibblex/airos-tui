---
title: 'The airos-tui version lives in core'
type: refactor
ticket: '1'
created: '2026-12-13'
status: built
baseline_revision: '9c1e1b2a4cc7e6188270a7b8caf8831540463ca0'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [AGENTS.md, pyproject.toml, airos_tui/__init__.py, airos_tui/device/client.py, airos_tui/device/firmware.py, .github/workflows/publish.yml, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, INV-1

**Problem:** `device/client.py` and `device/firmware.py` import `__version__` from the package root, which holds `cli.py`; `rust-anything analyze` therefore tangles `airos_tui/`, `device/` and `screens/` into one 16,909-line piece through a false cycle (AD-7).

**Approach:** First cherry-pick `main`'s `e82ab7092de521a686fa1f10f72390e246007142` (airos-tui 2.1.1) with `-x`. Then define `__version__ = "2.1.1"` only in a new `airos_tui/core/version.py`; `airos_tui/__init__.py` re-exports it, and `device/client.py`, `device/firmware.py` and `cli.py` import it from `core/version.py`. Point `pyproject.toml`'s `[tool.hatch.version] path`, AGENTS.md's release line (in place, inside the managed block) and `publish.yml`'s header comment and tag-mismatch error at the new file. The User-Agents stay `airos-tui/<version>`. Save the new `analyze --whole-app` report, with AGENTS.md's excludes, as `_bmad-output/initiative-rust-port/research/rust-anything-analyze-after-ad7.md`.

</frozen-after-approval>

## Implementation Notes

Oneshot: about 20 changed lines across 10 files, all mechanical (one new module, the root's re-export, three import lines, one config path, the release line, publish.yml's two strings, core's docstring and design.md's module map), plus the cherry-pick and the saved report. No Rust code and nothing of `main` but `e82ab70` changes.

- `cli.py` also moves to `from .core.version import __version__`: the story's description says the rest of the package reads it from `core/version.py`, and it keeps cli's imports in layer order. Its `from . import __version__` did not create the cycle (cli is in the root unit).
- `core/__init__.py`'s docstring and `docs/design.md`'s module map name the new module, so the layer map stays true.
- `git cherry-pick -x e82ab70` made `03886074babd067d473ef7b5509cdc4d6f9193a3` (author and message kept, origin line added).
- `airos_tui/__init__.py` re-exports with `from .core.version import __version__` plus `__all__ = ["__version__"]`, so ruff's F401 reads it as an intended re-export (ruff is not installed on the uConsole and CI does not run it).
- Files: `airos_tui/core/version.py` (new), `airos_tui/__init__.py`, `airos_tui/core/__init__.py`, `airos_tui/cli.py`, `airos_tui/device/client.py`, `airos_tui/device/firmware.py`, `pyproject.toml`, `AGENTS.md`, `.github/workflows/publish.yml`, `docs/design.md`, and the report.
- Checked beyond the table: hatchling 1.33 (from uv's cache, offline, run outside the repo) reads version 2.1.1 from the new path and builds `airos_tui-2.1.1-py3-none-any.whl` with `airos_tui/core/version.py` inside; Python 3.10 imports the package and `python3.10 -m airos_tui --version` prints `airos-tui 2.1.1`.
- `analyze` after the move: 5 units instead of 3, no cycle; waves 0 `airos_tui/core/` and `airos_simulator/`, 1 `device/`, 2 `screens/`, 3 the root (`cli.py`, `__main__.py`, `__init__.py`); decision D3 (tangled units) is gone. Before the move, the same command still showed the cycle.
- `git grep` only sees tracked files: `airos_tui/core/version.py` was added with `git add -N` before the E01-REQ-01.2 check.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer): 0 high, 0 medium, 1 low, 0 false, 0 maybe-false.

- low, patched: Implementation Notes counted 8 files and three doc strings; the diff touches 10 files (plus the report). The count was corrected. The reviewer found every requirement of the story met by inspection, and could not check E01-REQ-04.2 that way.

## Verification Result

`python3 -u tests/run.py --e2e`, run after the review: 2243 OK, 0 FAIL in 462 s, e2e 87 OK in 27 groups. `test_emu6`, `test_emu6_pages` and `test_emu8` ran against QEMU (15, 25 and 29 OK), none skipped. Every other command of the Verification section gave its expected output.

## Verification

**Commands:**
- `python3 -c 'import airos_tui; print(airos_tui.__version__)'` -- expected: `2.1.1`
- `git grep -n "__version__ =" airos_tui/` -- expected: one line, in `airos_tui/core/version.py`
- `git grep -n "from .. import __version__" airos_tui/` -- expected: no line
- `python3 -c "import tomllib; print(tomllib.load(open('pyproject.toml','rb'))['tool']['hatch']['version']['path'])"` -- expected: `airos_tui/core/version.py`
- `git grep -n "airos_tui/__init__.py" AGENTS.md .github/workflows/publish.yml` -- expected: no line
- `python3 -c 'from airos_tui.device import client, firmware; print(client.USER_AGENT, firmware._HEADERS["User-Agent"])'` -- expected: `airos-tui/2.1.1 airos-tui/2.1.1`
- `rust-anything analyze --whole-app --exclude '_bmad/**' --exclude '.agents/**' --exclude 'tests/**' -o _bmad-output/initiative-rust-port/research/rust-anything-analyze-after-ad7.md` -- expected: no cycle through `airos_tui/__init__.py`; `device/` and `screens/` no longer tangled with the root
- `python3 tests/test_client.py`, `python3 tests/test_firmware.py`, `python3 tests/test_i18n.py` -- expected: pass (quick check while iterating)
- `python3 -u tests/run.py --e2e` -- expected: every suite and e2e scenario passes (battery checked first; working tree untouched while it runs)
