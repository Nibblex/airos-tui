---
title: "What discovery shows of a device has no control characters"
type: bugfix
ticket: ''
created: '2026-12-18'
status: done
baseline_revision: '53ad63e0698441c4b1a6a94b98411e3d378ab01d'
route: oneshot
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [AGENTS.md, rust/RULES.md, airos_tui/device/discovery.py, docs/design.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `--discover` writes on the terminal the name, the model, the SSID and the firmware that any device of the network announces, as they came. They need no login, and an ESC, a `\r` or a `\n` in them can clear the list or change its rows. It is so in the published Python program and in the Rust one, which copies it.

**Approach:** Where discovery reads a text of a device (Ubiquiti discovery, CDP, LLDP, and the model that the active search reads of a web), each control character (U+0000 to U+001F, U+007F to U+009F) becomes a space, and then the text is stripped as before. A space, because CDP and LLDP bring descriptions of several lines, whose words `_finish_neighbor` looks at one by one. In `main` first, and then in `rust-port`, with its unit recorded and gated again.

**Success:** a device that announces control characters in every field gives one row of the table, with none of them; the version of an antenna whose description has several lines is still found; and the Rust answers the same.

</frozen-after-approval>

## Implementation Notes

- `_plain` and `_text` in `discovery.py`, beside `_mac`; `parse_discovery` used a copy of `_text`. `_active_entry` cleans the model of the web that it is given, in a copy, so the JSON's `web.model` is clean too. In the Rust, `packets::plain` (`char::is_control` is the same set) and `device::active_entry`.
- A firmware cut by a line end (`WA.\nv8.7`) had no version and now has one: the line end is a space.
- The recording has such texts in every field (`domain.py`), and a web's model with them. `rust-anything.json` and the unit's `README.md` have the functions' new lines, as a new `bridge` gives them.
- The screens were not at risk: `dialog` draws a control character as text (run: `^[[2J`). `--json` escaped U+0000 to U+001F, and gave U+007F to U+009F as they came.
- **Checked (2026-12-18, on battery with the maintainer's yes):** on `main` (`adb9c99`), the six new checks failed without the fix; then the battery with `--e2e`, 2249 OK, 0 FAIL. On `rust-port`, the unit's `record`, `build`, `diff` (5,600 of 5,600) and `gate` (19 of 19, 1,087 fresh and 550 perturbed inputs), its fmt, both clippys and its tests, also on CPython v3.12.3's library; `cargo test --workspace --locked`, 205 tests; the namespace suite with each program; `compare_programs.py`, 30 cases equal; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2451 OK, 0 FAIL, 6 skipped. `compare_sims.py` and `capture.py` were not run again: no source of either simulator changed.
- Pushed with the maintainer's yes: `main` at `6978269` (the fix, `adb9c99`, and the version), CI run 50430445002, 2093 OK in each Python; `rust-port` at `beedf63`, CI run 50430445006, green in its five jobs. airos-tui 2.1.2 is on GitHub and on PyPI, whose wheel has the 48 files of the commit that CI tested.

## Plan Change Log

## Review Triage Log

One lens, quick: 5 findings, 1 medium, 3 low, 1 false.

- **medium, patched:** the unit's new offline test was missing from the list that `no_live_test_here_passes_without_python` expects, so `cargo test` would fail.
- **false:** "the unit has not been recorded again": it waited for the charger, as the plan's Verification says, and is recorded and gated before the commit.
- **low, patched:** `rust-anything.json` and `README.md` had the functions' old lines.
- **low, patched:** three new lines of `domain.py` past 100 characters.
- **low, patched:** nothing took such a text through the whole program: `test_neighbors_netns.py` has a device that announces them by LLDP, for either program. The Rust binary of before failed there, and nowhere else.

## Verification

**Commands:**
- on `main`: `python3 tests/test_discovery.py`, `test_neighbors.py`, `test_layers.py`, `test_i18n.py`; `uvx ruff check` on the files touched; the battery `python3 -u tests/run.py --e2e` -- 0 FAIL
- on `rust-port`: `sh rust/unit.sh device-discovery build diff gate` -- 19 of 19 checks; the unit's fmt, clippy (with and without `python-module`) and tests; `cargo test --workspace --locked`; the namespace suite with `AIROS_TUI_BIN`; `tests/compare_programs.py`; the battery with `AIROS_SIM=rust`
