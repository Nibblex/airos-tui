---
title: 'A difference between the two simulators fails CI'
type: chore
ticket: '14'
created: '2026-12-16'
status: done
baseline_revision: 'badfd67ad1f402f209128465c0915d4ad8ac423e'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-a-difference-between-the-two-simulators-fails-ci.md, _bmad-output/initiative-rust-port/research/random-comparison.py, .github/workflows/tests.yml, airos_simulator/cli.py, airos_simulator/device.py, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-56, E01-REQ-57, E01-REQ-61, INV-1, INV-3, INV-4, INV-7

**Problem:** What proved the Rust simulator equal to the Python one was a script run once, and it hardly touched airOS 6. Some of the crate's tests compare a value with itself, hide a wrong one under a wide margin, or pass only because a request arrives in less than a second. Stories 15 and 16 change the code under all of them.

**Approach:** Put a random comparison of both simulators in the repository and in CI's `rust` job, with a seed that repeats it. Make the weak tests compare with the Python, and make the hurried ones move the device's own times instead of waiting.

## Boundaries & Constraints

**Always:** INV-1 — a difference that the comparison finds is reported to the maintainer before anything is corrected. INV-3 — every simulator of the comparison runs in a network namespace of its own; the crate's tests stay on 127.0.0.0/8. INV-4 — only made-up test credentials. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. The script runs on Python 3.10 with the standard library only. Debug builds; temporaries outside the repository, deleted at the end.

**Never:** change `airos_simulator/`, the Rust simulator's `src/`, a unit, the recording (`rust/app-cases/`, `tests/sim-cases/`) or `research/random-comparison.py`; touch `tests/run.py` or the shim (story 17); move code for order's sake (story 15); push without the maintainer's yes right before it.

**Approved by the maintainer at the checkpoint (2026-12-16):**
1. **Each simulator in its own network namespace** (`unshare -rn`), both at port 8080, instead of one machine with two ports. No port is left out of the comparison, and nothing can leave the machine.
2. **CI compares the same 200 devices at every push** (seeds 0 to 199, about 14,000 requests), so that a red run is always the change's fault. Other seeds are run by hand.
3. **CI pins Python 3.15.3**, the goldens' own version, only for the two new steps, at the end of the `rust` job. The rest of the job keeps the runner's 3.12, which the tests also have to pass.
4. **The goldens' file gains the command line's defaults**, because its texts do not show them.
5. **One dated line in the retrospective** that says what its random comparison did not cover.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-56, 56.2 | comparison | seeds 0 to 199 | exit 0; the count of requests by version, path and status, and of devices by flag | — |
| E01-REQ-56, 56.4 | a difference | one simulator started with another password | exit 1; the seed, the flags, the request, both answers, and the command that repeats it | — |
| E01-REQ-56.1 | clock values | uptimes, times, countdowns, byte counters | equal within 5 minutes; the same constant under the same key compared exactly | further apart: a difference |
| E01-REQ-56.3 | repeatable | the same seeds twice | the same digest of the requests | — |
| E01-REQ-56.6 | lengths | each answer of each simulator | its `Content-Length` is its body's, but for `HEAD` | a difference |
| E01-REQ-56 | a simulator that ends, or a machine without `unshare` or `ip` | — | exit 2 and what failed | never exit 0 or 1 |
| E01-REQ-57 | power | 99 and 5 dBm in `running`, both versions | the Python's `effective_power`, and not all equal | — |
| E01-REQ-57.1 | local time | `TZ` of Buenos Aires and of Tokyo, NTP on | `time` and `last_sync` within 5 minutes of the Python's | — |
| E01-REQ-57.2 | counters | `boot` 1,000 s ago | `rx_bytes` and `tx_bytes` at the Python's rates | — |
| E01-REQ-57.3 | defaults | no flag but `--port` and `--control` | the Python's restart, test time, addresses and airView period | — |
| E01-REQ-57.4 | goldens | a text or a default changed in a copy of `cli.py` | exit 1, naming the cases | another Python than the goldens': exit 2 |
| E01-REQ-57.5 | upload | a backup uploaded with a journal | its name, size and sha256 | — |
| E01-REQ-61 | late requests | each request 5.5 s late | the crate's tests pass | — |

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-15 and 16 at `badfd67`. **[read]**: read there. `T/` is `rust/crates/airos-tui-sim/tests/`.

- **The old script** (`research/random-comparison.py`). On airOS 6 it never logs in with its cookie: of 1,040 requests to 60 seeds' devices, 1,007 were `GET /cfg.cgi` answered with a redirection **[run]**. It also leaves `cfgupload` out of its uploads, which `web6.py` requires, so no configuration of airOS 6 was ever applied **[read]**. About a third of its requests went to devices that no longer answered **[run]**.
- **A draft with those faults corrected**, the missing flags and every path, with a namespace for each simulator: seeds 0 to 199, 80 steps each, 14,036 requests, 4,040 of them to airOS 6, **no difference**; 244 s on the uConsole, four devices at a time; the same digest twice **[run]**. Another password on one side: differences at once **[run]**. It is in `/var/tmp/airos-tui-story14/` (`draft2.py`, `worker.py`): a help for the implementer, not code to keep.
- **Why namespaces.** With two ports on one machine, a configuration with `httpd.port=80`, `20` or `5745` makes both simulators open the same port, and the second one fails, whichever it is **[run]**. This machine lets a user open port 80 (`ip_unprivileged_port_start` is 0) **[run]**; CI's value is `unverified`, and the same seed could take another path there. `T/announce.rs` already runs in `unshare -rn` and the `rust` job already allows it **[read]**.
- **Windows of time in the Python** **[read]**: a kicked station comes back after 3 s, a survey ends after 1 s, PPPoE connects 1 s after a restart, and airOS 6 tells the old PPPoE state for 2 s more. Nothing else with `--restart 0`.
- **Which flags change an answer.** `--lang` does not: no `tr(` in `web8.py`, `web6.py` or `device.py` **[run: `grep`]**. `--discovery`, `--announce` and `-v` answer no HTTP; `T/discovery.rs` and `T/announce.rs` compare the first two **[read]**.
- **The goldens.** `T/golden/capture.py` gives today's `cli.json` byte for byte with Python 3.15.3, in 57 s. With `--restart`'s default changed to 9 it still does: the help says "(default 8)" as plain text **[run]**. Python 3.15.3 exists for `ubuntu-24.04` on x64 and arm64 **[run: actions/python-versions' manifest]**.
- **Weak tests** **[read]**. `T/control.rs` `the_calls_answer_as_the_pythons_methods` puts the power in `saved`, and `effective_power` reads `running`. `T/seed.rs`'s `MARGIN` is 4 hours, in the machine's own zone. `T/multipart.rs`'s last test checks an upload's name and size in the journal, not its sha256. `T/control.rs`'s `Process::start` always gives `--bind` and `--restart`.
- **Hurried tests.** With every request of `tests/common` 5.5 s late, 15 fail **[run]**. `T/maintenance.rs`: `a_backup_goes_to_another_simulator…`, `a_factory_password_device_takes…`, `a_firmware_is_checked_flashed…`, `a_first_setup_from_a_backup_waits…`, `passwords_the_management_radio…`, `the_first_setup_checks_its_form…`, `the_support_file_is_the_tar…`, `with_a_flash_delay…`. `T/live.rs`: `airview_reads_a_new_frame…`, `pppoe_info_and_its_restart`, `the_country_and_uisp…`, `the_speed_test_answers…`, `the_survey_scans…`. `T/server.rs`: `test_mode_not_confirmed…`, `while_restarting_requests_close…`. `T/discovery.rs`, `T/announce.rs` and `T/seed.rs` pass.
- **What that run cannot see** **[read]**: `a_download_releases_the_lock…` (two threads, both late), a test's later waits behind its first failure, and `T/control.rs`'s `same(…)`, which allows one change of second. `T/control.rs` and `T/web6.rs` were not run to the end with the delay: `unverified`.

## Tasks & Acceptance

**Execution:**
- [x] `tests/compare_sims.py` (new) -- the comparison -- E01-REQ-56 to 56.7
- [x] `T/golden/capture.py`, `T/golden/cli.json` -- the defaults; `--check`, which writes nothing -- E01-REQ-57.4
- [x] `T/control.rs` -- the power in `running`; the defaults against the Python's `main()`; `same(…)` without its second -- E01-REQ-57, 57.3, 61
- [x] `T/seed.rs` -- two time zones, 5 minutes; the counters' rates -- E01-REQ-57.1, 57.2
- [x] `T/multipart.rs` -- the sha256 -- E01-REQ-57.5
- [x] `T/common/mod.rs` -- `AIROS_SIM_TEST_LATE`, the seconds that each request waits before it goes; a helper that checks how long a restart is and ends it -- E01-REQ-61
- [x] `T/maintenance.rs`, `T/live.rs`, `T/server.rs` -- no wait that a late request breaks -- E01-REQ-61
- [x] `.github/workflows/tests.yml` -- at the end of the `rust` job: Python 3.15.3, the goldens' check, the comparison, and the comparison with another password, which must exit 1; the header comment -- E01-REQ-56, 56.5, 57.4
- [x] `docs/design.md` -- a paragraph beside "The simulator's recording": what the comparison covers and how to repeat a seed
- [x] `epic-simulator-in-rust-retrospective.md` -- the dated line -- Decided 5
- [x] local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-57, 57.1, 57.2: WHEN the Rust answers a power, a zone or a rate that is not the Python's, its test shall fail (seen once for each, with a planted fault).
- E01-REQ-61: WHEN `AIROS_SIM_TEST_LATE=5.5`, every test of the crate shall pass.
- E01-REQ-61: WHEN the crate's tests run three times with the four cores busy, they shall pass.
- INV-1: the recording shall replay 402 of 402.

## Implementation Notes

- **What the comparison draws now.** 13,009 requests for seeds 0 to 199 (9,279 to 149 airOS 8, 3,730 to 51 airOS 6), digest `27f38a54…ae73d`. Drawn at random alone, the pages answered 200 but showed little: of some 280 firewall and port forwarding listings one had a rule, and no speed test was ever seen over. So half of the times the request after a change is one that shows it (`Client.shows`), each firewall table mostly gets rules of its own kind, and port forwards are drawn too. Counted in the final run's answers: 47 listings with rules, 24 with forwards, 33 speed tests over, 16 airOS 6 pages with a PPPoE session, 24 that tell another firmware after a flash.
- **`--test-time` past 64 bits is not drawn.** The draft drew `99999999999999999999` and hid `time_left` whole. Rust answers the nearest `i64` there: the known difference that story 6 recorded (Q7) and the maintainer accepted. With values compared within 5 minutes it would be reported, so `1000000000000` is drawn instead.
- **A window that the plan did not name.** With `--test-time 0` or `-5`, the first request after a test starts ends it, whichever it is, and restarts the device: PPPoE's second counts from that request, not from the POST. `Windows` takes it into account. Nothing else in the "Windows of time" list changed.
- **Python 3.10.** The script compiles and runs there, and seeds 103 and 106 have no difference; most other seeds do have one, because 3.10's `http.server` writes other error pages (`E01-REQ-56.5`'s reason). The script says so when it finds a difference on another Python than 3.15.
- **Two files that the plan did not name.** The late run would take too long without them. `T/journal.rs`: its two tests under load send 6,000 requests each, over 9 hours at 5.5 s; with `AIROS_SIM_TEST_LATE` set they make 6 pairs, and 3,000 as before without it. `T/web6.rs`: its long test sent every request to one simulator after another, for two devices in turn; now each device has its test, and a request goes to both simulators at once. The requests and the checks are the same.
- **`Process` moved from `T/control.rs` to `T/common/mod.rs`**, because `T/live.rs` (airView's period through the command line) and `T/seed.rs` (a `TZ` of its own) need a simulator in another process too. Each suite with one has the test `a_simulator_of_its_own`, which checks nothing.
- **Two tests take real time.** The download and the flash's timer sleep in the simulator, and no field shortens them. They last 15 s and 10 s, so that the requests that must come meanwhile have over 5 s each. The flash's timer with its firmware discarded is a test of its own, at 127.0.0.168.
- **The defaults** are compared as the whole device that each command line starts, field by field, not only the five that the matrix names. `--announce-every` is not in a device's state: `cli.json` has the Python's, and nothing compares it with the Rust's.
- **Planted faults**, in a scratch copy, in the suites `control`, `seed` and `multipart`: each made its own test fail, and the rest of the three passed. They were the country's limit plus 1 dBm, `time` in UTC, `tx_bytes` at 450,000 a second, an airView default of 2 s, the sha256 of a file without its first byte. `compare_sims.py` found the UTC one in 5 of 6 devices.
- **No difference between the simulators was found**, so nothing had to be reported under INV-1.
- **Local checks (2026-12-16, uConsole, Python 3.15.3, on the charger).** `cargo fmt --check` and clippy pass; `cargo test --workspace` 131 passed. `compare_sims.py --devices 200` twice: no difference, the same digest, 320 and 330 s; seeds 1000 to 1039, no difference; with `--password other`, exit 1, and the printed command repeats it. A missing `ip`, an `unshare` that is refused, a missing binary and a simulator that ends: exit 2. `capture.py --check`: exit 0 in 59 s; in a scratch copy, a changed default is the only thing it names, and a changed text names 17 cases, exit 1 both. Every test with each request 5.5 s late: 124 passed, in 36 minutes, with the plan's arguments for each test binary, but in four groups side by side that share no port. Three rounds with four busy loops: 124 passed in each. The recording: 402 of 402.
- **Not checked:** CI itself. The new steps have not run there, so whether `setup-python` has 3.15.3 for both architectures and how long the comparison takes are still the plan's statement and an unknown.

- Orchestrator (2026-12-16, after the review's patches): fmt and clippy pass; `cargo test --workspace --locked`, 131 passed; `capture.py --check`, as the goldens; `compare_sims.py`, seeds 0 to 199, no difference in 318 s with the digest above, and seeds 5000 to 5059, before the patches, no difference; `--password other`, exit 1; the recording, 402 of 402. Four faults planted again, in the simulator's `src/` and then restored: `tx_bytes` at 450,000 a second, the local time in UTC, a restart of 9 s by default and the country's limit plus 1 dBm. Each made its own test fail and no other of its suite. The run with every request 5.5 s late was not repeated after the patches, which touch none of those tests. CI waits for the push.
- Commit `dda78f0`, pushed to `rust-port` with the maintainer's yes (with `badfd67`). CI run 49729145437, green in its five jobs. In `rust`, on both architectures: Python 3.15.3 installed, the goldens as `cli.py` says, 13,009 requests with no difference and the uConsole's digest (245 s on x86_64, 249 s on aarch64), and exit 1 with another password. `suites-rust-sim` 2179 OK; `suites` 2106 OK each.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 4 findings: 0 high, 2 medium, 2 low, 0 false, 0 maybe-false; 4 patched, one of them in part.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | An answer that cannot be read (a broken gzip, an impossible date) ends the run with a traceback: no seed, no request, and the differences already found are lost | medium | reproduced: `comparable` raises `EOFError` and `ValueError`, and `run_device` catches only `CannotCompare`. E01-REQ-56.4, and stories 15 and 16 lean on it | patch: it is a difference |
| Q2 | Nothing compares the Rust's defaults of `--port` and `--announce-every` with the Python's | low | `cli.rs` gives both by itself; the test always passes `--port`, and the device's state has no `announce_every` | patch for `--port`; `--announce-every` can only be seen from inside `src/cli.rs`, which this story may not touch: a note on story 15, which does |
| Q3 | `end()` waits for ever when an answer larger than the pipe is left unread, as when the other simulator has just ended | medium | reproduced with `/airviewdata.cgi`, 191,918 bytes: CI would stop at its 90 minutes with no message, where the matrix asks for exit 2 | patch: close its output before the wait |
| Q4 | The support file's owners are not compared, and E01-REQ-56.1 leaves out only its compressed bytes | low | `unpacked` gives names, types, modes and contents; `T/maintenance.rs` compares the whole tar with Python's, for one device | patch: the numbers and names of the owners too |

## Design Notes

- **The script.** `compare_sims.py [--seed N] [--devices N] [--steps N] [--jobs N] [--rust-flags "…"]`; the binary is `AIROS_SIM_BIN` or the debug one. Each device has its own `random.Random(seed)`, which draws the flags and the requests; what it learns (session, token, configuration) comes from the Python's answers. So the order in which devices run changes nothing. `--rust-flags` adds flags to the Rust one only: it is how the comparison is seen to fail.
- **A namespace** is the script itself, started again inside `unshare -rn`: it brings `lo` up, starts one simulator, and sends what its standard input says, one JSON line for each request and each answer. The simulator ends with it.
- **What is compared:** every byte, after this. `Date` and `Server` keep their line and lose their value. `Content-Length` is checked against its own body. `/support.cgi` is unpacked: names, modes, contents, not its bytes or its files' times. A clock value is taken as equal within 5 minutes, only where the clock writes it: `uptime` near 259,200 or 7,200, not the constant 5,400 or 864,000; `rx_bytes` and `tx_bytes` but the session's 10,677 and 15,628; `time`, `last_sync`, `timestamp`, `time_left`, `timeout`, `duration`; airOS 6's countdown; the first part of `/cfg.cgi`, whose md5 follows its time. Whether a connection with no answer was closed or reset is not told apart: TCP decides it.
- **What is sent:** the old script's requests, and the paths it left out (`/support.cgi`, `/ipscan.cgi`, `/survey.json.cgi`, `/stakick.cgi`, `/changelog.md`, `/api/fw/download-eula`); uploads with odd boundaries and file names; PPPoE with the right credentials; changes of address and port, and requests to the old and the new ones. After a window of time opens, the next request that can see it waits until it is over: a longer wait never hurts. A device that leaves 12 requests in a row unanswered is over.
- **Restarts in the tests.** `restart` is 1,000 s. After the change, the device must be down for the right multiple of that, `silent` at any moment, and then the test sets `down_until` (and `ppp_up_at`, `running_cfg_at`, `test_until`, `kicked_until`, `survey_until`, `airview_at` where they matter) to the past. `T/web6.rs` already works so. Where the command line is what is tested, the control API moves the times.
- **The defaults** in `cli.json` are what the Python's parser gives with no argument. `T/control.rs` compares the running Rust with what the Python's `main()` gives `make_server`, so a default changed on either side fails.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `AIROS_SIM_TEST_LATE=5.5 cargo test -p airos-tui-sim --locked -- --test-threads=24` -- pass (it sleeps far more than it works)
- the crate's tests three times with four busy loops beside them -- pass
- `python3 tests/compare_sims.py --devices 200`, twice -- exit 0, the same digest; with `--devices 1 --rust-flags "--password other"` -- exit 1, and the printed command repeats it
- `python3 -m py_compile` and one device with Python 3.10 -- pass
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check` -- exit 0; in a scratch copy with a default changed, and with a text changed -- exit 1
- `rust-anything app replay .`, against the Rust binary -- 402 of 402
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- its CI run green, with the comparison's counts in the log

No battery: nothing that `tests/run.py` runs changes. Git and CI are the orchestrator's. Temporaries go under `/var/tmp/airos-tui-story14/`, the draft among them, and are deleted at the end. One long run at a time (the 200 devices, the late requests, the three busy rounds, the goldens), and only while `cat /sys/class/power_supply/*/status` does not say `Discharging`. IF it does, THEN do everything else first; IF it still does when only the long runs are left, or the battery is under 25 %, THEN stop and report which ones are missing. IF the code or the Python does not behave as this plan says, THEN stop at that point and report it.
