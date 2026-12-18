---
title: "airos-tui-io asks an antenna's web as the Python does"
type: feature
ticket: '6'
created: '2026-12-18'
status: done
baseline_revision: 'da8e98c688e5214abaf2f4062a48b428bce18a65'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-airos-tui-io-asks-an-antenna-s-web-as-the-python-does.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/client.py, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-20, E02-REQ-21, E02-REQ-22, E02-REQ-23, E02-REQ-24, E02-REQ-25, E02-REQ-30, E02-REQ-32, INV-1, INV-3, INV-4, INV-7, INV-9

**Problem:** The Rust program cannot ask an antenna's web anything. Every later epic, and the active search (2.8), sends through one client that must send the Python's requests and read its answers the same way, or an antenna sees another program (INV-1).

**Approach:** Add to `airos-tui-io` one request over TCP or TLS (C8), and on it the `AirOS` client with `new`, `raw`, `probe` and `base` (C9). Compare the bytes sent, the answers read and what `probe` finds with the Python's by live tests, behind an OpenSSL front that the tests start (`tests/tls_front.py`).

## Boundaries & Constraints

**Always:** INV-1 — the Python's bytes, header order and `Host`. INV-3 — 127.0.0.180 to 127.0.0.199, and a network namespace for every test that needs ports 443 and 80, a route or a name. INV-4 — certificates made at each run, in the test's folder; made-up sessions. INV-7 — `#![forbid(unsafe_code)]`, clippy clean. INV-9 — AD-39's first text with its Spanish.

**Never:** a second place that opens a connection to a web; following a redirect, reusing a connection or resuming a TLS session; a handshake told by its text (E02-REQ-22.1); `login`, `connect` or any page's request (E03 to E08); the searches and their sockets (2.7, 2.8); a TLS that checks certificates (E08); HTTPS in the simulator (AD-42); a unit changed; a crate from crates.io other than rustls 0.23.49 and what it needs; a push without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-18):**

- A response's head is read by a reader of our own, line by line as `http.client`, and not by `httparse`: with every tolerance on, it differed from the Python in eight of 48 answers. AD-14 and both Stack tables change.
- After `TLS error with {host}:` comes rustls's reason, not OpenSSL's, and a host that rustls takes for no name (`127.1`, `a-`) goes with no SNI. Both go in `docs/design.md`.
- A name that is not ASCII is turned into punycode by code of our own, with `ß` as `ss` and `ς` as `σ`: the Python's name for every Latin, Greek and Cyrillic letter that stays as it is there. Any other character (37 letters such as `ª`, `ŀ` and `ϐ`, a combining mark, another script) gives `Invalid address`, a known difference for `docs/design.md`. The `idna` crate was measured and left out: 30 crates, 197 KB, and not the Python's names either.

**Decided by the maintainer after the review (2026-12-18):**

- With `http://` typed, or a redirect to another port, `probe` sends only what the Python sends. If the HTTPS behind it has an old TLS, the first request that meets it gives AD-39's text, so E02-REQ-24 holds there one request after `probe`.
- Four more known differences, in `docs/design.md`: the limit of time counts for each write and not for the whole sending; the final dot of a name is left out of the SNI; the handshake's signature is not checked (AD-39); the number in the error of a body cut before a `Content-Length` past 64 bits.
- A `probe` that fails leaves the scheme and the port of the address, where the Python keeps the last ones tried; and an answer in the clear from the port of an unsupported TLS is AD-39's error. Both go in `docs/design.md`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-20, 20.2, 20.3 | requests | GET; POST with a form and a session; POST with no body; GET with a body and `auth` false; a header of the call that replaces one; IPv6, also with a zone; a listener that answers with a redirect | the Python's bytes but for the version; one connection each | `tests/airos.rs` (live) |
| E02-REQ-20.1 | `Host` | 8443 over HTTPS; 443 with 80 as the default | `:8443`; `:443` | `tests/http.rs` |
| E02-REQ-21 to 21.2 | bodies | by length, chunked (extensions, trailers, cut, bad size), to the end of the stream; 204, 304, 100 then 200; cut, with a limit and without; over TLS with no `close_notify` | the Python's body or error; as it came with a limit | `tests/http.rs` (live), `tests/tls.rs` |
| E02-REQ-22 | answers that are no HTTP, odd heads | the 48 answers of the Code Map | the Python's status, headers, body and error text | `tests/http.rs` (live) |
| E02-REQ-22, 22.1 | failures (namespace) | a closed port; silence; plain HTTP and SSH where TLS is expected; TLS 1.0; no route; no name; `192.168..20`, `192.168.1 .20` | `Refused`, `Timeout`, `NotTls`, `UnsupportedTls`, `Unreachable`, `Unresolved`, `InvalidAddress` | `tests/http.rs`, `tests/tls.rs` |
| E02-REQ-22 | names that are not ASCII | each Latin, Greek and Cyrillic letter inside a name; `ñandú`, `españa.local`, a combining mark, another script | the Python's `encode("idna")`, or `InvalidAddress` | `tests/http.rs` (live) |
| E02-REQ-23, 32 | certificates | RSA 2048 and 1024, EC; TLS 1.2 only, 1.3 only; airOS 8 and 6 behind the front | each page is read | `tests/tls.rs` |
| E02-REQ-24 to 24.2 | old TLS (namespace) | TLS 1.0 on 443 with HTTP closed, and with an HTTP that only sends there; `https://` typed with HTTP open; `127.0.0.180:8443` typed | AD-39's first text, in both languages; nothing reaches port 80; it offers `http://127.0.0.180` | `tests/airos.rs` |
| E02-REQ-25 | `probe` (namespace) | HTTP only; HTTPS only; an HTTP that sends to its HTTPS on 8443, and to a broken port; both closed; a port typed | the Python's scheme, port, `http_fallback`, notes and error | `tests/airos.rs` (live) |
| E02-REQ-25 | journals | `probe` by the Python and by the Rust, on airOS 8 and 6 | the same `http` entries | `tests/airos.rs` (live) |
| E02-REQ-25.1 | addresses | `http://[x`, `ftp://127.0.0.1`, `127.0.0.1:x`, empty, IPv6 without brackets, spaces around | the Python's host, port, scheme, `base`, or its error and text | `tests/airos.rs` (live) |
| E02-REQ-25.2 | no session | `auth` false, and a cookie in the answer; then cookies set, changed and deleted | no `Cookie` or `X-CSRF-ID`, the cookies unchanged; then the Python's cookies, in order | `tests/airos.rs` (live) |
| E02-REQ-30 | debug log | one request answered, one refused, debugging on | two entries with the Python's headers, the second with its error; no secret | `tests/airos.rs` |

</frozen-after-approval>

## Code Map

Measured on 2026-12-18 in `/var/tmp/airos-tui-story2-6/` (`wire.py`, `wire2.py`, `tls.py`, `probe/`: a help, not code to copy blindly), in network namespaces. **[run]**: run there; **[read]**: read.

- **What the Python sends** **[run]**: `METHOD path HTTP/1.1`, `Host`, `Accept-Encoding: identity`, `Content-Length` (a body, or any POST), then `hdrs`: `User-Agent`, `Accept: */*`, `Connection: close`, `Origin` and `Referer` (POST), `Cookie`, `X-CSRF-ID`, and the call's own, which replace in place.
  - `Host` drops an IPv6 zone (`[fe80::5]:8200`); `Origin` and `Referer` keep it.
  - Header values are Latin-1, both ways. An empty path is `/`.
- **How it reads a head** **[run, read: `http/client.py`]**: lines up to 65,536 bytes, at most 100 headers, ending at `\n` with or without `\r`, or where the stream ends.
  - The status line is `line.split(None, 2)`, must start with `HTTP/1.`, and has a status from 100 to 999. `HTTP/1.0`, `1.1`, `1.2` and no reason are fine; 100 is skipped, 103 is the answer.
  - Headers go through the email parser: a folded line stays in its value with its line end; a first folded line or an empty name is dropped; a line with no colon, or with a space before it, ends the headers. A value loses the white space before it.
- **How it ends a body** **[run]**: `chunked` (exactly, in any case) wins over a length; then the first `Content-Length` if it is `[0-9]+` once trimmed; else the end of the stream. 204, 304 and 1xx have none. A last chunk with no trailer is fine.
- **Its error texts** **[run, read: `client.py:262-281`]**:
  - `{host} cut the connection or answered badly ({error}).`, with `RemoteDisconnected('Remote end closed connection without response')`, `BadStatusLine('…')`, `UnknownProtocol('…')`, `IncompleteRead(2 bytes read, 8 more expected)`, `LineTooLong('…')` or `HTTPException('got more than 100 headers')`;
  - `{host} did not answer in time.`; `Could not connect to {host}:{port} ({strerror}).`; `TLS error with {host}: {reason}`; `Invalid address: {target!r}`.
  - A web that answers before it reads the whole body is `Connection reset by peer`, not its answer.
- **Python 3.12 and 3.10 against 3.15.3** **[run]**: two answers differ, `Content-Length: +2` and exactly 100 headers; 3.10 also keeps the zone in `Host`. CI runs the live tests on 3.12.
- **rustls 0.23.49 against OpenSSL** **[run]**, with a verifier that accepts all and lists SHA-1 schemes too:
  - it reads TLS 1.2 and 1.3 with RSA 2048, RSA 1024, RSA 1024 signed with SHA-1, EC and Ed25519;
  - TLS 1.0, 1.1, and 1.2 with RSA key exchange, CBC or DHE only: `AlertReceived(_)`. Plain HTTP and SSH: `InvalidMessage(InvalidContentType)`. Silence: `WouldBlock`. A close during the handshake: `UnexpectedEof` with no rustls error inside;
  - with no `close_notify`, every byte arrives and then `UnexpectedEof`.
- **Names that are not ASCII** **[run]**: the Python uses `host.encode("idna")` (IDNA 2003) to resolve and in `Host`, on the lower-cased name. Plain punycode gives the same in 1,045 of the 1,082 Latin (to U+024F, and U+1E00 to 1EFF), Greek and Cyrillic (to U+052F) letters. `getaddrinfo` takes no such name by itself.
  - A header whose text is not Latin-1, such as the `Origin` of a Greek name, is `Invalid address` in the Python too.
- **`std`** **[run]**: `to_socket_addrs` takes zones and short forms (`127.1`) as the Python; its errors have no code, so they are `Unresolved` once the name passed the Python's own checks; an errno's text has ` (os error N)` after it.
  - `ServerName::try_from` refuses `127.1`, `a-` and zones.
- **To reuse** **[read]**: `device-client`'s `client::bracket_ipv6`, `url::{urlsplit, SplitResult::{hostname, port}}`; `core-i18n`'s `tr`, `install` and `repr`; `airos-tui-io`'s `Error`, `Transport`, `debug::{debugging, request}`; `airos-tui-sim`'s `make_server`, `spawn` and `Make.journal`, a dev-dependency; `tests/announce.rs:74` for a test run again inside `unshare -rn`.
- **The catalog** **[read: `rust/airos-tui/tests/catalog.rs:473`]**: only `airos-tui` and `airos-tui-sim` may name its crate, so a test of Spanish reads `es.json` at run time.
- **CI** **[read: `tests.yml:170`]**: the `rust` job allows namespaces before `cargo test`. That its OpenSSL serves TLS 1.0 at `@SECLEVEL=0` is `unverified`.

## Tasks & Acceptance

**Execution:**
- [x] `tests/tls_front.py` (new) -- ends TLS with `ssl` before an address, with the versions, ciphers and key asked for, with or without `close_notify`; the certificate by `openssl`, in the folder given; it says when it listens -- E02-REQ-32
- [x] `rust/crates/airos-tui-io/src/{http,tls,airos}.rs`, `src/error.rs`, `Cargo.toml`, `rust/Cargo.lock` -- C8's request, the TLS toward an antenna, C9's client -- E02-REQ-20 to 25, 30
- [x] `rust/crates/airos-tui-io/tests/{http,tls,airos}.rs`, `tests/common/` -- the matrix's rows
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- AD-39's first text -- INV-9
- [x] `docs/design.md` (the decisions above); AD-14 and the Stack of `arch-spine-rust-port.md`, and the Stack of `arch-epic-binary-and-discovery.md` (no `httparse`)
- [x] (orchestrator) the local checks below

**Acceptance Criteria:**
- INV-1: The journals that both programs' `probe` leave in the same simulator shall be equal, on airOS 8 and 6.
- E02-REQ-20.2: No code of `airos-tui-io` but `http` shall open a connection.
- E02-REQ-32: No key or certificate shall be in the repository.

## Implementation Notes

- **Implementer (2026-12-18):** `http`, `tls`, `airos` and `idna` (a module of its own, which this plan does not list); `error.rs` needed no change. 34 tests on Python 3.15.3 and 3.12.16; 19 planted faults, all seen.
  - The Latin letters go up to U+02AF, with `ⱥ` and `ⱦ`: the lower case of letters such as `Ɓ` is there.
  - `HTTP/0.9` is taken, and a 204 or a 304 with `chunked` reads its chunks: the Python does, and the Code Map did not say so.
  - A header of the call replaces one of the same name in any case, as C8 says. The Python would send both; no caller has such a one.
- **Implementer, the review's patches (2026-12-18):** 24 tests in the three suites on 3.15.3, and the live ones on 3.12.3's library too. Six answers are compared only on exactly 3.15.3. Ten planted faults, all seen. The retry of `flush` after a signal has no test of its own.
- **Orchestrator (2026-12-18, with the charger):** on the final code, fmt; clippy of the workspace; `cargo test --workspace --locked`, 186 tests in 31 binaries (it was 162 in 28); the crate's 42 tests on CPython v3.12.3's library, CI's; `test_layers.py` and `test_i18n.py`; the `grep`s (`http.rs` alone connects, no key in the repository) and `cargo tree` (no tokio, aws-lc, webpki-roots, httparse or idna). Before the patches, with the new `es.json`: `capture.py --check`, 103 cases and 24 defaults; `compare_sims.py`, 13,009 requests to 200 devices, no difference, the digest of always; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2419 OK, 0 FAIL, 6 skipped. The simulator's binary is the same one after them, so those three were not run again. The real Data folder kept its files, modes, sizes and times.
- Commit `ea6207f`, pushed to `rust-port` with the maintainer's yes (with `da8e98c`). CI run 50394876345, green in its five jobs at the first try: in `rust`, on both architectures, the crate's tests on the runner's Python 3.12.3, TLS 1.0 and 1.1 behind its OpenSSL too; `suites-rust-sim` 2350 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

Four lenses: quick (Q), adversarial (A), edge cases (E), verification gaps (G); and the orchestrator's reading (O). 33 findings and one of O, in 23 rows: 0 high, 8 medium, 14 low, 1 rejected; 0 false, 0 maybe-false. Two rows were the maintainer's to settle, without reverting the code.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| O1, E2 | A typed port with an old TLS that answers 400 in the clear is taken for an HTTP web, with `http_fallback` | medium | read: `detect_scheme` looks at `unsupported` only when there is a Location | patch, test |
| A1, E1 | `http://` typed and a redirect to an old TLS: `probe` is `Ok`, and then rustls's raw text | medium | read; AD-39's own text sends the user to that address | intent_gap, settled: AD-39's text at the first request that meets it; patch, test |
| A2, E3, Q3 | A failed `probe` leaves its last scheme: a second one asks HTTP alone | medium | read: `self.scheme` is set before it asks. The Python does it too, and `cli.py:475` makes a new client | patch, test |
| A3 | `Answer` derives `Debug` with the session in it, and a panic's message goes to `last-error.txt` | medium | read: INV-4; `panic.rs` writes the payload | patch |
| Q1 | "101 trailers" fails on CI's Python 3.12.3 | medium | read: its `http/client.py` has no limit; the local 3.12.16 has it | patch; the tests run against 3.12.3's library |
| Q2 | "two lengths" changes in the next 3.15 and in Ubuntu's patched 3.12 | low | read: the 3.15 branch raises `HTTPException` | patch: such cases only on exactly 3.15.3 |
| A4, Q5 | A connection given can be used twice, and outlives the request | low | read: `request` borrows it | patch: the request is taken by value |
| A5, A6, E4, E7 | The method is any text: a line end reaches the wire, and HEAD would wait for a body | low | read; C8 has GET and POST, and no caller gives another | patch: an enum |
| E7 | "Which error comes first" is not `http.client`'s with a bad host and a bad header | low | true, and both are refused | patch: the comment |
| A7 | `tls: true` does not say that it checks no certificate | low | true | patch: the comment |
| E6 | A signal during a TLS flush is an error | low | read: rustls's `flush` may give `Interrupted`, and a socket with a timeout is not restarted | patch |
| A8 | The limit of time counts for each write | low | true: the Python's `sendall` has one for all | intent_gap, settled: accepted |
| A9, E8, Q4 | `docs/design.md` lists some of the hosts whose SNI differs | low | read: rustls's `trim_hostname_trailing_dot_for_sni`; its names | intent_gap, settled: accepted; patch |
| A10 | The signature of the handshake is not checked, and no list says so | low | true: OpenSSL checks it with `CERT_NONE`; AD-39 decided it | intent_gap, settled: accepted; patch |
| Q6 | The number of a cut body's error with a length past 64 bits | low | true: only a text | intent_gap, settled: accepted; patch |
| G5 | Every web of the tests closes: waiting for the end of the stream would pass | medium | read: `Web::start` | patch: tests |
| G4, A11 | No body goes through TLS | medium | read: every POST of the tests is over HTTP | patch: tests |
| G1, A11 | `PeerIncompatible`, TLS 1.1 and DHE are never tried | medium | read; the probes gave alerts only | patch: tests |
| G2, G6, A11 | The timeouts are never told apart, nor a stop in the middle of a body | low | read | patch: tests |
| G3 | The name in punycode is never looked at in `Host` or in the SNI | low | read | patch: tests |
| A12 | C8 says that the transport logs, and knows no `Failure` | low | read: `contract.yaml` | patch |
| A13 | No notes, unticked tasks, and a step of CI that names one crate | low | true | patch |
| E5 | A `Call.timeout` of zero is an error, the Python's default | low | true; no caller gives one, and it fails loudly | rejected |

## Design Notes

- **`http::request(&Request) -> Result<Answer, Failure>`**. `Request` has C8's fields, `stream` among them. `Failure` is C8's `Transport` and the reason's text, from which each caller makes its message: the Python's `AirOS` and its active search word them differently.
- **Who logs:** `AirOS::raw` writes each exchange to `debug.log`, as `_raw` does, with its own headers only (no `Host`) and its own error text. The active search will do the same (2.8). `http` does not log.
- **`raw(&self, …)`**: the cookies and the token are behind a small lock, held only to read or to store them, because the Python's pings call `_raw` from another thread without the client's lock (C9).
- **Nothing unsafe leaves:** a path with a control character or a space, or a header with a line end, is refused before connecting, with the Python's text where it has one.
- **`probe`** keeps the Python's order and AD-39's rule: an unsupported TLS is remembered, and is the error if HTTP fails or only sends to that same HTTPS. An HTTP that answers by itself is `http_fallback`, and one that sends to another port is followed as the Python does.
- **TLS:** one `ClientConfig`, made once, with no session resumption, as a Python context keeps none. A name that rustls refuses goes with no SNI.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `cargo test -p airos-tui-io --locked` with a `python3` that is 3.12 -- pass
- `cargo tree -p airos-tui-io -e normal` -- no tokio, aws-lc or webpki-roots
- `grep -rln 'TcpStream::connect' rust/crates/airos-tui-io/src/` -- `http.rs` alone; `git ls-files | grep -E '\.(pem|key|crt)$'` -- nothing new
- `capture.py --check`, `compare_sims.py`, `python3 tests/test_layers.py`, `python3 tests/test_i18n.py` -- pass
- `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It runs no battery, `compare_sims.py` or workspace test. It may run the crate's fmt, clippy and tests, one command at a time, while `/sys/class/power_supply/axp22x-ac/online` is 1; with 0 it stops and reports. IF something does not behave as this plan says, THEN stop at that point and report it.
