---
title: 'airos-tui-simulator serves airOS 6'
type: feature
ticket: '9'
created: '2026-12-15'
status: done
baseline_revision: '4339bd1afd379094f67ddb6950687909f9ddfe8f'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/web6.py, airos_simulator/device.py, airos_simulator/server.py, airos_simulator/data.py, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-airos-tui-simulator-serves-airos-8-live-and-network-pages-plan.md, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-33, INV-7

**Problem:** `airos-tui-simulator --airos 6` stops with "this simulator does not serve airOS 6 yet", so nothing of airOS 6 can run against the Rust simulator.

**Approach:** Add `web6.rs` to `rust/crates/airos-tui-sim` with airOS 6's fourteen paths, its per-request sessions and hidden token, and the missing airOS 6 branches of `Device` (`status()`, `apply_running`), as the Python's; `--airos 6` builds that device and the CLI's refusal goes away.

## Boundaries & Constraints

**Always:** INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. Stories 1.6 to 1.8's airOS 8 paths, order of checks and journal keep their behavior. Plain HTTP only, on 127.0.0.0/8. Session ids and tokens are drawn as airOS 8's are, the id first, then the token (C5's order, which story 1.11 seeds). Python semantics through `sim-data`'s `py` helpers and the crate's own; `core-i18n`'s gate passes again once its Rust-only refusal message is removed. Debug builds; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story9/`, deleted at the end.

**Never:** HTTPS (E02); discovery and announcements (story 1.10), whose flags stay accepted; `--seed` (1.11); the control API (1.12); change any unit but `core-i18n`'s `es.json`; change the Python simulator or the e2e scenarios' steps; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-33.2, 33.4 | no known cookie | `GET /status.cgi` | 302 `/cookiechecker?uri=/status.cgi`, `Set-Cookie: AIROS_68D79A98FBFF=<32 hex>; Path=/` before `Location` | `/poll.cgi`: 200 empty, and `GET /login.cgi`: the form, each with the cookie |
| E01-REQ-33.6 | known, not logged in | `GET /status.cgi` with that cookie | 302 `/login.cgi?uri=/status.cgi`, no cookie | — |
| E01-REQ-33.3 | login | good credentials with `uri=/status.cgi`; without `uri`; bad ones | 302 to `/status.cgi`; to `/index.cgi`; 200 with `<div>Invalid credentials.</div>` | a `uri` past latin-1: closed with no answer, as the Python's `UnicodeEncodeError` |
| E01-REQ-33.3 | login with no cookie | `POST /login.cgi`, good credentials | 302 to `/index.cgi` with no `Set-Cookie`, though a session was made (the Python's quirk) | — |
| E01-REQ-33 | pages | `/`, `/index.cgi`, `/status.cgi`, `/cfg.cgi`, `/getboardinfo.sh`, `/system.cgi` logged in | the Python's status, headers and bodies | unknown path: 404 `not found` |
| E01-REQ-33.1 | upload and apply | `/system.cgi` with `cfgfile` and the token, then `/apply.cgi` | the page's `var testmode` script; the configuration applied, `saved` | radio not enabled: `Invalid configuration file structure`; no token: nothing changes |
| E01-REQ-33.1 | test mode | `/apply.cgi testmode=…`, then apply again, or `/discard.cgi testmode=…`, or neither | `test-confirmed`; `test-discarded` and a restart; `test-expired` | `/apply.cgi` without a token: 200 empty; `/discard.cgi`: `OK` |
| E01-REQ-33.1 | country, PPPoE, reboot | `/regdomain_by_country.cgi?chanbw=…&country=…`, `/cc_change.cgi`, `/pppinfo.cgi`, `/reboot.cgi` | the Python's answers | `chanbw=x`: no answer; a `chanbw` past `i64`: the country's line and `""` |
| E01-REQ-28 | flag | `--airos 6 --mode router --lang es` | the Python's banner; airOS 6 served | — |

</frozen-after-approval>

## Code Map

- **Python reference:** `web6.py` whole (157 lines): `_v6` (`:21-111`), `_pppinfo_page` (`:113-145`), `_system_page` (`:147-157`), `LOGIN_V6` (`:12-15`); `device.py:111-116` (`apply_running`: `prev_running`, `running`, `soft_restart`, `running_cfg_at = down_until + 2.0`), `:888-906` (`status()` of airOS 6; `devmodel` ends in a space; `frequency` is `f"{c.get('radio.1.freq')} MHz"`, so `None MHz` without it); `server.py:84` (the dispatch by version), `:87-94` (`_reboot`), `:191` (no wizard on airOS 6).
- **The Rust crate (`rust/crates/airos-tui-sim/src/`):** `server.rs` dispatches every request to `web8` today; `device.rs` already has airOS 6's templates (`:462`), `fw_version` (`:520`), and its branches of `pppoe_state` (`:1157`, reading `prev_running` and `running_cfg_at`), `interfaces` (`:1200`, `:1217`) and `effective_power` (`:1311`); it lacks `apply_running` and `status()`'s airOS 6 half. `sessions` is `IndexMap<String, String>` (id → csrf, `:397`; used in `web8.rs:161`, `:264`): airOS 6 keeps `{auth, token}`, so it needs a type for both. `web8.rs:243` `token()` draws from `/dev/urandom`. `cli.rs:465-471` refuses `--airos 6`, `:493` hard-codes `version: 8`. `http.rs` has `Answer`, `header`, `send` (latin-1 check) and multipart files.
- **`sim-data`:** `regdomain_v6(bw: i64, cc: i64)` (apply `tables::cc` first), `country_options()`, `tables::{BOARD, PPPINFO_LABELS, countdown}`, `py::dumps`. `sim-cfgfile`: `cfg::parse`, `cfg_text`.
- **Tests:** `tests/common/mod.rs` (`start`, `make`, `request`, `unanswered`, `python`, `command_line`, `Rng`); `tests/cli.rs:85-114` checks the refusal that goes away; `rust/units/core-i18n/locales/es.json:1822` holds its Spanish.
- **e2e:** `v6` is the only airOS 6 scenario.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-sim/src/device.rs` -- a session type for both versions, `apply_running`, airOS 6's `status()` -- E01-REQ-33, 33.1
- [x] `src/web6.rs`, `src/lib.rs`, `src/server.rs` -- the fourteen paths in the Python's order of checks; the server dispatches by `version` -- E01-REQ-33 to 33.6
- [x] `src/cli.rs`, `tests/cli.rs`, `rust/units/core-i18n/locales/es.json` -- `--airos 6` reaches `make_server`; the refusal, its test and its catalog entry go; `gate` on `core-i18n` -- E01-REQ-28
- [x] `rust/crates/airos-tui-sim/tests/web6.rs` -- the matrix's rows; and one durable comparison: the same list of requests (pages, uploads, apply, test mode, discard, country, PPPoE, reboot, wrong tokens, odd `uri`s) sent to the Rust server and to the Python's `make_server(6, …)` run by `python3 -I`, with status, headers and body equal once ids, tokens, `Date`, `Server` and clock values are normalized. No assertion may depend on how fast the machine is -- matrix
- [x] local checks below; git, the full battery and CI are the orchestrator's -- E01-REQ-33.7

**Acceptance Criteria:**
- E01-REQ-28, E01-REQ-33: WHEN `AIROS_SIM=rust` runs the e2e scenario v6, and every scenario that passed in stories 1.6 to 1.8, each shall pass.
- E01-REQ-33.5: `cargo tree -p airos-tui-sim` shall list no TLS crate.

## Implementation Notes

Implemented 2026-12-15 by a subagent, on top of `4339bd1`. What deviates from the plan, or decides what it left open:

- **`http.rs` changed too, which the tasks do not list.** The Code Map says `send` has a latin-1 check; it had none: a char past latin-1 went out as `?`. `send` now writes each of an answer's headers through `header_bytes`, which returns Python's `UnicodeEncodeError` text (checked against Python's), so a `uri` past latin-1 closes with no answer. `reason` gained 302 (`Found`), which no airOS 8 path answers. airOS 8's own headers are ASCII: nothing changes there.
- **Sessions.** `device::Session` is an enum, `V8 {csrf}` or `V6 {auth, token}`, as the Python's two dicts; story 1.12's control API maps it to and from them.
- **Shared with airOS 8.** `web6.rs` takes `Request`, `Step`, `cookie_name` and `token` from `web8.rs`; `test_deadline` moved from `web8.rs` to `Device`; `Request::uploaded` tells a missing file from an empty one (`"cfgfile" in self.files`).
- **Known difference, on standard error only.** With `-v`, Python logs the 302 of a login whose `uri` is past latin-1 before it raises; Rust logs the failure alone.
- **Tests.** `tests/web6.rs`, 6 tests on 127.0.0.160 to 127.0.0.168 with a port of its own (18762). The comparison starts the Python's `make_server(6, …)` as a process (`common::python_process`) and sends both the same requests, over 300 in bridge mode and as many as a router station. After each request it compares the whole answer, header order included, and the device: the three configurations with their key order, `prev_running`, the events, who has logged in, and whether it is restarting. Restarts last 1,000 s and end when the test moves the device's times, so nothing waits on the machine. The banner is compared with the Python's `cli.main` on the same arguments. HTTP/0.9 is left out: Python 3.12 (CI's) reads headers after such a line, and 3.15 does not.

**Verification (2026-12-15):**

- In `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`: pass (24 unit tests, the CLI's goldens, 11 live, 14 maintenance, 7 server, 6 web6, 7 catalog). `tests/web6.rs` also passes against Python 3.10.22, 3.12.16 and 3.14.10 (3.15.3 is the default), and three runs in a row with the four cores busy.
- Twelve mutations of `web6.rs`, `http.rs` and `device.rs` (the cookie at `/poll.cgi`, the order-blind `running != system`, the login's name, `testtime_left`, the latin-1 check, `prev_running`…): each one fails `tests/web6.rs`.
- `rust-anything gate rust/units/core-i18n`: `Gate passed.` (247 of 247 cases, 19 checks; its line is in `rust/audit.jsonl`); the unit's fmt, clippy and tests pass.
- `cargo tree -p airos-tui-sim`: no TLS crate (E01-REQ-33.5).
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py v6 airview tools ping stations pppoe router graphs maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals`: `FAILURES: none`, in 7 min 12 s.
- Not run here, the orchestrator's: `python3 -u tests/run.py --e2e`, git and CI.

- Orchestrator (after the review's patch): the notes above on the `-v` "known difference" no longer hold (Q1 removed it); `tests/web6.rs` has 7 tests, on addresses up to 127.0.0.169. Workspace fmt, clippy and `cargo test --locked` pass (web6 7, live 11, maintenance 14, server 7, unit 24, CLI goldens, catalog); `core-i18n`'s gate passed (247/247); `AIROS_SIM=rust python3 tests/e2e/e2e.py` on v6 and the 22 scenarios of stories 1.6 to 1.8: no failure; `python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 406 s, emu suites ran. CI waits for the push.
- Commit `17d24c4`, pushed to `rust-port` with the maintainer's yes (with `4339bd1`). CI run 49461109973: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`, `tests/web6.rs`'s comparison with the runners' `python3` included, every unit's `diff` whole; `suites` green on Python 3.10 and 3.x.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 2 findings: 0 high, 0 medium, 2 low, 0 false, 0 maybe-false; 1 patched, 1 handed off.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | With `-v`, a login whose `uri` is past latin-1 gets no `[sim]` line (E01-REQ-28.3) | low | the Python's `send_response(302)` logs before the header raises; run on 3.15.3: the line, then the traceback | patch: `http::send`'s error carries the status, logged before the failure; tested through a child process's stderr |
| Q2 | Story 1.12's ticket does not say that `Device::sessions` is now an enum, where C3's `sessions` is a dict of dicts | low | `contract.yaml`, C3 `fields`; stories 1.7 and 1.8 left such notes | note on story 1.12 |

## Design Notes

- **Order of checks** (`_v6`), after the server's common ones: (1) no `sid` or an unknown one → draw id, then token, store `{auth: false, token}`, and, unless the path is `/login.cgi` or `/poll.cgi`, 302 to `/cookiechecker?uri=<path>` with `Set-Cookie` first; (2) `/poll.cgi`; (3) `/login.cgi`; (4) not `auth` → 302 to `/login.cgi?uri=<path>`; (5) the pages; (6) 404. Only `/poll.cgi` and `GET /login.cgi` carry the new cookie besides (1): a `POST /login.cgi` never does, good or bad.
- **Login** compares with `dev.user` and `dev.password` (not `login_name()`), both as `Option`: a missing field equals a `None` password.
- **Location.** `<path>` is the raw path; `uri` is the form's, written as latin-1 whatever it holds. Verified on 3.15.3: `uri=/a%C3%B1o` is sent as latin-1; one past latin-1 raises, so the connection closes with no answer; a `uri` with CR LF is written as it is (the simulator listens on 127.0.0.0/8 only).
- **Tokens.** `/system.cgi`'s upload, `/apply.cgi`, `/discard.cgi`, `/pppinfo.cgi`'s restart and `/reboot.cgi` act only on a POST whose `token` is the session's.
- **Apply.** `testmode` truthy: `test_until = now + restart + test_secs`, then `apply_running(system)`, event `test-start`; else with a test pending: `saved = running`, `test-confirmed`, no restart; else `apply_running(system)` only if `running != system` (dict equality, order ignored), `saved = system`, event `saved`. Discard: `system = saved`, `modified = false`; with `testmode` also `running = saved`, `test_until` none, a restart, `test-discarded`.
- **`/system.cgi`.** `var testmode`/`var testtime_left` appear when `modified` or a test is pending; `testtime_left` is `test_secs` whole, not what is left. `cfgfile` decodes as UTF-8 with replacement.
- **`/cfg.cgi`** is `cfg_text(system)` unmasked, `application/force-download`, with no `Content-Disposition`.
- **Unanswered.** Where the Python raises (`int("x")`, the latin-1 header), `Err`, closed with no answer and journaled unanswered, as story 1.6 set.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `XDG_DATA_HOME=/var/tmp/airos-tui-story9/xdg rust-anything gate rust/units/core-i18n` -- `Gate passed.`
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py v6 airview tools ping stations pppoe router graphs maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals` -- no failure
- `python3 -u tests/run.py --e2e` once at the end, tree untouched while it runs -- 0 FAIL
- CI after the push -- `rust` and `suites` green on both architectures
