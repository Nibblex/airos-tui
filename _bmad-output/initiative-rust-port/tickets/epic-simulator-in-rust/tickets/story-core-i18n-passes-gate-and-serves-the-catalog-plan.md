---
title: 'core-i18n passes gate and serves the catalog'
type: feature
ticket: '3'
created: '2026-12-14'
status: done
baseline_revision: 'd5e68a614da71128cf1c3203fea9d075fec816c8'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, airos_tui/core/i18n.py, airos_tui/locales/es.json, .github/workflows/tests.yml]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-07, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-22, E01-REQ-23, E01-REQ-24, INV-2, INV-7, INV-9

**Problem:** The Rust side has no unit yet: no catalog, no `tr()`, no Python `repr()` of a text, and nothing stops Rust code from using a msgid with no Spanish entry (AD-17, C6).

**Approach:** Bridge `airos_tui/core/i18n.py` as `airos-tui-core-i18n` into `rust/units/core-i18n/` (scaffold), record with `--messages` and non-ASCII inputs, port `N_` and `current_language` in `src/port.rs` over C6's API in `src/port/catalog.rs` and `src/port/repr.rs`, embed a copy of `es.json`, pass `gate` locally; add the catalog test in `rust/airos-tui/tests/catalog.rs` and `build` + `diff` of every unit to CI's `rust` job.

## Boundaries & Constraints

**Always:** INV-2 — the unit is done only when `rust-anything gate` passes on it locally, with its line in `rust/audit.jsonl`. INV-7 — no `unsafe`; `cargo clippy --all-targets -- -D warnings` passes on the unit and on the workspace. INV-9 — the catalog test guards every msgid literal of the Rust code. `src/port.rs` holds only the recorded exports (AD-24). Debug builds only; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story3/`, deleted at the end.

**Never:** change `airos_tui/locales/es.json`, `airos_tui/core/i18n.py` or `tests/test_i18n.py`; run `enable` or `shadow` (AD-23); run `gate` in CI (AD-32); write a `[[size]]` decision — over budget, stop and ask (E01-REQ-21); add `sim-data`'s helpers (story 1.4) or make `airos-tui` depend on a unit (story 1.6); push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-22 | Spanish or msgid | `set_language("es")`; `tr` of a msgid with an entry, of one without | the Spanish text; the msgid | — |
| E01-REQ-22.1, 22.2, 22.8 | placeholders | `{name}`, `{name!r}` with `Str("ñ'\"\n")`, `Num("3")` | `ñ'"` + newline; `'ñ\'"\n'`; `3` in both | unknown name: placeholder kept |
| E01-REQ-22.3 | `n_` | any text | unchanged | — |
| E01-REQ-22.4, 22.5 | language | `set_language("fr")`, then `current_language()` | `en` | — |
| E01-REQ-22.6, 22.7, 22.10 | detection | `AIROS_LANG`, `LC_MESSAGES` unset, `LC_ALL=""`, `LANG=ES_AR.UTF-8` | `es` | — |
| E01-REQ-22.11 | unknown language | `AIROS_LANG=pt`, `LANG=es` | `en`; `LANG` never read | — |
| E01-REQ-23 | msgid without Spanish | a scratch tree with `tr("No such msgid", &[])` in a `.rs` | the catalog check reports it | — |
| E01-REQ-23.1 | skipped files | same call under `target/`, or in a unit's generated `src/lib.rs` | not reported | — |
| E01-REQ-24 | catalogs in step | Rust copy with one Python key changed or missing | reported | — |

</frozen-after-approval>

## Code Map

- `rust-anything bridge . airos_tui/core/i18n.py --name airos-tui-core-i18n -o rust/units/core-i18n --end-state scaffold` (tried on a scratch copy): exports `N_` and `current_language`; keeps `tr` (`**kwargs`), `detect_language` (environment), `set_language` (`global`) in Python. Writes `Cargo.toml` (pyo3, serde_json with `preserve_order`, mimalloc; `[lints.clippy] all = warn`), `src/lib.rs` (generated; already has patch 0002's `allow`), `src/port.rs` (`pub fn n_(message: String) -> Result<String, String>`, `pub fn current_language() -> Result<String, String>`), `python/airos_tui_core_i18n/__init__.py`, `.gitignore` (`target/`, `.rust-anything/`, `*.so`), `README.md`, `rust-anything.json`, `build.rs`. Commit all of them, plus `Cargo.lock`, `cases.jsonl`, `recorded-from.json`.
- Gate facts (scratch, patched 5.3.1, Python 3.15.3): a trivial port passed all 19 checks in 20 s; build 12 s. `size` counts non-blank, non-comment lines of `src/port.rs` and `src/port/`, inline `#[cfg(test)]` modules included, `tests/` excluded; i18n.py counts 49 lines, so the budget is 3×49+50 = 197. Last gate state lives in ignored `.rust-anything/`; `rust/audit.jsonl` gets one line per gate. `map --check` exits 0 with the unit.
- `airos_tui/locales/es.json`: 1,814 entries, only `{name}` (1,508) and `{name!r}` (6) placeholders, no `{{`; 130 keys hold non-ASCII.
- `.github/workflows/tests.yml` job `rust`: per-unit fmt/clippy/test loop over `units/*/Cargo.toml` (picks the unit up as is); `map --check` last. `diff` needs `rust-anything build` first, and python3 (on the runners).
- `rust/airos-tui/Cargo.toml`: no dependencies yet; workspace lints; `clippy.toml` allows unwrap/expect/panic in tests.
- `tests/test_i18n.py` scans only `SOURCES`/`SIM_SOURCES` (Python): the unit's generated `python/` package does not reach it.

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/core-i18n/` -- run the bridge above -- E01-REQ-20.1
- [x] `rust/units/core-i18n/locales/es.json` -- byte copy of `airos_tui/locales/es.json` -- E01-REQ-22.9
- [x] `rust/units/core-i18n/inputs.jsonl` -- `N_` cases: Spanish, CJK, Arabic, emoji with modifiers, combining marks, NBSP, ZWJ, BOM, and made-up texts with the non-ASCII chars of the catalog's msgids (no real msgid: `runtime` rejects a recorded value found in the embedded `es.json`); then `XDG_DATA_HOME=/var/tmp/airos-tui-story3/xdg rust-anything record rust/units/core-i18n --messages --inputs rust/units/core-i18n/inputs.jsonl` -- E01-REQ-20.1, 20.2
- [x] `rust/units/core-i18n/src/port.rs` -- `pub mod catalog; pub mod repr;` and the two exports as thin wrappers over `catalog` -- AD-24
- [x] `rust/units/core-i18n/src/port/catalog.rs` -- C6: `Arg`, `tr`, `n_`, `current_language`, `set_language`, `detect_language`, `detect_language_from` -- E01-REQ-22 to 22.11
- [x] `rust/units/core-i18n/src/port/repr.rs` -- `repr(text) -> String` as CPython -- E01-REQ-22.8
- [x] `rust/units/core-i18n/tests/` -- cargo tests of the matrix's E01-REQ-22 rows and repr cases taken from CPython; no inline test modules (they count in `size`) -- E01-REQ-22
- [x] `rust/airos-tui/Cargo.toml`, `rust/Cargo.lock` -- `serde_json` as a dev-dependency -- catalog test
- [x] `rust/airos-tui/tests/catalog.rs` -- the catalog test, with tests of its own failure cases on scratch trees -- E01-REQ-23, 23.1, 24
- [x] `.github/workflows/tests.yml` -- after the per-unit loop: for each `rust/units/*/`, `rust-anything build` then `rust-anything diff` -- E01-REQ-19
- [x] local -- unit fmt and clippy `--all-targets -D warnings`, `cargo test`, `build`, `diff`, then `gate` (same `XDG_DATA_HOME`); over 197 lines in `size`, stop and ask -- E01-REQ-07, 20, 21
- [x] git, the full battery and CI -- not the implementer's: the orchestrator runs the battery, commits on `rust-port` and pushes after review, each push confirmed with the maintainer; the implementer makes no commit, no push and no other remote write -- E01-REQ-19

**Acceptance Criteria:**
- E01-REQ-20: WHEN the builder marks the story done, `rust/audit.jsonl` shall hold a passing `gate` line for `rust/units/core-i18n`.
- E01-REQ-07: `cargo clippy --manifest-path rust/units/core-i18n/Cargo.toml --all-targets -- -D warnings` shall pass.
- E01-REQ-20.2: the recording shall hold non-ASCII `N_` inputs from `inputs.jsonl`.
- E01-REQ-23: WHEN run on the real tree, the catalog test shall pass.
- E01-REQ-19: WHEN `rust-port` is pushed, the `rust` job shall run `diff` on `core-i18n` and pass on both architectures.

## Implementation Notes

- Implemented by a subagent from this plan. Deviation: the first `gate` failed only `runtime` (its line stays in `rust/audit.jsonl`): `N_` returns its input, and the 8 real catalog msgids in `inputs.jsonl` sit verbatim in the embedded `es.json`, which `runtime` reads as an included file holding recorded values. They were replaced by 3 made-up texts carrying every non-ASCII char the catalog's keys use; the 35 inputs are all non-ASCII (E01-REQ-20.2 holds). So the arch-epic's "`include_str!` of `es.json` passes `runtime`" holds only while no recorded value is a catalog text.
- `gate` then passed 19/19: 247 cases, `size` 148 lines for 49 of Python (budget 197).
- `repr` was also checked against CPython 3.15.3 over every code point; the catalog test's helpers return `Result`, since `allow-unwrap-in-tests` covers only test functions; its scratch trees live under `CARGO_TARGET_TMPDIR`.

- Correction to the first note: 34 of the 35 inputs hold non-ASCII; line 28 (controls) is ASCII only.

## Plan Change Log

- 2026-12-14, review finding Q6 (the `inputs.jsonl` task asked for real msgids, which `gate`'s `runtime` check rejects). Amended: the task now asks for made-up texts with the catalog's non-ASCII chars, and the `tr` Design Note now separates what C6 does not support from what Python raises on (Q3). Known-bad state avoided: a recording whose `N_` values sit in the embedded `es.json`, failing `runtime`. KEEP: all of the code as built; the implementer had already made this change and documented it, so no code was reverted or re-derived.

## Review Triage Log

Quick review (one context-free reviewer), 8 findings: 0 high, 2 medium, 4 low, 0 false, 0 maybe-false, 2 rejected as plan-only or routed to the plan.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `tests.yml` build-and-diff step runs from the root without `RUSTUP_TOOLCHAIN`, so `rust-anything build`'s cargo may skip the pinned toolchain | medium | rustup resolves `rust-toolchain.toml` from the current folder; the root has none; the install step already sets `RUSTUP_TOOLCHAIN` for the same reason; the uConsole has no rustup, so only CI shows it | patch |
| Q2 | `tr` forces the catalog's `LazyLock` in English: 190 KB parsed and 1,814 pairs kept | medium | `Option::as_ref(&CATALOG)` runs before the `SPANISH` filter; Python loads the catalog only in `set_language("es")`; C6 reaches the `airos-tui` binary, whose memory OKR-2 grades; also seen by the orchestrator on the step-03 diff | patch |
| Q3 | `fill`'s doc and a test name say Python raises on another conversion and a format spec | low | `"{a!s} {a!a} {a:>3}".format(a="x")` formats; unreachable today (only `{name}`, `{name!r}` in the catalog), but the text is false; direct correction | patch; Design Note fixed |
| Q4 | `catalog.rs`'s module doc says the catalog test fails "when the two differ" | low | `out_of_step` lets Rust-only keys pass (E01-REQ-24.1); direct correction | patch |
| Q5 | Implementation Notes: "the 35 inputs are all non-ASCII" | rejected | plan-only, no code defect; line 28 is ASCII only; note corrected by an appended line | — |
| Q6 | No real msgid left in the inputs against the task; the arch-epic still says `include_str!` passes `runtime` | low | the deviation was forced by `gate` (INV-2) and documented; the arch-epic's claim predates this change, which exposed it | plan amended (Plan Change Log); arch-epic deferred to the architect |
| Q7 | Scratch trees under `CARGO_TARGET_TMPDIR` can be read by the real-tree scan when the target folder is inside `rust/` under another name | low | default `rust/target/tmp` is skipped; a `CARGO_TARGET_DIR` such as `rust/build` is not; direct change of the scratch root | patch |
| Q8 | The bridged `current_language` reads the Rust language, which Python's `set_language` never writes; with `enable` it would stay `en` | low | AD-23 keeps `enable` out of E01 and admits from E02 only units whose exports read no module state; undocumented in the port; doc line | patch |

## Design Notes

- **API split.** `catalog.rs` is C6 for callers: `pub enum Arg<'a> { Str(&'a str), Num(String) }`, `tr(&str, &[(&str, Arg)]) -> String`, `n_(&str) -> &str`, `current_language() -> &'static str`, `set_language(&str) -> &'static str` (the language in use, as Python returns), `detect_language(Option<&str>) -> &'static str`. State: an `AtomicBool` for Spanish and a `LazyLock<Option<HashMap<String, String>>>` from `include_str!("../../locales/es.json")`; a catalog that fails to parse leaves English, as Python's `except` does. `port.rs` wraps: `Ok(catalog::current_language().to_owned())`.
- **`tr`.** No values: the text as is (Python formats only with values). With values: `{{`/`}}` become one brace; `{name}` and `{name!r}` look the name up; what C6 does not support (another conversion, a format spec) and what Python raises on (an unknown name, a lone brace) stay as written. Slice only at the ASCII brace positions `find` returns.
- **`detect_language_from(explicit, env: impl FnMut(&str) -> Option<String>)`** holds the logic; `detect_language` passes `std::env::var_os`, lossy. The sources are a lazy iterator, so the variable after a deciding one is never read; tests record the names read. One test re-runs its own binary with `Command::env` to prove the real-environment wrapper, since `set_var` is `unsafe` in edition 2024.
- **`repr`.** CPython's `unicode_repr`: `"` as the quote only when the text has `'` and no `"`; escape the quote and `\`; `\t \n \r`; other C0 and `\x7f` as `\xhh`; non-printable non-ASCII as `\xhh`, `\uhhhh` or `\Uhhhhhhhh`. Printable comes from std: `c` is non-printable when `str::escape_debug` escapes it after a first char, except 9 ranges Rust escapes and CPython prints (U+034F, 115F–1160, 17B4–17B5, 180B–180D, 180F, 3164, FE00–FE0F, FFA0, E0100–E01EF). Measured over every code point: Rust 1.99.1 against CPython 3.15.3 (Unicode 17.0.0), no other difference. Golden: `'ñ\'"\n'`, `"it's"`, `'\x80\xa0\xad'`, `'\u200b\u2028\u3000\ue000\u0378\ufeff'`, `'😀\U0010ffff'`.
- **Catalog test.** A small lexer over every `.rs` under `rust/` that skips comments, strings, raw strings and char literals, finds the identifiers `tr` and `n_` followed by `(`, and decodes a string literal first argument (escapes and `\`-newline). Skips any `target/` folder, and `lib.rs`, `js.rs`, `pyconv.rs`, `pynum.rs` only directly under `units/*/src/` (generated; `airos-tui/src/lib.rs` is still read). Both catalogs parse as `HashMap<String, String>`; Rust-only keys pass (E01-REQ-24.1). Tests that need a msgid with no entry pass it through a variable, which the test does not read.
- Tests that change the language share one `Mutex` per test file: the language is process-wide.

## Verification

**Commands:**
- `cargo fmt --manifest-path rust/units/core-i18n/Cargo.toml --check` and `cargo clippy --manifest-path rust/units/core-i18n/Cargo.toml --all-targets -- -D warnings` -- pass
- `cargo test --manifest-path rust/units/core-i18n/Cargo.toml` -- pass
- in `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `rust-anything build rust/units/core-i18n && rust-anything diff rust/units/core-i18n` -- all cases match
- `rust-anything gate rust/units/core-i18n` -- `Gate passed.`, `size` at most 197 lines, a new line in `rust/audit.jsonl`
- `rust-anything map --check` -- exit 0
- `cmp airos_tui/locales/es.json rust/units/core-i18n/locales/es.json`; `git diff --stat d5e68a6 -- airos_tui tests/test_i18n.py` -- identical; empty
- `python3 -u tests/run.py --e2e` once at the end, tree untouched while it runs -- 0 FAIL
- CI after the push -- `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`, with the diff step on `core-i18n`

**Results (2026-12-14, on the uConsole, after the review's patches):**
- Unit: fmt, clippy `--all-targets --locked -D warnings` and `cargo test --locked` pass (12 tests, 31 assertions). Workspace: fmt, clippy and `cargo test --locked` pass (the catalog test's 7).
- `rust-anything build` and `diff`: 247/247. `map --check`: exit 0. `cmp` of the two catalogs: identical. No change under `airos_tui/` or `tests/test_i18n.py` since `d5e68a6`; no `enable` block.
- `gate`, run by the orchestrator with a scratch `XDG_DATA_HOME` (left empty): passed 19/19, `size` 151 lines in 3 files for 49 of Python (3.1x, budget 197). `rust/audit.jsonl` keeps all four runs: the failing `runtime` one, and three passes.
- `python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 464 s; `test_emu6`, `test_emu6_pages` and `test_emu8` ran (15, 25 and 29 OK), none skipped; e2e 87 OK in 27 groups.
- Commit `46cf070`, pushed to `rust-port` with the maintainer's yes (with the four commits before it). CI run 49230108731: `rust` green on `ubuntu-24.04` (50 s) and `ubuntu-24.04-arm` (40 s), on the cache of the patched rust-anything; the unit's fmt, clippy and tests, then `build` and `diff` of `rust/units/core-i18n` with `RUSTUP_TOOLCHAIN` 1.99.1: 247/247; `suites` green on Python 3.10 and 3.x. `diff` printed two notes, not failures: recorded under Python 3.15.3 and replayed under the runner's 3.12.3, and in another time zone.
