---
title: "Binary and discovery: epic technical design"
template: arch-epic
version: 1.0.0
status: final
created: "2026-12-17"
updated: "2026-12-17"
sources: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/deferred-work.md, AGENTS.md, airos_tui/core/, airos_tui/device/client.py, airos_tui/device/discovery.py, airos_tui/cli.py]
companions: [contract.yaml]
---

# Binary and discovery: epic technical design

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine): what binds this epic; what was measured for it
- [Codebase grounding](#codebase-grounding): the seven modules, their budgets, what of each stays in Python
- [Story seam contracts](#story-seam-contracts): C8 to C15; [contract.yaml](contract.yaml)
- [Component and state flows](#component-and-state-flows): crates, a search, what one port's answer means, proof lanes, build order
- [Invariants and decisions](#invariants-and-decisions): AD-33 to AD-45, and the bounds and invariants they touch
- [Stack](#stack): new dependencies
- [Spine impact and deferred](#spine-impact-and-deferred): amendments, the epic's questions settled, what waits
- [Open questions](#open-questions)

## Context and inherited spine

This design serves the epic [Binary and discovery](../epic-binary-and-discovery.md) (E02), which owns the **binary (CAP-2)** and **discovery (CAP-3)** of the [PRD](../../../prd-rust-port/prd-rust-port.md#e02-binary-and-discovery). It moves **Start (OKR-1)** and **Size (OKR-4)**. The epic has no requirements yet: the product owner writes them from this design.

**Binding decisions**, read-only: one Python module, one unit (AD-1); the code lives in the unit crates (AD-2); PyO3 never reaches a binary (AD-3); errors keep their text (AD-5); recordings never reach a network (AD-8); Python's order, text and numbers (AD-9); no async runtime (AD-10); the journal proves INV-1 (AD-12); TLS with rustls (AD-13); one HTTP client of our own (AD-14); lexopt (AD-16); a panic ends in a report (AD-18); the simulator stands apart (AD-19); from E01, what a unit crate holds (AD-24), no `enable` committed (AD-23), jiff (AD-31) and the CI lanes (AD-32). From AD-7, `airos-tui` gives its version to `airos-tui-io`. This design amends AD-4, AD-5, AD-13, AD-17, AD-19, AD-20 and E01's AD-30, with the maintainer's yes: [Spine impact](#spine-impact-and-deferred).

**Words of rust-anything used below:** `bridge` cuts a Python module into a unit and writes the bindings between both; `record` keeps what the original answers to generated inputs, and a `domain` says which inputs those are; `diff` compares the port with the recording; `gate` is the definition of done, with 19 checks. Among them, `size` limits the port's lines, `runtime` refuses a port that embeds recorded values, and held-out tries inputs that are not in the recording. F20 to F36 are findings of [E01's retrospective](../../epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md#findings).

**Measured for this design** on 2026-12-17, on the uConsole, in disposable clones at `2302edc` and in network namespaces. Nothing was committed.

| Question | Result |
|---|---|
| `core-config`'s real size (F20) | A draft of the whole module matched 1,627 of 1,627 cases. It takes 856 lines: 446 of port and 410 of Python's helpers. The budget is 764. A `[[size]]` decision makes gate pass. The helpers that only the later units need add about 90. |
| What gate sees of `core-config` | 12 exports. The class `Config` stays in Python. Its 12 functions whose names start with `_` are dropped **with no message**, and gate still passes with 67 of its 180 lines that can run never run (gate's 238 also count docstrings and continued lines). |
| A unit that takes `Config` (AD-3's open question) | It records, diffs and gates when each configuration is recorded as a plain `dict`: five functions of `network.py`, 1,055 of 1,055. |
| The same with real `Config` objects | **Wrong answers, with no message.** The recorder hands the original a `dict` with the keys `$object` and `attrs`, so `net_mode` of a router records `"bridge"`. |
| CPython-only texts under `--messages` (AD-5) | With the generated inputs, 2,638 of 4,441 cases of `network.py` are such texts. With a `domain` for each parameter, none, and its coverage goes from 36 % to 78 %. |
| A unit that returns texts of the catalog | `runtime` fails: the embedded `es.json` holds 8 recorded texts (`validate_value`). With the catalog out of the unit, 19 of 19 checks, 287 of 287 cases; `core-i18n` passes too. |
| Sets and bytes (`discovery.py`) | Sets cross as `{"$set": […]}` in any order, and bytes as `Vec<u8>`: 702 of 702. The generator never makes a set: the domain gives them. |
| `build` after another unit's `build` | It can fail with "conflicts with global allocator", while `diff` stays green on the old module: the units share `~/.cache/rust-anything/target`, and the files of a `cdylib` crate carry no hash. With a target folder per unit: 15 of 15 builds. |
| CDP and LLDP with no `unsafe` written | nix 0.32 exports `sockopt_impl!`, which declares `PACKET_ADD_MEMBERSHIP` under `#![forbid(unsafe_code)]`. The prototype joins the same four groups as the Python (`/proc/net/dev_mcast`), with no promiscuous mode. |
| rustls toward an antenna | It connects to RSA 2048, RSA 1024, EC, TLS 1.2 only and 1.3 only. Its failures differ by type (table in [AD-39](#ad-39--tls-toward-an-antenna)). |
| HTTPS for the tests | A TLS front in Python before the plain simulator works for airOS 8 and 6: the Python program finds both, logs in and reads the configuration. |
| Two runs of the Python program | Their journals are equal after the normalization of AD-12, on airOS 8 and 6. |
| A static binary | With AD-20's profile, the simulator is 2.6 MB. A probe with rustls, regex, jiff, serde_json and the catalog is 2.5 MB and prints its version in 1 ms. |
| `cargo install --git` | It installs today's `airos-tui` package from a clone, with nothing published. |

**Key results.** The probe is a floor: it has no interface and no program code.

| Key result | Passable | Good | Excellent | Early reading |
|---|---|---|---|---|
| Start (OKR-1) | < 50 ms | < 20 ms | < 10 ms | 1 ms |
| Size (OKR-4) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | 2.5 MB |

## Codebase grounding

**The seven units.** Lines are counted as gate does, without blank lines and comments; the budget is 3 times those plus 50.

| Unit | Lines | Budget | Stays in Python (`--keep`), and where it goes |
|---|---|---|---|
| `core-config` | 238 | 764; 1,002 with AD-34 | `Config`, `_find` and `_merge`: ported, and proved by a live test (AD-37) |
| `core-debuglog` | 138 | 464 | `start_debug`, `stop_debug`, `debugging`, `debug_request`: `airos-tui-io` |
| `core-validation` | 114 | 392 | `QuickSetting` and `QUICK_SETTINGS`: live test. `validate_value` took 91 lines |
| `device-network` | 393 | 1,229 | `_network`, which returns an `IPv4Network`, and what changes its `Config` or returns one: ported, live test |
| `device-limits` | 369 | 1,157 | The class `DeviceLimits`, which takes a callback, and the class `Channel` (a `NamedTuple`), so also `parse_regdomain_v8` and `parse_regdomain_v6`, which return one, and `_band_of` (no message): ported, live test. `check_config` and `new_problems` are recorded with no limits, and a live test gives them some (bridged on 2026-12-17) |
| `device-client` | 1,103 | 3,359 | `AirOS` (with a message), `reachable` (`--keep`), `_tls_context` and `_multipart` (no message): `airos-tui-io` (`AirOS` in story 2.6; `_multipart` in the first epic that uploads). It depends on `core-config` and `core-i18n` only (bridged on 2026-12-17) |
| `device-discovery` | 904 | 2,762 | `local_ipv4`, `discover`, `neighbor_sockets`, `listen_neighbors`, `active_scan`, `_Pacer`, `_get`, `_identify`, `_probe_port`, `_probe_host`: `airos-tui-io`. `target_problem`, `scan_ranges`, `read_arp` and what takes or returns an `IPv4Network`: ported as C15 says, live test |

**How the Python talks to the network** ([client.py](../../../../../airos_tui/device/client.py), [discovery.py](../../../../../airos_tui/device/discovery.py)):

- `AirOS._raw` and the active search's `_get` send the same headers in the same order. They differ in `Host`: the search uses `HTTPConnection` also for HTTPS, so it sends `Host: 10.0.0.1:443`, where `AirOS` sends `Host: 10.0.0.1` (run).
- `_get` reads 64 KiB of body at most, connects in 1.5 s and waits 8 s for each read. `AirOS` waits 12 s, or what the call says.
- `_probe_port` tries HTTPS first on a port that ends in 443, then HTTP on the same port; the other way round elsewhere. A timeout ends the port, and the second round asks again. Any other failure tries the other protocol.
- The active search spaces its new connections at 40 a second over 64 threads, and asks once more those that did not answer.
- Ubiquiti discovery leaves through one interface at a time with `IP_PKTINFO`, every 0.8 s. A range of no local network is swept address by address, twice.
- CDP and LLDP use two raw sockets in all, which hear every interface but `lo`. They need root or `CAP_NET_RAW`; without it, the search goes on and says so.
- `--discover` ends with 0 when it found an antenna, 1 when it found none and 2 for a bad target. Its list goes to standard output and everything else to standard error. Ctrl+C shows what was found so far.

**What E01 leaves ready:** `airos_tui_sim::server::make_server` and `Simulator::spawn`, public, start a simulator inside a test; the journal (C2); `--discovery` and `--announce`; `tests/compare_sims.py`'s way of running a program in a namespace.

## Story seam contracts

[contract.yaml](contract.yaml) is the canonical form of C8 to C15. Numbers go on from E01's C7.

| Contract | What it fixes | Consumed by |
|---|---|---|
| **C8 — HTTP transport** | `airos-tui-io`'s one request: headers, `Host`, limits, when a body ends, errors | `AirOS`, the active search; E08's Ubiquiti client |
| **C9 — `AirOS` client** | `new`, `raw`, `probe`; cookies and CSRF token; what each later epic adds | E03 to E08 |
| **C10 — Errors** | The error enum, and the map from a unit's `Err` text | Flows and the interface, from E03 |
| **C11 — Clock and stop** | The `Clock` trait, the stop flag | Discovery, flows, tests |
| **C12 — Journal comparison** | `tests/compare_journals.py`: how it runs both programs, what it normalizes, its exit codes | Every epic from E02 |
| **C13 — Catalog** | `airos-tui-catalog` and `core-i18n`'s `install` | Both binaries, every later epic |
| **C14 — Command line** | The options of this epic's `airos-tui`, its outputs and exit codes | `bench.py`, the e2e scenarios, E03 |
| **C15 — What discovery's unit gives** | The functions of `device-discovery` that `airos-tui-io::discovery` calls, and which `_names` each module exports | The two builders of discovery; E03 |

## Component and state flows

**Crates of this epic.** Bold ones are new; the simulator's are E01's.

```mermaid
flowchart BT
  I18N["core-i18n: tr(), install()"]
  CFG["core-config: Config, Python's helpers"] --> I18N
  DBG["core-debuglog"] --> CFG
  VAL["core-validation"] --> CFG
  NET["device-network"] --> VAL
  LIM["device-limits"] --> NET
  CLI["device-client"] --> CFG
  DIS["device-discovery"] --> CLI
  IO["<b>airos-tui-io</b>: transport, TLS, AirOS, discovery's sockets, Data folder, debug log, errors, clock"] --> DIS
  IO --> DBG
  CAT["<b>airos-tui-catalog</b>: es.json"]
  BIN["airos-tui: command line, both binaries"] --> IO
  BIN --> CAT
  BIN --> LIM
  SIM["airos-tui-sim"] --> CAT
  BIN -->|"feature simulator"| SIM
  IO -.->|dev-dependency| SIM
```

**A search** (`--discover --active-scan`), each worker on its own thread:

```mermaid
sequenceDiagram
  participant M as main
  participant U as Ubiquiti discovery
  participant N as CDP and LLDP
  participant A as active search (pool of 64)
  M->>M: parse, install the catalog, check the target
  M->>N: open the raw sockets (no privilege: say so, go on)
  par
    M->>U: ask every 0.8 s until the timeout
  and
    M->>N: listen for up to 65 s
  and
    M->>A: first round, then who did not answer
  end
  Note over M: Ctrl+C sets the stop flag: main shows what was found within 0.5 s
  U-->>M: answers
  N-->>M: announcements
  A-->>M: webs, notes, addresses with an unsupported TLS
  M->>M: merge, keep airOS only, print the list, then the notes
```

**What one port's answer means** (AD-41), where a new state, `tls`, joins the Python's five:

```mermaid
flowchart TD
  C{connect} -- refused --> CL["closed: next port"]
  C -- no route --> AB["absent: no more ports of this address"]
  C -- no answer --> NO["'' : next port"]
  C -- open --> F["first protocol: HTTPS on a port that ends in 443, else HTTP"]
  F --> ID{what comes}
  ID -- "airOS 8 or airOS 6" --> W["web: an antenna, found"]
  ID -- "another web" --> X["web: no antenna, next port"]
  ID -- "it only sends to its own HTTPS" --> R["asked there, once"]
  ID -- "a TLS not supported" --> T["tls: noted, next port"]
  ID -- "a timeout" --> NO
  ID -- "any other failure" --> S["the other protocol, once; then open, next port"]
```

An address with an `absent` or a `''` is asked once more in the second round; the other states are final.

**Where each part is proved:**

| Lane | What it proves | Where it runs |
|---|---|---|
| `gate` of each unit | What crosses the bridge (INV-2) | Locally; `rust/audit.jsonl` |
| Live tests against the Python (AD-37) | `Config`, and the functions that change or return one | `cargo test` of each unit, locally and in CI |
| `cargo test` of `airos-tui-io` | The transport, `AirOS`, TLS's failures, the stop flag, file modes | Locally and in CI |
| `tests/compare_journals.py` (AD-43) | The requests and datagrams of `--discover` (INV-1) | Locally and in CI |
| `tests/test_neighbors_netns.py` with the Rust program | CDP, LLDP and the broadcast, with no traffic on the host's networks (INV-3) | Locally and in CI |
| `tests/test_networks_netns.py` with the Rust program | C15's networks, with several addresses on an interface; no IPv4 address; webs that never end their answer | Locally and in CI |
| `bench.py --only start,size` on the released binary | Start and Size | The uConsole, at the release |

**Build order** (sequencing only; `bmad-build` plans the tasks):

1. The ground: a target folder per unit (AD-33), `airos-tui-catalog` (AD-35), `__all__` (AD-37); the four units of E01 gated again.
2. `core-config` (AD-34; it needed no `[[size]]` decision).
3. `core-debuglog` and `core-validation`; then `device-network`, `device-limits`, `device-client` and `device-discovery`, in that order.
4. `airos-tui-io`: errors, clock, Data folder, debug log, transport, TLS, `AirOS`.
5. Discovery's sockets, then the active search.
6. The command line, then the journal comparison.
7. The release workflow, and the first 0.x.

## Invariants and decisions

Local decisions go on from E01's AD-32. Each was checked against the Passable and Good bounds of OKR-1 and OKR-4: the [early reading](#context-and-inherited-spine) is 1 ms and 2.5 MB, and none adds more than a small crate to the binary.

| Decision | Invariant | How it holds |
|---|---|---|
| AD-38, AD-39, AD-41, AD-43 | Same behavior toward the antenna (INV-1) | The same headers, order and `Host`; both programs' journals compared |
| AD-34, AD-36, AD-37 | Done at the gate (INV-2) | No check is loosened: `core-config` fitted its budget (AD-34's note). Live tests cover what gate does not see |
| AD-40, AD-42 | No traffic to real devices (INV-3) | Namespaces and 127.0.0.0/8 |
| AD-44 | No secrets in files (INV-4), same data folder (INV-5) | One owner of the folder, 0700 and 0600; redaction in the unit |
| AD-45 | Nothing else to install (INV-6) | Static musl binaries |
| AD-40 | What the compiler checks (INV-7) | `#![forbid(unsafe_code)]` in every product crate |
| AD-35, AD-39 | Two languages (INV-9) | One catalog; each new text with its Spanish |

### AD-33 — A target folder for each unit
- **Binds:** E02 to E08
- **Prevents:** a `build` that fails because of another unit's, and a `diff` that passes on the module of before.
- **Rule:** `build`, `diff` and `gate` run with `CARGO_TARGET_DIR` set to the unit's own `target/`. One script sets it, locally and in CI: `rust/unit.sh UNIT COMMAND…` runs the commands in order and stops at the first that fails.
- **Rule:** The story that adds it puts it in `rust/RULES.md` and in `AGENTS.md`.
- **Why:** measured (see Context). The fault needs a warm cache, so CI has not seen it. A folder takes 0.5 to 1.1 GB, so CI deletes each one after its unit.

### AD-34 — `core-config` keeps its own helpers, over its budget
- **Binds:** E02 to E08; amends AD-4's budget
- **Prevents:** a program that shares Python's helpers with the simulator, where no comparison of both would see a fault.
- **Rule:** `core-config`'s `src/port/py.rs` holds the helpers of the program's units. It starts as a copy of what `core/` and `device/` need of `sim-data`'s. AD-19 stays as it is.
- **Rule:** IF `core-config` goes over its budget, THEN `rust/obligations-decisions.toml` gives it a `[[size]]` with `max = 4`, 1,002 lines, and `rust/DECISIONS.md` its `ADR-001`. The maintainer accepted it on 2026-12-17, and confirms the entry at the unit's first gate, because the tool reserves that file for a person.
- **Rule:** IF the unit exceeds 1,002 lines, THEN the builder stops and asks.
- **Rule:** Each helper is compared with CPython in `tests/`, as `sim-data`'s are.
- **Rule:** No JSON writer goes in: no module of `core/` or `device/` writes JSON. serde_json's `PrettyFormatter` writes `recent.json` (indent 1, in `airos-tui-io`) and the `--json` list (indent 2, in `airos-tui`) as the Python does. `auto-update.json`, in one line and in ASCII, is E08's.
- **Note (2026-12-17, story 1):** the `[[size]]` is not signed. Neither file exists. `core-config` passed gate with 735 lines (756 since story 3), and the budget with no decision is 785: 3 times the 245 lines of `core/config.py`, its `__all__` included, plus 50. The maintainer decided to keep the normal budget, and is asked again when a later unit's helpers go over it. `max = 4` would now allow 1,030 lines; the 1,002 above is the figure they accepted.
- **Why:** 856 lines measured, and about 90 more for the later units. A plain crate of helpers would count in every unit, and the simulator's unit would tie the program to it. The cost is about 400 repeated lines.

### AD-35 — The catalog lives in a crate, and the binaries install it
- **Binds:** E02 to E09; amends AD-17 and AD-19, and E01's C6
- **Prevents:** a unit that returns messages and cannot pass gate.
- **Rule:** `airos-tui-catalog`, a plain crate under `rust/crates/`, holds `es.json` and gives its text. Nothing else is in it.
- **Rule:** `core-i18n` embeds nothing. Its `install(json)` takes the catalog, before `set_language`. Without it, every text is its English msgid. A test that wants Spanish installs it first.
- **Rule:** Only product crates depend on `airos-tui-catalog`: `airos-tui` and `airos-tui-sim`. No unit does. It joins `core-i18n` as the second crate that the simulator may take (AD-19).
- **Rule:** No unit includes a file from outside its crate, in its tests either: a test reads it at run time. With an `include_str!`, gate says "passed" and the unit then counts whole in its dependents' `size`.
- **Rule:** `rust/airos-tui/tests/catalog.rs` reads the new path. A change of `es.json` gates no unit any more: the story that moves it also corrects "Gated again" in `rust/RULES.md`.
- **Rule:** A text that only the Rust uses goes only in this crate's `es.json`: `tests/test_i18n.py` fails on an entry of the Python's that no Python code uses.
- **Why:** gate's `runtime` refuses an embedded file that holds three recorded values, and `validate_value` records eight. The units record in English, where the catalog is not used.

### AD-36 — How a unit that takes `Config` is recorded
- **Binds:** E02 to E08
- **Prevents:** recordings that hold wrong answers, and gates that prove CPython's error texts.
- **Rule:** A recorded configuration is a plain `dict` of texts, never a `{"$object": "Config"}`. `--from-tests` is not used on a unit that takes `Config`.
- **Rule:** Each such unit's `rust-anything.json` has a `domain`: a seeded `generator` script in the unit's folder, with configurations, odd values, non-ASCII texts and, where a parameter takes one, `{"$set": …}`.
- **Rule:** A domain never lists every value of every parameter: held-out needs something new to try.
- **Rule:** An export that changes its `Config`, returns one, or calls more of it than `get`, `keys` and `in`, is kept in Python and proved by AD-37.
- **Rule:** In Rust, `core-config` gives `Config::from_value`, and a port turns its `serde_json::Value` into a `Config` there.
- **Rule:** A parameter whose size drives the original's time has its values in the domain: `js_to_fixed` with a generated `digits` hangs 10 s a case.
- **Why:** measured (see Context). By a static reading, 14 of the 100 public functions over `Config` need a real one, and 4 return one.

### AD-37 — What gate does not see is compared with the Python
- **Binds:** E02 to E08
- **Prevents:** code that passes gate and that nothing ever ran.
- **Rule:** On the `rust-port` branch, each module of this epic's units gets an `__all__`: every public name, and the `_names` that C15 lists for it, which another module or a product crate calls. `core/i18n.py` and the simulator's modules get none. `tests/_common.py`'s `_defined` leaves `__all__` out.
- **Rule:** What still does not cross the bridge has a live test in the unit's `tests/`: the same inputs to the Rust and to `python3 -I` on the repository's module, as E01's AD-26 does. `Config` has one for its parsing on both flavors, `repeated`, `text`, `diff`, `set` and `delete`.
- **Rule:** In the story of a unit, the plan lists what `bridge` dropped. The tool does not say it: the builder compares the module's functions with `rust-anything.json`.
- **Rule:** The live tests fail when `python3` is missing. At E09 they become fixtures.
- **Rule:** The spine's conventions and `rust/RULES.md` hold this rule and AD-36's, because E03 and E05 port 15 more units.
- **Why:** of the 180 lines of `core/config.py` that can run, 67 never ran under a passing gate.

### AD-38 — One transport, two callers
- **Binds:** E02 to E08
- **Prevents:** a second HTTP stack in discovery, and a `Host` or a header order that differs from the Python's.
- **Rule:** `airos-tui-io::http` sends one request over a stream it opens or is given, as C8 says. `AirOS` and the active search call it; nothing else opens a connection to a web.
- **Rule:** `airos-tui` makes the User-Agent from its own version and passes it to `AirOS` and to the active search (AD-7). `airos-tui-io` never reads its own version.
- **Rule:** The caller says which port `Host` leaves out: `AirOS`, its scheme's; the active search, always 80, as the Python does.
- **Rule:** A body ends at its `Content-Length`, at its last chunk or, with neither, at the end of the stream. Only in that last case is an end with no `close_notify` a normal one.
- **Rule:** With a body limit (the active search), a body that ends before its `Content-Length` is given as it came, as the Python's `read(65536)` does. Without one, it is a bad answer.
- **Rule:** A read that the timeout cuts comes as `WouldBlock` or `TimedOut`: both are the timeout.
- **Why:** embedded webs often close with no `close_notify`; rustls reports it as `UnexpectedEof` after every byte has arrived (run).

### AD-39 — TLS toward an antenna
- **Binds:** E02 to E08; completes AD-13
- **Prevents:** an antenna with an old TLS that looks switched off.
- **Rule:** The verifier accepts any certificate and any signature without calling rustls's own checks, which refuse RSA 1024.
- **Rule:** One function builds the provider from `rustls::crypto::ring` with `#[expect(deprecated)]`: rustls 0.23.48 deprecated it for lack of post-quantum algorithms, which no antenna has.
- **Rule:** A failed handshake is told by its type, never by its text:

  | What rustls gives | What it is |
  |---|---|
  | `AlertReceived(_)`, `PeerIncompatible(_)` | A TLS that this version does not support |
  | `InvalidMessage(_)` | No TLS there: plain HTTP, SSH… |
  | `WouldBlock`, `TimedOut` | No answer in time |
  | Any other | A failure, told with its text |

- **Rule:** `AirOS::probe` remembers an unsupported TLS. IF the web over HTTP does not answer either, or only sends to that HTTPS, THEN the error is the first text of the table below. With `https://` typed, it is the error at once, with no request over HTTP, as in the Python.
- **Rule:** In that text, `{url}` is `http://` and the host, without the port typed.
- **Rule:** IF the port of the unsupported TLS also answers in the clear, as a web that wants TLS may with a 400, THEN it is that error too, and no web over HTTP (the maintainer, 2026-12-18).
- **Rule:** Any request of `AirOS::raw` that fails with an unsupported TLS gives that text, not only `probe` (the maintainer's decision of 2026-12-18). `probe` goes where an HTTP sends without asking there, as the Python does: with `http://` typed, or with a redirect to another port, it is the next request that finds the old TLS.
- **Rule:** The active search tells the addresses with an unsupported TLS in one note after its list, without those that the list already shows. The note does not call them antennas: nobody can tell.

| Text (msgid) | Spanish |
|---|---|
| `{host} answers over HTTPS with a TLS that this version does not support. Turn on its web over HTTP and connect to {url}, or use airos-tui 2.x (the Python version, on PyPI).` | `{host} responde por HTTPS con un TLS que esta versión no admite. Activa su web por HTTP y conéctate a {url}, o usa airos-tui 2.x (la versión en Python, en PyPI).` |
| `{count} address(es) answer over HTTPS with a TLS that this version does not support: {addresses}. airos-tui 2.x (the Python version, on PyPI) can open them.` | `{count} dirección(es) responden por HTTPS con un TLS que esta versión no admite: {addresses}. airos-tui 2.x (la versión en Python, en PyPI) puede abrirlas.` |

- **Why:** the Python connects to webs with TLS 1.0, RSA key exchange or CBC suites only, and rustls does not (run). The maintainer chose the note, and accepted both texts, on 2026-12-17.

### AD-40 — CDP and LLDP as the Python hears them
- **Binds:** E02, E03; settles E01's AD-30 for receiving
- **Prevents:** promiscuous mode, `unsafe` in the project's code, and a test that passes with no group joined.
- **Rule:** rustix opens the two `AF_PACKET` raw sockets (`eth::LLDP`, `eth::P_802_2`). nix's `sockopt_impl!` declares `PACKET_ADD_MEMBERSHIP`; nix joins the four groups on every interface but `lo`, polls and receives with `LinkAddr`.
- **Rule:** Frames of type `PACKET_OUTGOING` are left out.
- **Rule:** The module stays under `#![forbid(unsafe_code)]`. The macro expands to `unsafe` inside our crate; the maintainer accepted on 2026-12-17 that INV-7 is about the code we write.
- **Rule:** The namespace suite is `tests/test_neighbors_netns.py`, which takes the Rust program from `AIROS_TUI_BIN`. Its ARP case goes on with the Python simulator, at 10.77.0.5, which the Rust one refuses; E09 decides what replaces it.
- **Rule:** With the Rust program, that suite also checks the four groups in `/proc/net/dev_mcast`. A veth has no filter: frames arrive there with no group joined.
- **Why:** the same sockets, groups and silence as the Python's (compared in a namespace). pnet_datalink would leave lines in the kernel's log and use far more CPU on a busy link.

### AD-41 — Discovery: the unit decides, `airos-tui-io` asks
- **Binds:** E02, E03
- **Prevents:** parsing or merging written again beside the sockets, and a search that Ctrl+C cannot stop.
- **Rule:** `device-discovery` holds what has no I/O: parsing, plans, merging, the list and its JSON. `airos-tui-io::discovery` opens the sockets and calls it. C15 lists the functions between both.
- **Rule:** A Python function that mixes both stays in the unit, and takes its I/O as a parameter: a resolver, the interfaces, the text of the ARP table.
- **Rule:** The interfaces come from nix's `getifaddrs`: every IPv4 address of each interface, by interface in index order and then in the kernel's, leaving out 127.* addresses. An address is of the interface that its label names, up to its `:`. No address at all, which the program says, is told apart from addresses that cannot be read.
- **Rule:** The port's states are the Python's five and `tls` (AD-39), as the flowchart of [a port](#component-and-state-flows) has them. A redirect to its own HTTPS is followed once: IF that fails with neither a timeout nor an unsupported TLS, THEN the port is another web.
- **Rule:** One stop flag ends a search. signal-hook sets it at the first Ctrl+C; the second one ends the program with status 130.
- **Rule:** Each worker puts what it finds in a shared list as it finds it. With the flag set, the main thread stops waiting within 0.5 s and shows that list.
- **Rule:** Every loop, every `poll` and every wait for a turn looks at the flag at least every 0.2 s. A worker inside a connection or a read is left behind, as the Python does.
- **Rule:** The time between connections is the `Clock`'s (C11), so a test of the pace waits for nothing.
- **Known difference:** a static musl binary resolves names with `/etc/hosts` and DNS only. Names that the host resolves another way, such as `antenna.local` through mDNS, do not resolve. The maintainer accepted it on 2026-12-17; the story that builds discovery writes it in `docs/design.md`.

### AD-42 — HTTPS in the tests is a TLS front
- **Binds:** E02 to E09
- **Prevents:** TLS inside the simulator, and rustls tested only against itself.
- **Rule:** `tests/tls_front.py` ends TLS with Python's `ssl`, that is OpenSSL as the antennas have, and passes the bytes to a plain simulator. It needs no third-party package, and stays after E09.
- **Rule:** It takes the TLS versions, the ciphers and the key type, so the failures of AD-39 are tests.
- **Rule:** It listens at the simulator's own address. Its certificates are made at each run, in the test's temporary folder (INV-4).
- **Why:** it works with both airOS versions (run). It does not follow a simulator that changes its address, which no test of HTTPS needs.

### AD-43 — The journal comparison
- **Binds:** E02 to E09; builds AD-12's script
- **Prevents:** a request that differs and that no scenario shows.
- **Rule:** `tests/compare_journals.py` runs the Python and the Rust program with the same arguments, each in a namespace of its own with a fresh Rust simulator and the same `--seed`, and compares the two journals as C12 says: the HTTP entries in order, and the datagrams in order, apart, because two threads send them.
- **Rule:** Each case names the exit code of the program, the same for both, and an entry that the journal must have. The script fails on a difference, and also when one of those is missing or a simulator ended by itself. Story 18 of E01 is the reason.
- **Rule:** The simulator neither sends to HTTPS nor passes for another web. For those cases the script starts a stub of its own, which writes C2's `http` entries.
- **Rule:** Its own tests show two runs of the Python as equal, and a header changed, moved or missing as different.
- **Rule:** This epic's cases: airOS 8 and 6, over HTTP and through the TLS front; an HTTP that only sends to HTTPS; a web that is no antenna; a closed port; Ubiquiti discovery of one address and of a range.
- **Rule:** CI's `rust` job builds `airos-tui`, and runs this script and the namespace suite with it. The same change names both in `AGENTS.md`, as finding F32 asks.

### AD-44 — The binary's own code
- **Binds:** E02, E03
- **Prevents:** the simulator's argparse clone in the program, and two owners of one file.
- **Rule:** `airos-tui`'s command line is a short parser on lexopt: C14's options, no abbreviations, no argparse layout. Its texts are the Python's msgids where they say the same.
- **Rule:** `--version` prints before the catalog is installed, and reads no file (OKR-1).
- **Rule:** The path of the Data folder comes from a function of `core-config`. `airos-tui-io` creates and opens its files, with the spine's modes.
- **Rule:** The debug log's text is `core-debuglog`'s (headers, bodies, redaction); opening, the 20 MB limit and the lock are `airos-tui-io`'s. Its time is jiff's.
- **Rule:** The panic hook only writes `last-error.txt`. In `--discover`, the main thread ends with status 1 when it or a worker panicked. From E03, AD-18 rules the interface.
- **Rule:** `airos-tui-io`'s tests start simulators in their own process through `make_server` and `spawn`, each at an address of its own from 127.0.0.180 to 127.0.0.199. They end with the test's process, so nothing needs to stop them.

### AD-45 — The 0.x releases
- **Binds:** E02 to E08; amends AD-20
- **Prevents:** thirty crate names that would stay for ever, and a Rust release that starts the PyPI workflow.
- **Rule:** A 0.x is a GitHub release with the tag `rust-v<version>`, made with `--latest=false`, so the Python's stays the latest. It carries the static musl binaries of `airos-tui` and `airos-tui-simulator` for both architectures, and a `SHA256SUMS`.
- **Rule:** A new workflow, started by the tag that the maintainer pushes, checks it against `rust/airos-tui/Cargo.toml`. It builds each architecture on its own runner (`ubuntu-24.04`, `ubuntu-24.04-arm`) with `musl-tools`, and checks that each binary is static and prints that version. It leaves the release as a draft, and the maintainer publishes it.
- **Rule:** `publish.yml`'s `build` job runs only for a tag that starts with `v`. The change goes in `rust-port`, whose copy of the file a `rust-v` tag uses.
- **Rule:** The profile of AD-20 stays as it is, and goes in `rust/Cargo.toml`. E03 looks at it again only if Live CPU (OKR-3) asks for it.
- **Rule:** `bench.py` gets `--only start,size`, which starts no simulator and no screen: this epic's binary has none. The maintainer runs it on the released aarch64 binary and writes both numbers in the release's notes.
- **Rule:** README.md's install section gains the binary, with its `sha256sum -c`, and the `cargo install` line below.
- **Rule:** Releases are built in CI, never by hand: a local binary holds the paths of the builder's home.
- **Rule:** Nothing goes to crates.io before E09. Until then, Rust users run `cargo install --git https://github.com/Nibblex/airos-tui --branch rust-port airos-tui`.
- **Why:** the maintainer's decision of 2026-12-17. The units exist because gate asks for one a module; with the Python gone, E09 can join them and publish a few crates. Publishing 15 new ones takes 90 minutes at least by crates.io's limits, and each 0.x would upload them all again.

## Stack

New dependencies of the released program, read on crates.io on 2026-12-17:

| Name | Version | Use |
|---|---|---|
| rustls | 0.23.49, with `ring`, `std`, `tls12` and no default features | TLS (AD-13, AD-39) |
| ring | 0.17.14 | rustls's provider |
| nix | 0.32.0 | `IP_PKTINFO`, `getifaddrs`, the packet sockets' groups and reads (AD-40) |
| rustix | 1.1.6 | Opens the packet sockets with their protocols (AD-40) |
| dns-lookup | 4.0.2 (2026-12-18) | `getaddrinfo` for IPv4 alone, as the Python asks it: std's asks for both families (AD-41) |
| signal-hook | 0.3.18 | Ctrl+C as a flag (AD-41); crossterm 0.29 takes the same one in E03 |
| lexopt | 0.3.2 | The command line |
| jiff | 1.1.1 | Local time in the debug log and `last-error.txt` (AD-31) |

webpki-roots waits for E08, its first user. `pnet_datalink` stays in the simulator, which sends with it.

## Spine impact and deferred

**Spine amendments**, which the maintainer's decisions of 2026-12-17 bring:

| What changes | Why |
|---|---|
| AD-4: `core-config` may take 1,002 lines with a signed `[[size]]`, not needed so far; it writes no JSON | AD-34 |
| AD-5: the inputs of a unit that takes `Config` come from a domain | AD-36 |
| AD-13: the provider's deprecation; the failed handshake's texts | AD-39 |
| AD-17, AD-19, and the convention "Gated again": the catalog is `airos-tui-catalog`'s, and the simulator may take it | AD-35 |
| Conventions: a target folder per unit; `__all__`, domains and live tests | AD-33, AD-36, AD-37 |
| AD-20: nothing on crates.io before 3.0.0 | AD-45 |
| E01's AD-30: nix can receive CDP and LLDP | AD-40 |
| Context: the tests' `$object` recordings of a `Config` are wrong | AD-36 |
| Contract index: C8 to C15 settled here | [contract.yaml](contract.yaml) |

**For the product owner**, when she slices this epic:

- `Done when`'s first line: GitHub only, with the tags of AD-45. The touch point "GitHub releases and crates.io" follows, and so do E09's notes and two lines of the [initiative](../../../initiative-rust-port.md): E02's row and its own touch point.
- Its fourth line: Ubiquiti discovery finds the simulator with `--target 127.0.0.1`. A broadcast does not reach it (F36).
- Its last note: the released rust-anything 6.1.0, not a patched one (F36).

**For the PRD's owner:** its line on E02 and its distribution section say that the first 0.x goes to crates.io too.

**The epic's open questions, settled here:**

| Question in the epic's Notes | Settled by |
|---|---|
| The release profile's values | AD-45: AD-20's, with 1 ms and 2.5 MB measured on a probe |
| The message for an unsupported TLS | AD-39, with its Spanish |
| A unit that takes `Config` | It gates, with plain dicts (AD-36) |
| `core-config`'s budget | AD-34 |
| The comparison script, `AirOS`, the error enum, `Clock` | C8 to C12; discovery's seam, C15 |
| How many CPython-only texts | None, with a domain (AD-36) |
| How CDP and LLDP are received | AD-40 |
| Whether the simulator serves HTTPS | No: a front does (AD-42) |

**The retrospective's F21 and the deferred work:**

| Item | Settled by |
|---|---|
| Python's helpers and local time, out of reach under AD-19 | AD-34; jiff again, some 20 lines (AD-44) |
| The argparse clone has no positionals, groups or `--version` | AD-44: it is not used |
| An in-process simulator never stops | AD-44: one address a test |
| Nothing is ready for crates.io | AD-45 |
| `str.isdigit` written in the simulator (deferred work) | It stays there (AD-19). The program needs `is_digits`, ASCII only |
| `exclude: units/*`, the budget of `sim-data`, `runtime` and the catalog, Spanish texts of the device, lexopt and httparse in the simulator (deferred work) | Corrected on 2026-12-17 in the spine, E01's design and `RULES.md` |

**Deferred to `bmad-build`:** the fields of each struct beyond the contract; the generators' values; the order of the functions inside a unit; the workflow's YAML; the sizes of buffers.

**Deferred to other epics:**

| Decision | Owner | Revisit when |
|---|---|---|
| `login`, `connect` and the requests of each page in `AirOS` | E03, then each epic | Its first screen |
| Whether the units are joined into fewer crates, and their names on crates.io | E09 | The Python is retired |
| ring or another provider, when rustls drops it | The first epic that updates rustls | rustls 0.24 |

## Open questions

- **OQ-9 — TLS on older airOS 8 releases** (the spine's): still unknown. Nothing waits for it: AD-39 tells the user in either case.
- **The name `airos-tui` on crates.io:** free on 2026-12-17. Somebody could take it before E09; crates.io forbids keeping a name with an empty crate. The maintainer accepted the risk.
