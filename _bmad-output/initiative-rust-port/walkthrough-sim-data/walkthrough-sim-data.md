# Walkthrough: sim-data passes gate, airView proved by fingerprints

Target: `676868b` on `rust-port` (the unit, after the review's patches), with `76aa0ea` closing the plan. Story: [story-sim-data-passes-gate-airview-proved-by-fingerprints.md](../tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints.md); plan: [its plan](../tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints-plan.md).

Review complete (2026-12-14): every block accepted.

## [x] 1. Intent — done (second opinion: everything callers use has a counterpart; three notes for later stories)

> `sim-data`, the first unit on top of a gated unit (`core-i18n`), passes gate with the simulator's helpers, CPython's `Random` and the tables, and `airview_payload` matches the Python's by sha256 fingerprints (AD-25, AD-26). Its helpers and JSON writer serve stories 5 onward.

Source: the story's Description, verbatim. `airview_payload` stays out of the recording (190 KB per case, about 38 MB for 200 cases), so a live comparison with `python3 -I` proves it instead.

## [x] 2. Broad strokes — done (demo: Rust and Python outputs identical)

`airos_simulator/data.py` becomes the unit crate `airos-tui-sim-data`: four recorded exports over four modules, proved by `gate` and by tests that ask the repository's Python.

1. [src/port.rs:20](../../../rust/units/sim-data/src/port.rs#L20) — the four exports `gate` records, thin over `src/port/`.
2. [src/port/py.rs:64](../../../rust/units/sim-data/src/port/py.rs#L64) — how the helpers read a value as Python sees it (JSON plus the bridge's markers).
3. [src/port/airview.rs:38](../../../rust/units/sim-data/src/port/airview.rs#L38) — `airview_payload`, kept out of the recording.
4. [tests/fingerprints.rs:71](../../../rust/units/sim-data/tests/fingerprints.rs#L71) — its proof: 61 sha256 against `python3 -I`.
5. [Cargo.toml:18](../../../rust/units/sim-data/Cargo.toml#L18) — `core-i18n` as a path dependency without bindings, which `size` leaves out as gated.

## [x] 3. Bridge, dependency and recording — done (test: 48 of 52 new inputs equal, the rest beyond the bridge; second opinion: every value the simulator sends is recorded)

The bridge wrote the crate with `airview_payload` kept ([rust-anything.json:86](../../../rust/units/sim-data/rust-anything.json#L86)). `core-i18n` comes in with `default-features = false` ([Cargo.toml:18](../../../rust/units/sim-data/Cargo.toml#L18)), so no second PyO3 module or allocator. The recording ran with `--messages` on 384 input lines ([inputs.jsonl](../../../rust/units/sim-data/inputs.jsonl)): 594 cases ([cases.jsonl](../../../rust/units/sim-data/cases.jsonl), [recorded-from.json](../../../rust/units/sim-data/recorded-from.json)); the passing gates are the last lines of [audit.jsonl](../../../rust/audit.jsonl).

## [x] 4. The exports and `_cc` — done (formal review: 8 patches applied, one finding deferred to story 6; changed during review)

Each export keeps the bridge's parameter types (AD-24): `channels_of` takes any value and reads it as `_cc` does; the `regdomain_*` take `i64`.

- [src/port.rs:20](../../../rust/units/sim-data/src/port.rs#L20) `channels_of`: channels as `{"$tuple": …}`, as the recording writes tuples.
- [src/port.rs:31](../../../rust/units/sim-data/src/port.rs#L31) `regdomain_v8`, [src/port.rs:63](../../../rust/units/sim-data/src/port.rs#L63) `regdomain_v6`, [src/port.rs:89](../../../rust/units/sim-data/src/port.rs#L89) `country_options`.
- [src/port/tables.rs:344](../../../rust/units/sim-data/src/port/tables.rs#L344) `cc`: `TypeError`/`ValueError` read as 0, an int beyond `i64` too, the infinity `OverflowError` passed on; [tables.rs:328](../../../rust/units/sim-data/src/port/tables.rs#L328) and [:336](../../../rust/units/sim-data/src/port/tables.rs#L336) the lookups.

## [x] 5. Reading Python values — done (test: 29 of 32 new values equal; the rest documented)

Values arrive as the bridge's JSON; `kind` turns them into Python's kinds, markers included, and every helper matches on that.

- [src/port/py.rs:64](../../../rust/units/sim-data/src/port/py.rs#L64) `kind` and [:78](../../../rust/units/sim-data/src/port/py.rs#L78) `object_kind` (markers by exact name, escaped dicts, instances).
- [py.rs:122](../../../rust/units/sim-data/src/port/py.rs#L122) `py_type`, [:140](../../../rust/units/sim-data/src/port/py.rs#L140) `py_str`, [:148](../../../rust/units/sim-data/src/port/py.rs#L148) `py_repr` (a text through `core-i18n`'s `repr`, imported at [:16](../../../rust/units/sim-data/src/port/py.rs#L16)), [:205](../../../rust/units/sim-data/src/port/py.rs#L205) `bytes_repr`.
- [py.rs:229](../../../rust/units/sim-data/src/port/py.rs#L229) `float_repr` and [:390](../../../rust/units/sim-data/src/port/py.rs#L390) `dumps` (`json.dumps` with its defaults, separators as a parameter).

## [x] 6. Python's `int()` — done (test: 7,500 perturbed inputs equal but the documented i64 limit; second opinion: NUL handling fixed; changed during review)

`py_int` reads a text as `int()` does: Python's whitespace around it, a sign, decimal digits of any script with single `_` between them, the 4,300-digit limit, and the error text with the repr cut at 200. Two known differences: an int beyond `i64`, and a NUL after more than 4,300 digits.

- [src/port/py.rs:300](../../../rust/units/sim-data/src/port/py.rs#L300) `py_int`, [:304](../../../rust/units/sim-data/src/port/py.rs#L304) `parse_int`, [:329](../../../rust/units/sim-data/src/port/py.rs#L329) `int_error`.
- [py.rs:37](../../../rust/units/sim-data/src/port/py.rs#L37) the Unicode 17 digit table, [:277](../../../rust/units/sim-data/src/port/py.rs#L277) `py_isspace`.
- [py.rs:349](../../../rust/units/sim-data/src/port/py.rs#L349) `py_int_of`: `int(x)` of any value (bools, floats, bytes, `TypeError` for the rest).

## [x] 7. CPython's `Random` — done (test: 27,000 interleaved draws equal; demo: the --seed 1 tokens equal)

MT19937 seeded as `random.seed(int)` seeds it, with the three draws the simulator uses.

- [src/port/pyrandom.rs:17](../../../rust/units/sim-data/src/port/pyrandom.rs#L17) `new` and [:36](../../../rust/units/sim-data/src/port/pyrandom.rs#L36) `init_by_array`.
- [pyrandom.rs:85](../../../rust/units/sim-data/src/port/pyrandom.rs#L85) `random`, [:92](../../../rust/units/sim-data/src/port/pyrandom.rs#L92) `getrandbits` (32-bit words, least significant first, for C5's tokens), [:105](../../../rust/units/sim-data/src/port/pyrandom.rs#L105) `gauss` with `gauss_next`.

## [x] 8. `airview_payload` — done (test: 300 more combinations equal; demo: identical spectra)

The Python's float order, `round_ties_even`, `libm::erf`, and the draws in the Python's order; counts in `i128`, written as `$int` past `i64`, so every `i64` frame matches.

- [src/port/airview.rs:13](../../../rust/units/sim-data/src/port/airview.rs#L13) `av_mean`, [:25](../../../rust/units/sim-data/src/port/airview.rs#L25) `av_pmf`, [:38](../../../rust/units/sim-data/src/port/airview.rs#L38) `airview_payload`.

## [x] 9. The tables — done (test and demo: the eight starting configurations and board.info equal)

All of `data.py`'s data in its order, but its two regexes; dicts as ordered slices, computed lists computed as the comprehensions do; `#[rustfmt::skip]` keeps the Python's layout (1,208 lines in `size` without it, 1,053 with it, for a budget near 1,211).

- [src/port/tables.rs:18](../../../rust/units/sim-data/src/port/tables.rs#L18) the templates, [:160](../../../rust/units/sim-data/src/port/tables.rs#L160) `V8_EXTRA` with its comments in `concat!`.
- [tables.rs:270](../../../rust/units/sim-data/src/port/tables.rs#L270) `BOARD`, [:301](../../../rust/units/sim-data/src/port/tables.rs#L301) `CHANNELS`, [:315](../../../rust/units/sim-data/src/port/tables.rs#L315) `COUNTRIES`.
- [tables.rs:408](../../../rust/units/sim-data/src/port/tables.rs#L408) `ap`, [:424](../../../rust/units/sim-data/src/port/tables.rs#L424) `SURVEY_APS`, [:455](../../../rust/units/sim-data/src/port/tables.rs#L455) `countdown`.

## [x] 10. Proved against `python3 -I` — done (tests: every mutation caught; Python 3.11 or newer needed, documented; changed during review)

Every test asks the repository's Python live, and fails without it.

- [tests/common/mod.rs:14](../../../rust/units/sim-data/tests/common/mod.rs#L14) the runner.
- [tests/py.rs:47](../../../rust/units/sim-data/tests/py.rs#L47) `int()`, [:122](../../../rust/units/sim-data/tests/py.rs#L122) `isspace`, [:132](../../../rust/units/sim-data/tests/py.rs#L132) digits, [:261](../../../rust/units/sim-data/tests/py.rs#L261) type/str/repr/dumps/int on marker values, [:352](../../../rust/units/sim-data/tests/py.rs#L352) 3,000 float reprs.
- [tests/pyrandom.rs:33](../../../rust/units/sim-data/tests/pyrandom.rs#L33) seven seeds bit for bit; [tests/tables.rs:111](../../../rust/units/sim-data/tests/tables.rs#L111) the tables and their order.
- [tests/fingerprints.rs:28](../../../rust/units/sim-data/tests/fingerprints.rs#L28) the 61 combinations; [:91](../../../rust/units/sim-data/tests/fingerprints.rs#L91) the rerun without `python3` (E01-REQ-26).

## [x] 11. Periphery — done (test: the generated files are the bridge's, byte for byte)

- [src/lib.rs](../../../rust/units/sim-data/src/lib.rs), [src/js.rs](../../../rust/units/sim-data/src/js.rs), [src/pyconv.rs](../../../rust/units/sim-data/src/pyconv.rs), [src/pynum.rs](../../../rust/units/sim-data/src/pynum.rs), [python/airos_tui_sim_data/__init__.py](../../../rust/units/sim-data/python/airos_tui_sim_data/__init__.py), [build.rs](../../../rust/units/sim-data/build.rs), [README.md](../../../rust/units/sim-data/README.md), [.gitignore](../../../rust/units/sim-data/.gitignore) — generated by the bridge, untouched.
- [deferred-work.md](../deferred-work.md) — two entries for the architect: the real `size` budget, and `RULES.md`'s Spanish rule.
- Notes in [story 5](../tickets/epic-simulator-in-rust/tickets/story-sim-cfgfile-and-sim-frames-pass-gate-on-top-of-sim-data.md) and [story 6](../tickets/epic-simulator-in-rust/tickets/story-airos-tui-simulator-serves-airos-8-login-configuration-and-t.md).
