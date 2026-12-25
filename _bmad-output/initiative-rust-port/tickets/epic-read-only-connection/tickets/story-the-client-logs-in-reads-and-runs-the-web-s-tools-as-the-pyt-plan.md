---
title: "The client logs in, reads and runs the web's tools as the Python does"
type: feature
ticket: '7'
created: '2026-12-24'
status: done
baseline_revision: '0ddb17bd3a1c94716d42e9c076990a7e6fa98d6d'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-client-logs-in-reads-and-runs-the-web-s-tools-as-the-pyt.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, airos_tui/device/client.py, rust/crates/airos-tui-io/src/airos.rs, rust/crates/airos-tui-io/src/http.rs, rust/crates/airos-tui-io/src/error.rs, rust/crates/airos-tui-io/src/recent.rs, rust/crates/airos-tui-io/tests/airos.rs, rust/crates/airos-tui-io/tests/common/mod.rs, docs/design.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-28, E03-REQ-29, E03-REQ-30, E03-REQ-31, E03-REQ-32, E03-REQ-33, E03-REQ-34, E03-REQ-35, E03-REQ-36, E03-REQ-37, E03-REQ-38, E03-REQ-39, E03-REQ-150, INV-1, INV-3, INV-4, INV-5, INV-7, INV-9

**Problem:** The Rust `AirOS` sends one request and finds its web, but cannot log in, read a page or run a tool, so stories 8 and 9 have nothing to stand on.

**Approach:** Port E03's methods of `client.py` into `airos-tui-io/src/airos/` (four files), with a turn lock, a renewed web session and a 16 MiB limit. Prove each method beside the Python's: the same requests, results, errors and notes.

## Boundaries & Constraints

**Always:** INV-1 — the Python's requests, in its order. INV-3 — tests on 127.0.0.180 to 127.0.0.199, or in a namespace. INV-4 — made-up secrets only; none in an error, a `Debug` or `debug.log`. INV-5 — the same `recent.json`. INV-7 — no `unsafe`, clippy clean, no file of `src/` over 600 lines. INV-9 — errors and notes compared in English and in Spanish.

**Never:** a change in `airos_tui/`, `rust/units/` or `airos-tui-testing`; another output or request of `airos-tui --discover` or `--active-scan`; a new crate in `rust/Cargo.lock`; a new difference beyond the three of the last matrix row; the order of connecting, its notices and the password question (3.8); the loops and the pings' thread (3.9); a call from `airos-tui` (3.10); `ping`, `status_at`, `retarget`, writes (E04); the lists of a first login, `countries`, `_ms`, the support file's limit (E08); a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

The exact inputs of each row are in the story's Verification table; each one is a case. "Written" is `tests/client.rs`, `each_method_answers_as_the_pythons`: both clients get the same written answers, and their results, state and request bytes are compared, in both languages.

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-28, 28.1 | Files, `WebSession` | the crate's `src/` | four files, no `airos.rs`, no `struct Session` | `modules.rs`; the compiler; review |
| E03-REQ-30, 31 | Whole visit | airOS 8 and 6, over HTTP and behind TLS: connecting, each read, each tool | the same journal, session values masked; the same answers where they are stable | `client.rs`, `both_leave_the_same_journal` |
| E03-REQ-30, 31, 34.1 | Before and at login | `public_info`; each answer of `/api/auth`; each page and refusal of `/login.cgi` | the Python's next request, or its error and `detail` | Written |
| E03-REQ-29.1 | First login | each mark, both, none; no cookie; no answer | the Python's `first` and `new_password`, or none | Written |
| E03-REQ-31, 35.4 | Firmware | the nine versions, after each login | flavor, firmware, notes | Written |
| E03-REQ-30, 31, 35.4 | Reads | board, channels, test mode, configuration, warnings, full version: good, odd, missing | values, whether a backup waits, or the error | Written |
| E03-REQ-30, 31 | Tools | Device Discovery, addresses, ping, airView, survey, traceroute, speed test: good, odd, empty | values or the error; no survey request on airOS 6 | Written |
| E03-REQ-31.1 | Bad answers | each read and tool: 500 with a page, 500 with a good body, no JSON, a JSON list, no answer | the Python's value or error | Written |
| E03-REQ-30.1 | Forms, queries | `&`, `+`, `%`, `=`, `~`, `/`, `*`, a space, `ñ`, an emoji, a line end | the Python's bytes | Written |
| E03-REQ-31.2 | Every line | the lines of E03's methods | all run by Written, or listed there with a reason | Written, its last check |
| E03-REQ-33, 34 | Lost session | each status and `Location`; lost again; login refused; no answer; a renewed login with other values; `warnings` meanwhile | one login and the request again; `Rejected`; `Refused`; the error; nothing old sent; none | Written |
| E03-REQ-30.2 | Times | each method's timeout | the Python's | review: a test would wait them out |
| E03-REQ-29 | `reachable` | first port open, only the second, none, a bad name | the Python's answer, no byte sent | `client.rs`, `reachable_answers_as_the_pythons` |
| INV-4 | `debug.log` | both logins, a renewal, a new password, a speed test | the Python's entries, no made-up secret | `client.rs`, `the_debug_log_has_no_secret` |
| E03-REQ-32 | Turn | two threads, 20 requests each; a `raw` meanwhile | one at a time; the `raw` does not wait | `turns.rs`, `one_request_at_a_time`, `raw_takes_no_turn` |
| E03-REQ-33 | Two threads lose it | the same lost session | one login | `turns.rs`, `a_session_lost_by_two_is_renewed_once` |
| E03-REQ-35 | Shared client | a status, a login, a tool, from two threads | each ends | `turns.rs`, `a_client_is_shared` |
| E03-REQ-35.1, 35.2 | New password | beside a ping that waits; right, then wrong | never two at once; the next read answers; `Refused`, and the wrong one stays | `turns.rs`, `a_new_password_takes_its_turn` |
| E03-REQ-35.3 | User given later | made with none, probed, given | connects with it; no second probe | `turns.rs`, `the_user_is_given_after_the_probe` |
| E03-REQ-29.2, 29.3 | Limits | kept beside the client in one struct; the web fails, then answers; JSON past 1,000 levels | they ask through it; not known, not asked again; the error goes up | `turns.rs`, `the_limits_stay_beside_the_client`; Written for the Python's |
| E03-REQ-36 | Panics | a thread panics holding each lock | the next request ends well | `airos/mod.rs`, `each_lock_recovers` |
| E03-REQ-34.2 | A unit's error | `AuthError` | `Refused`, empty `detail` | `tests/error.rs` |
| E03-REQ-37, 37.1, 37.2 | Largest answer | 16 MiB and one byte more, by length, chunks and close; cut short | whole; `BadAnswer`; `BadAnswer` | `tests/http.rs`, `a_body_past_its_limit_is_a_bad_answer` |
| E03-REQ-38 | Active search | its tests | they pass, changed only in the limit's form | `tests/active.rs`, `http.rs`, `tls.rs` |
| E03-REQ-39, 39.1 | Forgetting | the file there, missing, in a folder that is read-only | removed; nothing; the error, the file still there | `tests/recent.rs` |
| E03-REQ-150 | Differences | `docs/design.md` | the 16 MiB; the time left of a test, and the firmware's first number, past 64 bits | review |

</frozen-after-approval>

## Code Map

All read on 2026-12-24 at `0ddb17b`, unless marked.

- `airos_tui/device/client.py` -- the source: `_session_lost` to `_req` l. 303-320; `connect` to `public_info` l. 357-427; `_login_page` to `_has_session_cookie` l. 450-553; `status` to `regdomain` l. 603-665; tools l. 723-745 and 1019-1096; `device_limits`, `test_mode_info` l. 768-788; `full_version` l. 1226; `reachable` l. 1242. Its 52 texts are all in the Rust's catalog (compared by a script).
- `rust/crates/airos-tui-io/src/airos.rs` (396 lines) -- moves whole to `airos/mod.rs`. `raw`, `headers`, `told`, `probe` stay as they are, but for the limit. `lock()` already recovers from a panic. `username`, `host`, `notes` and the rest are public fields.
- `src/http.rs` (495 lines) -- `body_limit: Option<usize>`, `read_body` l. 398, `read_chunks` l. 432. With a limit, a body short of its `Content-Length` is given as it came: the active search's, to keep. `connect` l. 236 is `socket.create_connection`, for `reachable`; `idna::encode` refuses a bad name.
- `src/error.rs` -- `Auth { message, detail }`, built only in `from_unit` and `tests/error.rs` (grep). `src/recent.rs` -- `RECENT_FILE`, `DataDir::path`. `src/active.rs:408` -- the one other user of the limit.
- To reuse: `device-client`'s `client::short`, `json::decode` (its `Err` is a `RecursionError`); `core-config`'s `py::{kind, Kind, truthy, py_str, py_strip, py_int, Pattern}`, `config::{Flavor, int, looks_like_cfg}`, `js::{js_parse_int, js_parse_float}`; `device-limits`' `limits::{DeviceLimits, V6_CAPS_KEY, parse_kv}`, `regdomain::{Channel, parse_regdomain_v8, parse_regdomain_v6}`. The units that read these answers take `&Map<String, Value>`.
- `DeviceLimits::new(flavor, board: Value, fetch: impl FnMut(i64, i64) -> Result<Option<Vec<Channel>>, String> + 'a)` -- an error whose text starts with `airos_tui.core.errors.` and `AirOSError`, `AuthError` or `SetupRefused` means not known, and is cached; any other goes up (`limits.rs:355`, `:697`).
- `tests/common/mod.rs` -- `outside` (a test alone in a namespace and a process: the language and the debug log are global), `Web` (one connection at a time, by path), `simulator`, `journal`, `Front`, `python`. `airos_tui_testing::command`'s prelude has `lines`, `say`, `back`, `watched(module, "12, 14-16")`.
- `tests/compare_journals.py:155-180` -- how a journal's session cookie and token are masked.
- `rust/airos-tui/tests/modules.rs` -- accepts `airos/` and checks circles, by paths and not by method calls, and the 600 lines.

## Tasks & Acceptance

**Execution:**
- [x] (orchestrator) `/var/tmp/airos-tui-e03s7/airos-tui-before` -- the debug binary of the baseline, to compare with -- "Must not change"
- [x] `src/http.rs`, `src/active.rs`, `tests/{http,tls}.rs` -- `body_limit: Option<BodyLimit>`, with `Cut(usize)` and `Fail(usize)`; the tests of 16 MiB -- E03-REQ-37, 38
- [x] `src/error.rs`, `tests/error.rs` -- `Refusal::{Refused, Rejected}` in `Auth` as `which`; `to_unit`, the way back of `from_unit` (`Io` is an `AirOSError`) -- E03-REQ-34, 29.3
- [x] `src/airos.rs` → `src/airos/mod.rs` (`git mv`), `src/form.rs`, `src/lib.rs`, `Cargo.toml`, `rust/Cargo.lock` -- `WebSession`, the locks, `request`, `reachable`, `set_user`, `urlencode`; `regex` and `device-limits` as dependencies
- [x] `src/airos/login.rs` -- `connect`, `login`, `new_password`, `public_info`, `v6_first_login_info`
- [x] `src/airos/read.rs` -- `status`, `get_config`, `board_info`, `regdomain`, `device_limits`, `test_mode_info`, `warnings`, `full_version`
- [x] `src/airos/tools.rs` -- `airview_data`, `site_survey`, `device_discovery`, `ip_scan`, `ping_once`, `traceroute_hop`, `speed_test`
- [x] `src/recent.rs`, `tests/recent.rs` -- `forget_devices`
- [x] `tests/client.rs`, `tests/turns.rs`, `tests/common/mod.rs` -- the matrix; a web of written answers and one that answers each connection in a thread of its own
- [x] `docs/design.md` -- the three differences -- E03-REQ-150
- [x] (orchestrator) in a scratch clone, a fault in each new method, in the turn, in the renewed session and in the 16 MiB limit: each one alone fails a test -- the story's extra check

**Acceptance Criteria:**
- E03-REQ-30.2: Each method shall pass the timeout of the Python's: airView 10 s, survey 15, ping 20, traceroute 30, speed test 15, Device Discovery its duration plus 5, `reachable` 2, the others none of their own.
- E03-REQ-31.2: IF a line of E03's methods never runs in Written, THEN that test shall fail, unless it lists the line with its reason.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `rust/units/` or `rust/crates/airos-tui-testing/`, and `rust/Cargo.lock` shall change only in `airos-tui-io`'s own dependencies.

## Implementation Notes

- **`src/page.rs`, a file that the tasks do not name:** what a page holds (`json_of`, `object_of`, `dict`) and the pattern on bytes. With them, and with `each_lock_recovers`, `airos/mod.rs` passed 600 lines. `airos/` keeps E03's four files (E03-REQ-28).
- **`rust/airos-tui/tests/modules.rs` changed too:** three of its tests took `airos.rs` and moved it to `airos/mod.rs` in a copy. They now start from `airos/mod.rs`, and "two files of one module" adds `airos.rs`. What each one checks is the same.
- **`a_number_past_64_bits_is_the_nearest`** (`tests/client.rs`) is a test that the matrix left to review.
- **Lines that never run in Written** (E03-REQ-31.2): two, the options of the lists of a first login, which come with E08. The test names them by their text, so a change of `client.py`'s line numbers does not break it.
- **Faults planted by the implementer,** one at a time, each put back: 13, and each one failed a test. They are the limit by its length, 16 MiB less one byte, the turn of `request` and of `new_password`, `Rejected`, a login that keeps the old session, a 308 as a lost session, a backup that goes on waiting, a named country with no channels, a ping's `error`, the no-break space of a first login, `~` in a form, and airView's "(empty)".
- **Faults planted by the orchestrator** in a scratch clone, one at a time: 78, in each new method, the turn, the renewed session, the 16 MiB limit and what they stand on. Each one fails a test. At first two did not. "`raw` takes the turn" was badly planted, as it changed nothing for a request with the session; planted again, `raw_takes_no_turn` sees it. "`unless_failed` hides a bug" was a gap in the tests: `a_bug_is_not_taken_for_no_answer` (`tests/client.rs`) now covers it. The Python also lets that `ValueError` go up from the three methods (run once by hand, with nothing sent). No code of `src/` changed.
- **A number of more than 4,300 digits is a fourth difference,** which the maintainer accepted on 2026-12-25. `int()` refuses it with a `ValueError`, which the Python lets go up as an unexpected error, and the Rust gives as `Error::AirOS` with the same text, by E02's contract (`contract.yaml`, `from_unit`: "ValueError to AirOS with its message"). It is in `docs/design.md`, and `a_number_past_4300_digits_is_an_error_of_the_antenna` compares both in its three places: the firmware's first number, airOS 6's `testtime_left`, and the code and `ttl` of a ping. In a JSON answer neither program reads such a number, and both leave out a channel's line with one.
- **The orchestrator's first run of the checks** had two failures: four tests of `airos-tui-sim`'s `tests/seed.rs` ("no simulator listens at …") and "its LLDP announcements arrive" of `tests/test_neighbors_netns.py`. Both wait for a Python simulator to start. Run again on the same tree, both pass (310 tests, 12 ignored; no failure). The likely cause is a slow start on a loaded computer whose disk had filled up; it is not proven.

## Plan Change Log

## Review Triage Log

Review of 2026-12-25: four lenses, 23 findings. None is a wrong answer for something that an antenna is known to give. Entries: P1 to P9, patches, which the orchestrator applied, as the implementer's session was gone; D1, deferred; the rest is rejected. No code of `src/` changed but two comments. After the patches, all of Verification passed again on 2026-12-25: 313 Rust tests, no difference in any comparison, the battery with 2,806 OK and none failed; and three more planted faults, for the new tests, each fail one.

| # | Lens | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|
| 1 | verification | No test sees that each tool passes its own timeout | medium | filed evidence: the clients of the tests wait 30 s and their webs answer at once. The values are the Python's (`client.py` l. 727, 740, 1036, 1062, 1079, 1091) | P1 |
| 2 | verification | Three tests of how an answer is read use `None`, which `AirOS` no longer sends | medium | filed evidence: `Fail` in `airos/mod.rs`, `Cut` in `active.rs`, and no other | P2 |
| 3 | verification | `docs/design.md` has an error that cannot happen | low | true: such a `Content-Length` is `BodyTooLong` before the body, and `Cut` gives a short body | P3 |
| 4 | quick | A number of more than 4,300 digits is a difference that is not written | medium | true: `docs/design.md` says that what it does not name is a fault. The maintainer accepts it (2026-12-25) | P4 |
| 5 | quick | The visit to airOS 6 leaves out five tools | medium | true: the matrix wants each tool on both. The five get a 404, and both journals are the same | P5 |
| 6 | quick | The same sentence of `docs/design.md` | low | true; as 3 | P3 |
| 7 | edge cases | A board of one key that reads like a marker breaks the limits | low | true, but no board has `$int` or `$num` as its only key, and the fix adds a wrapper | reject |
| 8 | edge cases | Over 16 MiB on HTTPS while probing gives `http_fallback` | low | true, as any bad answer there in both programs; the user is asked before any password goes in the clear (C16). No antenna's first page is that long, and the fix adds a branch | reject |
| 9 | edge cases | `reachable`'s test waits for 7 connections, and 5 come | low | true: it always slept its 5 s | P6 |
| 10 | edge cases | `Copy::with` can still take files out, and nobody asks it to | low | true: no caller gives `None` | P7 |
| 11 | edge cases | `to_unit` is not the way back that it says | low | true: `detail`, which refusal and a `ValueError` do not come back | P8 |
| 12 | adversarial | A board of one key that reads like a marker | low | true; as 7 | reject |
| 13 | adversarial | The JSON of a 16 MiB answer takes much more memory | low | true by its sizes, not measured: some 600 MB for a list of zeros. It has a bound, which the maintainer set (AD-61), and another one is for the maintainer to set | reject |
| 14 | adversarial | The lines of the chunks do not count toward the limit | low | true, but they are not kept, so the memory is safe; a web that sends little by little holds the turn as long, in the Python too | reject |
| 15 | adversarial | The 4,300 digits are not in `docs/design.md` | medium | true; as 4 | P4 |
| 16 | adversarial | The user and the firmware cannot change once the client is shared | medium | true: `screens/apply.py:579`, `screens/system.py:892` and `screens/firmware.py:403` change them. The intent leaves the writes to E04 and E08, and AD-49 names only the session and the address | D1 |
| 17 | adversarial | No test protects each method's time | medium | true; as 1 | P1 |
| 18 | adversarial | `to_unit` and its comment | low | true; as 11 | P8 |
| 19 | adversarial | An error of `speed_test` may repeat the password | low | true only if the antenna's page repeats the address; the Python shows the same body. The comment said more than that | P8 |
| 20 | adversarial | Forgetting leaves a `recent.json.new` | low | true after a write that failed; from before this story, and the Python's | reject |
| 21 | adversarial | The channels are parsed with `state` locked | low | true, but it is some hundred lines in memory, no request waits meanwhile, and the lock recovers | reject |
| 22 | adversarial | Comparisons that would not see an answer missing from the Python | low | true: four loops compare up to the shortest | P9 |
| 23 | adversarial | A failed assertion leaves a folder that cannot be removed | low | true, only when that test fails, in a temporary folder named by its process | reject |

Pushed to `rust-port` on 2026-12-25, with the maintainer's yes: `06b0cbd`. CI's run 51750368292 is green in its five jobs, x86-64 and ARM, and the release's run 51750368297 builds and proves both targets, with no draft, as there was no tag.

## Design Notes

- **Two locks.** `turn: Mutex<()>` holds one request at a time; `state: Mutex<State>` has what changes after connecting: the `WebSession`, the login's JSON, which login it was, the password and whether a backup waits. `state` is held only to read or write, never while a request waits. `request` holds `turn` and calls `login`, which takes no turn: Rust's `Mutex` is not reentrant.
- **`connect` takes `&mut self`**, as `probe`, which it calls: nobody shares the client yet, so `flavor`, `fw`, `fw_major` and `notes` stay plain public fields with no lock. Every method after it takes `&self`, which is how this plan reads E03-REQ-35. `set_user` takes `&mut self` too.
- **`device_limits` takes `&Arc<Self>`**, the one exception: its limits keep the client, so they can stay beside it (`DeviceLimits<'static>`).
- **What a method gives:** a JSON object as `Map<String, Value>`, with the bridge's markers inside, as the units take it; `ping_once` too, in the shape that `device-tools`' `ping_stats` reads; a test mode and a first login as structs. A ping's time past a float's range is the marker `{"$num": "Infinity"}`, as `json!` would write `null`.
- **What is swallowed.** `warnings`, `public_info` and `v6_first_login_info` give none at any error that the Python has as an `AirOSError` (`AirOS`, `Auth`, `SetupRefused`, `Io`). A `Bug` goes up: a header that cannot be sent, or JSON nested too deep.
- **A body past the limit** says `BodyTooLong('got more than 16777216 bytes when reading body')`, after `http.client`'s own `LineTooLong(…)`. A `Content-Length` past the limit fails before the body is read.
- **Bytes and text.** `_login_cgi`, `board_info` and `test_mode_info` search bytes: `regex::bytes` with `(?-u)`. `v6_first_login_info` and the firmware's number search text: `Pattern`.
- **Which case a request is of.** Python runs all the written cases in one process. Each client's `User-Agent` names its case and its program, and the web gives that case's next answer; a missing one closes the connection.
- **Seeing a missing lock.** The web of `turns.rs` keeps each answer until a second request is there, or for a moment: a client with no turn fails, and a right one never depends on the time.

## Verification

Never two `cargo` at once; debug builds only; temporary files in `/var/tmp/airos-tui-e03s7/`, deleted at the end. The implementer runs the first four; the orchestrator the rest, one at a time, on the charger, editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-io --locked` -- passes
- `cargo test -p airos-tui --test modules --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust /var/tmp/airos-tui-e03s7/airos-tui-before --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end
