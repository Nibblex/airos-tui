---
title: 'airos-tui-simulator serves airOS 8 live and network pages'
type: feature
ticket: '8'
created: '2026-12-14'
status: done
baseline_revision: 'a7956f4abf2d13bb875dd7ecc479a3c38520f6ff'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/data.py, airos_simulator/server.py, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-airos-tui-simulator-serves-airos-8-maintenance-plan.md, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-32, INV-3, INV-7

**Problem:** The Rust simulator answers airOS 8's tools, live data and network listings as unknown paths, and `--airview-period` has no effect, so the tools, airView, PPPoE and router scenarios cannot run against it; after this story every airOS 8 path of the Python simulator is in Rust.

**Approach:** Extend `rust/crates/airos-tui-sim` with the remaining airOS 8 paths and `Device`'s methods behind them (ping, traceroute, speed test, IP scan, web discovery, airView frames over `sim-data`'s `airview_payload`, survey, station kick, firewall and port-forward listings, DHCP leases, PPPoE info and restart, regdomain and country, UISP), as the Python's; `/api/warnings` and its dismiss are already served (story 1.7).

## Boundaries & Constraints

**Always:** INV-3 — the simulated tools send nothing to the addresses they name: the code opens no outbound connection. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. Stories 1.6 and 1.7's paths, order of checks and journal keep their behavior. Python semantics through `sim-data`'s `py` helpers and the crate's `Int`/`int_of_float`/`float_json`; regexes through the `regex` crate (RULES.md). Debug builds; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story8/`, deleted at the end.

**Never:** airOS 6 (story 1.9); the UDP discovery responder and announcements (1.10) — the `discovery` e2e scenario needs them and is not this story's; `--seed` (1.11); the control API (1.12) — `speedtest_speedup`, `ui_lang` and other fields without a flag keep their defaults and are set only in tests; change any unit; change the Python simulator or the e2e scenarios' steps; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-32.7, 32.12 | tools inside `unshare -rn` (only `lo`) | ping 192.168.1.1 five times, 192.0.2.1; traceroute 8.8.8.8 hops 1–4 with resolve; `/ipscan.cgi` | `0|192.168.1.1|0.69`…`0.62`; `-4|`; the Python's hops (`gateway.lan`, timeout, `*`, `dns.google`, `last_hop`); `192.168.1.1\n192.168.1.21\n` | a non-numeric `hop`: no answer, as the Python's `ValueError` |
| E01-REQ-32.7 | speed test | `remote`, `start`, `status`, `stop` with tickets; `ticket=x`, `ticket=1000` | the Python's keys and values (Neumaier sum, `round` half-even, int/float as Python's `min`) | 400 `{"error": "Invalid \"ticket\" parameter"}` |
| E01-REQ-32.8, 32.9, 28 | airView | `--airview-period 0.5`: reads ≥ 0.5 s apart, then two within 0.5 s | frames n+1, n+2…; the close second read repeats the same bytes; one step per read however long the gap | management radio on: empty body |
| E01-REQ-32.8 | survey, kick | `update=` then `update=last`; kick the station | `scanning` with one AP, then `completed` with all; station gone for 3 s | kick without `staif=ath0`: `{"ok": false, "error": "Invalid request"}` |
| E01-REQ-32.10 | listings | router mode with firewall rules, port forwarding and DHCP; bridge mode with ebtables | the Python's texts byte for byte, leases as the Python's | an iptables rule without `--protocol`: no answer, as the Python's `TypeError` |
| E01-REQ-32.11 | country, UISP | `/api/regdomain?cc=840`, `/api/regdomain/country` 724 and 999, UISP enable with a key and empty, disable | the Python's answers and configuration changes | `{"error": "Invalid country code"}`, `{"ok": false, "error": "Invalid key"}` |

</frozen-after-approval>

## Code Map

- **The Rust crate:** `web8.rs`'s tables (`V8_ANY`: `/airviewdata.cgi`, `/api/regdomain`, `/api/firewall/user-rules`, `/api/firewall/port-forward`, `/api/dhcp-server/leases`, `/api/pppoe/info`, `/survey.json.cgi`, `/ipscan.cgi`, `/sptest_action.cgi`; `V8_POST`: `/stakick.cgi`, `/api/unms/enable`, `/pingtest_action.cgi`, `/api/traceroute`, `/discovery.cgi`, `/api/unms/disable`, `/api/pppoe/restart`, `/api/regdomain/country`; none in `V8_ONLY_IF`). `device.rs` already has `change_country`, `pppoe_state`, `v8_stations`, `airview_state`, `radio_up`, `dhcpd_entries`; it lacks the fields `speedtest` and `airview_cache` (add them; C3 lists `speedtest`). `cli.rs:537` already assigns `airview_period`. An `Err` from a handler closes with no answer (`server.rs`'s `unanswered`). `tests/common/mod.rs` and `tests/maintenance.rs` show the in-process and `python3 -I` test patterns.
- **`sim-data`:** `airview::airview_payload(frame, own, bw) -> Value`, `py::dumps(…, DEFAULT_SEPARATORS)`, `regdomain_v8(i64)` (apply `tables::cc` first; an int beyond `i64` gives `[]`), `tables::{SURVEY_APS, SURVEY_TIME, NEIGHBORS, SPEEDTEST_PEER, LEASES, PORTFW_OFF, EB_PROTOS, IP_PROTOS, IPT_PROTOS, IPT_HEADER, PPPOE_SESSION}`.
- **Python reference:** `web8.py:109-112` (airView), `:131-133` (regdomain), `:135-150` (listings, PPPoE info), `:152-162` (survey, ipscan), `:164-189` (speed test), `:197-238` (stakick, UISP enable, ping, traceroute, discovery), `:246-251`, `:336-344`; `device.py:278-351` (`discovered`, `own_ips`, `ping_answer`, `trace_hop`, `speedtest_status`), `:572-705` (`_rules`, `_rule_fields`, `_ipt_row`, `_ipt_ports`, `_ebtables_listed`, `firewall_listing`, `portfw_listing`, leases), `:707-728` (`airview_data`), `:412-414` (`pppoe_restart`).
- **e2e:** `airview` (`--airview-period 0.3`), `tools` (`--station`, survey), `ping` (ipscan, ping, traceroute), `stations` (stakick), `pppoe` (router, PPPoE), `router` (`--mode router --advanced`, leases), `graphs`; plus every scenario that passed in stories 1.6 and 1.7. `discovery` needs story 1.10's UDP responder; `/sptest_action.cgi`, `/api/unms/*`, `/api/firewall/*`, `/api/regdomain*` have no e2e and need cargo tests.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-sim/src/device.rs` (+ a module for the listings if it grows) -- the methods above, the `speedtest` and `airview_cache` fields -- E01-REQ-32.7–32.11, 28
- [x] `src/web8.rs` -- the paths in their tables and their answers -- E01-REQ-32.7–32.11
- [x] `rust/crates/airos-tui-sim/tests/` -- the matrix's rows in-process (127.0.0.192–199 and any still free in .160–.199); the listings, speed test, traceroute and ping compared with the Python's own functions run by `python3 -I` on the same configurations; the tools test also inside `unshare -rn` -- matrix
- [x] local checks below; git, the full battery and CI are the orchestrator's -- E01-REQ-32.15

**Acceptance Criteria:**
- E01-REQ-32.7–32.11: WHEN `AIROS_SIM=rust` runs the e2e scenarios airview, tools, ping, stations, pppoe, router and graphs, and every scenario that passed in stories 1.6 and 1.7, each shall pass.
- E01-REQ-32.12: `grep -rn "connect(\|UdpSocket\|TcpStream::connect" rust/crates/airos-tui-sim/src` shall find no outbound connection.

## Implementation Notes

Implemented 2026-12-14 by a subagent, on top of `a7956f4`. What deviates from the plan, or decides what it left open:

- **Modules.** `device.rs` grew past 1,300 lines, so the new methods are two more `impl Device` blocks: `src/tools.rs` (`own_ips`, `ping_answer`, `trace_hop`, `speedtest_status`, `discovered`, `pppoe_restart`, `airview_data`) and `src/listings.rs` (`_rules`, `_rule_fields`, `_ipt_row`, `_ipt_ports`, `_ebtables_listed`, `firewall_listing`, `portfw_listing`, `leases`). `device.rs` gains the fields, `pub(crate)` on `get`, `get_or`, `numbered`, `compiled` and `dhcpd_entries`, `Int::text`, `Int::to_f64` (Python's `float(int)`, `OverflowError` past the floats), `Ord for Int` (by value: `sorted` of a rule's indexes, `int(n)` past `i64` included) and `cmp_float_int` (Python's exact float–int comparison, `None` for NaN). `pyfloat.rs` gains `py_round` (`{:.N}` then `parse`: ties to even on the exact binary value, as `double_round`; checked against Python) and `py_sum` (CPython 3.12+'s Neumaier `sum`).
- **`speedtest`** is a struct `Speedtest {ticket, start, duration: Int, direction}`, not a dict; story 1.12's control API maps it to and from the Python's four keys. `speedtest_status_at(ticket, now)` takes the clock so that the tests drive it; `speedtest_status` reads `clock::now()`.
- **`isdigit`** is `tools::py_isdigit`: the decimal digits plus a table of the 128 other `Numeric_Type=Digit` chars, generated from CPython 3.15's `str.isdigit` (Unicode 17.0). RULES.md names `core-config`'s helpers, which do not exist yet (E02): moving it there is E02's.
- **Ints past `i64`** (story 1.6's accepted difference, option c): in airView, `radio.1.freq` or `radio.1.chanbw` past `i64` raise as the Python's where the float conversion overflows (`mhz - own`, then `bw / 2`), else go in saturated (`airview_payload` takes `i64`, and the units are not this story's): the same frames as Python's unless the other value is near or past `i64`'s range too. `airview_frame + 1` past `i64` is an `Err`. The speed test's figure count saturates through `int_of_float`, reachable only with an absurd `speedtest_speedup`.
- **Python 3.10 and 3.11** add floats without compensation: the speed test's averages follow 3.12+ (the plan), so its differential test needs `python3` ≥ 3.12 (CI's `ubuntu-24.04` has 3.12).
- **Tests:** `tests/live.rs`, 11 tests on 127.0.0.192–198; `command_line` and `Rng` moved from `tests/maintenance.rs` to `tests/common/mod.rs`. Compared with the Python simulator's own functions through `python3 -I`: the tools over HTTP (five pings, 192.0.2.1, a name, traceroute 8.8.8.8 hops 1–4, discovery) and in-process (bridge and router: 51 pings, 432 traceroute hops with ints past `i64`, `discovered`); the speed test over HTTP and 1,008 `speedtest_status` cases (durations past `i64` and past the floats, speed-ups 0, 1 and 3); airView frames 1–4 byte for byte through `--airview-period 0.5`, and 12 channel and width values (defaults, bad, past `i64`, past the floats); the survey's JSON; 621 listing configurations (21 crafted, 600 generated: rules of random words and Python whitespace, indexes `01` and `٣`, port forwarding entries, DHCP and LAN tweaks, `ui_lang` en, es, fr), then router and bridge mode over HTTP; `/api/regdomain` of seven `cc`s. Mutations: dropping the eager `--protocol` `TypeError` fails the listings test; dropping Neumaier's compensation fails the speed-test test (elapsed 7.7, 17.4 and 45 s are where it changes an average).

**Verification (2026-12-14):**

- In `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`: pass (23 unit tests, the CLI's goldens, 11 live, 14 maintenance, 7 server, 7 catalog). The live tests passed four runs in a row, one with the four cores busy.
- `unshare -rn sh -c 'ip link set lo up && <live test binary> the_tools_answer_as_the_pythons_and_send_nothing --exact'`: passes; the whole live binary passes there too. `grep -rn "connect(\|UdpSocket\|TcpStream::connect" rust/crates/airos-tui-sim/src`: nothing.
- Comparison script (`/var/tmp/airos-tui-story8/compare.py`, deleted at the end): the Python and the Rust simulators side by side (`--mgmt-ip 127.0.0.150`, bridge and router), 200 requests each mode (IP scan, regdomain, listings, PPPoE info and restart, the survey, 20 speed-test requests, 15 pings, 98 traceroutes, discovery, kicks and `status.cgi` after them, UISP, the country, `getcfg.cgi`, airView reads with the management radio, rules and port forwarding written, a rule without `--protocol`, 404s): status, `Content-Type`, `Content-Disposition` and bodies equal once discovery's uptime, PPPoE's duration and the running speed test's figures are left out.
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py airview tools ping stations pppoe router graphs` and `… maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals`: `FAILURES: none` each.
- `python3 -u tests/run.py --e2e` once at the end, the tree untouched: 2257 OK, 0 FAIL in 395 s; the emu suites ran (emu8 29, emu6_pages 25, emu6 15). Git, the review and CI are the orchestrator's.

- Orchestrator (after the review's patches): workspace fmt, clippy and `cargo test --locked` pass (live 11, maintenance 14, server 7, unit 23, CLI goldens, catalog); the tools test passes inside `unshare -rn` with only `lo`; `AIROS_SIM=rust python3 tests/e2e/e2e.py airview tools ping stations pppoe router graphs maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals`: no failure; `python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 394 s, emu suites ran. CI waits for the push.
- Commit `f8d498e`, pushed to `rust-port` with the maintainer's yes: CI run 49451900617 failed in `rust` on both architectures, in one test only, `the_speed_test_answers_as_the_pythons`. The test's fault, not the port's: with `speedtest_speedup` at 1000 it needed 2 ms between starting the speed test and asking for it, which the uConsole takes and the runners do not (0.6 and 1.2 ms). It now sets 1e6, as `tests/test_tools.py` does.
- Commit `def7d6f` (that fix), pushed with the maintainer's yes. CI run 49453461628: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`, every unit's `diff` whole; `suites` green on Python 3.10 and 3.x.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 4 findings: 0 high, 1 medium, 3 low, 0 false, 0 maybe-false; 2 patched (by the orchestrator: two mechanical test edits), 2 handed off.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `tests/maintenance.rs`: the doc comment of the moved `Rng` now documents `BACKUPS` | low | the struct went to `tests/common/mod.rs`, its comment stayed | patch: deleted |
| Q2 | The tools test inside `unshare -rn` never traces 192.0.2.1, which the story's Verification names (E01-REQ-32.7, 32.12) | medium | it traced only 8.8.8.8, a `NEIGHBORS` entry; the unknown address's route was reached only by a direct call | patch: hops 1, 2 and 30 of 192.0.2.1 over HTTP, compared with the Python's |
| Q3 | `tools.rs` holds its own `isdigit`, which RULES.md sends through `core-config` (E02) | low | the hand-off was only in this plan | `deferred-work.md` |
| Q4 | C3's `speedtest` is a dict in Python and a typed struct in Rust; story 1.12's ticket does not say so | low | `contract.yaml:144`; `tests/test_tools.py:1186-1196` | note on story 1.12 |

## Design Notes

- **airView.** `airview_data`: read the clock; if `airview_state() == 2` and `now − airview_at ≥ airview_period`, `frame += 1`, `airview_at = now`, cache cleared; if no cache, `py::dumps(airview_payload(frame, int(radio.1.freq or 0) or 5745, int(radio.1.chanbw or 20)))` bytes; return the cache. One step per read; state 0 freezes the frame and keeps the stale cache; state 3 answers an empty body. `Content-Type: application/json; charset=utf-8` (bytes body, not forced).
- **Ping and traceroute.** `ping_answer`: `pings += 1` before `round(ms + pings % 5 × 0.07, 3)`, Python's float repr; `-4|` for `[0-9.]+|[0-9A-Fa-f:]+` fully matched, else `-1|`. `trace_hop`: NEIGHBORS names map to addresses; the routes and rtts as the Python's (`"*"` at 100.64.0.1). `hop` through `Int` (a huge hop is echoed).
- **Speed test.** Events `sptest:{action}` before any check (`None` when absent); `isdigit` is Unicode (`²` passes it, then `int()` fails: no answer); `speedtest_status` with Python's `min` (first argument unless the second is strictly smaller, keeping its int/float kind), `n = int(elapsed × 3.3) + 1`, `sin`/`cos` from `f64`, `round(…, 2)` half-even on the binary value, averages with CPython 3.12+'s compensated (Neumaier) float `sum`, empty lists giving int `0`.
- **Listings.** `_rules` indexes rebuilt from `int(n)` (so `t.01.cmd` alone raises: no answer); `cmd.split()` on Python's whitespace (`py_isspace`); a router rule without `--protocol` raises (the Python's eager default): no answer; ebtables' fw6 entry has no space before its comma; `f"{None}"` prints `None` (`to:None`). `PORTFW_OFF` by `ui_lang` (`en` from the command line).
- **Unanswered.** Every place where the Python raises inside a handler returns `Err` and closes with no answer, journaled unanswered, as story 1.6 set.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `unshare -rn sh -c 'ip link set lo up && <the tools test binary>'` -- passes
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py airview tools ping stations pppoe router graphs maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals` -- no failure
- `python3 -u tests/run.py --e2e` once at the end, tree untouched while it runs -- 0 FAIL
- CI after the push -- `rust` and `suites` green on both architectures
