---
id: 6
type: story
title: "airos-tui-io asks an antenna's web as the Python does"
parent: epic-binary-and-discovery
covers: [E02-REQ-20, E02-REQ-21, E02-REQ-22, E02-REQ-23, E02-REQ-24, E02-REQ-25, E02-REQ-30, E02-REQ-32]
invariants: [INV-1, INV-3, INV-4, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, airos_tui/device/client.py]
after: [3, 5]
refined: true
hitl: false
risk: high
---

# airos-tui-io asks an antenna's web as the Python does

## Description

`airos-tui-io` finds out where an antenna's web answers, over HTTP or HTTPS, with the requests that the Python sends, and says so when its TLS is too old for this version. The active search (story 8) and every later epic send through it, so nothing else opens a connection to a web.

## Requirements

- **E02-REQ-20 — Same requests:** `airos-tui-io` shall send each request with the Python's headers, header order and `Host` (INV-1).
- **E02-REQ-20.1 — Port in `Host`:** `airos-tui-io` shall leave out of `Host` only the port that its caller names as the default (C8).
- **E02-REQ-20.2 — One connection a request:** `airos-tui-io` shall neither follow an antenna's redirect nor reuse a connection.
- **E02-REQ-20.3 — Its name:** `airos-tui-io` shall send the User-Agent that its caller gives it, and never read its own version.
- **E02-REQ-21 — End of a body:** `airos-tui-io` shall end a body at its `Content-Length`, at its last chunk or, with neither, where the stream ends.
- **E02-REQ-21.1 — A body cut short:** IF a body with no limit ends before its `Content-Length`, THEN `airos-tui-io` shall return `BadAnswer`.
- **E02-REQ-21.2 — With a limit:** WHERE the caller sets a body limit, `airos-tui-io` shall return a body cut short as it came.
- **E02-REQ-22 — Failures told apart:** IF a request fails, THEN `airos-tui-io` shall return the error of C8 that names the cause.
- **E02-REQ-22.1 — By type:** `airos-tui-io` shall tell a failed handshake by rustls's error type, never by its text (AD-39).
- **E02-REQ-23 — Any certificate:** `airos-tui-io` shall connect over TLS 1.2 and 1.3 to an antenna with any certificate, RSA 1024 included.
- **E02-REQ-24 — Old TLS:** IF an antenna's web answers only over a TLS that rustls does not support, THEN `AirOS::probe` shall return AD-39's first text.
- **E02-REQ-24.1 — With `https://` typed:** IF the address typed starts with `https://`, THEN `AirOS::probe` shall return that error with no request over HTTP.
- **E02-REQ-24.2 — The address it offers:** That text shall offer `http://` and the host, without the port that was typed.
- **E02-REQ-25 — The client:** `airos-tui-io` shall give the later epics the `AirOS` client of C9, with `new`, `raw`, `probe` and `base`.
- **E02-REQ-25.1 — A bad address:** IF the address is not valid, THEN `AirOS::new` shall return the Python's error and text.
- **E02-REQ-25.2 — Without the session:** WHERE `auth` is false, `raw` shall neither send the session's cookies and token nor keep the answer's.
- **E02-REQ-30 — Debug log:** WHILE debugging is on, `airos-tui-io` shall write to `debug.log` each request that it sends, with its answer or its error.
- **E02-REQ-32 — OpenSSL in the tests:** `tests/tls_front.py` shall end TLS with OpenSSL before a plain simulator, with the versions, ciphers and key that a test asks for.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.180 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-7` (no `unsafe`, clippy), `INV-9` (two languages).
- Must not change: what the units answer; the simulator, which gains no HTTPS (AD-42).
- Never: a unit's name that C15 does not list, used without adding it to C15 and `__all__` and gating that unit and its dependents again.
- Out: logging in and each page's requests (E03 to E08); the searches (stories 7 and 8); a strict TLS for Ubiquiti's servers (E08).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-20, E02-REQ-20.2, E02-REQ-20.3 | The same GET, and the same POST with a session, sent by the Python's `AirOS._raw` and by `raw` to one listener, which answers with a redirect | The same bytes, but for the version in User-Agent; one connection each | Live test |
| E02-REQ-20.1 | Port 8443 over HTTPS; port 443 with 80 as the default | `Host` with `:8443`; `Host` with `:443` | `cargo test` |
| E02-REQ-21, E02-REQ-21.1, E02-REQ-21.2 | Bodies whole, chunked, cut short, and ended by the connection with no `close_notify` | Whole; `BadAnswer` with no limit; as it came with one | `cargo test` |
| E02-REQ-22, E02-REQ-22.1 | In a namespace: a closed port, a listener that never answers, plain HTTP where TLS is expected, a TLS 1.0 web, an address with no route, a name that does not resolve, and `192.168..20` | `Refused`, `Timeout`, `NotTls`, `UnsupportedTls`, `Unreachable`, `Unresolved`, `InvalidAddress` | `cargo test` |
| E02-REQ-23, E02-REQ-32 | The front with RSA 2048, RSA 1024 and EC keys, with TLS 1.2 only and 1.3 only, before airOS 8 and 6 | Each one connects and reads the page | `cargo test` |
| E02-REQ-24, E02-REQ-24.1 | In a namespace, on ports 443 and 80: TLS 1.0 only, with HTTP closed, and with HTTP that only sends to it; then `https://` typed, with HTTP open | AD-39's first text in both languages; in the last case, no request reaches port 80 | `cargo test` |
| E02-REQ-24.2 | `127.0.0.180:8443`, with TLS 1.0 only | The text offers `http://127.0.0.180` | `cargo test` |
| E02-REQ-25 | In a namespace: HTTP only on port 80, HTTPS only on port 443, and an HTTP on port 80 that sends to its HTTPS on 8443, with 443 closed | The Python's scheme, port, `http_fallback` and notes | Live test |
| E02-REQ-25.1 | `http://[x`, `ftp://127.0.0.1`, `127.0.0.1:x`, an empty text | The Python's messages | Live test |
| E02-REQ-25.2 | A request with `auth` false to a server that gives a cookie | No `Cookie` sent, and the client's cookies unchanged | `cargo test` |
| E02-REQ-30 | A request that is answered and one that is refused, with debugging on | Two entries, the second with its error | `cargo test` |

Verify: `cargo test -p airos-tui-io` passes against the simulator over HTTP and behind OpenSSL, for airOS 8 and 6; an antenna with TLS 1.0 only gets the message of AD-39 in both languages.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-20 to E02-REQ-25, E02-REQ-30, E02-REQ-32), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Codebase grounding, AD-38, AD-39, AD-42
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections http_transport (C8), airos_client (C9)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-10, AD-13, AD-14

## Notes

- Extra check for this high-risk story: the journals that the Python's `AirOS.probe` and the Rust one leave in the same simulator are equal, on both airOS versions. No other story sees `AirOS`'s requests: `--discover` does not use it.
- With a port typed, the Python asks HTTPS and HTTP on that same port: the cases with two webs need ports 443 and 80, and so a namespace.
- Decision: 2026-12-17 — The maintainer approved fetching rustls 0.23.49 and the crates it needs from crates.io: the uConsole's offline cache had 0.23.46. Any other crate is asked for.
- rustls marked its `ring` provider as deprecated in 0.23.48: one `#[expect(deprecated)]`, in one function (AD-39).
- OpenSSL makes the front's certificates at each run, in the test's temporary folder: no key is committed (INV-4).
- From 2.3: device-client depends on core-config and core-i18n only, so airos-tui-io takes device-limits and core-debuglog itself for AirOS. client.py's USER_AGENT, FORM, SUPPORT_TIMEOUT and FW_UPLOAD_TIMEOUT were not ported in 2.3 and go with AirOS (USER_AGENT made by airos-tui from its version, AD-38).
- From 2.5: airos-tui-io has C8's names as error::Transport (BadAnswer, InvalidAddress, Unresolved and Other carry a text) inside Error::Io, Error::from_unit for a unit's Err, and debug::request(&Exchange), whose bodies are bytes and whose headers are ordered pairs: the HTTP client calls it for each exchange when debug::debugging().
