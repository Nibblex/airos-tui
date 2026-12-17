---
title: "Simulator in Rust: epic technical design"
template: arch-epic
version: 1.3.0
status: final
created: "2026-12-13"
updated: "2026-12-17"
sources: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, AGENTS.md, airos_simulator/, airos_tui/core/i18n.py, tests/_common.py, tests/e2e/e2e.py, tests/bench/bench.py]
companions: [contract.yaml]
---

# Simulator in Rust: epic technical design

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine): binding spine ADs; what was verified on the uConsole
- [Codebase grounding](#codebase-grounding): the Python simulator's modules, how the tests use it, randomness, HTTP behavior
- [Story seam contracts](#story-seam-contracts): C1 to C7; [contract.yaml](contract.yaml)
- [Component and state flows](#component-and-state-flows): crates, a request's path, proof lanes, build order
- [Invariants and decisions](#invariants-and-decisions): AD-21 to AD-32, and the invariants each touches
- [Stack](#stack): new dependencies
- [Spine impact and deferred](#spine-impact-and-deferred): amendments, the epic's questions settled, what waits
- [Open questions](#open-questions): the upstream rust-anything fixes (settled)

## Context and inherited spine

This design serves the epic [Simulator in Rust](../epic-simulator-in-rust.md) (E01), which owns **Simulated antenna (CAP-1)** in the [PRD](../../../prd-rust-port/prd-rust-port.md#e01-simulator-in-rust). It moves no key result; the simulator is the bench on which `bench.py` measures Memory (OKR-2) and Live CPU (OKR-3) from E03 on. Every invariant applies; the [decisions](#invariants-and-decisions) table lists the ones this epic touches.

**Binding spine decisions** ([spine](../../../arch-spine-rust-port/arch-spine-rust-port.md#invariants-and-decisions)), read-only: one Python module, one unit (AD-1); the code lives in the unit crates (AD-2); PyO3 never reaches a binary (AD-3); Python-semantics helpers live in the lowest unit (AD-4); errors keep their text (AD-5); two binaries, no front door (AD-6); `__version__` moves to `core/` (AD-7); recordings never reach a network or the Data folder (AD-8); Python order, text and number rules (AD-9); no async runtime (AD-10); the simulator's journal proves INV-1 (AD-12); command lines with texts from the catalog (AD-16); one catalog, in a unit (AD-17); the simulator stands apart (AD-19); release artifacts and profile (AD-20).

**Verified for this design** on 2026-12-13, on a scratch copy of the repository, with rust-anything 5.3.1 on the uConsole (aarch64). Nothing was committed.

| Question | Result |
|---|---|
| A unit on top of a gated unit (AD-3) | It works: `sim-probe` on `sim-cfgfile`, with `default-features = false`, recorded, built, matched 228/228 and passed every gate check but `size`. |
| Why `size` failed | rust-anything 5.3.1 never recognizes a gated dependency. `gated_crate` reads `last["stamp"]["port"]`, but `GateOutcome` writes the stamp flattened. `size` then counted the dependency's 7 files, generated bindings included: 122.1 times the original's lines. With a nested stamp added by hand, `size` read 0.9 times and named the dependency "gated". rust-anything's `main` has the same code. |
| `sim-data`'s `size` budget (AD-4) | The budget is 1,211 lines: gate counts 387 of data.py's 459, without blank lines and comments (corrected on 2026-12-17; this row said 1,427). The hardest part, `airview_payload` with CPython's MT19937, `random()`, `gauss()` and `libm::erf`, took 165 lines. 40 payloads matched the Python's, values and key order included. The whole unit, with the simulator's helpers, takes 1,127 lines (the estimate was about 810). |
| The size of `airview_payload`'s recording | One case is 190 KB, so 200 cases would add about 38 MB to git. |
| `record --sandbox` on the uConsole (AD-8) | It works, with bubblewrap: inside the sandbox the original could not reach a listener on 127.0.0.1; outside, it could. `diff` and `gate` run the port outside any sandbox. |
| `enable` | It rebinds a module's functions in place. With `sim-cfgfile` on, `test_client.py` passed, but the Python simulator lost the password of another device's backup (`None` instead of `secret-a`). `sim_hash` writes `SIM_PASSWORDS`, which the bridge did not detect, and the unit's gate had passed. |
| `refresh` | It binds every `pub fn` of `port.rs`, helpers included. |
| A typed own parameter for a `dict` | It turns Python's `AttributeError` into a `TypeError`, which `diff` counts as a difference. |
| The catalog in a unit | `include_str!` of `es.json` passes `literals` and `size`, and `runtime` only while fewer than three recorded values are texts of the catalog. A message that a port returns as the original spells it passes `literals`. |
| `core/i18n.py` through the bridge | Only `N_` and `current_language` cross it. `tr` (`**kwargs`) and `detect_language` (the environment) stay in Python. The bindings generated for `N_` fail clippy (`n__inner`). |

## Codebase grounding

**The Python simulator** (`airos_simulator/`, 2,555 lines on 2026-12-17), and where each module goes:

| Module | Lines | What it is | In Rust | Proved by |
|---|---|---|---|---|
| `data.py` | 459 | Templates, tables, `channels_of`, `regdomain_v8`, `regdomain_v6`, `country_options`, `airview_payload` | Unit `sim-data`, with the simulator's helpers (AD-25) | Gate; `airview_payload` by fingerprints (AD-26) |
| `cfgfile.py` | 29 | `parse_cfg`, `cfg_text`, `sim_hash` and its `SIM_PASSWORDS` | Unit `sim-cfgfile` | Gate |
| `frames.py` | 49 | `cdp_frame`, `lldp_frame` | Unit `sim-frames` | Gate |
| `device.py` | 917 | `Device`: the configurations, restarts, test mode, sessions, pages' data | Native, in `airos-tui-sim` | `app replay`, the suites, `cargo test` |
| `web8.py`, `web6.py` | 597 | The HTTP paths, as methods of the request handler | Native | Same |
| `server.py` | 220 | `Handler`, `Cluster`, discovery responder, announcements | Native | Same |
| `cli.py`, `__main__.py`, `__init__.py` | 243 | Command line and package surface | Native | The suites, e2e |
| `i18n.py` | 43 | `tr()` over airos-tui's catalog | `airos-tui-core-i18n` | `core-i18n`'s gate, `cargo test` |

**How the tests use the simulator** (counted in `tests/`):

- 22 suites start it in-process with `S.make_server(...)`. They read and write `srv.dev`: `running` (42 reads), `saved` (39), `system` (17), `events` (13), `test_until`, `sessions`, and `lock` (6 `with d.lock:` blocks). They call `airview_data`, `tick`, `firewall_listing`, `portfw_listing`, `reachable_ips`, `discovery_reply`, `status`, `set_password` and `backup_file`. They use `srv.serve_forever`, `srv.shutdown`, `srv.server_close` and `srv.cluster.shutdown()`.
- `make_server` also gets `bind=` (`test_actions.py:1257`) and `flash_delay=` (`test_firmware.py:353`), which the command line lacks. `test_actions.py:1259` calls `S.serve_discovery` on a running simulator.
- `test_actions.py:907-960` applies one simulator's backup on another, which logs in through the shared `SIM_PASSWORDS`.
- 13 files build `S.Device(...)` only as test data, with no server. Other pure uses: `S.cfg_text`, `S.BOARD`, `S.MAC`, `S.regdomain_v8`, the frames, `S.fw_update_arg`, `S.detect_language`.
- `S.main(args)` runs in-process in `test_firmware.py:277`, `test_neighbors.py:178` and `test_i18n.py:144-150`. Those tests check exit code 2, `usage:` or `uso:`, and translated errors.
- The e2e scenarios start `airos_simulator/__main__.py` as a process, or the Rust binary, through `SIM_CMD`. `bench.py` starts the one that `AIROS_SIM` names, the Python one by default.
- Some cases reach into Python objects. `test_app.py` and `test_discovery.py` wrap `srv.socket` in TLS. `test_limits.py` replaces `d.effective_power`. `test_pppoe.py:145` builds a `S.Handler` to render a page. `test_neighbors_netns.py:139-146` runs `S.make_server(..., mgmt_ip="10.77.0.5")` as a library.

**Randomness and time in the simulator:**

- airOS 8's login draws a session id, then a CSRF token, with `dev.token()`: `secrets.token_hex(16)`, or the next draw of `--seed`.
- airOS 6 draws a session id, then a form token, for every request without a known session cookie (`web6.py:24-26`).
- `airview_payload` seeds `random.Random(frame)` and `random.Random(7)`.
- `device.py` reads the wall clock in 28 places and formats local time with `time.strftime`.

**HTTP behavior to keep** (`http.server` and `server.py`):

- The server answers HTTP/1.0 and closes each connection.
- A method other than GET or POST gets `http.server`'s 501 error page, before the device's lock.
- For GET and POST, the handler takes the lock and ticks test mode. While restarting, or at an address the device no longer has, it closes the connection with no answer and never reads the body. Otherwise it reads the body.
- An unknown path gets the simulator's own `404 not found` with a session. Without one, airOS 8 answers 403 and airOS 6 redirects (302).
- A body that is not multipart is parsed as a query string, whatever its `Content-Type`.
- JSON answers use `json.dumps`' defaults.
- `Cluster` opens one listener per address and port the device takes, and keeps it open.

**The catalog:** `airos_tui/locales/es.json` (1,815 entries on 2026-12-17, 190 KB) serves airos-tui and the simulator. Its msgids use `{name}` and `{name!r}` placeholders, and no format specs.

## Story seam contracts

[contract.yaml](contract.yaml) is the canonical, machine-readable form of C1 to C5.

| Contract | What it fixes | Consumed by |
|---|---|---|
| **C1 — Simulator command line** | Both simulators' flags, types and checks; the test flags | The suites, e2e, `bench.py`, `app record` and `app replay`; every later epic |
| **C2 — Request journal** | One JSON line per HTTP request or UDP datagram received | E02's and later journal comparisons (AD-12) |
| **C3 — Control API** | `GET` and `POST` under `/__sim/`, with `--control` only | The Python shim (C4); Rust tests that start the binary |
| **C4 — Suites switch** | `AIROS_SIM=rust`, `AIROS_SIM_BIN`, `tests/sim_rust.py`, `SIM_CMD`, the Python-only cases | Every suite, e2e, `bench.py` |
| **C5 — Seeded tokens** | `--seed N` in both simulators (AD-27) | Both simulators; `app record`'s inputs |
| **C6 — Catalog API** | `airos-tui-core-i18n`'s `src/port/catalog.rs` | The simulator; every later epic |
| **C7 — Simulator units' API** | The ports of `sim-data`, `sim-cfgfile` and `sim-frames`, with what lives in `src/port/` | `airos-tui-sim` |

**C6 — Catalog API:**

- **`tr(msgid: &str, values: &[(&str, Arg)]) -> String`**, with `enum Arg<'a> { Str(&'a str), Num(String) }`.
- `tr` returns the Spanish entry when the language is `es` and the entry exists; otherwise it returns the msgid.
- `{name}` takes the value's text. `{name!r}` takes Python's `repr()` of a `Str`, and the text of a `Num`.
- A caller writes a number as Python's `format()` would, through its side's helpers (`core-config`'s in the program, the simulator's own in the simulator: spine AD-19), and passes it as `Num`.
- `n_(msgid)` returns the msgid unchanged.
- `current_language()` and `set_language(lang)` keep the Python's names; any language other than `es` is English.
- `detect_language(explicit)` takes the first non-empty value of `explicit`, `AIROS_LANG`, `LC_ALL`, `LC_MESSAGES` and `LANG`, cut at the first `.`, `_` or `-` and lower-cased. A value other than `en` or `es` gives `en`; the next variable is not read.
- `src/port/repr.rs` holds Python's `repr()` of a text, once. `core-config` and `sim-data` call it instead of copying it.
- The catalog file is `rust/units/core-i18n/locales/es.json`, embedded with `include_str!`. E02's AD-35 moves it to `airos-tui-catalog`, and each binary installs it.

**The catalog test** (the epic's last Done-when line; spine AD-17) is `rust/airos-tui/tests/catalog.rs`. It reads every `.rs` file under `rust/`, except `target/` and the generated `lib.rs`, `js.rs`, `pyconv.rs` and `pynum.rs`. It collects each string literal passed first to `tr(` or `n_(`. It fails on a literal with no entry in `core-i18n`'s `es.json`. It also fails when a key of `airos_tui/locales/es.json` is missing from the Rust copy, or has another value there (until E09).

**C7 — Simulator units' API:**

- **`sim-data`** holds in `src/port/py.rs` the helpers that the simulator's units share (`airos-tui-sim` adds its own in `pyint.rs`, `pyfloat.rs` and `pytext.rs`): `py_type`, `py_str`, `py_repr` (through `core-i18n`'s `repr.rs` for text), `py_int` (Python's `int()` of a text, Unicode digits included), the `str.isspace` test, and a JSON writer with `json.dumps`' defaults (AD-25).
- `sim-data` also holds CPython's `Random` (`random`, `getrandbits`, `gauss`) in `src/port/pyrandom.rs`, the tables (`MAC`, `BOARD`, `COMMON_CFG`, `COUNTRIES`, the templates) in `src/port/tables.rs`, and `airview_payload` in `src/port/airview.rs` (AD-26).
- **`sim-cfgfile`** keeps `SIM_PASSWORDS` as a static map in its port. The simulator reads it there, and shares it between processes with `--sim-passwords` (C1).
- **`sim-frames`** exports `cdp_frame` and `lldp_frame`.

## Component and state flows

**Crates of this epic:**

```mermaid
flowchart BT
  I18N["core-i18n (unit): catalog, tr(), repr of a text"]
  DATA["sim-data (unit): helpers, tables, CPython Random, airView"]
  CFG["sim-cfgfile (unit): SIM_PASSWORDS"]
  FR["sim-frames (unit)"]
  DATA --> I18N
  CFG --> DATA
  FR --> DATA
  SIM["airos-tui-sim: server, device, webs, journal, control, CLI"] --> CFG
  SIM --> FR
  SIM --> DATA
  SIM --> I18N
  PKG["airos-tui: bin airos-tui-simulator, feature simulator"] --> SIM
```

**A connection to `airos-tui-sim`**, in the Python's order:

```mermaid
flowchart TD
  A[Accept on one of the device's listeners] --> B[Read the request head]
  B --> M{"GET or POST?"}
  M -- no --> N["http.server's 501 page, no lock"]
  M -- yes --> C{"/__sim/ path, with --control?"}
  C -- yes --> K["Read the body; control API, never ticks"]
  C -- no --> L[Lock the device; tick test mode]
  L --> R{"Restarting, or not at this address?"}
  R -- yes --> X["Journal it unanswered, body not read; then close with no answer"]
  R -- no --> D[Read the body]
  D --> W["web8 or web6 handler; new addresses get listeners"]
  N --> Y[Journal it]
  W --> Y
  Y --> Z["Write the answer, HTTP/1.0; close"]
```

Without `--control`, a `/__sim/` path is an ordinary path: the webs answer it, as in Python, and the journal records it. Control requests are never journaled. The device's states (sessions, restart, test mode, a backup or a firmware waiting) keep the Python's transitions; `cargo test` drives them in-process, and the suites drive them through C3.

**Where each part is proved:**

| Lane | What it proves | Where it runs |
|---|---|---|
| `rust-anything gate` per unit | The units against the Python (INV-2) | Locally; the result goes to `rust/audit.jsonl` |
| `app replay` of the airOS 8 recording | The binary's HTTP answers against the Python simulator's | Locally and in CI |
| The suites and e2e with `AIROS_SIM=rust` | airOS 6, router, station, moved addresses, first setup, firmware, discovery, announcements | Locally and in CI |
| `cargo test` | Device transitions, the catalog, the fingerprints of `airview_payload` | Locally and in CI |

**Build order** (sequencing only; `bmad-build` plans the tasks):

1. Move `__version__` (AD-7).
2. Install rust-anything with the patches (AD-21; since 2026-12-16 the released 6.1.0, with no patches: AD-21's note); create the workspace, `rust/RULES.md` and the CI skeleton (AD-32).
3. `core-i18n`.
4. `sim-data`, then `sim-cfgfile` and `sim-frames`.
5. `airos-tui-sim` and the `airos-tui-simulator` binary.
6. `--seed` in the Python simulator, then `app record --http` and `app replay` (AD-27, AD-28).
7. The control API, the shim, and the suites with `AIROS_SIM=rust` (AD-29); CI complete.

## Invariants and decisions

The local decisions continue above the spine's AD-20. None moves a key result, and none changes the `airos-tui` binary that OKR-1 to OKR-4 grade. The invariants they touch:

| Decision | Invariant | How it holds |
|---|---|---|
| AD-21, AD-23, AD-24, AD-26 | Done at the gate (INV-2) | No gate check is loosened; a kept export is proved by another lane |
| AD-22, AD-27, AD-28, AD-29 | Same behavior toward the antenna (INV-1) | The simulator stays faithful to the Python's, so journals compare what airos-tui sends |
| AD-29 | No traffic to real devices (INV-3) | Every simulator listens on 127.0.0.x; the netns case stays Python-only |
| AD-32; C2 | No secrets in files (INV-4) | Journals and the password file live only in a test's temporary folder |
| AD-30 | What the compiler checks (INV-7) | Raw frames go through `pnet_datalink`, with no `unsafe` in the project's code |
| C1, C6 | Two languages (INV-9) | The simulator's help and errors come from the catalog |

### AD-21 — rust-anything with the gated-dependency fix
- **Binds:** E01 to E09
- **Prevents:** every unit that imports another unit failing `size` on its dependency's generated bindings, and clippy failing on the bindings of `N_`.
- **Rule:** Right after AD-7's move, and before the first unit that imports another (`sim-cfgfile` on `sim-data`), a story fixes two bugs of rust-anything 5.3.1. `gated_crate` reads the stamp that `GateOutcome` writes flattened. The bindings of a name that ends in `_` pass clippy.
- **Rule:** Each fix has a test that fails without it, and a fresh agent reviews the change.
- **Rule:** The fixes live in `rust/patches/rust-anything-5.3.1/` as patch files. Both the uConsole and CI install rust-anything this way: clone upstream at tag `v5.3.1`, run `git apply`, then run `cargo install --path . --locked`. A release with both fixes replaces the patches.
- **Rule:** An agent sends the upstream issue and pull request only after the maintainer approves them. The report also names the bridge missing `sim_hash`'s write to `SIM_PASSWORDS`.
- **Why:** verified (see Context): `size` read 122.1 times with 5.3.1, and 0.9 times once the dependency was recognized.
- **Superseded on 2026-12-16 (story 16):** rust-anything 6.1.0 carries both fixes, so `rust/patches/` is gone. `rust/install-rust-anything.sh` installs the released 6.1.0 on the uConsole and in CI: it downloads the binary and compiles nothing. It records the commit of tag `v6.1.0` and the sha256 of each architecture's archive, and installs nothing when either differs. The sha256 proves that the archive is the published one, not that it was built from the tag's source; the maintainer accepted that. Anything sent upstream still needs the maintainer's yes.

### AD-22 — The simulator's device and webs are native code
- **Binds:** E01
- **Prevents:** units that the bridge cannot record, and two copies of one device state.
- **Rule:** `device.py`, `web8.py`, `web6.py`, `server.py`, `cli.py` and `i18n.py` of `airos_simulator/` become native code in `airos-tui-sim`. The units are `data.py`, `cfgfile.py` and `frames.py`.
- **Why:** `web8` and `web6` are methods of the request handler. The handlers and the tests change `Device` in place. `Device` holds a lock and a callback, most of its methods return nothing, and it reads the clock in 28 places. Its behavior shows over HTTP, where `app replay` and the suites check it.

### AD-23 — `enable` and `shadow` are never committed
- **Binds:** E01 to E09
- **Prevents:** recordings that capture the Rust port's behavior instead of the Python original's, and enabled units that change the Python's behavior with no failing check.
- **Rule:** No `enable` block reaches a commit. CI fails when `git grep ">>> rust-anything:"` finds one in `airos_tui/` or `airos_simulator/`.
- **Rule:** `record`, `fuzz` and `app record` run on the Python with every unit off.
- **Rule:** E01 uses neither `enable` nor `shadow`.
- **Rule:** From E02, `enable` or `shadow` may run as an optional check in a throwaway worktree. Only a unit whose exports neither read nor write module state qualifies, and only with the maintainer's yes for that unit.
- **Why:** with `sim-cfgfile` on, the Python simulator lost a password, and the unit's gate had passed (see Context).

### AD-24 — What a unit crate holds, and where
- **Binds:** E01 to E08
- **Prevents:** helpers that `refresh` turns into broken bindings, and ports that fail on wrong-shape inputs that the original handles.
- **Rule:** `src/port.rs` holds only the recorded exports. Helpers, tables and native code of a unit crate live in modules under `src/port/`.
- **Rule:** A port keeps the bridge's parameter types: `serde_json::Value` for a `dict` or an unhinted parameter. The port answers a value of the wrong shape as the original does, through the helpers.
- **Why:** verified (see Context): `refresh` bound `pub fn` helpers, and an own typed parameter turned `AttributeError` into `TypeError`.

### AD-25 — The simulator's helpers live in `sim-data`
- **Binds:** E01
- **Prevents:** a copy of the helpers in each simulator unit, and a unit over its `size` budget.
- **Rule:** `airos-tui-sim-data`'s `src/port/py.rs` holds the Python-semantics helpers that the simulator's units share (C7), as the spine's AD-4 places them.
- **Rule:** `sim-cfgfile` and `sim-frames` take `sim-data` as a path dependency, with `default-features = false`. So `sim-data` is gated first.
- **Rule:** The native code of `airos-tui-sim` uses the same helpers, its JSON writer included. What no unit needs lives in its own `pyint.rs`, `pyfloat.rs` and `pytext.rs` (as built in stories 6 to 15).
- **Why:** `cfgfile.py`'s budget is 113 lines. Its measured port with `py_type`, `py_str` and `py_repr` already took 104, which leaves no room for `py_int`. `sim-data`'s budget leaves 84 lines free (corrected on 2026-12-17; the estimate was about 600).

### AD-26 — `airview_payload` is proved by fingerprints
- **Binds:** E01
- **Prevents:** about 38 MB of recorded cases in git.
- **Rule:** `sim-data` is bridged with `--keep "airview_payload: 190 KB per case; proved by fingerprints and app replay"`. The port lives in `src/port/airview.rs`.
- **Rule:** A Rust test in `rust/units/sim-data/tests/` runs `python3 -I` on the repository's `airos_simulator`. For each combination of frame, frequency and width, it compares the sha256 of the Python's `json.dumps(payload, separators=(",", ":"))` with the sha256 of the port's payload written the same way.
- **Rule:** The combinations are about 60, over the frequencies and widths that the simulator serves. The test fails when `python3` is missing. It runs on each CI architecture, so no fixture depends on one architecture's math library.
- **Rule:** The port uses `libm::erf`, and the standard library's `sin`, `cos`, `ln` and `sqrt`. A static musl build may differ in the last bit; no test checks it.
- **Why:** verified (see Context): 40 of 40 payloads matched on the uConsole. At E09 the Python goes, and the fingerprints become fixtures, one file per architecture; so does what every other Rust test that runs the Python expects (`airos-tui-sim`, `sim-data`, `sim-frames`).

### AD-27 — `--seed` makes the sessions repeatable
- **Binds:** E01 to E09
- **Prevents:** recorded requests whose session cookie or CSRF token no later run accepts.
- **Rule:** With `--seed N`, each simulator draws every session id and token from `random.Random(N).getrandbits(128)`, written as 32 lowercase hex digits, in the Python's order (C5). An `N` past 64 bits draws in Rust as the largest one that fits, an accepted difference (`docs/design.md`).
- **Rule:** The Python simulator gets the same flag, as a `Device` attribute outside the unit modules, so the recordings stay valid. Without the flag, the Python keeps `secrets.token_hex(16)` and the Rust reads `/dev/urandom`.
- **Rule:** The clock stays the wall clock. Values that depend on it become `[..]` wildcards in `app record`.
- **Why:** `app record`'s flow bindings substitute path segments only, never headers.

### AD-28 — One HTTP recording, airOS 8
- **Binds:** E01
- **Prevents:** a recording that no single command can start, and noise from a time-stamped archive.
- **Rule:** `app record --http` runs `python3 airos_simulator/__main__.py --airos 8 --port {port} --seed 1 --restart 0 --airview-period 0`, with `--inputs tests/sim-cases/airos8.jsonl`, the traps on and `--error-bodies exact`.
- **Rule:** The inputs file holds hand-written request sequences: login, each path that airos-tui uses, writes with test mode, and error answers. `/support.cgi` stays out.
- **Rule:** The suites prove airOS 6 and the other configurations (AD-29).
- **Why:** `app record` keeps one recording, with one saved command, per repository.
- **Why the two flags** (amended 2026-12-15, story 11): with the default `--restart 8`, 54 of 62 cases got no answer after the first change; with `--airview-period 1`, airView's frame depends on the clock.

### AD-29 — The suites reach the Rust simulator through a control API
- **Binds:** E01, then every epic that runs the suites
- **Prevents:** suites that stop checking the simulator's state when it runs in Rust, and suites that pass on the Python simulator while they claim the Rust one.
- **Rule:** `AIROS_SIM=rust` makes `tests/_common.py` give the suites `tests/sim_rust.py` as `S`, and the binary (`AIROS_SIM_BIN`) as `SIM_CMD`. The e2e scenarios and `test_neighbors_netns.py` start `SIM_CMD`.
- **Rule:** `bench.py` reads `AIROS_SIM` and `AIROS_SIM_BIN` itself. Its default stays the Python simulator until E03 decides.
- **Rule:** Each use of the Python simulator in `tests/` takes one route:

  | Use | Route |
  |---|---|
  | `make_server(...)` keyword arguments | The matching flags; `bind=` becomes `--bind` |
  | `flash_delay=` and other device fields | `POST /__sim/state` `set`, right after the start |
  | `srv.dev` fields, `running`, `saved`, `system` | `GET` and `POST /__sim/state`, writing through per key |
  | `srv.dev.sessions`, `srv.dev.events` | Proxies that send one `POST /__sim/state` per `clear()`, `append()` or deletion |
  | `with d.lock:` | No-op: each write goes through at once. `[ASSUMPTION: no request reaches the simulator inside these blocks; true in test_network.py:444, the story checks the other five]` |
  | `d.tick()`, `airview_data()`, `set_password()`, `backup_file()` and the other calls | `POST /__sim/call` |
  | `S.serve_discovery(dev, ip, port)` | `POST /__sim/call` `serve_discovery` |
  | `S.main(args)` | The shim runs the binary with `args`, copies its standard output and error, and raises `SystemExit` with its exit code |
  | `SIM_PASSWORDS` across simulators | One `--sim-passwords FILE` per test process. Each binary appends the hashes it makes and reads the file on lookup. The shim also writes the Python registry's entries before each start and each control request |
  | `S.Device(...)` as test data; `cfg_text`, `BOARD`, `MAC`, the frames | The Python simulator, unchanged: no server is involved |
  | `S.BOARD[8][...] =` before a device starts (`test_wireless.py`) | The shim sends what differs to C3's `board` field (amended 2026-12-15, story 12) |
  | `d.discovered` replaced (`test_tools.py`) | The suite replaces the client's `device_discovery` instead (amended 2026-12-15, story 12) |

- **Rule:** Seven cases run only against the Python simulator, each named with its reason in `PYTHON_SIM_ONLY` (C4): the TLS wrap of `srv.socket` in `test_app.py` and in `test_discovery.py`; the replaced `effective_power` in `test_limits.py`; the `S.Handler` page in `test_pppoe.py`; `S.detect_language` in `test_i18n.py`; `S.fw_update_arg` in `test_firmware.py`; the library simulator at 10.77.0.5 in `test_neighbors_netns.py`.
- **Rule:** The epic's "Python suites pass" means: every suite and every e2e scenario passes with `AIROS_SIM=rust`, with only those seven cases excepted. Each still passes against the Python simulator. Six are skipped; in `test_discovery.py` the one HTTPS device of four stays the Python one, so its six shared checks run (amended 2026-12-15, story 12).

### AD-30 — Raw Ethernet frames with pnet_datalink
- **Binds:** E01; constrains E02
- **Prevents:** `unsafe` in the project's code for raw Ethernet.
- **Rule:** The simulator's `--announce` sends its CDP and LLDP frames through a `pnet_datalink` channel on the named interface.
- **Rule:** E02 receives CDP and LLDP with no `unsafe` in the project's code. nix 0.32 cannot do it: it builds a `sockaddr_ll` only through `unsafe from_raw`, and has no `PACKET_ADD_MEMBERSHIP` option. rustix 1.1.6 has no link-layer address.
- **Rule:** E02's `arch-epic` chooses how to receive, with the maintainer's yes. `pnet_datalink`'s promiscuous capture is one choice. It is visible to the user: `ip link` shows `PROMISC`, and the kernel logs it. The Python joins the multicast groups instead.
- **Note (2026-12-17, E02's AD-40):** nix can do it. Receiving needs no `sockaddr_ll` of ours, and nix's public `sockopt_impl!` declares `PACKET_ADD_MEMBERSHIP`. E02 joins the groups as the Python does, with no promiscuous mode.
- **Why:** `pnet_datalink` 0.35.0 gives a safe channel. Its last release is from 2024-05-30, a maintenance risk that E02 weighs too.

### AD-31 — Local time with jiff
- **Binds:** E01, E02
- **Prevents:** two ways of reading the time zone.
- **Rule:** Local times use jiff 1.1.1 with the system's zone (`TZ`, then `/etc/localtime`) and no bundled database. `time.strftime("%Y-%m-%d %H:%M:%S")` becomes jiff's `strftime` of the given time in the system's zone.
- **Why:** the standard library has no time zones. jiff reads the zone from the same sources as libc, which the Python uses.

### AD-32 — CI for the Rust side
- **Binds:** E01 to E09
- **Prevents:** a unit, the simulator or a recording that changes with no failing check.
- **Rule:** A `rust` job runs on `ubuntu-24.04` and `ubuntu-24.04-arm`, with the toolchain pinned in `rust/rust-toolchain.toml`. It runs the spine's "Lints" convention on the workspace and on every unit, and `cargo test` on both.
- **Rule:** The job then runs `rust-anything map --check`, `rust-anything diff` on every unit, `app replay` against the debug binary, and AD-23's check.
- **Rule:** A `suites-rust-sim` job runs the suites and the e2e scenarios with `AIROS_SIM=rust` on x86_64.
- **Rule:** CI does not run `gate`, whose held-out step draws from the clock. The builder runs `gate` locally before marking a unit done (INV-2), and the result goes to `rust/audit.jsonl`.
- **Rule:** CI installs rust-anything as AD-21 says, and pins each action to its commit, as `.github/workflows/` does today.
- **Note (2026-12-16, story 16):** CI installs rust-anything with `rust/install-rust-anything.sh` at each push, with no cache (AD-21's note). Its clippy runs twice on each unit, the second time with `--features python-module`: 6.1.0 leaves that feature off by default, and the bindings would go unchecked.

## Stack

New dependencies of this epic, each the latest stable release on crates.io on 2026-12-13:

| Name | Version | Use |
|---|---|---|
| rust-anything | 6.1.0, the GitHub release, checked on 2026-12-16 (until then, 5.3.1 with AD-21's patches) | Bridge, record, diff, gate, `app record` and `app replay` |
| pnet_datalink | 0.35.0 | The simulator's CDP and LLDP frames (AD-30) |
| jiff | 1.1.1 | Local time (AD-31) |
| libm | 0.2.16 | `erf` for `airview_payload` (AD-26) |
| sha2 | 0.11.3 | The journal's hashes (C2); the fingerprint test (AD-26) |
| flate2 | 1.1.11 | The gzip of the simulator's support file (`/support.cgi`); its tar is `support.rs`'s own |
| md-5 | 0.11.0 | `sim_hash`, the backup's checksum |
| indexmap, serde_json | 2.15.0, 1.0.157 | Ordered maps and JSON (`preserve_order`) |
| lexopt | 0.3.2 | The simulator's raw arguments; `argparse.rs` parses them |

Random bytes without `--seed` come from `/dev/urandom` through `std::fs`. Bytes in the control API travel as hex, so no other crate is needed.

## Spine impact and deferred

**Spine impacts.** None of them reopens a decision. The maintainer approved them on 2026-12-13, and the spine carries them from version 1.1.0, except the epic ticket's line, which the product owner updates when slicing the epic:

- **AD-2's Why** holds only with AD-21's patches: rust-anything 5.3.1 never leaves a gated dependency out of `size`. Since 2026-12-16 it holds with no patches: 6.1.0 carries the fix (AD-21's note).
- **AD-4:** Python's `repr()` of a text lives in `core-i18n` (C6), the lowest unit, and `core-config` calls it. The other helpers stay where AD-4 puts them.
- **Stack, nix row:** nix cannot serve the packet sockets. The simulator sends with `pnet_datalink`, and E02 chooses how to receive (AD-30).
- **Consistency conventions:** add AD-24's two rules (`src/port/`, and the bridge's parameter types), which `rust/RULES.md` then copies.
- **Contract index:** three rows become settled, with [contract.yaml](contract.yaml) as their canonical path: the simulator's command line, the request journal's format, and how the Python suites run against the Rust simulator.
- **Epic ticket:** its Done-when line "The Python suites pass against the Rust simulator" reads as AD-29 defines it, so the stories are sliced against that text.

**The epic's open questions, settled here:**

| Question in the epic's Notes | Settled by |
|---|---|
| A unit on top of another gated unit (AD-3) | Verified; it needs AD-21's patches (since 2026-12-16, only 6.1.0: AD-21's note). In E01: `sim-cfgfile` and `sim-frames` on `sim-data` (AD-25) |
| The `size` budget of `sim-data` (AD-4) | Measured: 1,127 of 1,211 lines; no `[[size]]` decision needed |
| `record --sandbox` on the uConsole (AD-8) | It works with bubblewrap. `diff` and `gate` stay unsandboxed, so I/O exports stay kept |
| When to use `enable` and `shadow` | AD-23 |
| How the Python suites run against the Rust simulator | AD-29; C3 and C4 |
| `device.py`, `web8.py`, `web6.py`: units or native | Native (AD-22) |
| Command line, deterministic mode, journal format, multi-request cases | C1, C2 and C5 in [contract.yaml](contract.yaml); AD-27, AD-28 |
| Msgid literals and the embedded `es.json` against `literals` and `size` | Both pass with no mark: the checker flags only values that the original never spells out, and `size` counts Rust lines only (verified). `runtime` does not, once three recorded values are texts of the catalog |
| CI jobs for rust-anything | AD-32 |
| Packet sockets, to send and to receive | AD-30 |
| Local time and time zones | AD-31 |

**Deferred to `bmad-build`:** the content of `tests/sim-cases/airos8.jsonl`; the shim's code; the 60 airView combinations; the header order of each simulator answer; the CI workflow's YAML.

**Deferred to other epics:**

| Decision | Owner | Revisit when |
|---|---|---|
| A unit whose signature takes another unit's type (`Config`) | E02 | E02's first device unit |
| How many CPython-only error texts `--messages` brings on units that take `Config` (AD-5) | E02 | `core-config`'s first recording |
| How E02 receives CDP and LLDP without `unsafe` | E02 | E02's discovery |
| Whether the simulator serves HTTPS for E02's TLS tests | E02 | E02's HTTPS client |
| Whether `bench.py` grades OKR-2 and OKR-3 on the Python or the Rust simulator | E03 | E03's first `bench.py` run |
| The airView fingerprints as per-architecture fixtures, and fixtures for the other Rust tests that run the Python | E09 | When the Python is retired |

## Open questions

- **Upstream rust-anything fixes:** whether and when a release carries AD-21's two fixes. The maintainer decides on the issue and the pull request; until then the patches serve. Nothing blocks; review at E02's first unit on top of another. **Settled on 2026-12-16 (story 16):** 6.1.0 carries both, and the patches are gone (AD-21's note).
