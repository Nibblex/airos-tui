---
title: 'device-services, device-status and device-stations pass gate'
type: feature
ticket: '6'
created: '2026-12-23'
status: done
baseline_revision: 'bb08f5908267257c005deceb3fff223bde292518'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-services-device-status-and-device-stations-pass-gate.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/RULES.md, rust/unit.sh, airos_tui/device/services.py, airos_tui/device/status.py, airos_tui/device/stations.py]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27, INV-2, INV-3, INV-4, INV-7, INV-9

**Problem:** The Services page's model, Status's rows and the stations' rows are only in Python, and stories 8, 11 and 13 build on them. Gate cannot see the three functions that write a configuration, nor a text that loses its translation.

**Approach:** First move what the live tests share to `airos-tui-testing`. Then bridge the three modules with those three functions kept out, record them from seeded domains, port and gate them. Live tests compare the three functions key by key, and every text in Spanish. Status and the stations also give their rows as data, each with a fixed name.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate. INV-3 — no traffic: no unit opens a socket, file or process (E03-REQ-26). INV-4 — every value of a domain or a test is made up, but for the two anonymized fixtures. INV-7 — no `unsafe`, clippy clean. INV-9 — texts compared in English and in Spanish. The three recordings use `--messages` and a scratch `XDG_DATA_HOME`.

**Never:** a change in `airos_tui/`, or in the port or the recording of a unit already gated; a check of gate loosened, `--float-tolerance` or `// recorded-literal:`; a fourth function out of the recordings; a port over 1,142 (`services`), 1,496 (`status`) or 371 (`stations`) lines without asking the maintainer (E03-REQ-16, E03-REQ-08); a new known difference without the maintainer's yes; the reads (3.7), the `Session` (3.8), the Status and Stations screens with their new texts (3.11, 3.13), the Services page (E07); a call to these units from `airos-tui`; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Recording" is gate's `diff` and held-out step on the unit's domain. An exact value of a row is in the domain at every seed.

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-15.10 | `dmz_mgmt_exceptions` | no DMZ; a DMZ off, without its exceptions, on another interface, and as an entry other than the first; each service on, off and missing; an empty port; a WAN by PPPoE; more old entries than new ones, up to 11, and fewer | the Python's changes, deletions among them | recording |
| E03-REQ-15.10 | `service_port_problem` | 50841, 53762, 61780; the port of each other service, on and off; `22:23`, `0x16`, `+22`, 0, 65535, 65536 | the Python's message, or none | recording |
| E03-REQ-15.10, E03-REQ-07.1 | UISP keys | 54 and 55 characters, some outside ASCII and outside 16 bits; `&amp;`, a name without `;`, a number | the Python's message and shown text | recording |
| E03-REQ-15.10 | `plan_watchdog`, `lldp_offered` | an interval of 0, empty and `None`; `v8.5.7`, `v8.6`, `v8.10.1`, `v9.0`, no version | the Python's keys and answer | recording |
| E03-REQ-15.10 | `format_status` | airOS 8, airOS 6 and none; both modes, PtP and PtMP; 0, 1, 2, 40 and 41 stations; the wireless off; GPS or not; the clock synced, not synced, off, unknown | the Python's text | recording |
| E03-REQ-15.10 | distances | 100000; under 300 m; just under and over each channel width's limit; coordinates of the GPS, of the configuration and at 0; near the measured one, much farther, much nearer; a difference between 17 % of one and of the other; PtMP with a fixed frame, a flexible one and neither | the Python's rows, with its `⚠` | recording |
| E03-REQ-15.10 | limits | 999, 1000, 10000, 100000 and 999500 bytes; a service of 299999 s out of 300000, and equal times; a link score of 0, 100 and 102.5; -1, 86399 and 86400 s | the Python's text | recording |
| E03-REQ-15.10 | odd states | a signal of 0; `ath0` with `enabled` at 0, and a second `ath0` that is off; UISP connected with a time of 0, `-` and none | the Python's text | recording |
| E03-REQ-15.10 | `station_rows` | an earlier read missing, without that station, with `None`, and with larger counters; 0, negative and no seconds | the Python's rows | recording |
| E03-REQ-15.12 | another kind | each field of a status, a station, its `remote` and an interface: `null`, a bool, a text, a number, a list, an object, and missing; the settings of each `plan_` function without one field | the Python's answer, or its error's class and text | recording; every field and kind in `tests/status.rs` and `tests/stations.rs` |
| E03-REQ-15.13 | `distance_between` | 100,000 pairs up to 60 km apart | the same float, by its bits | `tests/status.rs` |
| E03-REQ-15.14 | Spanish | the recorded inputs of each export that gives a text; the real status; `station_text` on what `station_rows` gives in Spanish | the Python's Spanish; every text that the modules write is said, or the test lists it with its reason | `tests/spanish.rs` of each unit |
| E03-REQ-15.15 | rows as data | the recorded statuses and the real one, joined by the test itself | the texts of `format_status` and of `station_text` | `tests/rows.rs` of `device-status` and `device-stations` |
| E03-REQ-15.16 | names | those statuses, each read anew in English and in Spanish, some with both warnings of the distance | the same names in the same order, none twice in a group | the same `tests/rows.rs` |
| E03-REQ-20, E03-REQ-20.8 | `network_back` | both webs and none: a change in each of the six services, in another key, in none; bridge and router; with a DMZ, without one, and with one only in the original, whose mode was changed | the Python's configuration: every key, its value, their order | `tests/services.rs` |
| E03-REQ-20, E03-REQ-20.8 | `plan_discovery` | discovery and CDP on and off, both webs and none, with a DMZ and without | the Python's changes, deletions among them, in order | `tests/services.rs` |
| E03-REQ-20, E03-REQ-20.8 | `plan_ssh_keys` | keys added, removed, in another order, turned off, more than ten; one without type, comment or `on`; old ones numbered with gaps; a key with no `value` | the Python's changes, `sshd.auth.key.10` before `sshd.auth.key.2`; its error's class and text | `tests/services.rs` |
| E03-REQ-20.9 | whole configurations | the simulator's of both webs, and the real one of airOS 8 | the same answers from both | `tests/services.rs` |
| E03-REQ-20.7 | the Python's lines that the recording misses | the live cases | all run, or the test lists the line with its reason | a test in `services.rs` |
| E03-REQ-17, E03-REQ-17.9 | recorded configurations | each export of `services` and `status` that takes a `Config` | no `$object`; an answer other than its default | an offline test in each |
| E03-REQ-19.4 | the 14 public constants and `_DMZ_SERVICES` | by name and in order | the Python's | a live test in each unit |
| E03-REQ-09 | helpers of Python | the table below | CPython's answer | the test that the table names |
| E03-REQ-27 | no `python3` | each live test binary with an empty `PATH` | no live test passes | a test in each binary |
| E03-REQ-27.1 | shared test code | the 13 units' tests, before and after the move | the same inputs to `python3` and the same answers | the orchestrator's comparison: no test can see the code of before |
| E03-REQ-26 | no I/O | `src/port.rs`, `src/port/` | nothing opens anything | review and the `grep` below: no test can show an absence |

**Decision (the maintainer, 2026-12-23):** a number past 64 bits that `status.py` divides by itself, with no `_int`, is the nearest 64-bit integer, as in the rest of the program: the capacities (`dl_capacity`, `ul_capacity`), `cpuload`, `cpubusy` with `cputotal`, and `totalram` with `freeram` in Status's own group. `docs/design.md` says it, a test of the port alone keeps it (`tests/status.rs`), and the recordings leave such numbers out.

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-23, in a scratch clone of `bb08f59` or here. **[read]**: read. **[story]**: from the story's Notes, whose trial is gone.

- **Bridge** **[run]**: `rust-anything bridge . airos_tui/device/X.py --out rust/units/device-X --name airos-tui-device-X --end-state scaffold`; for `services`, with `--keep "NAME: gives, copies or changes a Config: live test"` for `network_back`, `plan_discovery` and `plan_ssh_keys`. Then `"messages": true` and `"domain": {"generator": "python3 rust/units/device-X/domain.py"}` in `rust-anything.json`. `cfg` comes with no type in `coordinates` and `format_status`: they read two keys of it **[read]**.
- **Exports, and what `bridge` left out** (E03-REQ-19) **[run: the modules' names less `rust-anything.json`'s]**:
  - `services`, 33 exports. Left, live test: the three; `LLDP_TRUE`, `_DMZ_SERVICES`, `UNMS_KEY_MIN`, `PWDOG_SUPPORT`, `PWDOG_DELAY`, `PWDOG_FAILURES`, `MAX_SSH_KEYS`, `SSH_KEY_FILE_MAX`. Left, ported inside: `_dmz_mgmt_v6`, `_dmz_mgmt_v8`, `_UNMS_KEY_RE`, `_whole`, `_SSH_KEY_RE`, `_PORT_MSGS`, `_model_port`.
  - `status`, 18 exports. Left, live test: `ATPC_LABELS`, `WIRELESS_MODES`, `PPPOE_ERRORS`, `MIN_DISTANCE`, `DISTANCE_TOLERANCE`, `EARTH_RADIUS`. Left, ported inside: `_fmt_uptime`, `_freq`, `_degrees`, `_GPS_DOP`, `_cinr`, `_eth_name`, `_eth_speed`, `_memory`, `_shown`, `_date_rows`, `_device_rows`, `_wireless_rows`, `_distance_rows`, `_v8_link_rows`, `_other_end_lines`, `_station_lines`, `_ip_lines`, `_txpower_text`.
  - `stations`, 5 exports. Left, live test: `BROADCAST_MAC`. Left, ported inside: `_mbps`.
- **Lines** **[story]**: the trial's recordings ran 290 of 309 (`services`; 18 of the others are the three's), 425 of 425 (`status`) and 97 of 97 (`stations`). The trial's domains are gone.
- **To reuse** **[read: each `pub fn`]**: `core-config`'s `Config`, `Updates`, `dict`, `int`, `merge`, `find`, `gen3`, `v8_on`, `cfg_def`, `model_bool`, `WEB_IPV4_RE`, `js::{js_round, js_to_fixed, js_parse_int, js_parse_float, port_kind}`, `py::{kind, Kind, truthy, py_str, py_type, py_int, py_strip, py_decimal, Pattern}`; `device-client`'s `html::unescape`; `device-network`'s `network::{main_iface, net_mode, netmode_label}`; `device-netmode`'s `firewall::nat_devname`, `netmode::restore_network`; `device-limits`' `SYSTEM_PORTS`; `device-wireless`' `tables::NO_ACK_DISTANCE`, `text::quotient`; `device-firmware`'s `firmware::fmt_version`. `netmode_label` and `fmt_version` take a text only: a value of another kind is answered before them. Models: `device-netmode` and `device-tools`, with their `domain.py` (`AT_EVERY_SEED`).
- **Shared test code to move** **[run: the names that repeat in `rust/units/*/tests`]**, from the 13 units that take `airos-tui-testing`:
  - Python: `watched` (4 files), `config` (4), `given` or `dec` (7), `number` (2), `noted` and the texts never said (2), the whole configurations' script (2), the script of the constants.
  - Rust: `missed` and `Live` (4), `number`, `places`, `kinds` (2), `pairs`, `items` (2), the reading of `cases.jsonl` with no `$object` (9), Spanish's catalog (5), the real status.
  - A part that only looks alike stays where it is: `device-client`'s `canon`, `device-discovery`'s `enc`, each unit's `same` over its own calls.
  - Outside: `core-i18n`, `core-debuglog`, `device-templates` and the three `sim-` units do not take the crate, and the maintainer's decision names the thirteen that do.
- **Gated again**, in this order **[read: each `Cargo.toml`]**: `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-client`, `device-firmware`, `device-system`, `device-limits`, `device-discovery`, `device-tools`, `device-graphs`, `device-airview`, `device-wireless`, `device-netmode`. `core-debuglog` is a fourteenth: it depends on `core-config`, whose tests change (`rust/RULES.md`, Gated again). From 1 to 4 minutes each **[read: `rust/audit.jsonl`]**.
- **Gate's `literals`** **[read: the wiki, `rust/RULES.md`]** reads the dependencies' code too, and fails with three recorded values that the module does not write in one line. Such a value leaves the domain, never the port. The script of story 5 that repeats the rule is gone: write it again, out of the repository.
- **CI** **[read: `tests.yml`]** takes every `rust/units/*`, on Python 3.15.3, on x86-64 and on ARM.

**Helpers of Python (AD-48):**

| Helper | Place | Compared by |
|---|---|---|
| `html.unescape` | 4, by the maintainer's decision: `device-client` | its own test there; recording |
| `x ** 2` | 1: `powf` with its exponent through `black_box` | `status.rs`, by bits |
| `math.radians`, `sin`, `cos`, `atan2`, `sqrt` | 1 | the same |
| `int / int`, rounded once | 4: `device-wireless`' `quotient` | its own test there; recording |
| `str.isdigit` | 2: `device-status`, `py_decimal` and 20 ranges | `status.rs`, every code point |
| `//` of ints, the divisor negative too | 2: `device-status` | `status.rs` |
| `f"{x:.0f}"` of NaN and of an infinity | 2: `device-status` | `status.rs` |
| `re.split(r"\s*\n\s*")`; `re.escape(p) + r"\.\d+\."` | 2: `device-services` | `services.rs` |
| UTF-16 length, slices by character, `divmod` by a positive int, `{:<21}`, `str.lower` | 1 | recording; `lower`, in `device-tools`' `tools.rs` |

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-testing/src/` and the `tests/` of the 13 units -- move the shared parts, divided by what they do; no test changes what it compares -- E03-REQ-27.1. Also `rust/RULES.md`, Tests: name what the crate now has
- [x] `rust/units/device-services/` -- bridge, domain, recording, port (`src/port/` divided by page), `tests/services.rs`, `tests/spanish.rs` -- it goes first: `device-status` takes `unms_state`
- [x] `rust/units/device-status/` -- bridge, domain, recording, port with its rows, `tests/status.rs`, `tests/rows.rs`, `tests/spanish.rs` -- E03-REQ-15.12 to 15.16
- [x] `rust/units/device-stations/` -- the same, `tests/stations.rs` -- E03-REQ-15.12 to 15.16
- [x] `docs/design.md`, Where the Rust program differs from the Python one -- the decision above: one more sentence in "A value past 64 bits"
- [x] (orchestrator) the move changes nothing: the 13 units' tests before and after, with a `python3` first in `PATH` that keeps what each run reads and writes; the inputs and the answers are the same, but for the lines to watch
- [x] (orchestrator) the extra check of the story's Notes, in a scratch clone: six faults behind one environment variable, in each of the three functions and a lost `tr()` in each unit. `diff` passes with all on; a live test fails with each one alone
- [x] (orchestrator) the gates of the three units before the review, and all seventeen once after its patches; the checks below; the Data folder compared before and after each recording

**Acceptance Criteria:**
- E03-REQ-15, E03-REQ-27.2: WHEN the story ends, `rust/audit.jsonl` shall hold a passing gate of the three units, and of the fourteen gated again, on their last code.
- E03-REQ-15.10: The recordings shall run every line of the exports that cross, but those that this plan explains.
- E03-REQ-15.11: Each new `rust-anything.json` shall have `"messages": true`.
- E03-REQ-17.10: Gate's held-out step shall try inputs that the recordings do not have, and pass.
- E03-REQ-17.11: The recordings shall hold only made-up names, addresses, coordinates, keys and configurations.
- E03-REQ-20.6: `js_only` shall name the three in `device-services`, each with its reason, and be empty in the other two.
- E03-REQ-26.6: The files, sizes and times of `~/.local/share/airos-tui` shall be the same before and after each recording.
- E03-REQ-27.1: No part that two units' live tests need shall be written twice.
- Must not change: `git diff` of the story shall show nothing in `airos_tui/`, and of another unit only its tests, `Cargo.toml` and `Cargo.lock`.

## Implementation Notes

- **On battery** (2026-12-23), with the maintainer's yes for this story. At 15 % (`cat /sys/class/power_supply/axp20x-battery/capacity`) the work stops at a safe point, with what is done ticked off here. What has to outlive a shutdown goes under `/var/tmp/airos-tui-e03s6`, never `/tmp`.
- **Before the move** (orchestrator): the 13 units' tests pass on `bb08f59`, and `/var/tmp/airos-tui-e03s6/before` has the hashes of what each `python3` of theirs read and wrote. Leave that folder, `shim/` and the scripts beside it as they are.
- **After the move** (orchestrator, 2026-12-23): the 13 units' tests, run again on the last `airos-tui-testing`: 112 runs of `python3`, 88 with the same input and output, 24 the same but for the watched lines, none lost and none new; the same names of tests, all pass.
- **Found by the orchestrator while reading the ports against the Python** and fixed in `device-status`: `distance_between` gave NaN for an infinite coordinate, and for the same place written with a latitude past 90 degrees, where Python's `math` raises `ValueError`; and `fmt_distance(text, False)` gave `None`, where Python raises `TypeError`. `tests/status.rs` has both now. The port is 1,477 lines, without comments and empty lines, of the 1,496 allowed.
- **The first gates** (orchestrator, 2026-12-23): every recorded case and every held-out one matches in the three units, and the Data folder is the same. `size` fails in the three: it leaves out only a dependency whose own gate is up to date, and the tests of theirs changed. So the fourteen have to be gated before these three, once, after the review, and not these three before it as the tasks say. `size` allows 3 times the Python's lines and 50 more: 1,172, 1,514 and 377 today. `literals` failed in `device-status` with three values, two of them of `device-wireless`: they left the domain, which was recorded again.
- **Planted faults** (orchestrator, 2026-12-24), in a copy out of the repository, behind `AIROS_FAULT`. With all on, `diff` passes in the three units; with none, their tests pass. Each one alone fails one test:
  - `network_back` does not see a change in `airview`: `the_network_goes_back_as_pythons`.
  - `plan_discovery` makes the DMZ's list with the discovery of before: `discovery_is_planned_as_pythons`.
  - `plan_ssh_keys` leaves the old comments: `the_keys_of_ssh_are_planned_as_pythons`.
  - "Connected" (`services`), "Cable SNR" (`status`) and "days" (`stations`) without their `tr()`: `every_text_is_pythons_in_spanish` of each unit.
- **Checks before the review** (orchestrator, 2026-12-24): fmt and clippy, with and without `python-module`, in 15 units; the three new units' tests with `AIROS_WHOLE_PROOF=1` (35), `tests/status.rs` with `--release` too; the workspace's (294); `map --check`; `test_services.py`, `test_stations.py`, `test_layers.py`, `test_i18n.py`; the `grep` of I/O finds nothing. Pending: the seventeen gates and the battery.
- **The maintainer's yes** (2026-12-24) to the ports' own errors for a value of another shape than the program gives (findings 3 to 6 and 15): they go in that entry of `docs/design.md`, with no change in the code.
- **Final results** (orchestrator, 2026-12-24), all on the last code, with P1 to P11 in:
  - The seventeen gates pass, in the Code Map's order: `device-services` with 6,803 cases and 780 lines, `device-status` with 4,149 and 1,489, `device-stations` with 1,838 and 365.
  - Ten of the units gated again failed only `tests` first, with 1 to 5 assertions fewer, which `airos-tui-testing` has now: `core-config`, `device-network`, `device-firmware`, `device-system`, `device-limits`, `device-discovery`, `device-graphs`, `device-airview`, `device-wireless` and `device-netmode`. Each was gated again with `--accept-missing-baseline`, and its reason is in `rust/audit.jsonl`.
  - The 13 units' tests give `python3` the same inputs as before the move, and get the same answers: 112 runs, none lost, none new.
  - Again, the six planted faults: `diff` passes with all, and each one alone fails the test above.
  - fmt, both clippys, the tests with `AIROS_WHOLE_PROOF=1`, `tests/status.rs` with `--release`, `cargo test --workspace --locked` (294), `map --check`, the I/O `grep`, `capture.py --check`, `compare_sims.py` (13,009 requests, no difference) and the four Python suites pass.
  - `python3 -u tests/run.py --e2e`: 2,806 OK, 0 FAIL, 0 skipped. The Data folder stayed the same.
- **Past the plan:** `.github/workflows/tests.yml` runs the distance's test with `--release` (P7).

Pushed to `rust-port` on 2026-12-24, with the maintainer's yes: `01ed3dc`. CI's run 51547526343 is green in its five jobs, x86-64 and ARM, and the release's run 51547526337 builds and proves both targets, with no draft, as there was no tag.

## Plan Change Log

## Review Triage Log

Review of 2026-12-24: four lenses, 27 findings. No answer of the ports is wrong for a value that the program gives. Entries: P1 to P11, patches; the rest is rejected.

| # | Lens | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|
| 1 | quick | Values of the real antenna's fixture in `made_status`, `made_station` and two domains | medium | true: 14 numbers and a version are those of the anonymized, published fixture; no name, MAC or place. E03-REQ-17.11 wants made-up ones | P1 |
| 2 | quick | No passing gate of the three units, nor new ones of the fourteen | false | a step that the plan puts after these patches, not a defect of the code | reject |
| 3 | quick | `ssh_key_shown` fails for a value that is a list | low | true; no one makes such a key | P2 |
| 4 | quick | `plan_*` have an own error for a field that is no text | low | true; the pages' settings are texts | P2 |
| 5 | quick | `add_ssh_keys` takes 1 and True as different | low | true; the same | P2 |
| 6 | quick | Those differences are not in `docs/design.md` | medium | true: the section says that what it does not name is a fault. The maintainer accepts them (2026-12-24) | P2 |
| 7 | quick | `docs/design.md` does not say what the new recordings leave out | low | true: its paragraph goes unit by unit | P2 |
| 8 | quick | `kinds`' filter and `every`, written in two units | medium | true: E03-REQ-27.1 | P3 |
| 9 | adversarial | The "every kind" test changes fields that others hide | medium | true: `fixed_frame: false`, a truthy `ieeemode`, both capacities and `cputotal` hide six fields | P4 |
| 10 | adversarial | Two live tests compare texts that Python says from 3.14 on | medium | true: `rust/RULES.md` wants both forms or `left_out`; seen on 3.10 | P5 |
| 11 | adversarial | `beside_empty` counts an error as another answer | medium | true: the test of `device-firmware` of before failed there | P6 |
| 12 | adversarial | CI does not run the distance's test with `--release` | medium | true: `tests.yml` has no `--release` in the units' loop | P7 |
| 13 | adversarial | Texts that the catalog's test does not see | medium | true: about 75 literals reach `tr()` through `row`, `of`, `between` or a variable, with no `n_()` | P8 |
| 14 | adversarial | Helpers in `port.rs` | medium | true: `dicts` and `place`, the first private functions in a `port.rs`; `rust/RULES.md`, Unit crate code | P9 |
| 15 | adversarial | Differences not in `docs/design.md` | medium | true, with `earlier` and the panel's rows; as 6 | P2 |
| 16 | adversarial | `HIGH` is not used in `device-services`' domain | low | true: no recorded infinity | P10 |
| 17 | adversarial | `changed` does not escape a JSON pointer nor take out a list's item | low | true, but no data has such a key, and the fix adds code | reject |
| 18 | adversarial | A test depends on the order of `RowName` | low | true: goes away with P11 | P11 |
| 19 | adversarial | The list of helpers in `rust/RULES.md` lacks `pairs` and `number` | low | true: that line is this story's | P3 |
| 20 | verification | Nothing ties a row's name to what it says, in Status | medium | filed evidence: two names crossed in a group pass every test | P11 |
| 21 | verification | The same in a station's own rows | medium | the same | P11 |
| 22 | verification | The distance's test in release | medium | as 12 | P7 |
| 23 | edge cases | `tests/status.rs`, errors' texts before 3.14 | medium | as 10 | P5 |
| 24 | edge cases | The distance's test, `math domain error` before 3.14 | medium | as 10 | P5 |
| 25 | edge cases | `tests/stations.rs`, the same | medium | as 10 | P5 |
| 26 | edge cases | `empty.expect("an answer")` lost in `device-firmware` | medium | as 11 | P6 |
| 27 | edge cases | The shared preparation written twice | medium | as 8 | P3 |

## Design Notes

- **Rows first, text after:** `format_status` joins what the rows' function gives, so the two cannot differ. `device-status` gives groups, each with its name, its heading and its rows; a row has a name, its label and its value, both in the current language, and rows with no value are already out. A connected device's row and an address's have no name.
- **A name is a variant of one enum** in `device-status`, which `device-stations` uses too, not a text: a screen of story 11 or 13 that names a row that does not exist fails to compile (INV-7). The two warnings of the distance, "Date (Synced)" and "{port} Speed" have their own.
- **A station's rows come from the status**, never from `station_rows`' panel, whose labels are already translated. A row of the panel that is already shown is left out by its name; `station_text`, which is given the panel, does it by its label, as the Python.
- **`x ** 2` is C's `pow`** **[run, 300,000 random distances against Python 3.15.3]**: in release, `x * x` and `powf(2.0)` give another last digit in 118, and `powf(black_box(2.0))` in none. In debug `powf(2.0)` hides it, so that live test also runs with `--release`.
- **IF a distance differs in CI on x86-64** from the one recorded here, THEN the builder asks the maintainer: a tolerance would loosen the whole unit.
- **`airos-tui-testing` keeps `serde_json` alone.** It depends on no unit: `pairs` and `items` take an iterator of texts, and the catalog is given as text. A function that reads a unit's folder takes its path, as `env!` would give this crate's.
- **One `Live`:** its script, its cases and how to answer one. The lines left without running come with their text, which `device-airview` needs.
- **The baseline of assertions** **[read: E02's story 12]**: a unit whose `tests/` lose one reads as tests removed. There, `.rust-anything/tests.json` is deleted and gate is run by hand with `CARGO_TARGET_DIR` at the unit's `target/` and `--accept-missing-baseline "<reason>"`.
- **The planted faults do not stay in the repository**, as in stories 4 and 5: the notes will hold each fault and the test that failed.

## Verification

**Commands** (long ones with the charger, or with the maintainer's yes):
- recordings: `XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-X record`
- `sh rust/unit.sh device-services build diff gate`, then `device-status`, then `device-stations`; after the review, the fourteen in the Code Map's order and these three again -- `Gate passed.`
- each unit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` with and without `--features python-module`, `AIROS_WHOLE_PROOF=1 cargo test --locked` -- pass
- in `device-status`: `cargo test --release --locked --test status` -- pass
- `git status --short airos_tui rust` -- the three new folders, `airos-tui-testing`, the 13 units' tests, `rust/RULES.md` and `rust/audit.jsonl`
- `grep -rnE 'TcpStream|UdpSocket|ToSocketAddrs|std::fs|File::|Command' rust/units/device-{services,status,stations}/src/port*` -- nothing
- in `rust/`: `cargo test --workspace --locked`; from the root, `rust-anything map --check` -- pass
- `python3 tests/test_services.py`, `tests/test_stations.py`, `tests/test_layers.py` -- pass, unchanged
- `python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green

**Who runs what:** the implementer does every task but the orchestrator's, in the working tree, with no gate, no battery and no commit. IF something does not behave as this plan says, THEN it stops there and reports it.
