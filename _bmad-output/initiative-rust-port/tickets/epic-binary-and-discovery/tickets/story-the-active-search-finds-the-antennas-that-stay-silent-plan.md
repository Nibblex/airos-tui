---
title: "The active search finds the antennas that stay silent"
type: feature
ticket: '8'
created: '2026-12-18'
status: done
baseline_revision: 'a1f6639c80a79147d85b906cbed594d908aba5c7'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-the-active-search-finds-the-antennas-that-stay-silent.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/discovery.py, airos_tui/cli.py, tests/test_neighbors_netns.py, docs/design.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-20, E02-REQ-30, E02-REQ-37, E02-REQ-38, E02-REQ-39, E02-REQ-40, E02-REQ-42, E02-REQ-49, INV-1, INV-3, INV-4, INV-7, INV-8, INV-9

**Problem:** The Rust `airos-tui` finds only the antennas that answer discovery or announce themselves. One with discovery, CDP and LLDP off stays out of its list, and the Python finds it by its web.

**Approach:** Add the active search to `airos-tui-io`: each address asked for its web, at the Python's pace, with its requests and its second round. `airos-tui` gains `--active-scan` and `--ports`, and a note that names the addresses with a TLS too old for this version. Both programs are compared in the cases of `tests/compare_programs.py`, and the namespace suite runs its ARP case with the Rust one too.

## Boundaries & Constraints

**Always:** INV-1 — the Python's requests, states and second round, at 40 new connections a second at most, one after another, and 64 addresses at a time. INV-3 — every search of a test in a network namespace or on 127.0.0.0/8. INV-4 — no user, password or cookie sent; `debug.log` through `core-debuglog`. INV-7 — no `unsafe` written by us, clippy clean. INV-8 — only the addresses that the Python asks, never this computer's own. INV-9 — each text in English and Spanish.

**Never:** the word antenna for an address of the old-TLS note; a second place that opens a connection to a web; the search's progress and the discovery screen (E03); `tests/compare_journals.py` (2.9); a change in a unit, in the Python program or in either simulator; a push without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-18):**

- The help of `--ports` goes without the screen that this version lacks: `the web's ports the active search asks (default {ports})` / `los puertos de la web que pregunta la búsqueda activa (por defecto {ports})`. AD-39's second text was accepted on 2026-12-17; the rest are the Python's msgids.
- A known difference, for `docs/design.md`: in `debug.log`, a request of the active search that fails has the Python's class and text when it had no answer or was refused (`TimeoutError: timed out`, `ConnectionRefusedError: [Errno 111] Connection refused`), and else the reason that `http` gives: `BadStatusLine('SSH-2.0-x\r\n')`, or rustls's. Corrected with the maintainer after the review: over HTTPS, the Python's text of no answer is its `_ssl`'s (`_ssl.c:1130: The handshake operation timed out`), and the Rust's stays `TimeoutError: timed out`.
- After the review: an answer nested past 1,000 levels of JSON is taken for another web's, and the search goes on.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-37, 42 | the antenna by its web | `--active-scan --target 127.0.0.20 --ports 8080`, airOS 8 and 6, as a table and with `--json`, with and without `--discover` | both programs' output equal, status 0 | `compare_programs.py` |
| E02-REQ-37 | what each port is (AD-41's chart) | a closed port; no route; silence; SSH; another web; a web that closes; a chunked body cut; airOS 8 and 6 over HTTP and behind `tls_front.py`; an HTTP that only sends to its HTTPS, which answers, is refused, is silent, and has TLS 1.0 | closed, absent, no answer, open, web or tls, each with the next port or the second round that the chart gives it | `airos-tui-io` (`cargo test`) |
| E02-REQ-20, 37.1 | requests | the simulator's journal after a search over HTTP and over HTTPS | `GET /api/info/public`, and `/` where the Python asks it; `User-Agent`, `Accept`, `Connection`; no cookie, no form; `Host` with every port but 80 | `cargo test` |
| E02-REQ-37.2 | asked again | an address that never answers; one that answers only the second time | asked twice, no more; found | `cargo test` |
| E02-REQ-37.3 | addresses | 10.77.0.0/29, this computer at .1 | .2 to .6 asked, never .1 | namespace suite |
| E02-REQ-37.4, 42.2 | refused | `10.0.0.0/8`; `--ports` `0`, `443,x`, empty, `70000` | the Python's text, status 2 | `compare_programs.py`, `cargo test` |
| E02-REQ-37.5 | together | one antenna by Ubiquiti discovery and by its web; by its web and ARP | one row, with every protocol | `compare_programs.py`, namespace suite |
| E02-REQ-37.6 | a network left out | no target, `--listen 0`, a /16 beside a /29 | the Python's note, before the list | namespace suite |
| E02-REQ-38 | pace | 200 addresses, with a `Clock` of the test | 25 ms of that clock at least between two connections, those of a redirect and of `/` too | `cargo test` |
| E02-REQ-38.1 | at once | 200 addresses, each connection held until 64 are | 64 reached, never 65 | `cargo test` |
| E02-REQ-39, 39.1 | old TLS | two addresses with TLS 1.0 alone, one of them of an antenna of the list; with `--json` too | AD-39's note after the list, on standard error, with the other one alone, in both languages | `cargo test` |
| E02-REQ-40 | Ctrl+C | a search of addresses that never answer, with one antenna found | the list long before its end, status 0 | `compare_programs.py`; the 0.5 s by hand: no test limits a time under 5 s |
| E02-REQ-40 | Ctrl+C before a turn | workers waiting for their turn of the pace | none connects after it | `cargo test` |
| E02-REQ-30 | debug log | `--active-scan --debug` | the Python's entries: one a request, with its answer or its failure | `compare_programs.py` |
| E02-REQ-37 | nobody | an address with no web | no hint of `--active-scan`; without `--active-scan`, the Python's hint | `compare_programs.py` |
| E02-REQ-49 | ARP | the namespace suite with `AIROS_TUI_BIN` | the antenna at 10.77.0.5, with the MAC that ARP gave, on its interface | namespace suite |

</frozen-after-approval>

## Code Map

Measured on 2026-12-18 in a network namespace with `/var/tmp/airos-tui-story2-8/ns.py` (a help, not code to copy). **[run]**: run there; **[read]**: read.

- **The Python's search** **[read: `discovery.py:_Pacer` to `merge_active`, `cli.py:34-143`]**:
  - `cli_discover` asks `scan_ranges` first, whose `ValueError` is the text of status 2, and then `target_problem`. It says "Active search: asking {count} addresses…" after "Looking for…" and before "Listening for…". The notes on networks left out come after "Interrupted…" and before the list.
  - `_probe_port`: its turn, then one connection of 1.5 s. Refused is `closed`; `EHOSTUNREACH`, `ENETUNREACH` and `EHOSTDOWN`, `absent`; any other failure, no answer. On that connection, HTTPS first if the port ends in 443, else HTTP. A timeout is no answer; any other failure tries the other protocol once, on a connection of its own; then `open`.
  - `_identify`: `/api/info/public`; airOS 8 if it is a 200 with a JSON object that has `product_name`. Else airOS 6 by its cookie. Else, unless it only sends to its own HTTPS, `/` on another connection, for airOS 6's cookie.
  - A redirect to its own HTTPS is asked there once: a timeout is no answer, and any other failure leaves the port as another web.
  - An address ends at the first port with an antenna, or at an `absent`. Those with no answer or absent are asked once more, by address. Every new connection waits its turn, also those inside a request.
- **What goes in `debug.log`** **[run]**: only what `_get` asks. The first connection of a port is made outside it: one that is refused, has no route or times out leaves no entry. A turn cut by Ctrl+C leaves none either.
- **Its interface and MAC** **[read]**: the interface is that of the first network of this computer (prefix under 31) that holds the address, empty for any other, also 127.*. The ARP table is read only for those.
- **Times** **[run]**: five silent addresses take 3.8 s: 1.5 s each round. A silent web takes 8 s a round.
- **To reuse** **[read]**:
  - `device-discovery`: `plans::{scan_ranges, scan_addresses, https_port, airos6_mac, parse_arp, parse_ports, ip_key, Interface::network}`, `device::{active_entry, merge_active}`. `active_entry` already cleans the model.
  - `device-client`: `client::setup_steps` and its JSON reader; `core-config`: `py::{py_str, truthy}` for `str(info.get("product_name") or "")`.
  - `http::request`, with `stream`, `host_default_port` 80 and `body_limit` 65536; `Failure`; `debug::{debugging, request}`, as `AirOS::raw` calls them; `discovery::{Found, local_ipv4, resolve}`; `clock::{Clock, SystemClock, Stop}`.
  - The tests' `common`: `outside`, `simulator`, `Web`, `Front`; `OLD_HELLO` and `Web::old_tls` for TLS 1.0.
- **`http::connect` is private** **[read]**: it stays the only place that connects (AD-38); the first connection of a port goes through it.
- **`discover::run`** **[read]** takes a list of named searches; `wait_for` leaves behind, after 0.3 s, one that does not end. `antennas` merges; `show` prints.
- **Left by 2.7** **[read]**: `HINT` in `compare_programs.py` and its checks in `test_harness.py` (`difference()`); `--active-scan` and `--ports` as unknown options in `tests/cli.rs`; the skipped ARP case in `test_neighbors_netns.py`.

## Tasks & Acceptance

**Execution** (the first two make the thinnest path: one address, its web, its row):
- [x] `rust/crates/airos-tui-io/src/active.rs` (new), `http.rs`, `lib.rs` -- the pace, a port, an address, the two rounds, the ARP table, the addresses with an old TLS -- E02-REQ-20, 30, 37, 38
- [x] `rust/airos-tui/src/{cli.rs,discover.rs,lib.rs}` -- the two options and their help, the search among the others, the notes, the hint -- E02-REQ-37, 39, 40, 42
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- AD-39's second text and the help of `--ports` -- INV-9
- [x] `rust/crates/airos-tui-io/tests/active.rs` (new), `rust/airos-tui/tests/cli.rs` -- the matrix's `cargo test` rows
- [x] `tests/compare_programs.py`, `tests/test_harness.py` -- its rows; the hint compared as any other text; each program's `debug.log` entries, but for their times, the version and the words of a failure
- [x] `tests/test_neighbors_netns.py` -- the ARP case with either program; its rows, with `AIROS_TUI_BIN`
- [x] `docs/design.md` -- the old TLS's entry says what the search does; the difference in `debug.log`; "The Rust program's searches" without its hint
- [x] (orchestrator) the local checks below, and by hand the 0.5 s of E02-REQ-40 and the pace of a /24, in a namespace

**Acceptance Criteria:**
- E02-REQ-37: With `--active-scan`, what story 7 lists shall not change but for the web and ARP that it adds.
- E02-REQ-38: No connection of the search shall leave without its turn.
- E02-REQ-39: The note shall not hold the word antenna, in either language.
- AD-38: `grep -rln 'TcpStream::connect' rust/crates/airos-tui-io/src/` shall give `http.rs` alone.

## Implementation Notes

- **Implementer (2026-12-19):** `active.rs` as the Design Notes have it, with `OldTls` for the addresses with an old TLS; `http::connect` is `pub(crate)`. Four planted faults; the tests saw three, and the fourth once its test was corrected.
  - `MOST` of `compare_programs.py` goes from 11 to 13: with 53 cases at once the Rust sent 12 queries in 10 s. Only 0.8 s between two are sure, in either program, so 2.7's "a slow computer only lowers it" was wrong.
  - The comparison leaves out the usage that argparse writes above an error of the command line.
  - A port that does not end in 443 and answers in the clear is another web, also when it speaks an old TLS: AD-41's chart asks it in the clear first.
- **Orchestrator (2026-12-19, with the charger), on the final code:** fmt; clippy of the workspace; `cargo test --workspace --locked`, 213 tests in 35 binaries (it was 205 in 34); the namespace suite with each program, and with the Rust one on CPython v3.12.3's library, CI's; `test_harness.py`, `test_layers.py`, `test_i18n.py` and `ruff` on the files touched; `compare_programs.py`, 53 cases, no difference, on 3.15.3 and on 3.12.3's library, and 24 different with `--timeout 0`; `airos-tui-io`'s `active` and `discovery` on 3.12.3's library; `capture.py --check`, 103 cases and 24 defaults; `compare_sims.py`, 13,009 requests to 200 devices, no difference, the digest of always; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2465 OK, 0 FAIL, 6 skipped. `http.rs` alone connects, and nothing of ours is `unsafe`. The real Data folder kept its files, modes, sizes and times.
  - **By hand, with nothing else running:** a /24 at two closed ports, 508 connections by each program; the gaps of the Rust, 23.7 ms at least and 25.1 in the middle (the Python, 14.0 and 25.2), and 40 at most in any second (the Python, 41). In eight searches of addresses that never answer, the program had ended 0.10 to 0.23 s after Ctrl+C.
- Commit `f0fdd0c`, pushed with the maintainer's yes (with `fa79654` and `a1f6639`). **CI run 50440929653 failed** in `rust` on both architectures, at `device-client`'s `diff`: `fa79654` had set the version to 2.1.2 in `core/version.py`, which `client.py` and `discovery.py` import, and their units were not recorded again. No case differed (2,400 of 2,400). The steps after it did not run. Both units were recorded again, with the same cases, and gated, `device-client` and then `device-discovery`: 19 of 19 checks each. `tests/test_layers.py` now compares each unit's `recorded-from.json` with today's files: on `f0fdd0c` it fails for those two and for no other.
- Commit `fe9aa23`, pushed with the maintainer's yes. CI run 50442360680, green in its five jobs: in `rust`, on both architectures, every unit's `diff`, the namespace suite with the Rust program and its ARP case, and `compare_programs.py` with its 53 cases equal and, with `--timeout 0`, 24 different; `suites-rust-sim` 2409 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

One lens, quick (the risk is medium): 2 findings, 2 medium; 0 false. The orchestrator made both patches.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | Over HTTPS, no answer is not told in `debug.log` as the Python tells it, and `docs/design.md` says that it is | medium | run in the plan's own measure: `TimeoutError: _ssl.c:1130: The handshake operation timed out`. The frozen decision was wrong | intent_gap, settled: accepted; patch: the document, and a silent HTTPS port in the case of the log |
| Q2 | "Nobody is asked in the one left out" cannot fail: that network is on `v0`, and only `a0`'s ARP is looked at | medium | read | patch: `v0`'s too, and a search there that must be seen |

## Design Notes

- **`active::scan(addresses, ports, ifaces, user_agent, clock, found, old_tls, stop)`** (or a struct of them) runs both rounds. `airos-tui` gives it the addresses that `scan_ranges` and `scan_addresses` made once, so a name is resolved once and the number that the notice says is the one asked.
- **Each web found goes at once to `Found`**, with its MAC from the ARP table as it is then: the kernel has just talked to it. The Python reads the table at the end, but after Ctrl+C the Rust's main thread does not wait for an end (AD-41).
- **The workers take addresses from one queue**, 64 at most, and are threads that the search does not join when `stop` is set. One that panics ends the program with 1 and its report, as any other (E02-REQ-31).
- **The turn is one lock**, held while it waits (`_Pacer.wait`), over `Clock`, so a test of the pace waits for nothing.
- **The state of a port** is an enum with AD-41's six. `tls` is final, and sends to the next port; an address goes in the note only if no port of it gave an antenna, nor the list has it among the addresses of a device.
- **In `debug.log`**, a failure is its `Transport` in the Python's words where they are the same, and else its reason.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui python3 tests/test_neighbors_netns.py`, and without the variable -- `FAILURES: none`
- `python3 -u tests/compare_programs.py` -- 0; with `--rust-flags "--timeout 0"` -- 1
- `python3 tests/test_harness.py`, `test_layers.py`, `test_i18n.py`; `uvx ruff check` on the files touched -- pass
- the live tests, the suite and the script on CPython v3.12.3's library -- pass
- `capture.py --check`, `compare_sims.py`; `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It may write and read with no charger. It builds and runs the crates' fmt, clippy and tests, the namespace suite, `test_harness.py` and `compare_programs.py`, one at a time, only while `/sys/class/power_supply/axp22x-ac/online` is 1; with 0, it goes on writing what is left, and then reports. It runs no battery, `compare_sims.py` or workspace test, and never a search outside a namespace unless its target is in 127.0.0.0/8. IF something does not behave as this plan says, THEN it stops at that point and reports it.
