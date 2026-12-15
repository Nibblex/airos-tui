---
title: 'The journal tells what happened, in order'
type: bugfix
ticket: '13'
created: '2026-12-15'
status: done
baseline_revision: '8524807b03e937b4c2cf1eedd0eeff7eeba796d9'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-the-journal-tells-what-happened-in-order.md, airos_simulator/server.py, airos_simulator/cfgfile.py, airos_simulator/device.py, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-37, E01-REQ-50, E01-REQ-51, E01-REQ-52, E01-REQ-53, E01-REQ-54, E01-REQ-55, INV-1, INV-4, INV-7

**Problem:** E02 to E09 compare journals line by line, and today a journal can list a request before the one that came first, be emptied by a start that fails, and leave an unanswered request without its reason. The simulator also reads multipart headers, the shared passwords and some control values differently from the Python.

**Approach:** Write each journal line before its client can see the outcome, empty the file only once everything is open, and give each unanswered request a cause. Read multipart parameters with the grammar of Python's `email`, take the last shared password, and make the control API refuse and take the values it should.

## Boundaries & Constraints

**Always:** INV-1 — no answer changes for a request that the recording or the suites send; C2's existing fields keep their meaning and `v` stays 1. INV-4 — the journal and the password file have mode 0600. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. INV-3 — tests only on 127.0.0.160 to 127.0.0.199. The comparison with the Python and the order under load stay as `cargo test`s. No test needs anything to arrive in under 5 seconds. Debug builds; temporaries outside the repository, deleted at the end.

**Never:** change the Python simulator, a unit under `rust/units/` or the catalog; write E02's script that compares journals; define the order of what two clients send at once; build story 14's random comparison of whole sequences or correct the older tests with tight limits (F15 to F19); move code around for order's sake (story 15); correct the architecture's other documents (action 6); push without the maintainer's yes right before it.

**Approved by the maintainer at the checkpoint (2026-12-15):**
1. **C2's new text**, and one line each in C1 and C3 (Design Notes, "The contract").
2. **A known difference (`RULES.md`, Numbers):** an uptime past `i64` on `/status.cgi` is answered as the nearest `i64`, where the Python writes its 301 digits. `/discovery.cgi` and the discovery reply already do so. Accepted too, later the same day: airOS 8's `rx_bytes` and `tx_bytes` there, which were already so.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-37, 50, 50.1 | refused head, then a request | 400, 505 and `PUT` in turn, 3,000 pairs, the four cores busy, each answer read by its length and not to the end of the connection | one line each, every pair in order, each line already in the file when its answer has been read | — |
| E01-REQ-50.2 | datagram, then a request | 3,000 pairs, the four cores busy | the same | — |
| E01-REQ-51 | a start that fails | the port taken; the `--discovery` port taken | exit 1; the file's bytes and mode unchanged; the running one's next line is valid JSON | a file that cannot be opened: exit 2, as today |
| E01-REQ-51.1 | emptied meanwhile | the file emptied between two requests | one line, valid JSON from the first byte | — |
| E01-REQ-52, 52.1 | causes | a request while restarting; at an address it left; one whose handler fails; a refused head | `restarting`, `moved`, `failed`, and `null` with the refused head's status | — |
| E01-REQ-52.2 | head cut short | a connection reset inside the head | "The request from {peer} failed: {error}" on standard error, no line | — |
| E01-REQ-53 | names | `copia-ñ.cfg`, a name `ñ`, bytes that are not UTF-8 | the Python's, in the journal too | — |
| E01-REQ-53.1 | boundaries | `a(b)c`, `a:b`, `"XX`, a body cut at `a` or at `XX` | the Python's parts | no boundary: no parts |
| E01-REQ-54 | a hash written twice | also one of this simulator's own | the last password logs in | — |
| E01-REQ-54.1 | the file deleted before `/apply.cgi` | a backup waiting | the whole backup applied, nobody's password works | a line on standard error |
| E01-REQ-55 | other version's session | airOS 6's on airOS 8, and the reverse | 400, nothing applied | — |
| E01-REQ-55.1 | floats | `--restart inf` and `nan`, read and written back | accepted, and read back the same | a bare `NaN` where no float goes: 400 |
| E01-REQ-55.2 | boot time | `boot` at −1e300, NTP off, both versions | `/status.cgi` answers | where the Python raises: no answer |

</frozen-after-approval>

## Code Map

Paths are under `rust/crates/airos-tui-sim/`. **[run]**: run on 2026-12-15 against the debug binary of this code, or against Python 3.15.3. **[read]**: read at `8524807`.

- **The order.** `src/server.rs`: `Conn::error` writes the page, then journals, without the device's lock; `handle` writes the answer, then journals, under it; `Conn::unanswered` closes, then journals **[read]**. A `PUT`, 400 or 505 therefore races with the next request: with four cores busy, 17 (505), 23 (`PUT`) and 2 (datagram) pairs of 3,000 swapped; idle, 0 of 500 each. The line was not yet in the file when its answer had been read in 3 to 5 % of the tries, also idle **[run]**. `connection()` closes only after journaling **[read]**, so a client that reads to the end of the connection, as `tests/common`'s `exchange` does, never sees the fault.
- **The datagrams.** `src/discovery.rs` `respond` sends, then journals; `answer` makes the reply under the device's lock and sends it without **[read]**. `tests/discovery.rs`'s `a_reply_too_long_for_a_datagram…` wants `answered: false` for a reply over 65,507 bytes, which only `send_to` finds out today **[read]**.
- **The file.** `src/journal.rs` `Journal::create` truncates and does not append; `src/cli.rs` calls it before `make_server` opens anything **[read]**. A second start on the same port: exit 1, the file from 239 bytes to 0, then 239 NULs before the first one's next line **[run]**. `make_server` opens the listener, the discovery responder and the announcements, in that order, and starts each thread as it opens it **[read]**.
- **Callers.** `serve_discovery(shared, bind, port)` is called by `make_server`, by `control.rs` and by `tests/discovery.rs`; `serve_announcements` only by `make_server`; `Journal::create` by `cli.rs` and three test files **[run: `grep -rn`]**. No Python suite reads a journal **[run: `grep -rn journal tests/*.py`]**.
- **The head.** `connection()` drops an error of `http::read_head` in silence, and takes the peer with `peer_addr()`, which a reset can leave without an address; `serve` uses `incoming()`, which does not give it **[read]**. A reset inside the head: nothing on standard error **[run]**. Python's `handle_one_request` catches only `TimeoutError` **[read]**, so `socketserver` reports it.
- **Multipart.** `src/http.rs`: `multipart` decodes the headers as latin-1 and reads `boundary`, `name` and `filename` with `param`, which is `Message.get_param` over the raw value **[read]**. Python's `default` policy parses the value first (`_header_value_parser.parse_mime_parameters`) and gives `get_param` the rewritten text **[read]**. Of 56 cases, 45 differ; Python 3.10, 3.12, 3.14 and 3.15 agree on all of them **[run]**. `http::parse_body` is public, so a test can call it **[read: `src/lib.rs`]**.
- **The passwords.** `src/passwords.rs` `password_of` asks this process first, then takes the file's first match, and fails when the file cannot be read; `src/device.rs` `apply_backup` gives up there, with the configuration changed and no restart **[read]**. `sim_hash` and `remember` append every pair but those with a line break **[read]**.
- **The control API.** `src/control.rs`: `Session::write` takes either version's shape; `fields!`'s `set` does not know the version; the body goes through `serde_json`, which has no `NaN` **[read]**. A v6 session on an airOS 8: 200. `inf` and `nan` read, then written back: 400 **[run]**. `tests/control.rs`'s `writable()` gives an airOS 6 session to an airOS 8 **[read]**.
- **The uptime.** `int_of_float(…)? + 86400 * 3` in `device.rs`'s `status_v6` and `status_v8`; with `boot` at −1e300 both panic with overflow **[run]**, and the Python answers **[run]**. `discovery_reply` and `tools.rs` already use `saturating_add` **[read]**.
- **Texts.** The three messages this story uses are already in the catalog **[run]**: "The request from {peer} failed: {error}", "Could not read {path}: {error}", "--journal: cannot write {path} ({error})". So no unit changes and no gate runs.

## Tasks & Acceptance

**Execution:**
- [x] `tests/journal.rs` (new), `tests/common/mod.rs` -- the matrix's rows of REQ-50, 51 and 52; a client that reads an answer by its `Content-Length`; a reader that takes only the file's new bytes; `wait_lines`' comment -- see the order rows fail before the fix
- [x] `src/journal.rs` -- open for appending; a method that sets the mode and empties a regular file; `status: Option<u16>` becomes `Ok(status)` or `Err(cause)`; `cause` written last -- E01-REQ-51, 51.1, 52
- [x] `src/server.rs` -- each line before its answer or its close; the causes; `accept()` for the peer; a broken head's message -- E01-REQ-50, 50.1, 52, 52.2
- [x] `src/discovery.rs`, `src/announce.rs`, `src/server.rs`, `src/cli.rs` -- opening apart from starting; `make_server` opens everything, empties the journal, then starts the threads; a reply over 65,507 bytes fails before the line is written -- E01-REQ-50.2, 51
- [x] `src/http.rs`, next to `params` -- the parameters' grammar, for the boundary, the names and the file names -- E01-REQ-53, 53.1
- [x] `tests/multipart.rs` (new) -- the fixed cases of the Design Notes and 2,000 random ones against `python3 -I`; `copia-ñ.cfg` uploaded to a simulator with a journal
- [x] `src/passwords.rs`, `src/device.rs` -- the file first, its last match; unreadable, no password and the rest applied; the uptime -- E01-REQ-54, 54.1, 55.2
- [x] `src/control.rs` -- sessions by version; `NaN`, `Infinity` and `-Infinity` -- E01-REQ-55, 55.1
- [x] `tests/control.rs`, `tests/server.rs` -- the rows of REQ-52.2, 54 and 55; `cause` in the keys' order; `writable()`'s sessions by version
- [x] `contract.yaml` -- the text below -- E01-REQ-52.1
- [x] local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-50: WHEN the order tests run against the code before the fix, they shall fail.
- INV-1: the recording shall replay 402 of 402, and the battery with `AIROS_SIM=rust` shall pass as before (2,248 OK).
- E01-REQ-55.3: fmt and clippy shall pass.

## Implementation Notes

**Multipart (E01-REQ-53, 53.1).** The first round stopped here over bare names; the Plan Change Log has the facts and the decision. `src/http.rs`'s `mime_header` now rewrites a header as Python does, and today's `param` reads the result. Three places where Python does not do quite what "The grammar" says, and Python was followed:
- A boundary is stripped of the white space at its end before it is compared, and for `str.rstrip()` the bytes 85 and A0 are white space: `XX` and a byte A0 cuts at `XX`, although it was not ASCII. The random cases found it.
- The main value does not stay exactly as it came: its quoted texts and comments are written again, without the backslashes that nothing needs and with what was left open closed.
- A value that ends in a backslash hides its closing quote from `get_param`, which reads on to the next one: `"a\\"; x=1` gives the boundary `a"; x="1`. Today's `param` already did so.

`tests/multipart.rs` has the fixed cases, bare names among them, and 2,000 random ones, each with two bodies. It also checks that the simulator's own `Handler._parse_body` reads the same. It takes about 25 s, nearly all of it Python's parser, in a process for each core. It passes with Python 3.10.22, 3.12.16, 3.14.10 and 3.15.3; the parser of before fails its five tests (1,456 of the 4,000 random bodies). Once, with another seed, 30,000 random cases gave no difference.

**Decided on the way:**
- The uptime's nearest `i64` is computed in `i128`: `saturating_add` after the cast would answer 259,200 more than the nearest one for a `boot` far in the future.
- A journal that cannot be emptied once everything is open (its mode cannot be set, for example) is `MakeError::Journal`: exit 2, with the message of one that cannot be opened.
- A connection reset before its first byte gives the same line on standard error as one reset inside the head, as Python's `socketserver` reports both.
- `tests/control.rs`'s readiness check reads the state as text: with `--restart inf`, its JSON is only Python's.

**Seen, and not changed:** with `boot` at −1e300, `/status.cgi` on airOS 8 also answers `rx_bytes` and `tx_bytes` as the nearest `i64`, where the Python writes all their digits. It was already so for a `boot` that did not overflow the uptime. The difference approved at the checkpoint names only the uptime. The maintainer accepted these two as well the same day.

**Order tests:** before the fix, 693 late lines and 19 swapped pairs of 3,000 (refused heads), and the datagrams' test read a line half written. With the fix taken away again at the end, 1,089 and 13 (refused heads), 1,188 and 93 (datagrams). With it, none. Both take about 42 s, one after the other.

- Orchestrator (2026-12-15, after the review's patch): workspace fmt and clippy pass; `cargo test --workspace --locked`, 125 passed, 0 failed; the recording, 402 of 402 on the Rust binary, and on the Python simulator before the patch. With the line and the page of a refused head swapped back, its order test fails: 1,159 reads without their line and 6 pairs swapped of 3,000. `tests/multipart.rs` passes with Python 3.12.16, 3.14.10 and 3.15.3. `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2248 OK, 0 FAIL in 444 s, as before the story, and no process or password file left. CI waits for the push.
- Commit `ae1da4d`, pushed to `rust-port` with the maintainer's yes (with `8524807`). CI run 49653194093, green: `suites-rust-sim`, 2179 OK, 0 FAIL; `rust` on `ubuntu-24.04` and `ubuntu-24.04-arm`, the recording 402 of 402 on both simulators; `suites` on Python 3.10 and 3.x, 2106 OK each.

## Plan Change Log

- 2026-12-15, during the implementation. The Design Notes said that a parameter with no `=` is skipped; the implementer stopped there, because Python keeps a bare name with an empty value. Checked again by the orchestrator with Python 3.10, 3.12, 3.14 and 3.15, all equal. E01-REQ-53.1 asks for the Python's reading, so the note was wrong and is corrected; so is the main value, which stays in the rewritten text. It avoids a parser that differs from the Python on purpose. KEEP: everything else of the first round.

## Review Triage Log

Quick review (one context-free reviewer), 3 findings: 0 high, 0 medium, 3 low, 0 false, 0 maybe-false; 1 patched, 2 rejected. Each was reproduced on the debug binary.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | A password with a line break loses to an older one that the shared file has for the same hash | low | reproduced: `given`, then `a line\nbreak` for one hash through `sim_passwords`, gives `given`. The file itself never has the two, so E01-REQ-54 holds; before this change the process's own pair won | rejected: no suite gives a hash a second password with a line break (the shim skips those passwords), and the fix needs to remember which pair came last |
| Q2 | The control API takes `{"$num": ["NaN"]}`, the stand-in of a bare `NaN`, as a float | low | reproduced: 200, and the field is `NaN` | rejected: only a client that writes the internal stand-in on purpose meets it, and the fix is another guard |
| Q3 | C2 does not say that a connection reset before its first byte also leaves a line on standard error, and no test sends one | low | reproduced: 20 lines of 20 resets, none in the journal | patch: C2's `excludes`, and an empty head in the test |

## Design Notes

- **Why the line goes first.** The status and the bytes are known before anything is written, so no new lock is needed, and a reader that has an answer also has its line: E02's script will not have to wait. The cost: `answered` says that the simulator answered, not that the client received it. It is so today for HTTP, whose write errors are ignored. For a datagram, the only refusal expected on loopback is the size, checked before.
- **Emptying.** Order in `make_server`: listener, discovery socket, announcement channel (errors in today's order), then mode 0600 and empty, then the threads. What can still fail after that is the system refusing a thread. A FIFO is written but not emptied: `ftruncate` fails on it. `serve_discovery` keeps its signature for its other callers.
- **The grammar** works on bytes as latin-1 characters and decodes the result as UTF-8 with replacement, in Python's order. Line breaks go first. The main value ends at the first `;` outside quotes and comments. Then, for each parameter: a name, `=`, and a value that is either quoted (a backslash goes, the next character stays; no closing quote, up to the end) or runs up to one of `tab space " ( ) * ' , / : ; < = > ? @ [ \ ]`. Spaces and nested comments around a name or a value are dropped. What follows a value up to the next `;` is dropped and the value stays. A parameter with no name, with no value after its `=`, or with text other than `=` after its name is skipped. A bare name (up to a `;` or the end, spaces and comments aside) stays, with an empty value: `boundary; boundary=XX` gives `''`. An unquoted `'` opens RFC 2231's form: `a'b'c` gives `c`, and `a'b` is skipped. The first of two equal names counts. The result is rewritten as Python does, the main value as it came, its comments too, then each `name="value"` or bare name, and goes through today's `param`: so `multipart/form-data (a; boundary=YY); boundary=XX` gives `YY)`, as in Python; boundary and file name are unquoted once more, as `get_boundary` and `get_filename` do. A boundary that is not ASCII matches no line. RFC 2231's `name*=` and encoded words stay undecoded: a difference the maintainer accepted on 2026-12-15 (F23). The random cases leave those two out.
- **The fixed cases**, so that the test does not depend on this session's script. Boundaries, each with a body cut at the whole text and at what Python reads: `a(b)c`, `a(b(c)d)e`, `a(b`, `(c)XX`, `a:b`, `a=b`, `a/b`, `a?b`, `a@b`, `a,b`, `a[b`, `a<b`, `a'b`, `a'b'c`, `'XX'`, `a%b`, `a*b`, `a b`, `a"b`, `a\b`, `"a:b"`, `"a\"b"`, `""`, none, `<XX>`, `"<XX>"`, `"XX`, `"XX; x=1`, `"X Y`, `"XX` and two spaces, `"XX" junk`, `XX junk; a=1`, `XX; boundary=YY`, `ñ`; `BOUNDARY=XX`; no `;` before it; `charset=utf-8;` before it. Names and file names: quoted and not, `ñ`, the byte F1 alone, `a:b`, `c d.cfg`, `"c.cfg` unclosed, `"a\\b"`, `"C:\dir\c.cfg"`, and a file name taken from `Content-Type`'s `name`.
- **Bare floats.** Before parsing, outside strings, `NaN`, `Infinity` and `-Infinity` become an object that only a float field reads, whose value is a list, so no text map takes it.
- **An unreadable password file** means that nobody knows the password, also for this simulator's own hash: the last one cannot be known. A pair that does not fit in a line is still found in this process when the file has none.
- **Cost:** the two loops of 3,000 pairs take about 35 to 40 s each on the uConsole, measured with a Python client.

**The contract.** C2 (`journal`), the keys that change:

```yaml
  file: >-
    JSON Lines, UTF-8, mode 0600; one line per entry, added at the end of FILE with one write. FILE
    is emptied once per start, when every address, port and interface of the command line is open
    and before the first entry. A simulator that cannot start leaves a FILE that existed as it was.
    IF another process empties FILE meanwhile, the next line goes at its start and `seq` goes on.
    One running simulator per FILE.
  order: >-
    `seq` counts every kind together, in the order of the lines. A line is in FILE before its client
    can see the outcome: before the answer's first byte, before the connection closes with no
    answer, before the reply to the datagram. So what a client sends after reading an answer comes
    later, and whoever has read an answer finds its line. The order of what two clients send at once
    is not defined.
  excludes: >-
    requests answered by control_api; a connection reset before its head is whole, also before its
    first byte (a line on standard error: "The request from {peer} failed: {error}"); one closed,
    not reset, before its first byte, or with a blank request line (no line on standard error)
  entries:
    http:
      answered: "bool; false when the connection closed with no answer: `cause` says why"
      status: "integer, or null when not answered"
      cause: >-
        null when answered; "restarting": the device restarts; "moved": the device no longer has
        the address or the port of `at`; "failed": the request could not be handled, where the
        Python's handler raises, and standard error has the message. The body is not read in the
        first two
      refused_head: >-
        a head answered with an error page is an answered entry, with the page's status, null cause,
        empty form and files, body_size 0 and body_sha256 null. It has what was read before the
        refusal, the rest empty: 400, 414 and 505 refuse the request line (method and path "", no
        query, no headers); 431 has no headers; 501 (a method other than GET and POST) has them all
    udp:
      answered: >-
        bool; false when discovery is off, the datagram is not a v1 query (01 00 ...), or its reply
        cannot be made (an impossible address in the configuration, over 65,507 bytes), and then
        standard error has the message. A reply that the system refuses to send stays true, with a
        line on standard error
```

C1, `--sim-passwords`: "…; of two pairs with one hash, the last counts". C3, `format`: "…; NaN, Infinity and -Infinity as Python's json writes them, both ways", and `errors`: "400 also for a session of the other airOS version".

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `tests/journal.rs`'s order tests with the fix taken away -- fail
- `tests/multipart.rs` with Python 3.12, 3.14 and 3.15 first on the `PATH` -- pass
- `rust-anything app replay .`, against the Rust binary -- 402 of 402
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, once, on the charger and alone -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- its CI run green

The implementer runs all but the last two. The battery, git (no commit, stash or push) and CI are the orchestrator's. Temporaries go under `/var/tmp/airos-tui-story13/`. On this machine, `cargo` builds only in debug, and one long run goes at a time. IF the code or the Python does not behave as this plan says, THEN stop at that point and report it instead of choosing another behavior.
