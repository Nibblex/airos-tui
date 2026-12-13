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

After the code review's patches: 2257 OK, 0 FAIL in 462 s (`test_layers` 14 OK; e2e 87 OK; the emu suites ran, none skipped).

## Verification

**Commands:**
- `python3 -c 'import airos_tui; print(airos_tui.__version__)'` -- expected: `2.1.1`
- `git grep -n "__version__ =" airos_tui/` -- expected: one line, in `airos_tui/core/version.py`
- `git grep -n "from .. import __version__" airos_tui/` -- expected: no line
- `python3 -c "import tomllib; print(tomllib.load(open('pyproject.toml','rb'))['tool']['hatch']['version']['path'])"` -- expected: `airos_tui/core/version.py` (Python 3.11 or newer: 3.10 has no `tomllib`)
- From outside the repository (uv in the repo creates `uv.lock` and `.venv`): `uv run --offline --no-project --with 'hatchling>=1.27' python -I -c "import os, sys; os.chdir('<repo>'); from hatchling.cli import hatchling; sys.argv = ['hatchling', 'build', '-t', 'wheel', '-d', '<temp dir>']; hatchling()"` -- expected: `airos_tui-2.1.1-py3-none-any.whl`, its METADATA `Version: 2.1.1`, with `airos_tui/core/version.py` inside
- `python3 tests/test_layers.py` -- expected: pass (the layers and the re-export; added by the code review)
- `git grep -n "airos_tui/__init__.py" AGENTS.md .github/workflows/publish.yml` -- expected: no line
- `python3 -c 'from airos_tui.device import client, firmware; print(client.USER_AGENT, firmware._HEADERS["User-Agent"])'` -- expected: `airos-tui/2.1.1 airos-tui/2.1.1`
- `rust-anything analyze --whole-app --exclude '_bmad/**' --exclude '.agents/**' --exclude 'tests/**' -o _bmad-output/initiative-rust-port/research/rust-anything-analyze-after-ad7.md` -- expected: no cycle through `airos_tui/__init__.py`; `device/` and `screens/` no longer tangled with the root
- `python3 tests/test_client.py`, `python3 tests/test_firmware.py`, `python3 tests/test_i18n.py` -- expected: pass (quick check while iterating)
- `python3 -u tests/run.py --e2e` -- expected: every suite and e2e scenario passes (battery checked first; working tree untouched while it runs)

## Code Review

### 2026-12-13

**Code review complete.** 2 `decision-needed`, 6 `patch`, 0 `defer`, 10 rejected. Lenses: blind-hunter, edge-case-hunter, verification-gap, intent-alignment; none failed. Target: `9c1e1b2..57a57d3`.

- [x] [Review][Decision] No automated check of the import direction — nothing keeps `core/` and `device/` from importing the package root or a later layer again; the story's grep sees one pattern only, and analyze is run by hand. Options: (1) new suite `tests/test_layers.py` (no ports, in `SUITES`) checking AGENTS.md's whole layer rule for `core/`, `device/`, `screens/` by AST; (2) only `core/` and `device/` against the root, inside `tests/test_i18n.py`; (3) no test, keep the manual checks. Recommended: (1) — it guards the rule AGENTS.md states and needs no ports or simulator.
- [x] [Review][Decision] No test that `airos_tui.__version__` is still re-exported — `publish.yml` reads it; the suites read the version through `core`, so losing the re-export passes every suite. Options: (1) in the same new suite; (2) in `tests/test_client.py`'s unit part. Recommended: (1) — one place for package-structure checks.
- [x] [Review][Patch] `__all__` as the re-export marker widens `import *` and makes `__all__` a name the tests' `Package` owns [airos_tui/__init__.py:11]
- [x] [Review][Patch] The merge recipe for a version bump from main is not where the resolver will see it [airos_tui/__init__.py:7]
- [x] [Review][Patch] The saved analyze report has no header: how it was made, and which picks AD-1 and AD-6 override [_bmad-output/initiative-rust-port/research/rust-anything-analyze-after-ad7.md:1]
- [x] [Review][Patch] version.py's docstring and the root's comment do not name every reader nor why the re-export stays [airos_tui/core/version.py:1]
- [x] [Review][Patch] The hatchling build check is only a note, not a Verification command [this plan, Verification]
- [x] [Review][Patch] The E01-REQ-03 tomllib command needs Python 3.11+ [this plan, Verification]

Rejected:

- false — one-definition grep misses `__version__=` forms: `tests/_common.py:46-69` asserts every top-level name has one owner, so any second definition stops every suite.
- false — AGENTS.md's managed-block stamp is outdated: it records the last refresh, still accurate; the story's Notes decide the in-place edit (two findings).
- false — plan `context:` lacks the touched files: the template sets it to the story's `context:` plus contracts.
- false — E01-REQ-01.1 only visible in git log: that is its surface; `0388607` (cherry picked from `e82ab70`) precedes `57a57d3`.
- false — `import airos_tui` now loads `core.version`: the intended effect of the re-export.
- false — INV-1 checked on constants, not the wire: the walkthrough demo captured `User-Agent: airos-tui/2.1.1` on the wire; discovery reuses `client.USER_AGENT`.
- false — Traces cite epic IDs: the template copies the story's `covers`, which are those IDs.
- low — the grep cannot see `cli.py`: reverting it makes no cycle (cli is in the root); a cli-only check adds complexity for no protection.
- low — battery result only as text: logs stay in `/tmp/airos-tui-tests`; committing them adds noise.

Resolved: the maintainer chose the recommended option for both decisions, so they became one patch, `tests/test_layers.py` (in `SUITES`). It checks AGENTS.md's layer rule for every module by AST (relative imports resolved, imports inside functions included), proves it sees six forms of breach, and checks `airos_tui.__version__` both in-process and with publish.yml's command. Three mutations, each in a copy of the tree in the scratchpad, each made it fail: `device/client.py` importing the root, the re-export removed, `core/` importing `device/` inside a function. All 8 findings were applied: the re-export is `from .core.version import __version__ as __version__` (no `__all__`), the root's comment holds the merge recipe and why the re-export stays, version.py's docstring names every reader, the report has a header note, and Verification gained the hatchling build, the 3.11 note and the new suite.
