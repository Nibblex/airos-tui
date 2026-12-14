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
