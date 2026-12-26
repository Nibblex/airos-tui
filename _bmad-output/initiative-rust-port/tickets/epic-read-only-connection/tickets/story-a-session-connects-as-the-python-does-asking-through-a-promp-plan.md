---
title: "A Session connects as the Python does, asking through a Prompt"
type: feature
ticket: '8'
created: '2026-12-25'
status: done
baseline_revision: '51b9acc316399ee2fd13324bdae496c3ac32bbcd'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-a-session-connects-as-the-python-does-asking-through-a-promp.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/RULES.md, airos_tui/cli.py, airos_tui/screens/app.py, airos_tui/screens/apply.py, airos_tui/screens/system.py, airos_tui/screens/firmware.py, rust/crates/airos-tui-io/src/airos/mod.rs, rust/crates/airos-tui-io/src/airos/login.rs, rust/crates/airos-tui-io/src/airos/read.rs, rust/crates/airos-tui-io/src/clock.rs, rust/crates/airos-tui-io/tests/common/mod.rs, rust/airos-tui/tests/modules.rs, docs/design.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-01, E03-REQ-03, E03-REQ-40, E03-REQ-41, E03-REQ-42, E03-REQ-43, E03-REQ-44, E03-REQ-45, E03-REQ-46, E03-REQ-47, E03-REQ-48, E03-REQ-49, E03-REQ-50, E03-REQ-51, E03-REQ-52, E03-REQ-53, E03-REQ-54, E03-REQ-55, E03-REQ-56, E03-REQ-62, E03-REQ-63, E03-REQ-150, INV-1, INV-3, INV-4, INV-7, INV-8, INV-9

**Problem:** The Rust client can log in and read, but nothing puts its requests in the order of connecting, tells the antenna's notices or asks the user, so stories 9 to 15 have no session to run on.

**Approach:** A new crate, `airos-tui-flows`, ports `connect_screen`, `App.load` and the notices of `App.run` as a flow with no screen, which asks through a `Prompt` made of events. Prove it beside the Python's: one log of requests, questions, notices and `recent.json` for each, with the same answers.

## Boundaries & Constraints

**Always:** INV-1 — the Python's requests, in its order. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-4 — made-up secrets only; none in a `Debug` or a file. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-8 — nothing to Ubiquiti: no daily check. INV-9 — every text compared in both languages, and each new one with the `ux-epic`'s Spanish.

**Never:** a change in `airos_tui/`, `rust/units/` or `airos-tui-testing`; what `airos-tui` prints or sends; what `AirOS`'s methods send or give; a third-party crate that `rust/Cargo.lock` does not have; a dependency of `airos-tui` on the new crate (3.10); a difference beyond the eight of the last row; the loop of the live readings, the tools' flows, the pings' thread (3.9); the session's thread, who runs a command, `catch_unwind`, drawing (3.10); the list, `AIROS_PASSWORD`, the screens of connecting, the notice of an error that ends connecting (3.11); a field whose list is asked to the antenna (3.15); writes (E04, E08); a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

The exact inputs of each row are in the story's Verification table; each one is a case. "Both" is `tests/connect.rs`: the Python's `cli._run` and `Session::connect` get the same written answers and the same user, and their logs are compared, in both languages.

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-01, 01.3, 03 | The crate's rules | the crate; its root left out of what was read | pass; fail | `modules.rs`, `the_ordered_crates_deny_long_functions`, with a list that lacks it; clippy |
| E03-REQ-40, 46 | The simulator | airOS 8 and 6, HTTP and TLS, "Check for Updates" on | the same journal, but for the Python's update check | `connect.rs`, `both_leave_the_same_journal` |
| E03-REQ-40, 40.5 to 40.8, 41, 41.1, 41.3, 43 to 43.2, 44 to 44.4, 45 to 45.3, 45.5 | Every connection of the story's live rows | written answers | the same log; the texts with the replaced sentences; `Connected` after `recent.json`, the first `Snapshot` after the limits | Both, `both_connect_alike` |
| E03-REQ-40.7 | `recent.json` | an address with `http://`, a port, a name; another user in the second try | the Python's file | Both, `both_remember_the_same` |
| E03-REQ-40.1 to 40.4, 47.3, 47.4 | The login's form | both given, one, none; empty ones; a suggested user; a second try | no form, or its start, texts, verbs, focus and reason; "User is required" | `connecting.rs`, `the_login_form` |
| E03-REQ-41.2, 40.14 | Not over HTTP | "Do not connect", Esc | nothing after `GET /`, no notice, `NotConnected` | `connecting.rs`, `no_means_nothing_more` |
| E03-REQ-42, 42.1 | A first setup | airOS 8's two marks, airOS 6's two | one notice, no form, no `POST` | `connecting.rs`, `a_first_setup_is_told` |
| E03-REQ-43.3 | A slip of the program | JSON past 1,000 levels in the second status, and in the warnings | that `Error::Bug`; nothing after it | `connecting.rs`, `a_slip_ends_it` |
| E03-REQ-40.8 to 40.10 | What it gives and keeps | a test going on, and none, with a `Clock` that moves at each request | the events in order; each `Snapshot` whole, with the time of its status; C16's `holds` | `connecting.rs`, `the_events_and_the_session` |
| E03-REQ-40.8 | A name for the antenna | the six statuses of the story | the Python's `title()` and address; a `host` that is no object, its address; a `devmodel` that is no text, no model (the maintainer, in the review of 2026-12-25) | Both, `both_name_it_alike`, and `an_odd_host_or_model_is_as_none` |
| E03-REQ-40.11 | Progress | one try, and two | EXPERIENCE.md's texts, in order, each one stoppable | `connecting.rs`, `the_progress` |
| E03-REQ-45.4 | One notice at a time | each one seen 5 s of the `Clock` later | nothing meanwhile | `connecting.rs`, `a_notice_waits` |
| E03-REQ-40.12, 40.13, 53, 53.1 | Stopped | a stop, the command's `Stop` and no interface, at each event and at each request | nothing after the client's call; `recent.json` as it was up to the login; `NotConnected` | `connecting.rs`, `a_stop_at_every_step` |
| E03-REQ-47, 47.1, 47.2 | The five calls | each answer of C17; commands 7 and 8 | that answer; one event a question, with its number | `prompt.rs`, `each_call`, `each_event_has_its_number` |
| E03-REQ-48 to 49.1 | A form's errors and warnings | the story's two sequences | no value before the last; errors sent back with their fields | `prompt.rs`, `a_form_waits`, `a_warning_waits` |
| E03-REQ-52 to 52.3, 62 | A decision that reads | readings of 0.4 s, of 3 s, one that fails; a limit of 10 s | the story's times, on the thread that asked; `TimedOut`; no real second | `prompt.rs`, `a_decision_reads`, `a_decision_ends` |
| E03-REQ-53, 53.1 | Nobody there | each call open when the interface goes, and at the `Stop` | none, none, `Cancelled`, seen, stopped; at once | `prompt.rs`, `each_call_is_cancelled` |
| E03-REQ-50 to 51 | A field's checks | the story's three rows of texts; 4,301 digits | the Python's error or value; the same reason as any wrong one | `fields.rs`, `each_check_beside_the_pythons`, `too_many_digits` |
| E03-REQ-54 to 55 | The password again | a command whose second request is refused; other errors | one box, the login, that request alone; no box | `session.rs`, `the_password_is_asked_again`, `other_errors_ask_nothing` |
| E03-REQ-56, 56.1 | Refused again | a cancel, a wrong one, a right one with no answer; the next command | the error; asked again, or not where the client kept a right one | `session.rs`, `refused_again` |
| E03-REQ-63 to 63.2 | The tools' settings | before, changed, another `Session`; the speed test left | the Python's defaults; kept; its user and password forgotten unless asked | `session.rs`, `the_tools_beside_the_pythons`, `the_speed_test_forgets` |
| E03-REQ-47.5, INV-4 | Secrets | every type that can hold a password; every file written | no `Debug` at all; not in a file | `prompt.rs`, `no_secret_can_be_shown`, which does not compile with one; `connecting.rs`, `no_file_has_the_password` |
| INV-9 | New texts | the ten of the `ux-epic` | its Spanish | `connecting.rs`, `the_new_texts`; `airos-tui`'s `catalog.rs` |
| E03-REQ-150 | Differences | `docs/design.md` | the story's eight, and no other | review: no test reads a list of prose |
| Must not change | `airos-tui` | the binary of before and of after | no difference in the three comparisons and both namespace suites | the scripts of Verification, in CI |

</frozen-after-approval>

## Code Map

Read on 2026-12-25 at `51b9acc`, unless marked.

- `airos_tui/cli.py` -- `connect_screen`, `device_address`, `remember_device`, `_run`. `airos_tui/screens/app.py` -- `load`, `_warn_repeated`, `title`, `_do` (its three titles), `run`: `dev.warnings()` is outside `_do`, so a slip there ends the program; `_ask_ip`, `_ask_mask`, `_ask_int`, `_ask_valid`. `apply.py` -- `pending_test`, whose status replaces the last one before its text is made; `resolve_test`, whose title is "Test mode". `system.py` -- `uploaded_backup`, `emergency_notice`. `firmware.py` -- `firmware_startup`, `firmware_uploaded`. `nettools.py` -- the three `_tool_settings`, and the `finally` of the speed test.
- `airos-tui-io` -- `airos/`: `AirOS::new`, `probe`, `http_fallback`, `public_info`, `v6_first_login_info`, `set_user`, `connect` (`&mut self`; gives the first status; its probe does nothing the second time), `base`, `notes`, `fw`, `flavor`, `status`, `get_config`, `backup_loaded`, `device_limits` (on `&Arc<Self>`), `test_mode_info`, `warnings`, `full_version`, `new_password`. `recent.rs`: `device_address`, `remember_device`. `clock.rs`: `Clock::sleep(seconds, &Stop)` ends when the `Stop` is set, and with `f64::INFINITY` only then. `panic.rs`: `report` is private and takes a `PanicHookInfo`.
- Units to reuse -- `device-client`'s `setup_steps`; `device-status`' `short_status`; `device-firmware`'s `fw_version`, `fw_uploaded_text`; `device-network`'s `parse_mask`; `device-tools`' `PING_COUNT`, `PING_SIZE`, `SPEEDTEST_PORT`, `SPEEDTEST_DURATION`; `core-config`'s `Config::{new, copy, repeated}` (not `Clone`), `PROTECTED_RE`, `int`, `dict` (the `AttributeError` of what is no dict), `is_digits`, `py::{py_strip, int_str, truthy, py_str}`. A unit's `Err` goes through `Error::from_unit`.
- `rust/crates/airos-tui-io/tests/common/mod.rs` -- `outside` (a test alone in a namespace and a process), `Web::of_requests` (its closure sees each request before it answers), `page`, `simulator`, `journal`, `Front`, `python`. It needs `airos-tui-io` and `airos-tui-sim`.
- `rust/airos-tui/tests/modules.rs` -- `ORDERED` already names the crate; the `known` lists of its first and of its long-functions test do not. `tests/catalog.rs` reads every `tr` and `n_` under `rust/`, the new crate's too.
- Tried in a clone (`cargo metadata --offline`): with those units as dependencies, `rust/Cargo.lock` gains the crate and seven units, and no third-party package.
- Tried with the Python (`App.title` with eight hosts): a `host` that is a list, a text or a number, and a `devmodel` that is no text, raise `AttributeError`; an empty one does not.

## Tasks & Acceptance

**Execution:**
- [x] (orchestrator) `/var/tmp/e03s8-build/airos-tui.before` -- the debug binary of the baseline -- "Must not change"
- [x] `rust/crates/airos-tui-io/src/clock.rs`, `tests/clock.rs` -- `Stop::child`, set with its parent or alone -- so that one sleep of the `Clock` waits for an answer, a `Stop` and a time
- [x] `rust/crates/airos-tui-io/src/panic.rs`, `tests/panic.rs` -- `report_bug`, an `Error::Bug` in `last-error.txt`; it gives whether it was written -- E03-REQ-44.4
- [x] `rust/crates/airos-tui-flows/{Cargo.toml,src/lib.rs}`, `rust/Cargo.lock`, `rust/airos-tui/tests/modules.rs` -- the crate and its rules -- E03-REQ-01, 03
- [x] `src/{live,prompt,channel}.rs` -- the types of C18, C17 and C19 -- E03-REQ-47 to 47.5
- [x] `src/asking.rs`, `tests/prompt.rs`, `tests/face/mod.rs` -- the `Prompt` of events; the tests' interface, `Clock` and web -- E03-REQ-47 to 49.1, 52, 53
- [x] `src/session.rs`, `src/connect.rs`, `tests/{connecting,connect}.rs` -- first the thinnest path: an antenna with no notice, both given, beside the Python; then the form, the decision, the first setup and the failures -- E03-REQ-40 to 44
- [x] `src/notices.rs`, the same tests -- the six notices -- E03-REQ-45
- [x] `src/fields.rs`, `tests/fields.rs` -- the three checks -- E03-REQ-50, 51
- [x] `src/session.rs`, `src/settings.rs`, `tests/session.rs` -- the password again, the tools' settings -- E03-REQ-54 to 56, 63
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- the new texts -- INV-9
- [x] `docs/design.md`, `rust/RULES.md` -- the eight differences, and what `last-error.txt` holds of an error with no panic; where the tests of two crates that need `airos-tui-io` share their webs -- E03-REQ-150
- [x] (orchestrator) in a scratch clone, one fault at a time: each request's place, each notice, each rule of the `Prompt`, the password again. Each one alone fails a test -- the story's extra check

**Acceptance Criteria:**
- E03-REQ-62: IF a flow waits, THEN it shall wait through the `Clock` alone.
- E03-REQ-45.2: WHEN a backup waits, `/api/warnings` shall go after its notice was seen.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `rust/units/` or `rust/crates/airos-tui-testing/`.

## Implementation Notes

- **Modules:** `live` ← `prompt` ← `channel` ← `asking`, and `fields`, `settings`, `session`, `connect` (an `impl Session`) and `notices`, with no circle. `live` has only C18's types: its loop is story 9's.
- **`Session::connect` gives `Result<Option<Session>, Error>`:** `None` is C16's `NotConnected`, `Some` is `Stay`. Inside, `Left` (`NotConnected` or `Failed`) goes up with `?`, and `Asking::going` looks at the `Stop` after each call of the client and each event.
- **`Given`,** what the interface keeps of a command, sets its `Stop` when it is dropped: an interface that ends while a request is under way is seen before `recent.json` is written, not at the next event.
- **The Python's side of `connect.rs`** says what its UI got with a request of its own (`SAY`) to a web of the test, so its events and its requests are in one log. Three things more than the plan's four are set apart there, by name: the last sentences that this version replaces, the text of "Unexpected error" and the reason of a TLS error, which `docs/design.md` has. The main menu's label of the stations is left out, as an odd status breaks it and it is no part of connecting; its title is the Python's own, and raises where it does there.
- **A `host` that is no object, or a `devmodel` that is no text:** the Python raises in its main menu's title; up to there, the test compares both logs whole.
- **`without_session`** went from `airos-tui-io`'s `tests/client.rs` to its `tests/common/mod.rs`: `connect.rs` compares journals too.
- **An answer has its time,** the `Clock`'s, taken with the lock of its place: a button pressed at the limit or after it is late, also when a reading was going on.
- **`Session::request`** takes the `Asking`, not a `Prompt`: after the login with the new password it looks at the command's `Stop`, which `Prompt`'s five calls do not tell.
- **Faults planted,** in a clone, one at a time: 138, of each request's place, each notice, each rule of the `Prompt`, the password again, the settings and the checks. 136 fail a test: 3 of them hang one, and 2 do not compile, which is what that check is. The other two change nothing: they take away a look at the `Stop` that the next line repeats before anything is sent.
- **`Stop::child`** keeps weak references to its children, so that the answers of a long command do not pile up.

## Plan Change Log

- 2026-12-25, review, I1 (findings 3, 23 and 24): the maintainer widened the eighth difference to a `devmodel` that is no text. Amended with it: the matrix's row of the antenna's name, and its Design Note. Avoided: an antenna that cannot be entered for a text of the bar, and a comparison where the harness, not the Python, chose where to fail. The code was kept, as one line of it changes.

## Review Triage Log

Review of 2026-12-25: four lenses, 31 findings, and one of the orchestrator's own reading. Entries: P1 to P13, patches; I1, for the maintainer, who widened the eighth difference; D1, deferred; the rest is rejected. After the patches, all of Verification passed on 2026-12-25: 353 Rust tests, no difference in any comparison, and the battery with 2,806 OK and none failed.

| # | Lens | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|
| 1 | quick | A stop during the login with the new password does not stop the request that follows | medium | true: `Session::request` calls `new_password` and then the request, and `&dyn Prompt` cannot say that the command was left | P2 |
| 2 | quick | `decide` gives a button pressed after its limit | medium | true: with a reading under way at the limit, the answer is looked at first, and nobody knows when it came (E03-REQ-52.3) | P1 |
| 3 | quick | A `devmodel` that is no text ends connecting sooner than in the Python, and the test hides it | medium | true: `App.run` calls `title()` in its main menu, after every read and notice; the harness calls it as soon as it is remembered. The plan's "no new difference" was wrong | I1 |
| 4 | quick | A missing `fwversion` is "None" in the firmware's notice | low | true: `fwversion or ''` gives `WA.`; seen only with an uploaded version `WA.` | P3 |
| 5 | quick | `unless_failed` is a second copy | low | true: `airos-tui-io`'s `airos/mod.rs` has it, generic (AD-47) | P4 |
| 6 | quick | `Snapshot` is not in the check of `Debug` | low | true: `Config` derives it, so one on `Snapshot` would compile | P5 |
| 7 | edge cases | As 1 | medium | as 1 | P2 |
| 8 | edge cases | Fewer values than fields, or of another kind, go through `fill` | low | true, but nothing gives them: the interface makes one value for each field of the form that it got. The fix guards a state that nobody showed | reject |
| 9 | edge cases | As 4 | low | as 4 | P3 |
| 10 | edge cases | The plan's "after each call of the client" does not hold in `request` | medium | as 1 | P2 |
| 11 | verification | No test stops connecting while a read fails | medium | filed evidence | P6 |
| 12 | verification | No test has a slip of the program in the limits | medium | filed evidence | P7 |
| 13 | verification | No test has an answer in time during a reading that ends past the limit | medium | filed evidence | P1 |
| 14 | verification | The new Spanish texts are looked up by the test, not told by the flow | medium | filed evidence | P8 |
| 15 | verification | As 6 | low | filed evidence | P5 |
| 16 | verification | No test has a report that cannot be written | medium | filed evidence | P9 |
| 17 | verification | No test leaves a command during a form's check | medium | filed evidence | P10 |
| 18 | verification | As 2 | medium | as 2 | P1 |
| 19 | adversarial | As 2 | medium | as 2 | P1 |
| 20 | adversarial | An answer or a stop between the end of the sleep and the look at the limit is lost | low | true, for some microseconds; P1 looks at both there | P1 |
| 21 | adversarial | Nobody tells the interface that a decision's time is over | medium | true: C19 has no event for it. No decision of E03 has a limit: E04's test box is the first (C17) | D1 |
| 22 | adversarial | As 1 | medium | as 1 | P2 |
| 23 | adversarial | A `devmodel` that is no text: no way into that antenna, and other requests than the Python's | medium | as 3 | I1 |
| 24 | adversarial | The harness makes the Python fail where the Rust does | medium | as 3 | I1 |
| 25 | adversarial | As 8, and the rows and the buttons too | low | as 8 | reject |
| 26 | adversarial | As 6 | low | as 6 | P5 |
| 27 | adversarial | A panic of `ZonedDateTime::now` with the turn taken blocks its own hook | low | true, with a clock out of jiff's years; the text only has to be made before the turn is taken | P11 |
| 28 | adversarial | A form that is sent back does not say that it is the same one, nor who keeps what was typed | low | true: only its `Arc` says it, and story 10 draws from it | P12 |
| 29 | adversarial | As 4 | low | as 4 | P3 |
| 30 | adversarial | As 5 | low | as 5 | P4 |
| 31 | adversarial | The CI's step of the namespaces does not name the new crate | low | true: its tests run in them too | P13 |
| 32 | orchestrator | `Notice` has a `Debug`, and that of repeated keys can hold a Wi-Fi key | low | true: `PROTECTED_RE` has no `wpa.psk`, so its values are in the text (INV-4, E03-REQ-47.5) | P5 |

Pushed to `rust-port` on 2026-12-26, with the maintainer's yes: `556c9b8`. CI's run 51897707165 is green in its five jobs, x86-64 and ARM, and the release's run 51897707212 builds and proves both targets, with no draft, as there was no tag.

## Design Notes

- **One copy of the tests' webs.** `airos-tui-flows`' tests include `airos-tui-io`'s with `#[path = "../../airos-tui-io/tests/common/mod.rs"] mod common;`. It takes no new crate and moves nothing. `airos-tui-testing` cannot have it, as it depends on no unit.
- **Events go out through a function,** `Fn(Event) -> bool`, not through an `mpsc::Sender`: story 10 gives one that sends, and false says that nobody listens. It runs on the session's thread, so a test writes each event in the same log as its web's requests, in their real order, with no second thread.
- **A question has one typed answer.** `Reply<T>` is given once: a row, the values, a button, "seen". The answer sets a child of the command's `Stop`, on which the flow sleeps, so one `Clock::sleep` ends with the answer, with the command's `Stop` or at the next reading. No poll.
- **Cancelled is not gone.** `Reply::cancel` is the user's Esc. A `Reply` dropped with no answer, or an event that nobody takes, is an interface that went: it sets the command's `Stop`. So a flow asks one thing, whether its `Stop` is set, after each call of the client and each notice.
- **A form is asked in rounds.** `fill` sends the form. Its values are checked on the session's thread, field by field and then together, as a limit may ask the antenna. Errors, or else warnings, go as another question about the same form, which is answered with other values, or with "use them anyway" for warnings alone.
- **`Debug`:** a type that can hold a password has none, as `AirOS` and `WebSession`. A compile-time check of the tests keeps it.
- **Times** are `Clock::monotonic`'s: `now` can go back.
- **A `devmodel` that is no text** is as none, as a `host` that is no object: the eighth difference, which the maintainer widened in the review. The Python ends with its `AttributeError` in its main menu, after every read and notice; this plan said that ending sooner was no new difference, and it was one.
- **The Python's side of a comparison** answers "Apply" to a backup and "Update" to a firmware, with both actions replaced by nothing, as its two questions come back until they are answered; and it stops at the main menu. The harness knows, by name, the only things that it takes out of a log: the HTTP question asked again, "Logging in as {user}…", "Not confirmed" and the update check.

## Verification

Never two `cargo` at once; debug builds only; temporary files in `/var/tmp/e03s8-build/`, deleted at the end. The implementer runs the first four; the orchestrator the rest, one at a time, on the charger, with the free space looked at before, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-flows -p airos-tui-io --locked` -- passes
- `cargo test -p airos-tui --test modules --test catalog --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust /var/tmp/e03s8-build/airos-tui.before --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end
