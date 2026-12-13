# Walkthrough: the airos-tui version lives in core

Target: `9c1e1b2..57a57d3` on `rust-port` (the code review's fixes followed in `df2c5f0`) — `0388607` (airos-tui 2.1.1, picked from `main`) and `57a57d3` (the move). Story: [story-the-airos-tui-version-lives-in-core.md](../tickets/epic-simulator-in-rust/tickets/story-the-airos-tui-version-lives-in-core.md).

Review complete (2026-12-13): every block accepted.

## [x] 1. Intent — done (second opinion: no other edge to the root)

> `__version__` moves to `airos_tui/core/version.py` at 2.1.1, and the rest of the package reads it from there, so `device/` stops importing the package root and `analyze` no longer sees a false cycle (AD-7). It is the epic's first change: no `bridge` runs before it.

Source: the story's Description, verbatim. The false cycle: `device/client.py` and `device/firmware.py` imported `__version__` from the root, which holds `cli.py`, which imports `device/` and `screens/`; `analyze` therefore fused the three into one 16,909-line piece.

## [x] 2. Broad strokes — done

One module now owns the version; everything else points at it.

1. [airos_tui/core/version.py:6](../../../airos_tui/core/version.py#L6) — the only `__version__ =` in the package.
2. [airos_tui/__init__.py:12](../../../airos_tui/__init__.py#L12) — the root re-exports it, so `airos_tui.__version__` (used by `publish.yml`) still works.
3. [airos_tui/device/client.py:19](../../../airos_tui/device/client.py#L19) — `device/` reads it from `core`, the change that breaks the cycle.
4. [pyproject.toml:40](../../../pyproject.toml#L40) — the build reads the version from the new file.
5. [rust-anything-analyze-after-ad7.md:190](../research/rust-anything-analyze-after-ad7.md#L190) — the proof: five units in four waves, no cycle.

## [x] 3. The 2.1.1 bump from main — done

`main`'s `e82ab70` changed only `__version__ = "2.1"` to `"2.1.1"` in the root. It came over first with `git cherry-pick -x` (`0388607`, author and message kept, plus a "cherry picked from" line), so the move then carries 2.1.1. A later merge of `main` will conflict on [airos_tui/__init__.py](../../../airos_tui/__init__.py); the story says to resolve it toward `core/version.py`.

## [x] 4. One definition, re-exported — done (changed during review: redundant alias instead of `__all__`; the comment holds the merge recipe)

[airos_tui/core/version.py:1-6](../../../airos_tui/core/version.py#L1-L6) holds a docstring naming every reader and the assignment, nothing else, so hatchling's regex and any reader find it trivially. The root ([airos_tui/__init__.py:7-12](../../../airos_tui/__init__.py#L7-L12)) re-exports it as `from .core.version import __version__ as __version__`: the redundant alias marks an intended re-export without a top-level assignment. The comment says why the value lives in `core`, why the re-export stays (publish.yml), and how to resolve a version bump merged from `main`. [tests/test_layers.py](../../../tests/test_layers.py) checks the layers and the re-export.

## [x] 5. Readers move to core; User-Agents unchanged (INV-1) — done (changed during review: discovery line added)

Three import lines change from the root to `core.version`; the values built from it do not.

- [airos_tui/device/client.py:19](../../../airos_tui/device/client.py#L19) → `USER_AGENT` at [client.py:29](../../../airos_tui/device/client.py#L29), still `airos-tui/<version>`.
- [airos_tui/device/firmware.py:16](../../../airos_tui/device/firmware.py#L16) → `_HEADERS` at [firmware.py:198](../../../airos_tui/device/firmware.py#L198), same form.
- [airos_tui/device/discovery.py:22](../../../airos_tui/device/discovery.py#L22) imports `USER_AGENT` from `client` for the active search ([discovery.py:821](../../../airos_tui/device/discovery.py#L821)), so it follows with no change.
- [airos_tui/cli.py:13](../../../airos_tui/cli.py#L13) → `--version` at [cli.py:660](../../../airos_tui/cli.py#L660). Not needed for the cycle (cli is in the root), changed so the whole package reads `core`.

## [x] 6. Release tooling follows — done

The build path and the two places that tell a human where to bump now name the new file.

- [pyproject.toml:39-40](../../../pyproject.toml#L39-L40) — `[tool.hatch.version] path`.
- [.github/workflows/publish.yml:3](../../../.github/workflows/publish.yml#L3) and [:34](../../../.github/workflows/publish.yml#L34) — header comment and tag-mismatch error; the check itself still imports `airos_tui.__version__` ([:32](../../../.github/workflows/publish.yml#L32)).
- [AGENTS.md:19](../../../AGENTS.md#L19) — the release line, edited in place inside the bmad-project-context block.

## [x] 7. The analyze evidence — done (changed during review: header note linked)

`rust-anything analyze --whole-app` with AGENTS.md's three excludes, rerun after the move. Before: 3 units, `airos_tui/` + `device/` + `screens/` tangled, decision D3. After: 5 units — wave 0 `core/` and the simulator, wave 1 `device/`, wave 2 `screens/`, wave 3 the root — and no D3.

- [Header note](../research/rust-anything-analyze-after-ad7.md#L3) — how it was made, and what AD-1 and AD-6 override (added by the code review)
- [Start here table](../research/rust-anything-analyze-after-ad7.md#L15)
- [Pieces, in port order](../research/rust-anything-analyze-after-ad7.md#L190)
- [Decisions for the user](../research/rust-anything-analyze-after-ad7.md#L198) (D1, D2 only)
- The earlier report, for comparison: [rust-anything-analyze.md](../research/rust-anything-analyze.md)

## [x] 8. Periphery — done (changed during review: run.py line added)

- [airos_tui/core/__init__.py:1-3](../../../airos_tui/core/__init__.py#L1-L3) — docstring names the new module.
- [docs/design.md:306](../../../docs/design.md#L306) — module map gains `version`.
- [tests/run.py:55](../../../tests/run.py#L55) — `test_layers` joins `SUITES` (from the code review).
- [story-the-airos-tui-version-lives-in-core-plan.md](../tickets/epic-simulator-in-rust/tickets/story-the-airos-tui-version-lives-in-core-plan.md) — the build plan, with notes, review triage and the battery result.
