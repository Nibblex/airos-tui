# Review log: walkthrough-sim-data

Target: rust-port 676868b (story 1.4's unit, after the quick review's patches) and 76aa0ea (plan closed); baseline 740d2e1.

## 1 — whole target — narrative created

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T14:31:45-03:00

- Action: wrote narrative with 11 blocks (intent, broad strokes, 8 slices, periphery); Draw offered for the whole change.
- Result: build already verified: gate 19/19 (size 1,053), battery 2257 OK, CI run 49347089289 green on both architectures; quick review 7 findings (3 patched, 2 deferred, 2 rejected).
- Evidence: ../tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints-plan.md

## 2 — block 1 (intent) — second opinion

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:18:33-03:00

- Action: fresh explore subagent (ses_d8a3ccc71ffeI0hunEtbJ892BG) listed every name callers take from data.py (airos_simulator/, tests/) and checked its Rust counterpart; texts and tables compared by a read-only script.
- Result: everything has a counterpart with equal values and order, except BACKUP_PART_RE and PASSWORD_RE (left out on purpose). Findings, all open: (a) PASSWORD_RE is also used by web8.py:115,351, not only device.py as tables.rs:4 says; (b) regdomain_v8/v6 take i64 while web8.py:132 and web6.py:56 pass text: native callers must apply tables::cc first and pass 484 as the default; (c) test_wireless.py:723 mutates S.BOARD[8] for a running simulator, which AD-29/C3 do not route (AD-29 treats BOARD as server-less data) — a story 1.12 gap; PPPOE_SESSION's mutation (test_pppoe.py:162) sits inside the Python-only S.Handler case. Other remarks by design (, , static tables, lookups left to callers).

## 3 — block 1 — second opinion's findings handled; block accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:46:42-03:00

- Action: user chose the proposal: (a) fixed tables.rs's module doc (PASSWORD_RE also used by web8.py), gate re-run 19/19 (size 1,053, audit.jsonl); (b) note on story 6 (regdomain_* take i64, callers apply tables::cc and the 484 default; regexes native); (c) note on story 12 and a deferred-work.md entry for the architect (BOARD changed under a running simulator, test_wireless.py:723).
- Result: (a) fixed, (b) and (c) deferred to stories 6 and 12. User accepted block 1.

## 4 — block 2 — demo

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:49:15-03:00

- Action: scratch binary on airos-tui-sim-data (default-features = false, debug, built into the unit's ignored target/) and a python3 -I script printed the same summary: regdomain_v8(724) and (999), channels_of(" ٤٨٤ "), airview_payload for (3, 5745, 20), (2, 5500, 40), (2^63-1, 5745, 20) with length, sha256 and heads.
- Result: outputs identical. A first run differed only in the demo's own printer (Value::to_string of a $int marker); printing through py::dumps fixed it. Pass.
- Evidence: demo-sim-data.md

## 5 — block 2 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:50:14-03:00

- Result: user moved on to block 3 after the demo; block 2 accepted.

## 6 — block 3 — test

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:52:16-03:00

- Action: channels_of through the built PyO3 module vs data.channels_of on 52 inputs outside the recording (NUL, fullwidth sign, Javanese and math digits, \x1c/\x1f, lone surrogate, 4,301 digits, bytes/bytearray/memoryview, floats, big ints, containers, Decimal, Fraction, __int__/__index__ objects); regdomain_v8 with text.
- Result: 48 equal; 4 differ, all kinds the bridge cannot carry (Decimal and Fraction refused by pyconv; __int__/__index__ objects cross as instances → 0); the simulator passes only str, None and int. regdomain_v8("840") stops in the binding (typed i64), as story 6's note says. Accepted as-is.
- Evidence: test-channels-of.md

## 7 — block 3 — second opinion

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:55:12-03:00

- Action: fresh explore subagent (ses_d8a1a6019ffeDqmWS7jtEmE6M1) traced every call site of _cc, channels_of, regdomain_v8/v6 and the values that reach them, against inputs.jsonl.
- Result: _cc's inputs (None, "", ASCII digits known or not, padded text, ints) are all recorded through channels_of. Gap reported: web8.py:132-133 and web6.py:55-57 pass cc as text to regdomain_v8/v6, recorded only with ints (the bridge typed cc as i64). Checked in Python: regdomain_*(x) == regdomain_*(_cc(x)) for the 88 texts and None of the recording (widths 5-80), so native callers applying tables::cc first (story 6's note) match, both halves recorded. Accepted as-is; ints beyond i64 in regdomain: not reachable.

## 8 — block 3 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T15:58:56-03:00

- Result: user accepted block 3 after the test and the second opinion.

## 9 — block 4 — formal review (bmad-code-review)

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:19:11-03:00

- Action: four lenses (blind-hunter, edge-case-hunter, verification-gap, intent-alignment) on 740d2e1..HEAD of port.rs and tables.rs; 25 raw findings triaged in the session scratchpad; results in the plan's Code Review section.
- Result: 2 decision-needed, 7 patch, 10 rejected. User chose the recommended options: (1) keep cc: i64 and document the tables::cc + 484 recipe (now a patch); (2) keep tables::cc's 0 for ints beyond i64, deferred to story 6 (note and deferred-work.md). Correction to entry 7: an int beyond i64 does reach web8.py:85 through a restored backup with a 20-digit radio.countrycode (not validated).
- Open: 8 patches — how to handle them (asked).

## 10 — block 4 — code review's patches applied

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:23:28-03:00

- Action: user chose "apply every patch": 8 patches in port.rs, tables.rs and tests/tables.rs (see the plan's Code Review section).
- Result: fixed. A duplicated BOARD key now fails tables_match_data_py_in_its_order (mutation checked, reverted); gate 19/19 again (size 1,053; 16 tests, 47 assertions); diff 594/594; catalog test and map --check pass.
- Open: commit; the user decides when block 4 is done.

## 11 — block 4 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:33:19-03:00

- Result: user ended the code review ("avanza") and moved on; block 4 accepted, changed during review (8a54803).

## 12 — block 5 — test

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:36:01-03:00

- Action: scratch binary on py.rs vs python3 -I on 32 bridge values outside tests/py.rs: dicts with tuple, mixed, big-int, -inf and -0 keys; nested sets; escaped marker-like dicts; NaN and big ints inside dicts; floats at the fixed/exponent boundaries (1e16, 9999999999999998.0, 1e-4, 9.999999999999999e-05, subnormal); quote mixes; controls, U+2028 and emoji in dumps; bytes with both quotes; a lone surrogate; an instance.
- Result: 29 of 32 equal in type, str, repr, dumps (both) and int. Differences, all documented: int(1e21) and int(1e22) give INT_TOO_LARGE; $utf16 is named by its key (unreachable from native code). Accepted as-is.
- Evidence: test-py-helpers.md

## 13 — block 5 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:40:24-03:00

- Result: user accepted block 5 after the test.

## 14 — block 6 — test

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:42:23-03:00

- Action: 6,000 perturbed texts and 1,500 bytes (seed 20261214) through py::py_int_of (scratch binary) vs int() on python3 -I.
- Result: 6,981 equal (2,863 ints, 4,020 invalid literals with their exact text, 98 digit-limit errors); 519 beyond i64 give the documented INT_TOO_LARGE; no other difference. Accepted.
- Evidence: test-py-int.md

## 15 — block 6 — second opinion

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:47:13-03:00

- Action: fresh subagent (ses_d89ecd779ffeYNYq261KuMVaIc) checked py_int/py_int_of against CPython 3.12.3's longobject.c and unicodeobject.c, with python3 -I one-liners on 3.15.3.
- Result: no other difference in parsing ASCII or valid Unicode texts. Open: (1) the NUL difference is wider than the plan's note says: CPython reads up to the first NUL, so any valid literal of more than 4,300 digits before a NUL (spaces before it, anything after, bytes too: b"1"*4301+b"\x00\x80") gives the limit error, the port "invalid literal"; (2) INT_TOO_LARGE's doc calls it "the one documented difference" while py_int_of also names $utf16 by its key; (3) ZEROS and core-i18n's repr follow Unicode 17 (CPython 3.15), CI's 3.12 has 15.0 (tests avoid the newer chars; py_int's doc does not say); (4) unreachable: a class name over 200 chars in the TypeError, and a $int over 4,300 digits.

## 16 — block 6 — second opinion's findings fixed (option A)

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:51:31-03:00

- Action: user chose A: parse_int and py_int_of's bytes read up to the first NUL as CPython; docs of INT_TOO_LARGE and py_int (one difference left on texts and bytes; Unicode 17 digits); TypeError cuts the type name at 200; tests/py.rs gained 10 NUL texts, 3 NUL bytes values and a 300-char class name.
- Result: fixed. fmt, clippy, the unit's tests, diff 594/594 pass; gate 19/19 again (size 1,063); catalog test and map --check pass. The unreachable $int over 4,300 digits stays as is.

## 17 — block 6 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:54:03-03:00

- Result: user accepted block 6, changed during review (5dfd4ae).

## 18 — review — user constraint

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:56:10-03:00

- Result: user's standing instruction from block 7 on: do not offer Test or Demo moves; run the fitting tests and demos on each block without asking, then present their results. The user still accepts each block.

## 19 — block 7 — test and demo

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T16:56:35-03:00

- Action: test: 9 seeds × 3,000 interleaved draws (random, gauss with several mu/sigma, getrandbits k 0–200) on one generator each, Rust vs python3 -I, floats by bits. Demo: the first four 128-bit tokens of --seed 1 (C5), both sides.
- Result: 27,000 of 27,000 draws equal (gauss_next survives other draws as in CPython); the four tokens identical. Pass.
- Evidence: test-demo-random.md

## 20 — block 7 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:01:44-03:00

- Result: user accepted block 7.

## 21 — block 8 — test and demo

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:03:20-03:00

- Action: test: 300 (frame, own, bw) combinations outside tests/fingerprints.rs (seed 8), odd values included (own 0, −1, 10^6; widths 0, 25, 160, −20; frames −2^31, 2^62), sha256 Rust vs python3 -I. Demo: latestPower sparklines (max per 25 MHz) for (0, 5745, 20), (2, 5745, 20), (0, 5180, 80), both sides.
- Result: 300 of 300 hashes equal; the three sparklines and hashes identical (own channel, neighbour at 5500 MHz on busy frames). Pass.
- Evidence: test-demo-airview.md

## 22 — block 8 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:04:31-03:00

- Result: user accepted block 8 and asked to commit.

## 23 — block 9 — test and demo

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:05:03-03:00

- Action: built Device.__init__'s eight starting configurations (8/6 × bridge/router × AP/station: templates + extra + STATION, parsed as parse_cfg) and board.info for 8 and 6 from tables.rs (scratch binary) and from data.py (python3 -I), compared as json.dumps text.
- Result: all ten identical (164/169 keys on airOS 8, 129 to 142 on airOS 6; STATION switches mode and wpasupplicant). Pass.
- Evidence: test-demo-tables.md

## 24 — block 9 — accepted

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:05:58-03:00

- Result: user accepted block 9.

## 25 — block 10 — tests

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:19:33-03:00

- Action: (1) the unit's cargo tests with python3 → CPython 3.10.22 and 3.14.10; (2) eight mutations in a scratch copy (float_repr, isspace, gauss_next, a V8_EXTRA value, airView's neighbour level, dumps of U+007F, NUL in parse_int, regdomain_v8's DFS code), cargo test --no-fail-fast each, and build + diff for the export.
- Result: 3.14 passes all; 3.10 fails 2 py tests on one message: 3.10 writes "Exceeds the limit (4300) for …", 3.11+ "(4300 digits)"; the port follows 3.15/3.12 (open: document or adapt). Every mutation caught: 1–7 by cargo tests (named in the evidence), 8 by diff (592/594), not by cargo tests, as designed.
- Evidence: test-tests.md

## 26 — block 10 — decision and acceptance

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:23:35-03:00

- Action: user chose option 1: documented in tests/py.rs's header that the tests need Python 3.11 or newer, and beside py.rs's digit-limit message that it is CPython 3.11+'s wording. gate re-run since py.rs changed (a comment): 19/19, size 1,063.
- Result: fixed (documented). User accepted block 10.

## 27 — block 11 — test

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:23:49-03:00

- Action: re-ran the story's bridge command on a git-archive copy of HEAD and compared every generated file with the committed one.
- Result: lib.rs, js.rs, pyconv.rs, pynum.rs, python/__init__.py, build.rs, README.md and .gitignore byte-identical; rust-anything.json differs only by record's "messages": true, Cargo.toml only by the story's three dependencies. Pass.
- Evidence: test-generated.md

## 28 — review — wrap-up

Session: ses_d8ca5e78effeFrxuzKMLz4Pxye · Timestamp: 2026-12-14T17:27:15-03:00

- Action: user accepted block 11 and the wrap-up: commit, push rust-port with the user's yes, check CI, archive in the project wiki. Story 5's note updated (size 1,063, ~148 lines left).
- Result: review complete; every block accepted. Changed during review: tables.rs's doc (block 1), the code review's 8 patches (block 4), py_int's NUL handling (block 6), the Python 3.11+ note (block 10); gate 19/19 after each. Deferred: BOARD under a running simulator (story 12, architect), the int beyond i64 at web8.py:85 (story 6).
- Open: CI of the push (recorded in the wiki).
