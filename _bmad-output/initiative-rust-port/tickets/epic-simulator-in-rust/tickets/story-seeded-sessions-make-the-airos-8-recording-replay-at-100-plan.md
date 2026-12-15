---
title: 'Seeded sessions make the airOS 8 recording replay at 100 %'
type: feature
ticket: '11'
created: '2026-12-15'
status: done
baseline_revision: '69e160462f569fbd035fd531c03b5d02a0c3e9b0'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/web8.py, airos_simulator/web6.py, airos_simulator/cli.py, airos_simulator/device.py, rust/crates/airos-tui-sim/src/cli.rs, rust/crates/airos-tui-sim/src/web8.rs, rust/crates/airos-tui-sim/src/web6.rs, .github/workflows/tests.yml, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-39, E01-REQ-40, E01-REQ-41, E01-REQ-42, INV-1, INV-4, INV-7

**Problem:** Both simulators draw their session ids and tokens at random, so no recorded request with a session can be sent again, and nothing in CI proves that the Rust simulator answers airOS 8's HTTP as the Python one does.

**Approach:** Give both simulators `--seed N` (C5), write `tests/sim-cases/airos8.jsonl` by hand, record the Python simulator with `rust-anything app record --http`, commit the recording in `rust/app-cases/`, and replay it at 100 % against the Rust binary, locally and in CI's `rust` job.

## Boundaries & Constraints

**Always:** without `--seed`, both simulators keep drawing as today (`secrets.token_hex(16)`; `/dev/urandom`). INV-4 — the inputs log in only as `ubnt`/`ubnt`, first setup and password changes included. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. Python code runs on 3.10 and adds no dependency. `core-i18n`'s gate passes again once its `es.json` changes. Everything listens on 127.0.0.0/8. Debug builds; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story11/`, deleted at the end.

**Never:** change `data.py`, `cfgfile.py`, `frames.py`, any unit but `core-i18n`'s `es.json`, or any unit's recording; record airOS 6 (AD-28) or `/support.cgi`; freeze or fake the clock; the control API (story 1.12); edit the recorded cases by hand to make them pass; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

**Decided at planning, approved by the maintainer (2026-12-15):** the recording's command is AD-28's plus `--restart 0 --airview-period 0`. As AD-28 and E01-REQ-41.1 write it, the simulator goes 8 s without answering after each change: tried on a scratch copy, 54 of 62 cases got no answer and were not recorded. With the two flags all of them answer, and airView gives a frame per read instead of one per second of real time. CI also replays the recording against the Python simulator itself, so a change in the Python that leaves the recording behind fails there.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-39, 39.1, 39.5 | airOS 8 login | `--seed 1`, both simulators | session `cd613e30d8f16adf91b7584a2265b1f5`, CSRF `1e2feb89414c343c1027c4d1c386bbc4`, on both; a second login gives the next two draws | a refused login draws nothing |
| E01-REQ-39, 39.2 | airOS 6 session | `--seed 1 --airos 6`, requests with no cookie | the same session ids, and the same form token once logged in, on both | — |
| E01-REQ-39.3, 39.4 | no flag | two runs of each simulator | different ids | — |
| E01-REQ-39 | other seeds | `0`, `-5`, `2**40` | the Python's draws | past `i64`: saturated, the difference story 1.6 accepted for every integer flag |
| E01-REQ-28 | command line | `--seed x`; `--help` in `en` and `es` | exit 2 with argparse's message; `--seed N` listed and translated, on both | — |
| E01-REQ-41 to 41.3 | replay | the recording against the debug Rust binary | every case passes, exit 0 | without `--seed` it fails (exit 1): the replay is not vacuous |

</frozen-after-approval>

## Code Map

- **Python draws:** `web8.py:82` (login: id, CSRF) and `web6.py:25-26` (id, form token), the only two uses of `secrets`; both run under `dev.lock` (`server.py`'s `_handle`). `device.py`'s `Device.__init__` (`:32`) takes the attribute. `cli.py:87-95` (flags), `:122` (`srv.dev.airview_period = …`, the model for setting it after `make_server`, whose signature stays).
- **Rust draws:** `web8.rs:251` `token()` (`/dev/urandom`), called at `web8.rs:270-271` and `web6.rs:42-43`, both with `&mut Device` at hand. `airos_tui_sim_data::port::pyrandom::Random::{new(i64), getrandbits(128) -> Vec<u32>}`, least significant word first. `cli.rs` (flags in C1's order, `:7` says `--seed` waits for this story; `:537` sets `airview_period`).
- **Catalogs:** `airos_tui/locales/es.json` (rewrite with `json.dumps(..., indent=1, ensure_ascii=False)` and a final newline) and `rust/units/core-i18n/locales/es.json`; `tests/test_i18n.py`; the workspace's catalog test.
- **CLI goldens:** `rust/crates/airos-tui-sim/tests/golden/capture.py` (`:68`, `:81` treat `--seed` as unknown to the Python) and `cli.json`; every usage text changes.
- **Recording (rust-anything 5.3.1, tried on the scratch copy `/var/tmp/airos-tui-story11/repo`):** inputs are `{"name", "method", "path", "headers", "body"}`, sent in name order to one fresh server per run, two runs; then 300 traps (the tool's cap; path segments, query values and whole bodies replaced, the headers kept). `app replay . --build "<command with {port}>"` exits 1 on any difference. `Date` and `Server` are never recorded or compared, which is E01-REQ-41.5. `rust/app-cases/rust-anything.json` keeps the command and the normalizers, so `rust-anything app record . --inputs tests/sim-cases/airos8.jsonl` records again as before. `replay-report.md` is written beside it on each replay.
- **A draft that works:** `/var/tmp/airos-tui-story11/full.jsonl` (97 requests; `scripts/mkinputs.py` wrote it, `scripts/rec.sh` records it). 397 of 397 cases passed on the Python and on a Rust prototype, three times each; 380 KB, 58 KB compressed.
- **CI:** `.github/workflows/tests.yml`, the `rust` job: after `cargo test (workspace)`.
- **Docs:** `docs/design.md:184-198` (the simulator) and `airos_simulator/__init__.py:24`.

## Tasks & Acceptance

**Execution:**
- [x] `airos_simulator/device.py`, `web8.py`, `web6.py`, `cli.py` -- `Device.rng` (none by default) and `Device.token()`; the two webs draw through it; `--seed N` sets it -- E01-REQ-39 to 39.3, 28, 40
- [x] `airos_tui/locales/es.json`, `rust/units/core-i18n/locales/es.json` -- the help's Spanish; then `gate` on `core-i18n` -- E01-REQ-40.1, 40.2
- [x] a suite that already logs in on both versions (`tests/test_client.py` or the best fit) -- `--seed`'s draws on airOS 8 and 6, and two unseeded devices that differ -- E01-REQ-39 to 39.3
- [x] `rust/crates/airos-tui-sim/src/{device,web8,web6,cli}.rs` -- the same, through `sim-data`'s `Random` -- E01-REQ-39 to 39.5, 28
- [x] `rust/crates/airos-tui-sim/tests/` -- the goldens captured again; a test that starts both simulators from their command lines and compares the matrix's first four rows -- matrix
- [x] `tests/sim-cases/airos8.jsonl` -- the requests, from the draft, in the order the Design Notes give -- E01-REQ-41, 41.4
- [x] `rust/app-cases/` -- the recording, made by the command below from a clean tree; `replay-report.md` in `.gitignore` -- E01-REQ-41.1, 41.2, 41.5
- [x] `.github/workflows/tests.yml` -- build the debug binary, replay it, and replay the Python -- E01-REQ-42
- [x] `docs/design.md` -- a paragraph: `--seed`, the recording, how to record again and replay
- [x] local checks below; git, the full battery and CI are the orchestrator's

**Acceptance Criteria:**
- E01-REQ-41.3: WHEN `app replay` runs three times against the debug `airos-tui-simulator`, every case shall pass each time.
- E01-REQ-41: every path in `web8.py`'s `V8_OPEN`, `V8_ANY` and `V8_POST` but `/support.cgi` shall have at least one input with a live session that gets its own answer, not 403 or 404.
- E01-REQ-40: `git diff --exit-code 69e1604 -- airos_simulator/data.py airos_simulator/cfgfile.py airos_simulator/frames.py rust/units/sim-data rust/units/sim-cfgfile rust/units/sim-frames` shall find no change, and `rust-anything diff` shall pass on the three `sim-*` units.

## Implementation Notes

- **What was built.** Python: `Device.rng` (none by default) and `Device.token()`, the only place ids and tokens are drawn; `cli.py` sets `rng` after `make_server`, whose signature stays. Rust: the same on `Device`, through `sim-data`'s `Random`; a seed past `i64` draws as `i64::MAX`. `tests/sim-cases/airos8.jsonl` has 102 requests, five more than the draft: the open paths are also asked with a live session, as the acceptance criterion wants. `rust/app-cases/` has those and 300 traps, 385 KB; none was left unanswered, and recording twice gives identical files.
- **The `uptime` wildcard** takes 2592xx and 72xx, so a replay slower than 100 s from the simulator's last boot would fail on it; one takes 1.4 s on the uConsole.
- **The Code Map's `docs/design.md:184-198`** is `README.md`'s; the new section is in `docs/design.md`.
- **Left stale:** three comments of the `sim-*` units name lines of `device.py` that moved (`sim-cfgfile/src/port/passwords.rs:2`, its `tests/passwords.rs:2`, `sim-frames/tests/announcements.rs:3`): E01-REQ-40 keeps those units unchanged.
- Orchestrator (2026-12-15, after the review's patches): workspace fmt, clippy and `cargo test --locked` pass (seed 5, announce 9, discovery 8, web6 7, live 11, maintenance 14, server 7, unit 25, CLI goldens, catalog); `core-i18n`'s gate passed; `diff` whole on `sim-data` (594), `sim-cfgfile` (694) and `sim-frames` (689); the recording: 402 of 402 on the Rust, three times, and on the Python; it fails without `--seed`, with another seed and with another password. `python3 -u tests/run.py --e2e`: 2261 OK, 0 FAIL in 396 s; then `AIROS_SIM=rust` on the same: 2261 OK, 0 FAIL in 392 s. CI waits for the push.
- Commit `a2c8a50`, pushed to `rust-port` with the maintainer's yes (with `69e1604`). CI run 49480610106: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`, 402 of 402 against the Rust and the Python simulators on each (the recording was made on aarch64), every unit's `diff` whole; `suites` green on Python 3.10 and 3.x.

## Plan Change Log

- 2026-12-15 (review Q1, Q2): the Design Note on wildcards said that `tests/server.rs` and `tests/live.rs` check the keys a wildcard hides; they do not, and the normalizers also hid three constants (5400, 864000, `time_left` 0). Amended: narrower normalizers, and a test that compares those answers whole with the Python's. Known-bad state avoided: a renamed key that passes both the replay and `cargo test`. KEEP: the inputs, their order and the command.

## Review Triage Log

Quick review (one context-free reviewer), 5 findings: 0 high, 1 medium, 4 low, 0 false, 0 maybe-false; 4 patched, 1 for the maintainer.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | The wildcards hide keys that no Rust test checks on airOS 8 (`host.uptime`, `time`, `timestamp`, `last_sync`, the byte counters, `time_left`) | medium | no assertion on them in `rust/crates/airos-tui-sim/tests/`; the plan claimed there was | patch: a test against the Python's answers (Plan Change Log) |
| Q2 | Constants recorded as wildcards: the station's and the Gateway's `uptime`, `time_left` 0 | low | E01-REQ-41.2 names only what the clock decides | patch: narrower normalizers, recorded again |
| Q3 | E01-REQ-41.5 asks for `Date` and `Server` as wildcards; the recording has neither | low | rust-anything never records nor compares them (its docs, Servers), so the Decision's aim holds: no replay depends on which Python recorded. `tests/server.rs:29-36` checks both headers on the Rust | the maintainer agreed (2026-12-15): E01-REQ-41.5 reworded to what holds |
| Q4 | `tools.rs:1` updated only one of its three line references | low | `device.py` moved 11 lines | patch |
| Q5 | C5's comments in `contract.yaml` name the old lines of the draws | low | `web8.py:81`, `web6.py:24-25` | patch |

## Design Notes

- **Order of the inputs.** Reboot, flash and reset clear the sessions, and a trap keeps its input's headers, so the requests come in two blocks: first what clears sessions (logins 1 to 3: reboot, firmware upload and flash, reset, then first setup, which answers with the fourth session), then everything else on that fourth session, which nothing clears. The traps, sent last, then reach real handlers: in the draft 87 of 300 get a 403. Each session's id and CSRF token are draws 1–2, 3–4, 5–6 and 7–8 of seed 1.
- **What would depend on time, kept out of the inputs.** A kick of the real station (gone for 3 s: the input kicks a MAC that is not there); a speed test with a length (`duration=0` is over at once); the survey once completed (1 s); a connected PPPoE session (the configuration's user is not the provider's, so it answers `Not connected`); a read of `/airviewdata.cgi` with a query (its traps add 190 KB each). Stories 1.6 to 1.8's tests and the e2e scenarios cover those.
- **Wildcards** (`--normalize name=regex`): `uptime`, `time` and `last_sync`, `timestamp`, `time_left` and `timeout`, `rx_bytes` and `tx_bytes`; the recorder finds by itself the time and the md5 of `/cfg.cgi`'s head. A wildcard also hides its key's name, so a test compares those keys with the Python's (Plan Change Log, Q1). No wildcard may cover more than its own key and value, nor a constant.
- **The backup in the recording** holds the hash of the simulator's own `ubnt` password (INV-4 allows it: a test credential, the same in every checkout).
- **Recording command:** `rust-anything app record . --http --inputs tests/sim-cases/airos8.jsonl --error-bodies exact --normalize … -- python3 airos_simulator/__main__.py --airos 8 --port '{port}' --seed 1 --restart 0 --airview-period 0`. No case may be left out as unanswered.
- **Replay commands:** `rust-anything app replay . --build "$PWD/rust/target/debug/airos-tui-simulator --airos 8 --port {port} --seed 1 --restart 0 --airview-period 0"`, and `rust-anything app replay .` for the Python.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `XDG_DATA_HOME=/var/tmp/airos-tui-story11/xdg rust-anything gate rust/units/core-i18n` -- `Gate passed.`; `rust-anything diff` on the three `sim-*` units -- whole
- the two replay commands, three times each -- every case passes; without `--seed`, exit 1
- `rust-anything map --check` -- as before the recording
- `python3 tests/test_i18n.py` and the suite that gains the seed's checks, on the local Python and on 3.10 if it is installed -- pass
- `python3 -u tests/run.py --e2e`, then `AIROS_SIM=rust python3 -u tests/run.py --e2e`, one after the other, tree untouched -- 0 FAIL each
- CI after the push -- `rust` and `suites` green on both architectures, both replays whole
