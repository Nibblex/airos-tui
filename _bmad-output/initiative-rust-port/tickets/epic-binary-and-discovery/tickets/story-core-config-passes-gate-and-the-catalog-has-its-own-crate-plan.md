---
title: 'core-config passes gate and the catalog has its own crate'
type: feature
ticket: '1'
created: '2026-12-17'
status: done
baseline_revision: '888ab2a75c64ef06db54bdb480b11647a3d713c0'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-core-config-passes-gate-and-the-catalog-has-its-own-crate.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/core/config.py, tests/_common.py, .github/workflows/tests.yml, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-01, E02-REQ-02, E02-REQ-03, E02-REQ-04, E02-REQ-05, E02-REQ-06, E02-REQ-07, E02-REQ-08, E02-REQ-09, E02-REQ-10, E02-REQ-11, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, INV-2, INV-3, INV-4, INV-7, INV-9

**Problem:** Every unit of the program stands on `core-config`, which does not exist yet, and gate does not see its class `Config`. A unit that returns messages cannot pass gate while the catalog is embedded in `core-i18n`, and one unit's build can break another's.

**Approach:** Lay the ground first (`rust/unit.sh`, `airos-tui-catalog`, `__all__`) with nothing changed in the simulator, gate E01's four units again, then port `core-config` with its domain and its live tests, and gate it with the maintainer's `[[size]]`.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate, in the order `core-i18n`, `sim-data`, `sim-cfgfile`, `sim-frames`, `core-config`. INV-3 — 127.0.0.0/8 and namespaces only. INV-4 — made-up values in the recording. INV-7 — no `unsafe`, clippy clean. INV-9 — both languages. The simulator of before, kept outside the repository, is the reference. What any Python function answers stays, and so do the recorded cases of the four units.

**Never:** another check of gate loosened; a `max` other than 4; an entry in `rust/obligations-decisions.toml` before the maintainer's yes at the first gate; a JSON writer in `core-config` (AD-34); `__all__` in `core/i18n.py` or in the simulator; `core-debuglog`, `core-validation`, `device-network` (2.2); the Data folder created or opened (2.5); anything on `main`; a push, or anything sent upstream, without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-17):** an int beyond `i64` becomes the nearest end of `i64` in the program, a known difference, as in the simulator since E01's story 6. It reaches `_int`, `_indices`, `_next_index`, `_freqs`, `js_parse_int`, `js_int_like`, `js_round` and `_fmt_countdown`. Every range check answers as the Python's; only a text that shows such a number differs. The domain leaves these values out, a test of the unit holds the rule, and `docs/design.md` says it.

**Corrected by the maintainer (2026-12-17), after the review:** the decision above holds for values only. The number N of a key (`dhcpc.N.status`) also builds other keys, so its nearest end would read and write another entry than the Python's. `indices`, `find` and `next_index` give an error in both languages when an N, or the next one, does not fit in `i64`; the Python goes on with it. Two more known differences are accepted, which no caller reaches: `js_to_fixed` with 23 digits or more, and the error of a value that is no configuration of texts. `docs/design.md` lists the four.

**Decided by the maintainer (2026-12-17), after the port took 727 lines:** IF `core-config`'s first gate passes `size` within the normal budget (3 times the original plus 50: 785 lines), THEN no `[[size]]` is signed in this story, and neither `rust/obligations-decisions.toml` nor `rust/DECISIONS.md` is written. This replaces E02-REQ-11, 11.1 and 11.2 here. The maintainer is asked again when a later unit's helpers take `core-config` over that budget. IF the first gate fails on `size`, THEN the builder stops and shows it, as before.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-01, 02 | `rust/unit.sh` | a stand-in `rust-anything` that writes its arguments and `CARGO_TARGET_DIR`; one that fails at the first command; an unknown unit | each command in order, with the unit's own `target/`, from the repository's root; an error, and the second never starts; an error | `tests/test_harness.py` |
| E02-REQ-01 | warm folders | `core-i18n`, `sim-data`, `core-i18n` again, `build diff` | all pass, each module in its own `target/` | by hand: minutes of release builds |
| E02-REQ-03, 03.1 | CI | a push | `rust` green on both; its log shows one unit's `target/` at a time | CI itself |
| E02-REQ-04, 04.1, 04.2 | one catalog | the `es.json` and the manifests under `rust/` | one file; only `airos-tui` and `airos-tui-sim` name the crate | `rust/airos-tui/tests/catalog.rs`; `capture.py --check` |
| E02-REQ-05, 05.1, 06 | `install` | Spanish asked before it; `"{"`; a good catalog; `"{"` again | msgid; false; Spanish; true, and the first one stays | `core-i18n/tests/install.rs` |
| E02-REQ-07 | same simulator | the goldens; seeds 0 to 199 with the binary of before and the new one | no expected value changed; the same journals | `tests/cli.rs`; the journals by hand: the old binary is not in the repository |
| E02-REQ-08, 08.2 | `__all__` | the seven modules; a copy that lacks a public name, and one that lacks a name of C15 | it passes; it fails, naming it | `tests/test_layers.py` |
| E02-REQ-08.1 | the suites' names | both batteries with `--e2e` | the checks of before, by name, all OK | the batteries |
| E02-REQ-13 | recorded configurations | `core-config`'s `cases.jsonl` | no `$object`; `Config::from_value` gives the Python's keys and values, in order | `core-config/tests/config.rs` |
| E02-REQ-15 | `Config` | `a=1`, `b=2`, `a=3` on both flavors, and seeded texts: comments, `=x`, `\r`, odd whitespace, non-ASCII | `a` is `3` on airOS 8 and `1` on airOS 6, `repeated` has `a`; all as the Python's, with `text`, `diff`, `set`, `delete` | `core-config/tests/config.rs` |
| E02-REQ-15.1, 15.2 | `find`, `merge`, the patterns, the helpers | made-up configurations; odd whitespace, signs, non-ASCII digits | the Python's answers | `core-config/tests/config.rs`, `tests/py.rs` |
| E02-REQ-16 | no `python3` | each live test binary run again by itself with an empty `PATH` | none of its live tests passes | a test in each binary |
| E02-REQ-18 | the path | `XDG_DATA_HOME` set, empty, unset | the Python's `DATA_DIR`; no folder created | `core-config/tests/config.rs` |

</frozen-after-approval>

## Code Map

Tried on 2026-12-17 in a scratch clone of `888ab2a`: `/var/tmp/airos-tui-story2-1/trial/` (a help, not code to copy blindly). **[run]**: run there; **[read]**: read.

- **The binary of before** **[run]**: `/var/tmp/airos-tui-story2-1/before/`, built from today's sources (`_binary.outdated` says None), sha256 `19056321…0d06`.
- **The catalog's move** **[run]**: `install` over a `OnceLock` in `core-i18n/src/port/catalog.rs`; `cli::run` installs before its first `set_language`. The 93 goldens pass, `capture.py --check` too (its `CATALOG` path changes), 12 seeds leave the journals of before, and eight command lines in both languages write the same bytes.
- **Gates with the catalog out** **[run]**, 19 of 19 each: 247, 594, 694 and 689 cases; `size` 156, 1,127, 89 and 105 lines. No recording changes.
- **`__all__`** **[run]**: 37, 11, 9, 31, 15, 14 and 62 names; every name of C15 exists. Nothing uses `import *` **[run: `grep`]**. `tests/_common.py`'s `Package` stops every suite (`__all__ is defined in …`) until `_defined` leaves it out.
- **What `bridge` leaves out of `core/config.py`** (E02-REQ-14) **[run]**: `Config` (a class whose `copy` returns an instance), `_find` (`**match`) and `_merge` (returns a `Config`). The other 22 functions are exports, the 10 other names of C15 among them. Its constants (the regexes, `DATA_DIR`, `V8_OFF_BY_DEFAULT`) do not cross either.
- **The domain** **[run]**: `"domain": {"generator": "python3 rust/units/core-config/domain.py"}` in `rust-anything.json`, with `RUST_ANYTHING_SEED` and `RUST_ANYTHING_CASES` set. The path is read from the current folder: `rust/unit.sh` goes to the repository's root first. 4,400 cases in 5 s, 11 threw, all `OverflowError` of an infinity. Coverage: 144 of 187 lines; the rest is `Config`, `_find`, `_merge` and one `return None` of `port_kind`. Two functions hardly vary: `is_digits` is never true, and `_on` once.
- **`size`** **[run: `grep -c`]**: `__all__` takes `config.py` from 238 to 246 lines as gate counts them, so `max = 4` allows 1,034. The builder's limit stays 1,002 (E02-REQ-12).
- **Helpers** **[read]**: `sim-data/src/port/py.rs` (580 lines; `dumps` and what serves it stay behind) and `tests/{common/mod.rs,py.rs}`, whose `python3 -I` runner fails with no Python. `repr` comes from `core-i18n`.
- **CI** **[read]**: `tests.yml`, job `rust`: one loop over the units for fmt, clippy and test, and another for `build` and `diff` on the shared cache.
- **Comments that go stale** **[read]**: `core-i18n/src/port/catalog.rs` and `src/port.rs`, `sim-data/Cargo.toml:17`, `sim-frames/tests/announcements.rs:6-8`, `rust/airos-tui/tests/catalog.rs`, `tests.yml`'s header.

## Tasks & Acceptance

**Execution:**
- [x] `rust/unit.sh` (new); `tests/test_harness.py` -- E02-REQ-01, 02
- [x] `rust/crates/airos-tui-catalog/` (new, with `git mv` of `es.json`), `core-i18n` (`install`, tests with a catalog of their own), `airos-tui-sim` (`cli.rs`), `airos-tui` (a dev-dependency until 2.7), `catalog.rs`, `capture.py`, the stale comments -- E02-REQ-04 to 07
- [x] the seven modules' `__all__`, `tests/_common.py`, `tests/test_layers.py` -- E02-REQ-08
- [x] (orchestrator) `core-i18n`, `sim-data`, `sim-cfgfile`, `sim-frames`: `sh rust/unit.sh UNIT build diff gate`, in order, once their code is final -- E02-REQ-10
- [x] `rust/units/core-config/`: `bridge --end-state scaffold`, the domain (each function with at least two answers, and a true `is_digits` and `_on`), `record --messages`, `src/port.rs` with thin exports, `src/port/{py,config,js}.rs`, the live tests -- E02-REQ-13 to 18
- [x] (orchestrator) its first gate: stop, show the maintainer what `size` counted, and wait. Then `rust/obligations-decisions.toml`, `rust/DECISIONS.md` (`ADR-001`, with the lines counted) and the gate again -- E02-REQ-11, 12
- [x] `.github/workflows/tests.yml`: one loop a unit (fmt, both clippys, test, `unit.sh UNIT build diff`, the size of every `target/`, then that unit's deleted) -- E02-REQ-03
- [x] `rust/RULES.md` and the spine's same rows (AD-33, 35, 36, 37; "Gated again"), `AGENTS.md`, `docs/design.md` (ints beyond `i64`) -- E02-REQ-09
- [x] (orchestrator) the extra check and the local checks below

**Acceptance Criteria:**
- E02-REQ-10: WHEN the story ends, `rust/audit.jsonl` shall hold a passing 6.1.0 gate of the five units on their last code, each after its dependencies'.
- E02-REQ-11: `core-config`'s gate shall pass with no `[[size]]`, as the maintainer's second decision says.
- E02-REQ-14: The exports of `rust-anything.json` and the three names above shall make the whole module.

## Implementation Notes

- **Implementer (2026-12-17):** `core-config` takes 727 lines, counted as gate does (`port.rs` 76, `config.rs` 285, `js.rs` 115, `py.rs` 251), and `config.py` 245 with its `__all__`. The budget with no decision is 3 × 245 + 50 = 785: `size` should pass with no `[[size]]`, against what E02-REQ-11 expects (the design's draft took 856). The helpers that the later units need, about 90 lines by the design, would take it over 785.
- `_find` follows the rule of ints beyond `i64` too. `py.rs` reads JSON's kinds and the markers `$num`, `$int` and `$object`: a later unit whose values hold tuples, sets or bytes adds them, and gates `core-config` again.
- **Orchestrator, with no charger (2026-12-17):** read the whole diff; fmt and tests of `core-i18n` (13) and `core-config` (21), and `core-config`'s clippy; `catalog.rs` (8), the goldens, `capture.py --check`, `map --check`, `test_layers.py` (27 OK), `test_harness.py` (40 OK). Every gate, the workspace's tests, the 200 seeds and the batteries wait for the charger.
- **Found on the way, in `sim-data`:** its `float_repr` writes another last digit than Python when two shortest texts are as near (`-1149636667324797.25`: `…797.3` in Rust, `…797.2` in Python; run). `core-config`'s does not. `sim-data` is not this story's to change.
- **After the review's patches (2026-12-17), with no charger:** the port takes 735 lines, under 785. Read again by the orchestrator, who ran the 23 tests of `core-config`, `catalog.rs` (8), the goldens, `capture.py --check` and `test_layers.py`. The error of an index past `i64` is a text of the Rust alone, the only change in `es.json`. The recording was made again, with 17 ranges of equal ends: 4,400 cases, 27 threw.
- **Orchestrator, on the final code and with the charger (2026-12-17).** `sh rust/unit.sh UNIT build diff gate`, in order, 19 of 19 checks each:

  | Unit | Cases | `size` |
  |---|---|---|
  | `core-i18n` | 247 of 247 | 156 |
  | `sim-data` | 594 of 594 | 1,127 |
  | `sim-cfgfile` | 694 of 694 | 89 |
  | `sim-frames` | 689 of 689 | 105 |
  | `core-config` | 4,400 of 4,400; held-out, 823 fresh and 694 perturbed | 735 for 245 of Python, 3.0x; the budget is 785 |

  So no `[[size]]` is signed (the maintainer's second decision). `literals` notes two values of `js.rs`, `"+Infinity"` and `"-Infinity"`, and passes: they are the texts that the original's pattern takes.
  - **Full folders:** `core-i18n`, `sim-data` and `core-i18n` again build and match, each module in its own `target/`.
  - **The extra check:** in a scratch copy with the two flavors of a repeated key swapped, gate passes without `tests/config.rs` (4,400 of 4,400), and with it fails on `cargo test` alone.
  - **The rest:** fmt and both clippys of the workspace and of the five units; 144 tests in the workspace; the recording, 402 of 402 on both simulators; seeds 0 to 199 with the binary of before and the new one, no difference, the digest of always and the same journals (11,735 lines); with another password, the comparison fails.
  - **The batteries with `--e2e`:** 2419 OK, 0 FAIL in both; 6 cases skipped with the Rust simulator, none with the Python one. They were 2401: the 18 more are `test_layers.py`'s 13 and `test_harness.py`'s 5, and no check of before is gone, by name, in those two; no other suite changed.
- **One run broke a rule:** while planning, three gates in a row ran in the scratch clone with no charger, some 11 minutes. The maintainer was told.
- Commit `d638563`, pushed to `rust-port` with the maintainer's yes. CI run 50163712970, green in its five jobs. In `rust`, on both architectures (501 s on x86_64, 437 s on aarch64): one unit's `target/` at a time, 373 to 558 MB each; every case of each unit (247, 594, 694, 689 and 4,400); `core-config`'s live tests on the runners' Python 3.12.3; 402 of 402 on both simulators; 13,009 random requests with no difference and the digest of always. `suites-rust-sim` 2350 OK, 0 FAIL, 6 cases skipped; `suites` 2234 OK each.

## Plan Change Log

## Review Triage Log

Four lenses (quick Q, adversarial A, edge cases E, verification gaps G), 31 findings in 18 rows: 0 high, 2 medium, 14 low, 2 false, 0 maybe-false; 10 rows patched, 1 deferred, 7 rejected. The index row is an intent gap: the maintainer settled it without reverting the code, since it touches three functions.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| A1, A2, E2, E3, E9 | An index past `i64` is saturated, and callers build keys from it; `next_index` can give one in use | medium | run: `_find` gives `99999999999999999999` and Python reads `dhcpc.<it>.status`; with the nearest end that key does not exist, so `ip_mode` would say static. The plan's "only a text differs" was false | intent_gap, settled: an error; patch |
| G3 | The pattern test has no octet from 200 to 249 and no uppercase key | medium | as filed: three changed patterns pass it | patch |
| G1 | No NaN or infinity to `js_round` and `js_to_fixed`, nor a negative that rounds to zero | low | as filed | patch |
| G2 | No port range with equal ends | low | as filed | patch: the domain, recorded again |
| Q4, A4, E4 (digits) | The patterns' `\d` lacks Unicode 17's U+11DE0 to U+11DE9 | low | run: `PROTECTED_RE` matches one in Python 3.15.3 | patch: no difference is left |
| Q4, A4, E5 (`js_to_fixed`) | Past 22 digits the last ones differ | low | run: 23 digits of 0.3 differ, 22 do not; callers use 6 at most | accepted by the maintainer; patch: the list |
| Q2, Q3, A3 | What is no configuration of texts gets another error, or one where the Python answers | low | run; AD-36 makes a configuration a dict of texts, and the program gives a `Config` | accepted by the maintainer; patch: the list |
| Q5, A5, E1 | The Data folder's test leaves an empty folder in the temporary one | low | ten in `/tmp` | patch |
| A6 | A pattern that does not compile matches nothing, in silence | low | true: `.ok()`; later units add patterns | patch: a `debug_assert!` |
| A12 | The spine and AD-34 still ask for a `[[size]]` | low | true | patch, after the gate says the lines: dated notes; the tickets are the product owner's |
| A13 | Only `tests/py.rs` says that they need Python 3.11 | low | true | patch: the comment goes to `common/mod.rs` |
| A10 | The check of `__all__` covers E02's seven modules only | low | true, and what E02-REQ-08 asks; E03 and E05 bring more units | deferred |
| A9 | The way to record again is not written, and drops `--messages` | false | run: `sh rust/unit.sh core-config record` gives the same recording, as `rust-anything.json` keeps `messages` | rejected; `domain.py` says the command, as it is recorded again anyway |
| Q1 | No gate in `audit.jsonl` | false | true of the story's state, not of the code: they wait for the charger, after these patches | rejected |
| Q6 | `test_layers.py` and `test_harness.py` fail in an sdist | low | true, but `rust-port` publishes no Python: the sdist is made from `main`'s `v` tags | rejected |
| A7 | `install`'s answer is ignored in the simulator | low | its catalog is a constant, and the Spanish goldens fail without it | rejected |
| A8, E8 | An English start parses the catalog | low | run, debug: 11 ms before, 34 ms now; C13 asks `install` to parse, at each call | rejected |
| A11, E6, E7 | Nothing checks `include_str!` paths in a unit; `unit.sh` with a local rustup; a `HOME` that ends in `//` | low | gate's `runtime` sees the port's; this uConsole has no rustup, and CI sets the toolchain; same folder, another text | rejected: new branches for cases nobody meets |

## Design Notes

- **The test of `__all__` reads C15 from `contract.yaml`** (its `core/…` and `device/…` lines, with a regex: PyYAML is not in the standard library), and fails if it does not find seven modules. A table copied into the test would let the contract move without it.
- **The helpers are a second copy on purpose** (AD-34): the program and the simulator share none, so a comparison of both can see a fault.
- **The extra check:** gate runs the unit's `cargo test`, so the live tests are inside it. In a scratch copy, a `Config` that reads a repeated key wrongly is gated twice: without `tests/config.rs` every check passes, and with it only `cargo test` fails. That is what "gate does not see it" means here.
- **The live tests run on CI's Python 3.12 too:** only characters that Unicode 15 already had, as `sim-data`'s.

## Verification

**Commands:**
- `sh rust/unit.sh UNIT build diff gate` in the order above -- `Gate passed.` five times
- each unit: fmt, `cargo clippy --all-targets` with and without `--features python-module`, `cargo test` -- pass; `rust-anything map --check`
- in `rust/`: fmt, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `rust-anything app replay .`, against the Rust binary and the Python one -- 402 of 402
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check` -- as the goldens
- `python3 -u tests/compare_sims.py --journals DIR` with the binary of before and with the new one, then `diff -r` -- no difference
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then without `AIROS_SIM` -- 0 FAIL, and every check of before still there, by name
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task above but those marked (orchestrator), in the working tree of the repository, and does not commit. It runs no `gate`, no battery, no `cargo test --workspace` and no `compare_sims.py` run of more than 12 devices: those, git and CI are the orchestrator's. What it checks itself, one command at a time: `sh rust/unit.sh UNIT build diff`; each unit's fmt, both clippys and tests; the workspace's fmt and clippy; `-p airos-tui-sim --test cli` and `-p airos-tui --test catalog`; `capture.py --check`; `tests/test_layers.py` and `tests/test_harness.py`. Nothing is written under `rust/obligations-decisions.toml` or `rust/DECISIONS.md`. The port's lines, counted as gate does (no blank lines, no comment lines, `src/port.rs` and `src/port/`), go in the report: over 1,002, it stops. Long runs go one at a time, and only while `/sys/class/power_supply/axp22x-ac/online` is 1. IF something does not behave as this plan says, THEN stop at that point and report it.
