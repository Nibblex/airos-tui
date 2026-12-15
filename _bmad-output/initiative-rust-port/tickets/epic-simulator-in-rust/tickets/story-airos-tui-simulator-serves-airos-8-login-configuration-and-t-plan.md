---
title: 'airos-tui-simulator serves airOS 8 login, configuration and test mode'
type: feature
ticket: '6'
created: '2026-12-14'
status: done
baseline_revision: '1dfd8eddf06dbeba794963f3fa0136a944931990'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/server.py, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/cli.py, airos_simulator/i18n.py, airos_simulator/data.py, airos_simulator/cfgfile.py, tests/_common.py, tests/e2e/e2e.py, rust/RULES.md, rust/Cargo.toml]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-27, E01-REQ-28, E01-REQ-29, E01-REQ-30, E01-REQ-31, E01-REQ-37, E01-REQ-38, E01-REQ-49, INV-1, INV-2, INV-3, INV-4, INV-7, INV-9

**Problem:** There is no Rust simulator: no `airos-tui-sim` crate, no `airos-tui-simulator` binary, no journal, and the e2e scenarios can only start the Python simulator (AD-19, AD-22, AD-29, C1, C2, C4).

**Approach:** Create `rust/crates/airos-tui-sim` (native: command line with lexopt in argparse's layout, HTTP server, device state, airOS 8's eleven paths with the session checks, C2 journal, jiff local time) over `core-i18n` and the three `sim-*` units; build `airos-tui-simulator` from the `airos-tui` package behind a default `simulator` feature; add `SIM_CMD` to `tests/_common.py` and have the e2e scenarios start it.

## Boundaries & Constraints

**Always:** INV-1 — the simulator answers as the Python one does, so journals compare what airos-tui sends. INV-2 — `core-i18n`'s gate passes again after this story adds catalog entries. INV-3 — listeners only on 127.0.0.0/8; Rust tests that start the simulator use 127.0.0.160 to 127.0.0.199. INV-4 — the journal file is created with mode 0600 and lives only in a test's temporary folder. INV-7 — `#![forbid(unsafe_code)]` in each crate root, `[lints] workspace = true`, `cargo clippy --workspace --all-targets -- -D warnings` passes. INV-9 — every help, error and banner text goes through `core-i18n`'s `tr` and exists in its `es.json`. The device's behavior, the answers' status, headers and bodies, and the order of checks follow the Python simulator; `json.dumps`, `int()`, `str()` and whitespace through `sim-data`'s `py` helpers; system.cfg through `sim-cfgfile`'s `cfg::parse`, `cfg_text` and `sim_hash`. Debug builds while iterating; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story6/`, deleted at the end.

**Never:** change the Python simulator or the e2e scenarios' steps (only how they start the simulator); change any unit but `core-i18n`'s `es.json` (and its recording only if its `runtime` check demands it); serve airOS 8's other paths (stories 1.7 and 1.8, which answer them as unknown paths today), airOS 6 (1.9), discovery and announcements (1.10), `--seed` (1.11), the control API and the shim (1.12) — their flags are accepted and checked now; HTTPS; `enable` or `shadow`; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

**Decided at the checkpoint (2026-12-14):** `lexopt 0.3.2` may be fetched from crates.io (not in the offline cache). The story's extra check compares the two simulators' `-v` request lines of the network scenario (method, path, status, in order), since the Python simulator writes no journal.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-29, 29.1 | bad command line | `--airos 7`, `--port x`, `--mode foo`, `--foo`, `--a`, `--port`; `--lang en` and `--lang es`; `COLUMNS=80` | exit 2; stderr equal to Python 3.15's `airos-tui-simulator` (usage lines, `airos-tui-simulator: error: …`) | — |
| E01-REQ-29.2 | help | `--help`, `--lang es --help`, `COLUMNS=80` | exit 0; stdout equal to Python 3.15's | — |
| E01-REQ-29.3 | loopback only | `--mgmt-ip 10.0.0.1` | exit 2, `… error: --mgmt-ip must be within 127.0.0.0/8` (`debe estar en 127.0.0.0/8`) | — |
| E01-REQ-30.2 | other method | `PUT /` | `HTTP/1.0 501 Unsupported method ('PUT')`, `http.server`'s page; lock not taken | — |
| E01-REQ-31.1 | no session | `GET /status.cgi`, `GET /nothing` | 403 `{"error": "unauthorized"}` | — |
| E01-REQ-30.5, 31.2 | session | `GET /nothing`, `GET /writecfg.cgi`, `POST /reboot.cgi` without `reboot=yes` | 404 `not found` | — |
| E01-REQ-30.4, 37.3 | restarting | a request during `--restart` | closed, nothing sent, body unread; journal `answered: false`, `status: null`, `body_size` = declared length or null | — |
| E01-REQ-31.3, 31.4 | test mode | `writecfg` with `testmode=yes`, no `apply` within `--test-time` | unanswered for `--restart` s, then `getcfg` gives the saved configuration | — |
| E01-REQ-31.6, 30.9 | moved address | apply management IP 127.0.0.165, then 192.0.2.5 | answers at 127.0.0.165 (old listener silent); no listener at 192.0.2.5 | — |
| E01-REQ-37, 38 | journal | an existing `FILE`; `--journal FILE` and three requests | truncated; 3 lines, `seq` 1–3, each readable at once; mode 600 | — |
| E01-REQ-49.3 | no binary | `AIROS_SIM=rust`, `AIROS_SIM_BIN` missing | the run stops with a message naming `AIROS_SIM_BIN` | — |

</frozen-after-approval>

## Code Map

- **Workspace.** `rust/Cargo.toml` (members `airos-tui`, `crates/*`; lints: forbid `unsafe_code`, deny `unwrap_used`/`expect_used`/`panic`/`todo`/`unimplemented`; `clippy.toml` allows them in tests); `rust/airos-tui/Cargo.toml` (lib only, `serde_json` dev-dependency for `tests/catalog.rs`). New member `rust/crates/airos-tui-sim/` (remove `crates/.gitkeep`). The units sit outside the workspace: path dependencies `../../units/<unit>` with `default-features = false` (AD-3; PyO3 stays out of the binary's linking). `rust/airos-tui/tests/catalog.rs` checks every literal passed to `tr(`/`n_(` against `core-i18n`'s `es.json`.
- **Crates in the offline cache:** `jiff 1.1.1` (AD-31: system zone, no bundled database), `httparse 1.10.1`, `indexmap 2.15.0`, `serde_json 1.0.157`, `sha2 0.11.3`. **Not cached: `lexopt 0.3.2` (AD-16)** — fetched from crates.io with the maintainer's yes at this checkpoint.
- **Python reference** (read it; reproduce it):
  - `server.py:21-94` `Handler`: `server_version = "lighttpd"`; HTTP/1.0, one request per connection; only GET and POST reach `_handle` — any other method gets `send_error(501, "Unsupported method ('X')")`: status line with that reason, headers `Server`, `Date`, `Connection: close`, `Content-Type: text/html;charset=utf-8`, `Content-Length`, body `http.server.DEFAULT_ERROR_MESSAGE` of Python 3.15.3 with `explain` "Server does not support this operation"; `-v` logs `[sim] code 501, message Unsupported method ('PUT')` then the request line. `_handle` (`:69-84`): lock (whole request) → `tick()` → `now < down_until` or (`follow` and the listener's `(ip, port)` not in `endpoints()`) → close silently, body unread, nothing logged → `urlsplit` path (not percent-decoded), `parse_qsl(keep_blank_values=True)` query (last duplicate wins) → POST only: body by `Content-Length`; `multipart/form-data` (case-sensitive prefix) split into form and files, any other non-empty body as a query string whatever its `Content-Type` → `SimpleCookie` `AIROS_68D79A98FBFF` → `_v8`. `_send` (`:36-47`): `HTTP/1.0 <code> <phrase>`, `Server`, `Date` (RFC 1123 GMT), `Content-Type` (forced `application/json` for dict/list bodies), `Content-Length`, extra headers in order. `log_message`: `[sim] "<request line>" <code> -` to stderr per answer. An exception in a handler: traceback to stderr, connection closed with no answer. `_reboot` (`:87-94`). `Cluster`/`make_server` (`:98-121`, `:168-220`): primary listener `(mgmt_ip or bind, port)`; with `mgmt_ip` or `web_follow` a cluster whose `ensure(ip, port)` adds a listener per new `127.*` address (others ignored), never closes one; `make_server` sets `wizard`, `setup_pending`, `factory_password`, `emerg_reason`, `flash_delay`, the firmware fields, `at`, and with `web_follow` `httpd.port` in the three configs.
  - `cli.py`: language set from the first exact `--lang X`/`--lang=X` before the parser is built (so argparse's texts translate: `usage: `, `options`, `show this help message and exit`, `invalid choice: …`, `invalid %(type)s value: %(value)r`, `unrecognized arguments: %s`, `expected one argument`, `argument %(argument_name)s: %(message)s` are msgids in `es.json`; `%(prog)s: error: %(message)s`, `ambiguous option: …`, `ignored explicit argument %r` stay English); the flags table, metavars (`PORT`, `USER`, `PASSWORD`, `SEC`, `127.0.0.X` literal, `IFACE`, `CODE`, `VERSION`) and help msgids at `:38-93`; checks in order at `:95-118` (`--mgmt-ip` prefix `127.`; `--fw-update` airOS 8 only and `fw_update_arg` at `:23-32`); `--advanced` adds `gui.network.advanced.status=enabled` to the three configs; banner at `:123-133` (host `mgmt_ip or 127.0.0.1`, port as given; `--fw-update` lines; router's PPPoE line). argparse's prog is `airos-tui-simulator` (console script); width `COLUMNS − 2`, else 78; `allow_abbrev` (unique prefixes; `--x=v` form).
  - `device.py`: `__init__` (`:31-109`; templates through `parse_cfg`, `sim_hash`, `STATION[8]`, `mgmt_ip` → `netconf.<lan|mlan>.ip` and router DHCP range); `tick` (`:483-490`), `soft_restart` (`:492-497`), `login_name` (`:382-384`), `reachable_ips`/`endpoints`/`iface_ip`/`_dhcp_on`/`_mgmt_blocked`/`_vlan_ports`/`_on_its_vlan` (`:499-568`), `status()` (`:841-888`) and what it calls (`_firewall` `:740`, `_services` `:730`, `airview_state` `:707`, `_dhcpd_entries` `:689`, `_polling` `:749`, `effective_power` `:821`, `v8_stations` `:258`, `radio_up` `:250`, `interfaces` `:763`, `pppoe_state` `:118`). Wall clock: `time.time()`, `time.strftime("%Y-%m-%d %H:%M:%S")` now and for `localtime(boot + 5)`.
  - `web8.py:15-129`, `:346-397`, `:398-439`: `V8_OPEN` (`/poll.cgi`, `/`, `/api/info/public`, `/api/auth` POST only, `/changelog.md`), session check (`sessions.get(sid)` and `X-CSRF-ID == csrf`, else 403 `{"error": "unauthorized"}`), `V8_ANY`, non-POST → 404 `not found`, `V8_POST` with `V8_ONLY_IF` (`reboot=yes`), else 404. The eleven handlers: `/` (200 `<html>airOS 8 (simulated)</html>`), `/poll.cgi` (200, empty), `/api/info/public` (`:58-74`), `/api/auth` (`:76-95`), `/status.cgi` (`:106`), `/getcfg.cgi` (`:114-117`, `system` with password keys masked as `-`, header `X-Cfg-Modified`), `/test_mode.cgi` (`:125-129`), `/writecfg.cgi` (`:346-362`), `/apply.cgi` (`:364-370`), `/discard.cgi` (`:372-385`), `/reboot.cgi` (`:387-389`). `PASSWORD_RE` (`data.py:16`, `\d` = Unicode digits, `re.match`) is ported here, natively.
  - `i18n.py`: `tr` over airos-tui's `es.json`; `detect_language` (explicit, `AIROS_LANG`, `LC_ALL`, `LC_MESSAGES`, `LANG`; first non-empty decides) = `core-i18n`'s `catalog::detect_language`.
- **Tests.** `tests/_common.py:23` defines `SIM` (the Python script); scenarios start `[sys.executable, SIM, …]` (`tests/e2e/e2e.py`), `ready()` (`:87-102`) reads `--port`/`--mgmt-ip` from `sim.args` and slices `args[2:]` in its error; stop with `terminate()`. `python3 tests/e2e/e2e.py NAME…` runs chosen scenarios. Every airOS 8 TUI start also requests `GET /api/warnings` and `POST /api/fw/update-check`, both tolerant of a 404 with a session. Scenarios within this story's paths: v8, power, network, access, system, advnet, wireless, date, vlan, signals (graphs too if `status()`'s counters are whole).

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-sim/Cargo.toml`, `rust/Cargo.lock` -- the crate, `[lints] workspace = true`; dependencies above; fetch `lexopt` once, lock -- E01-REQ-27.1, 28.1
- [x] `rust/crates/airos-tui-sim/src/cli.rs` (+ `argparse.rs`) -- C1's flags (all but `--seed`) with lexopt: types, defaults, choices, unique-prefix abbreviations, `--x=v`; argparse's usage/help/error layout and texts from the catalog; checks in cli.py's order; exit 2 / exit 0; banner; build the device and listeners; serve until killed (SIGTERM ends it) -- E01-REQ-28, 28.1, 28.2, 29, 29.1–29.3
- [x] `src/http.rs` -- request head with httparse; `urlsplit`, `parse_qsl`, `SimpleCookie`, multipart and query-string bodies; answers as `_send` and `send_error` write them -- E01-REQ-30.1, 30.6, 30.10, 30.12
- [x] `src/server.rs` -- listeners (one per address and port, 127.* only, never closed), a thread per connection, the device under one mutex for the whole request, the order of checks, `-v` lines -- E01-REQ-30.2–30.5, 30.8, 30.9, 30.11
- [x] `src/device.rs` -- `Device` with this story's fields and methods, `status()` whole, `soft_restart` opening listeners through a callback -- E01-REQ-31.3–31.7
- [x] `src/web8.rs` -- the dispatcher and the eleven handlers; `/api/warnings` and every other airOS 8 path fall to the unknown-path rule -- E01-REQ-31, 31.1, 31.2
- [x] `src/journal.rs` -- C2's `http` entry, file truncated at start with mode 0600, `seq` under its own mutex, flushed per line -- E01-REQ-37, 37.1–37.4, 38
- [x] `rust/airos-tui/Cargo.toml`, `src/bin/airos-tui-simulator.rs` -- feature `simulator` (default) with the optional dependency; `[[bin]]` with `required-features = ["simulator"]` -- E01-REQ-27
- [x] `rust/units/core-i18n/locales/es.json` -- Spanish for each new Rust-only msgid (`--journal`, `--control`, `--bind`, `--sim-passwords` help, and any other); then `gate` on `core-i18n` -- E01-REQ-28.4
- [x] `rust/crates/airos-tui-sim/tests/` -- the matrix's rows in-process on 127.0.0.160–199; command-line and help texts against golden files captured from Python 3.15.3's `airos-tui-simulator` with `COLUMNS=80` (CI runs Python 3.12, whose argparse words choices differently) -- all matrix rows
- [x] `tests/_common.py`, `tests/e2e/e2e.py` -- `SIM_CMD` (C4: `[sys.executable, SIM]`, or `[AIROS_SIM_BIN]` when `AIROS_SIM=rust`, default `rust/target/debug/airos-tui-simulator`, a missing binary stops the run naming `AIROS_SIM_BIN`); every scenario starts `[*SIM_CMD, …]`; `ready()` slices `len(SIM_CMD)` -- E01-REQ-49, 49.1–49.3
- [x] local checks below; git, the full battery and CI are the orchestrator's (no commit, push or remote write by the implementer) -- E01-REQ-27.2

**Acceptance Criteria:**
- E01-REQ-27: WHEN `cargo build -p airos-tui --no-default-features --bin airos-tui-simulator` runs, Cargo shall refuse, naming feature `simulator`.
- E01-REQ-27.1: `cargo tree -p airos-tui-sim --depth 1` shall list only `core-i18n`, the three `sim-*` units and external crates, `lexopt` among them.
- E01-REQ-28.2, 28.3: WHEN both simulators start with `--mode router -v --lang es` and get one request, they shall print the same banner lines and one `[sim]` line each.
- E01-REQ-31.7: WHEN both run with `TZ=America/Argentina/Buenos_Aires`, `/status.cgi`'s `host.time` shall agree to the second.
- E01-REQ-31: WHEN `AIROS_SIM=rust` runs the scenarios v8, power, network, access, system, advnet, wireless, date, vlan and signals, each shall pass.
- E01-REQ-49.1: WHEN `AIROS_SIM` is unset, the full battery shall pass as before.

## Implementation Notes

Implemented 2026-12-14 by a subagent, on top of `1dfd8ed`. What deviates from the plan, or decides what it left open:

- **No httparse (deviation from the Code Map and the `http.rs` task).** The request head is parsed natively in `http.rs`, mirroring `parse_request`, `http.client`'s header lines and `email`'s compat32 parsing. httparse rejects request lines that `http.server` accepts or answers with its own errors (HTTP/0.9, extra words, `HTTP/2.0` → 505, `HTTP/1` → 400), and it trims a header value's trailing whitespace, which `X-CSRF-ID`'s comparison sees in Python. httparse is therefore not a dependency.
- **lexopt reads the process's arguments** (`Parser::from_env`, `bin_name` as argparse's `prog`, `raw_args`); argparse's own algorithm (O/A classification, unique prefixes, `--x=v`, short clusters, nargs, error order, `difflib` suggestions, `HelpFormatter`/`textwrap` layout) lives in `argparse.rs`, because lexopt's tokenization (`-5`, `-vx`, values that start with `-`, args with spaces) differs from argparse's where the goldens look.
- **argparse's English-only messages** (`%(heading)s:`, `%(prog)s: error: %(message)s\n`, `ambiguous option: …`, `ignored explicit argument %r`, and 3.15's `invalid choice: …, maybe you meant …?`) go through `tr` and have an entry in the Rust `es.json` whose value is the English msgid itself: they exist in the catalog (INV-9, the catalog test) and stay English, as Python prints them.
- **Rust-only flags** come after `--lang`, in C1's order: `--journal FILE`, `--control`, `--bind 127.0.0.X`, `--sim-passwords FILE` (help texts and `FILE` metavar in the Rust `es.json`). `--bind` is checked like `--mgmt-ip` (`--bind must be within 127.0.0.0/8`, exit 2). `--control` and `--sim-passwords` are accepted and inert until 1.12; `--discovery` and `--announce` inert until 1.10 (the Rust binary does not fail on `--announce` without root, as Python does); `--first-setup`/`--factory-password` set nothing until 1.7 (`wizard` is set as Python sets it).
- **airOS 6 is refused** after `cli.py`'s own checks: `--airos 6: this simulator does not serve airOS 6 yet` (exit 2), until 1.9.
- **Goldens**: `tests/golden/capture.py` runs the real `airos_simulator.cli.main` per case (Python 3.15.3, prog `airos-tui-simulator`, pipes, only the case's environment) with the four Rust-only flags added to the parser after `--lang` (texts from the Rust catalog); 93 cases (help, errors, abbreviations, clusters, languages from `--lang` and the environment, `COLUMNS` 0/10/40/60/80/120/unset/invalid). `tests/cli.rs` replays them in one test (the language is process-wide), then the Rust-only checks.
- **Terminal width**: `COLUMNS` (when a positive int), else 80, minus 2; the terminal itself is never queried (`ioctl` would need `unsafe`). Python queries a terminal when `COLUMNS` is unset and stdout is one.
- **Signals**: SIGTERM ends the process (default action); SIGINT too, with the signal's status, where Python exits 0 on `KeyboardInterrupt` (no handler without `unsafe` or a new crate).
- **Python exceptions in a handler** (bad `int()`/`float()` of a config value, a `CookieError`, a listener that cannot open): `The request from {peer} failed: {error}` on stderr (translated), the connection closed with no answer, the journal entry `answered: false`, `status: null`.
- **Listeners**: the address is read as `inet_aton` reads numeric hosts (`127.1` included) and never looked up; anything outside 127.0.0.0/8 is refused (INV-3). A port outside 0..65535 fails as Python's `bind` (`bind(): port must be 0-65535.`; at start, `Cannot listen at {address}: {error}`, exit 1).
- **Journal**: written under the journal's lock after the answer is composed and before it is written to the socket (so a client that has its answer can read the line); unanswered requests have empty `form`/`files`, `body_size` = declared `Content-Length` (or bytes read, when an exception came after reading), `body_sha256` null unless read. JSON written with `sim-data`'s `dumps` and compact separators.
- **Known edges not reproduced**: multipart transfer encodings (base64, quoted-printable), RFC 2231 parameters and nested multiparts are taken raw; non-UTF-8 arguments are read lossily (Python surrogate-escapes them); `urlsplit`'s NFKC netloc check is not ported.
- **Python float()** (`pyfloat.rs`) and big ints (`device::Int`, `argparse::PyInt`) are native: `sim-data` lacks `float()`, and an int past `i64` (`ccode`, `frequency`, `ff_frame_dur`, `--airos 999…`) is written as Python writes it.

**Verification (2026-12-14):**

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (catalog test, 15 unit tests, 93 goldens + Rust-only checks, 6 matrix tests): pass.
- `cargo build -p airos-tui --locked` builds `rust/target/debug/airos-tui-simulator` (no `libpython`, no `Py*` undefined symbols); `--no-default-features --bin airos-tui-simulator` is refused naming `simulator`; `cargo tree -p airos-tui-sim --depth 1` lists the four units and jiff, indexmap, lexopt, serde_json, sha2.
- `XDG_DATA_HOME=/var/tmp/airos-tui-story6/xdg rust-anything gate rust/units/core-i18n`: `Gate passed.` (247/247; result in `rust/audit.jsonl`).
- Comparison script against the Python simulator: banner and `[sim]` line with `--mode router -v --lang es` equal; `host.time` with `TZ=America/Argentina/Buenos_Aires` equal to the second (and `TZ=Asia/Tokyo` honored); 26 answers of a fixed request sequence (login, status, getcfg, writecfg in test mode, restart, apply, discard, reboot, errors, 501) equal but for the clock's values, `Date`, `Server` and the tokens.
- Differential random testing of `http.rs` (cookie, `parse_qsl`, `urlsplit`, headers, request lines, bodies) and `textwrap.wrap` against Python 3.15: 20,000 cases over 5 seeds, all equal after fixing tab expansion and bracketed netlocs.
- `AIROS_SIM=rust python3 tests/e2e/e2e.py v8 power network access system advnet wireless date vlan signals graphs`: every scenario passes, graphs included.
- Extra check, the network scenario with `-v` under both simulators: the same 24 requests in the same order; two statuses differ, both explained: `GET /api/warnings` and `GET /cfg.cgi` (stories 1.7/1.8's paths) answer 404 with a session in Rust, 200 in Python. The Rust journal's 24 lines match its `-v` lines.
- `python3 -u tests/run.py --e2e` with `AIROS_SIM` unset, tree untouched: 2257 OK, 0 FAIL in 395 s (the emu suites ran, none skipped). Temporaries in `/var/tmp/airos-tui-story6/` deleted afterwards.
- `AIROS_SIM=rust AIROS_SIM_BIN=/nonexistent python3 tests/e2e/e2e.py v8`: stops with `AIROS_SIM=rust: no simulator binary at /nonexistent: build it (cargo build -p airos-tui, in rust/) or point AIROS_SIM_BIN at it`.

**After review (2026-12-14):**

- Correction: ints past `i64` are not all written as Python writes them. `ccode`, `frequency`, `center1_freq`, `chanbw`, `flex_mode` and `ff_frame_dur` are; but `Int::saturated`, `int_of_float` and `effective_power` saturate (a `--test-time` of 10^20 gives `time_left` 2^63−1 where Python gives the exact int). The maintainer accepted this as a known difference (option c).
- With `AIROS_SIM=rust`, every e2e scenario that applies changes takes airos-tui's fallback branch of `_safety_backup` (`airos_tui/screens/apply.py:289` → `airos_tui/screens/system.py:740-750`), because `GET /cfg.cgi` (story 1.7) answers 404: those scenarios pass on that branch, not on the one the Python run takes.
- The maintainer accepted lexopt reading only the raw arguments, and httparse not being used (option a); deferred to the architect.
- Fixed: the 501/400 error page is filled in one pass (a method `EXPLAIN` no longer gets the explanation substituted into its message); the journal entry is written after the answer, or after the close without one (C2's `order`), so the earlier note that it is written before the answer no longer holds; every unanswered entry, a handler's exception included, has `body_size` = the declared `Content-Length` or null, `body_sha256` null and empty `form` and `files`; an I/O error reading the body writes `The request from {peer} failed: …` too; `tests/_common.py` stops on an `AIROS_SIM` other than unset, `python` or `rust`.

- Orchestrator (2026-12-14, after the review's patches): workspace fmt, clippy `--all-targets --locked -D warnings` and `cargo test --locked` pass (the CLI's 93 golden cases, 7 server tests, the catalog test); `cargo build -p airos-tui` builds the binary, `--no-default-features` refuses naming `simulator`; `AIROS_SIM=rust python3 tests/e2e/e2e.py v8 power network access system advnet wireless date vlan signals graphs`: no failure; `AIROS_SIM=Rust` and a missing `AIROS_SIM_BIN` stop the run; `python3 -u tests/run.py --e2e` (Python simulator): 2257 OK, 0 FAIL in 396 s, emu suites ran. CI waits for the push.
- Commit `72cf186`, pushed to `rust-port` with the maintainer's yes (with `1dfd8ed`). CI run 49424824786: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm` (the workspace's clippy and tests built `airos-tui-sim` and ran `tests/cli.rs` and `tests/server.rs`); `suites` green on Python 3.10 and 3.x.

## Plan Change Log

- 2026-12-14 (review, the maintainer's decisions): (a) `lexopt` reads only the raw arguments and a clone of argparse parses them, and request heads are read by own code instead of `httparse` (the Code Map and the `http.rs` task named them): accepted, deferred to the architect (AD-16, Stack; `deferred-work.md`); (c) ints past `i64` saturate (`--test-time 1e20` → `time_left` 2^63−1): accepted as a known difference (RULES.md, Numbers). KEEP: everything else as built.

## Review Triage Log

Quick review (one context-free reviewer), 8 findings: 0 high, 4 medium, 4 low, 0 false, 0 maybe-false; 6 patched, 2 resolved by the maintainer's decisions.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `send_error` fills the page with chained `replace`s: a message holding `EXPLAIN` gets the explain text inside it | low | Python fills `error_message_format % {...}` in one pass; `EXPLAIN / HTTP/1.0` showed it | patch: one pass; test with method `EXPLAIN` |
| Q2 | The journal line is written before the answer is sent or the connection closed | medium | E01-REQ-37.2 and C2's `order`: after the answer or the close | patch: written after |
| Q3 | A request closed because its handler failed journals the bytes read and their sha256 | medium | E01-REQ-37.3: declared `Content-Length` or null, sha256 null, empty form and files | patch: one rule for every unanswered entry |
| Q4 | `lexopt` and `httparse` are used in name only (E01-REQ-28.1, AD-16, the Stack) | medium | `lexopt` gives only the raw arguments; `httparse` is not a dependency | maintainer: (a) accepted, deferred to the architect |
| Q5 | With `AIROS_SIM=rust`, every e2e apply takes airos-tui's `_safety_backup` fallback (`/cfg.cgi` 404 until story 1.7) | medium | `screens/apply.py:289` → `screens/system.py:740-750` | patch: documented; note on story 1.7 to rerun them |
| Q6 | Any `AIROS_SIM` other than `rust` silently uses the Python simulator | low | C4 defines unset, `python`, `rust`; AD-29's Prevents | patch: other values stop the run |
| Q7 | Ints past `i64` saturate, against the notes | low | `Int::saturated`, `int_of_float`, `effective_power`; `--test-time 1e20` | maintainer: (c) known difference; note corrected |
| Q8 | A body read error leaves no line on stderr | low | the other handler failures write one | patch |

## Design Notes

- **Crate shape.** `src/lib.rs` (`#![forbid(unsafe_code)]`) with `cli`, `argparse`, `http`, `server`, `device`, `web8`, `journal`; the binary only calls `airos_tui_sim::cli::main()` and exits with its code. Later stories add `web6`, maintenance, live pages, discovery, control — keep `web8`'s dispatcher a table (open, any, post, only-if) so they slot in.
- **Device state.** All of `Device.__init__`'s fields that this story reads or resets exist now with the Python's initial values (sessions as an ordered map `sid → csrf`, events as a `Vec<String>`); configs as `IndexMap<String, String>` (Python dicts: re-assigning keeps the position, new keys at the end). Sessions are drawn as 16 bytes of `/dev/urandom` in lowercase hex (C5's without-flag rule), session id first. `tick`, `soft_restart`, writecfg, apply, discard, test_mode and `_reboot` follow the Python's transitions and event names (`saved`, `test-start`, `test-confirmed`, `test-discarded`, `test-expired`, `reboot`, in the Python's order relative to the restart). Fields of later stories keep their Python defaults (`backup_loaded` false, `provmode_until` none, `unms_state` 0, …) so `status()` and `/api/info/public` answer as the Python does by default.
- **`/api/auth`.** Session id then CSRF; answer keys `fullVersion` (`WA.ar934x.<fw_version>.48279.250811.0636`), `readOnlyUser`, `boardinfo` (`BOARD[8]` in order), `ccode`, `rd`; `ccode` is `_cc(radio.countrycode) or 484` — through `py::py_int_of`: an int beyond `i64` is truthy in Python, so `ccode` writes its digits and `rd` is `[]` (story 1.4's note); headers `Set-Cookie: AIROS_68D79A98FBFF=<sid>; Path=/; HttpOnly`, `Set-Cookie: ok=1; Path=/`, `X-CSRF-ID: <csrf>`; failure 403 `{"error": "Invalid credentials"}`. With `device_setup` in the form and `wizard` set (the default), the Python runs `first_setup` (`device.py:416-467`) and answers 200 `{"error": …}`. In this story `setup_pending` and `factory_password` stay false (`--first-setup` and `--factory-password` are accepted, their effect is story 1.7's), so only `first_setup`'s first three checks can answer, and they are ported now: `first` without `new_ccode` → `Missing device setup params.`; `first` → `Device setup is already complete.`; `cfg` → `Cannot upload backup config because device is already setup.`; anything else → `Cannot create new username & password because they are already setup.`
- **Unknown paths.** Without a session 403, with one 404 — so `/api/warnings` and `/api/fw/update-check` (every TUI start) get 404 with a session, as an airOS 8 without them would; the client tolerates it.
- **Python errors.** Where the Python raises inside a handler (an `int()` of a bad config value), close with no answer and write a short line to stderr; journal it `answered: false`, `status: null`.
- **argparse.** Reproduce Python 3.15.3's `HelpFormatter` for this parser only: usage wrapping (`usage: ` + prog, then option groups wrapped at width with the indent of `len(prefix) + len(prog) + 1`), help rows (invocation column up to 24, help text wrapped), `options:` heading, the description; error = usage + `airos-tui-simulator: error: <message>`. Golden files from the Python cover help and errors in both languages.
- **Journal.** One line per answered or unanswered HTTP request, C2's field order; `t` when the head was read; headers as received (name case kept); `form`/`files` from the parsed body (empty when unanswered); `body_sha256` null when not read. Excludes nothing yet (control API is story 1.12).
- **Time.** jiff `Zoned::now()` in the system zone, `strftime("%Y-%m-%d %H:%M:%S")`; `boot + 5` likewise. `timestamp` = `int(now·1000) & 0xFFFFFFFF`.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass (the catalog test included)
- `cargo build -p airos-tui --locked` -- builds `rust/target/debug/airos-tui-simulator`; `cargo build -p airos-tui --no-default-features --bin airos-tui-simulator` -- refused, naming `simulator`; `cargo tree -p airos-tui-sim --depth 1` -- as the AC says
- `XDG_DATA_HOME=/var/tmp/airos-tui-story6/xdg rust-anything gate rust/units/core-i18n` -- `Gate passed.`
- a script in `/var/tmp/airos-tui-story6/` comparing both simulators: banner and `[sim]` lines (`--mode router -v --lang es`), `/status.cgi`'s `host.time` with `TZ=America/Argentina/Buenos_Aires` -- equal
- `AIROS_SIM=rust python3 tests/e2e/e2e.py v8 power network access system advnet wireless date vlan signals` -- each passes; graphs reported
- the story's extra check: the network scenario under both simulators with `-v` (an `AIROS_SIM_BIN` wrapper adding `-v --journal`), the requests' method, path and status compared in order -- equal, or each difference explained
- `AIROS_SIM=rust AIROS_SIM_BIN=/nonexistent python3 tests/e2e/e2e.py v8` -- stops naming `AIROS_SIM_BIN`
- `python3 -u tests/run.py --e2e` once at the end, tree untouched while it runs -- 0 FAIL
- CI after the push -- `rust` and `suites` green on both architectures
