---
id: 3
type: story
title: "core-i18n passes gate and serves the catalog"
parent: epic-simulator-in-rust
covers: [E01-REQ-07, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-22, E01-REQ-23, E01-REQ-24]
okrs: []
invariants: [INV-2, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, airos_tui/core/i18n.py, airos_tui/locales/es.json]
after: [1, 2]
refined: true
hitl: false
risk: medium
---

# core-i18n passes gate and serves the catalog

## Description

The first unit, `core-i18n`, passes gate with the embedded catalog and C6's API, and the catalog test guards every msgid of the Rust code (AD-17). It gives `repr.rs` to story 4 and the catalog to stories 6 onward.

## Requirements

- **E01-REQ-20.1 — Bridged as the spine says:** The builder shall bridge `airos_tui/core/i18n.py` as `airos-tui-core-i18n` into `rust/units/core-i18n/`, end state `scaffold`, recording with `--messages`.
- **E01-REQ-20.2 — Non-ASCII recorded:** The recording shall include non-ASCII inputs for every export that takes text (AD-9).
- **E01-REQ-20 — Gate:** `rust-anything gate` shall pass on `core-i18n`, recorded in `rust/audit.jsonl`, before the builder marks this story done.
- **E01-REQ-21 — Size budget:** IF `core-i18n`'s port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer for a `[[size]]` decision.
- **E01-REQ-07 — `N_` passes clippy:** The bindings that the bridge generates for `N_` shall pass `cargo clippy --all-targets -- -D warnings` on the unit.
- **E01-REQ-22 — Spanish or the msgid:** `tr(msgid, values)` shall return the Spanish entry when the language is `es` and the entry exists, and otherwise the msgid.
- **E01-REQ-22.1 — Text placeholders:** `tr` shall replace `{name}` with a value's text, and `{name!r}` with Python's `repr()` of a `Str` value.
- **E01-REQ-22.2 — Number placeholders:** `tr` shall write a `Num` value's text unchanged in both `{name}` and `{name!r}`.
- **E01-REQ-22.3 — `n_`:** `n_(msgid)` shall return the msgid unchanged.
- **E01-REQ-22.4 — Set the language:** `set_language(lang)` shall choose Spanish for `es` and English for any other value.
- **E01-REQ-22.5 — Read the language:** `current_language()` shall return the language that `set_language` chose last.
- **E01-REQ-22.6 — Where the language comes from:** `detect_language(explicit)` shall take the first non-empty value of `explicit`, `AIROS_LANG`, `LC_ALL`, `LC_MESSAGES` and `LANG`.
- **E01-REQ-22.7 — Cut:** `detect_language` shall cut that value at its first `.`, `_` or `-`.
- **E01-REQ-22.10 — Lower case:** `detect_language` shall compare the cut value in lower case.
- **E01-REQ-22.11 — Unknown language:** IF the cut value is neither `en` nor `es`, THEN `detect_language` shall return `en` without reading the next variable.
- **E01-REQ-22.8 — One `repr`:** `src/port/repr.rs` shall write Python's `repr()` of a text as CPython does, for quotes, backslashes, control and non-ASCII characters.
- **E01-REQ-22.9 — Embedded catalog:** The unit shall embed `rust/units/core-i18n/locales/es.json`, seeded as a copy of `airos_tui/locales/es.json`.
- **E01-REQ-23 — Msgid without Spanish:** IF a `.rs` file under `rust/` passes `tr(` or `n_(` a literal with no entry in the Rust `es.json`, THEN the catalog test shall fail.
- **E01-REQ-23.1 — What the test reads:** The catalog test, `rust/airos-tui/tests/catalog.rs`, shall skip `target/` and the generated `lib.rs`, `js.rs`, `pyconv.rs` and `pynum.rs`.
- **E01-REQ-24 — Catalogs in step:** IF a key of `airos_tui/locales/es.json` is missing from the Rust copy or has another value there, THEN the catalog test shall fail.
- **E01-REQ-24.1 — Rust-only entries:** An entry that only the Rust code uses shall live only in the Rust `es.json`.
- **E01-REQ-19 — Diff in CI:** CI's `rust` job shall run `rust-anything diff` on `core-i18n`.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: `airos_tui/locales/es.json`, `airos_tui/core/i18n.py` and `tests/test_i18n.py`.
- Must not change: `src/port.rs` holds only the recorded exports; helpers and the catalog code live under `src/port/` (AD-24).
- Out: `enable` and `shadow` (AD-23).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-20, E01-REQ-20.1, E01-REQ-20.2 | `rust-anything gate` on `core-i18n` | Passes; `rust/audit.jsonl` holds the result | Gate |
| E01-REQ-07 | `cargo clippy --manifest-path rust/units/core-i18n/Cargo.toml --all-targets -- -D warnings` | Passes | Shell |
| E01-REQ-22 | `set_language("es")`, then `tr` of a msgid with an entry, and of one without | The Spanish text; the msgid | `cargo test` |
| E01-REQ-22.1, E01-REQ-22.2, E01-REQ-22.8 | `{name}` and `{name!r}` with `Str("ñ'\"\n")` and `Num("3")` | Python's text and `repr()`, and `3` | `cargo test`, cases taken from CPython |
| E01-REQ-22.4, E01-REQ-22.5 | `set_language("fr")`, then `current_language()` | `en` | `cargo test` |
| E01-REQ-22.6, E01-REQ-22.7, E01-REQ-22.10, E01-REQ-22.11 | `AIROS_LANG` and `LC_MESSAGES` unset, `LC_ALL=` empty, `LANG=ES_AR.UTF-8`; then `AIROS_LANG=pt`, `LANG=es` | `es`; then `en`, with `LANG` not read | `cargo test` |
| E01-REQ-23 | A test adds `tr("No such msgid", &[])` under `rust/` | The catalog test fails | `cargo test` |
| E01-REQ-24 | A test changes one value of the Rust `es.json` | The catalog test fails | `cargo test` |
| E01-REQ-23.1 | `tr("No such msgid", &[])` planted under `rust/target/` | The catalog test passes | `cargo test` |
| E01-REQ-19 | A push | The `rust` job runs `diff` on `core-i18n`, green | CI |

Verify: `rust-anything gate` passes on `core-i18n`; `cargo clippy --manifest-path rust/units/core-i18n/Cargo.toml --all-targets -- -D warnings` passes; the catalog test passes, and fails when a test adds a msgid with no Spanish entry.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-19 to E01-REQ-24), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, section Story seam contracts (C6, the catalog test), Invariants and decisions (AD-21, AD-23, AD-24)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Invariants and decisions (AD-1, AD-4, AD-5, AD-9, AD-17), Consistency conventions

## Notes

- Decision: 2026-12-13 — Only `N_` and `current_language` cross the bridge; `tr` and `detect_language` stay in the Python, and `cargo test` proves their Rust versions (arch-epic, Context).
