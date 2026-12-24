---
id: 7
type: story
title: "The client logs in, reads and runs the web's tools as the Python does"
parent: epic-read-only-connection
covers: [E03-REQ-28, E03-REQ-29, E03-REQ-30, E03-REQ-31, E03-REQ-32, E03-REQ-33, E03-REQ-34, E03-REQ-35, E03-REQ-36, E03-REQ-37, E03-REQ-38, E03-REQ-39, E03-REQ-150]
invariants: [INV-1, INV-3, INV-4, INV-5, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, airos_tui/device/client.py, rust/crates/airos-tui-io/src/airos.rs, rust/crates/airos-tui-io/src/http.rs, rust/crates/airos-tui-io/src/error.rs, rust/crates/airos-tui-io/src/recent.rs, rust/crates/airos-tui-io/tests/airos.rs, docs/design.md]
after: [1]
refined: true
hitl: false
risk: high
---

# The client logs in, reads and runs the web's tools as the Python does

## Description

`AirOS` gets both logins, the reads of every screen and the web's tools, with one request at a time and the web session renewed as the Python's `_req` does. Each method is proved against the Python's. Stories 8 and 9 reach the antenna only through it.

## Requirements

The client's files and methods (AD-46, C9):

- **E03-REQ-28 — Files by pages:** `airos-tui-io/src/airos/` shall replace `airos.rs`, with E03's four files of AD-46's table.
- **E03-REQ-28.1 — Its web session:** The struct `Session` of `airos-tui-io` shall be named `WebSession` (AD-49).
- **E03-REQ-29 — E03's methods:** `AirOS` shall have the methods that C9's `built_in_E03` lists.
- **E03-REQ-29.1 — A first login:** `v6_first_login_info` shall tell whether the login page asks for a first login, and whether it asks for a new password.
- **E03-REQ-29.2 — Limits that stay:** `device_limits` shall give limits that its caller can keep beside the client, in one value (C16).
- **E03-REQ-29.3 — Channels not known:** IF the antenna fails while the limits ask for a country's channels, THEN the limits shall take them as not known, as the Python's.

What it sends and gives (INV-1):

- **E03-REQ-30 — The Python's requests:** Each method of `AirOS` shall send the requests that the Python's method sends, in its order (INV-1).
- **E03-REQ-30.1 — Forms and queries:** `AirOS` shall write each form and each query with the bytes of the Python's `urlencode`.
- **E03-REQ-30.2 — Its time:** `AirOS` shall give each request the time limit that the Python's method gives it.
- **E03-REQ-31 — Methods compared:** Each new method of `AirOS` shall have a test that compares what it gives with the Python's, on the same simulator.
- **E03-REQ-31.1 — Written answers:** Where the simulator's answer changes between two reads, or never comes, that test shall give both clients the same written answer.
- **E03-REQ-31.2 — Every line:** Those tests together shall run every line of the Python's methods that this story ports.
- **E03-REQ-31.3 — Both languages:** Those tests shall compare every error and note of the client in English and in Spanish (INV-9).

One request at a time (AD-49):

- **E03-REQ-32 — One request at a time:** `request`, and neither `raw` nor `login`, shall take the client's turn lock.
- **E03-REQ-33 — A lost session:** WHEN the web session was lost, `request` shall log in again once, inside its turn, as the Python's `_req`.
- **E03-REQ-34 — Which refusal:** `Error::Auth` shall carry `Refused` for a login's refusal and `Rejected` for a request refused after a good login.
- **E03-REQ-34.1 — What the antenna said:** A login's `Error::Auth` shall carry in `detail` the text that the Python's `AuthError` carries there.
- **E03-REQ-34.2 — From a unit:** `from_unit` shall give `Refused` for an `AuthError`.
- **E03-REQ-35 — A shared client:** From `connect` on, every method of `AirOS` shall take `&self`.
- **E03-REQ-35.1 — A new password:** `AirOS::new_password` shall take a new password and log in with it, inside one turn (C9).
- **E03-REQ-35.2 — Refused again:** IF the antenna refuses the new password, THEN `AirOS` shall keep it in place of the old one.
- **E03-REQ-35.3 — Given later:** `AirOS` shall take its user and password after `probe` and before `connect` (C16).
- **E03-REQ-35.4 — What it knows:** `AirOS` shall give its user, flavor, firmware, notes and whether a backup waits through `&self`.
- **E03-REQ-36 — Locks after a panic:** Each lock of the client shall recover from a panic of the thread that held it.

The largest answer (AD-61, C8):

- **E03-REQ-37 — The largest answer:** IF a body passes 16 MiB, THEN `AirOS` shall stop reading and give `BadAnswer`.
- **E03-REQ-37.1 — At the limit:** `AirOS` shall give whole a body of 16 MiB exactly.
- **E03-REQ-37.2 — Cut short:** IF a body ends before its `Content-Length` or its last chunk, THEN `AirOS` shall still give `BadAnswer`.
- **E03-REQ-38 — The active search's limit:** The active search shall keep cutting a body at 65,536 bytes and going on.

The recent devices (C20):

- **E03-REQ-39 — Forgetting:** `recent::forget_devices` shall remove `recent.json`, as the Python's `forget_devices` does.
- **E03-REQ-39.1 — Not removed:** IF `recent.json` is there and cannot be removed, THEN `forget_devices` shall give the system's error.

- **E03-REQ-150 — Differences written:** This story shall write in `docs/design.md` each difference with the Python that it brings.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.180 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-5` (same data folder), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: the Python program; what `airos-tui --discover` and `--active-scan` print and send; what `raw`, `probe` and `base` do, but for the largest answer; the units and their recordings; `airos-tui-testing`, whose change gates every unit that takes it again.
- Out: the order of connecting, its notices and the question of the password (story 8); the loops, their rates and the thread of the pings (story 9); a call to `AirOS` from `airos-tui` (story 10); `ping`, `status_at`, `retarget` and every write (E04); the lists of a first login, `countries`, `_ms` and the support file's own limit (E08).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-28, E03-REQ-28.1 | `modules.rs`, and a search for `struct Session` in `airos-tui-io` | It passes, with no `airos.rs`; nothing is found | `cargo test`, review |
| E03-REQ-30, E03-REQ-31 | Connecting, then each read and each tool, by both clients: airOS 8 and 6, over HTTP and through the TLS front | The same entries in the simulator's journal, in order, with the session's cookie and token masked as `compare_journals.py` does; the same answers where they do not change between two reads | Live test |
| E03-REQ-30, E03-REQ-31 | `public_info` answered 200 with an object, 200 with a list, 404 with an object, and not at all | The Python's object, or none | Live test |
| E03-REQ-30, E03-REQ-31, E03-REQ-34.1 | `POST /api/auth` answered: 200 with a token, with none, with `error`, and with no JSON object; 401 and 403 with `error`, with `message`, with an empty `error` beside a `message`, with neither and with no JSON; an `error` that is a number; 404 | The Python's next request, or its error with its `detail` | Live test |
| E03-REQ-30, E03-REQ-31 | airOS 6's login: its cookie at once, only after `/`, and never; refused by a 200, by a 302 to `login.cgi` and by a 307, on a first boot, with the factory password, with both and with neither; `first_login`, a no-break space and `: true`; accepted, and then `/index.cgi` sends to the login | The Python's requests and its error | Live test |
| E03-REQ-29.1 | That page with each mark, with both and with neither; `first_login`, a no-break space and `: true`; no cookie; no answer | The Python's `first` and `new_password`, or none | Live test |
| E03-REQ-30, E03-REQ-31, E03-REQ-35.4 | A status with `v8.7.19`, `v7.2`, `v6.3.26`, `v5.6.15`, `x`, `x'y`, `v٨.7`, no version and a `host` that is no object, after each login | The Python's flavor, firmware and notes | Live test |
| E03-REQ-30, E03-REQ-31 | `board_info` and `regdomain`: the login's answer has them, as an object, as an empty one and as text, with `true` and `null` among the values, with `ccode` as text, with another country, or has none; airOS 6's with the radio's capabilities, without, and with no answer of `/system.cgi`; a country with no channels, and one not named | The Python's values or error, and no request where it sends none | Live test |
| E03-REQ-30, E03-REQ-31, E03-REQ-35.4 | `test_mode_info` on airOS 8 and 6: going on, ended, `active` as `"0"`, with no time left and with no mark; `get_config` with `X-Cfg-Modified` at 1 on both, at 0 and missing, with a page that is no configuration, and failing after a backup was waiting | The Python's values, whether a backup waits, or its error | Live test |
| E03-REQ-30, E03-REQ-31 | `device_discovery` with control bytes inside its JSON, with `devices` that is no list, and with an entry that is no object; `ip_scan` with empty lines and `\r\n`; `ping_once` with the codes 0, -4 and -1, no number, too few fields and an empty body; airView with an empty body | The Python's values, or its error | Live test |
| E03-REQ-30, E03-REQ-31 | `site_survey` with `again` on and off; `traceroute_hop` with `resolve` on and off; both on airOS 6 | The Python's requests; no request of the site survey on airOS 6, and the Python's error | Live test |
| E03-REQ-30, E03-REQ-31, E03-REQ-31.1 | Each read and tool answered 500 with a page, 500 with a body that is good at 200, 200 with no JSON, 200 with a JSON list, and not at all | The Python's value or error; `device_discovery` takes the good body at any status, as the Python | Live test |
| E03-REQ-29.2 | A struct of the test that holds the client and its limits, used after the call that made it | It compiles, and the limits ask for channels through that client | `cargo test` |
| E03-REQ-29.3 | A country's channels asked with the web closed and with the login refused; asked again with the web open | Not known, and not asked again, as the Python's limits | Live test |
| E03-REQ-29.3 | A country's channels answered with JSON nested past 1,000 levels | The error goes up: a difference that `docs/design.md` already has | `cargo test` |
| E03-REQ-30.1 | A user, a password and a speed test's fields with a space, `&`, `+`, `%`, `=`, `~`, `/`, `*`, `ñ`, an emoji and a line end | The Python's bytes | Live test |
| E03-REQ-30.2 | The time limit of each method beside the Python's | airView 10 s, site survey 15, ping 20, traceroute 30, speed test 15, Device Discovery its duration plus 5, `reachable` 2 for each address of each port, the others the client's 12 | Review |
| E03-REQ-31.2 | The lines of those methods that the live tests run in the Python, measured once | All, or the rest explained one by one in the plan | Review |
| E03-REQ-31.3 | The cases above that give an error or a note, with the released catalog | The Python's text in each language | Live test |
| E03-REQ-32 | Two threads, 20 requests each, on a web that answers each connection in a thread of its own and counts the requests that it is answering | One at most; a `raw` sent meanwhile does not wait | `cargo test` |
| E03-REQ-33, E03-REQ-34 | The session lost by a 401, by a 403 and by a 301, 302, 303 and 307 to `login.cgi`, `cookiechecker` and `nocookies`, one of them in capitals; a 302 to another page, and a 308 to `login.cgi` | One login and the request once more; the page as it came | Live test |
| E03-REQ-33, E03-REQ-34 | The session lost again after that login; the login refused; the login with no answer | `Rejected`; `Refused`; the error of the connection | Live test |
| E03-REQ-33 | A session renewed by a login whose answer has another `fullVersion`, cookie and token | The new three; nothing of the old session is sent | Live test |
| E03-REQ-33 | `warnings` with the session lost and the login refused | None, and no error, as the Python | Live test |
| E03-REQ-33 | Two threads whose session is lost at the same time, on such a web | One login | `cargo test` |
| E03-REQ-34.2 | An `AuthError` of a unit | `Refused`, with an empty `detail` | `cargo test` |
| E03-REQ-35 | A status, a login and a tool called from two threads on one client | It compiles with a shared reference, and each one ends | `cargo test` |
| E03-REQ-35.1, E03-REQ-35.2 | On such a web, a password changed while another thread's ping waits for its answer; then the new one, right, and one that is wrong | Never two requests at once; the next read answers; `Refused`, and the next login sends the wrong one | `cargo test` |
| E03-REQ-35.3 | A client made with no user, probed, and then given its user and password | It connects with them, and `probe` sends nothing more | `cargo test` |
| E03-REQ-36 | A thread that panics while it holds each lock, then a request | The request ends as if nothing had happened | `cargo test`, inside the module: the locks are private |
| E03-REQ-37, E03-REQ-37.1 | Bodies of 16 MiB and of one byte more: with their length, in chunks, and ended by the connection | Whole; `BadAnswer`, with the Python's text of a web that answered badly | `cargo test` |
| E03-REQ-37.2 | A body cut before its length, and one cut inside a chunk | `BadAnswer`, as today | `cargo test` |
| E03-REQ-38 | The tests of the active search and of `http`'s limit | They pass, unchanged but for the limit's new form | `cargo test` |
| E03-REQ-29 | `reachable` with the first port open, only the second, none, and a name that is not valid | The Python's answer, and no byte sent | Live test |
| E03-REQ-39, E03-REQ-39.1 | `recent.json` there, missing, and in a folder that cannot be written | Removed; nothing; the error, with the file still there | `cargo test` |
| INV-4 | `debug.log` after both logins, a session renewed, a new password and a speed test, with made-up user passwords, session cookies and `X-CSRF-ID` | None of those is in it; its entries are the Python's | Live test |
| E03-REQ-150 | `docs/design.md`, Where the Rust program differs from the Python one | It has the limit of 16 MiB and the two numbers past 64 bits | Review |
| Must not change | The two namespace suites, `compare_programs.py`, `compare_journals.py` and `compare_random.py` with the Rust program; `git diff` of the story's commit | Exit 0; nothing in `airos_tui/`, `rust/units/` or `airos-tui-testing` | CLI, CI |

Verify: `cargo test -p airos-tui-io` passes, where each new method sends the Python's requests and gives what the Python's gives, on airOS 8 and 6; two threads never have two requests at once; a body one byte past 16 MiB gives `BadAnswer`; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-28 to E03-REQ-39, E03-REQ-150), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Codebase grounding (The client), AD-46, AD-47, AD-49, AD-61
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections session (C16), data_folder (C20), http_transport (C8), airos_client (C9), errors (C10)
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections http_transport (C8), airos_client (C9), errors (C10)
- port rules — rust/RULES.md, Product crates, Regexes, Numbers, Errors, Tests

## Notes

- Decision: 2026-12-24 (the maintainer) — `AirOS` gets `new_password`, which C9 did not list (E03-REQ-35.1). C9's `login` takes no turn. Tried with the Python's client: a ping waited for its answer, the password was new, and `login` ran beside it. The web got two requests at once, two logins among them, which AD-49 is there to prevent. In one turn, it got one at a time.
- Decision: 2026-12-24 (the maintainer) — The two numbers that `client.py` reads by itself, airOS 6's time left of a test (`testtime_left`) and the firmware's first number, become the nearest 64-bit number past 64 bits, as those that `core/config.py` reads.
- Decision: 2026-12-24 (the maintainer) — High risk, with an extra check: a fault planted in each new method, and one in the turn, in the renewed session and in the limit of 16 MiB. Each one alone fails a test.
- Tried with the Python's client on its simulator, airOS 8 and 6: connecting, every read and tool, what comes before the login, `reachable`, a lost session and a wrong password run 193 of the 229 lines of these methods. The other 36 need a written answer: refused logins, first boots, odd firmwares, bodies that are not what they should be.
- On the simulator, `status`, `airview_data`, `device_discovery` and `ping_once` change between two equal calls, and so do `site_survey` with `again`, and airOS 8's `test_mode_info` and `speed_test` while a test goes on: what they give is compared on written answers, and their requests in the journal.
- The simulator has no login page of airOS 6 on a first boot or with the factory password: its page always says `first_login : false`.
- Limits that borrow the client cannot stay beside it in one value (`DeviceLimits` keeps the function that asks): `device_limits` needs the client shared, in an `Arc` or as a handle of its own. The pings' thread needs it too.
- C21 counts one more login after the new password. IF the session is lost once more after it, THEN the request logs in again, as in `_req`, before its `Rejected`.
- `tests/common`'s `Web` answers one connection at a time, so it never sees two requests at once: the rows about threads need one that answers each in its own thread.
- `v6_first_login_info` looks at the page as text, where Python's `\s` takes a no-break space. `_login_cgi` looks at its bytes, where it does not.
- With a limit, `http` gives today a body cut short as it came: that is the active search's (E02-REQ-21.2). `AirOS`'s limit needs the other form of C8, which fails.
- The text in brackets of "answered badly (…)" is not translated: it is the name of the Python's exception, or one like it.
- `DeviceLimits` takes its channels from a function whose error is a unit's text, with the class of the Python's error at its start: the client's errors need the way back of `from_unit`. An error of the antenna there never asks for the password, as in the Python.
- `warnings` gives none at any error of the antenna, a refused login among them, as the Python.
- `urlencode` has no port yet. Only `airos-tui-io` needs it, so it is a module of that crate, compared with CPython.
- A bytes pattern needs `regex`, which `core-config` already brings into `Cargo.lock`. Any other new crate is asked for.
- What only the tests of `airos-tui-io` need stays in its `tests/common`: a change in `airos-tui-testing` gates again every unit that takes it.
- The arch-epic puts `_ms` with E03's methods, but only `backup_config` uses it: it comes with E08.
