---
epic: epic-binary-and-discovery
date: 2026-12-19
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Retrospective: Binary and discovery (E02)

## Epic summary

- **Epic:** [Binary and discovery](epic-binary-and-discovery.md), 10 tickets, every one `done`; none at `built`, none unfinished.
- **The maintainer's going-in concern:** the size and order of the code.
- **Ranges** (each from its plan's `baseline_revision` to the next one's). Lines added and deleted without planning documents, recorded cases, lock files and the generated bindings:

| Story | Range | Lines | Largest file | Risk |
| --- | --- | --- | --- | --- |
| 1 | `888ab2a..d9aec3c` | +3,649 −74 | `core-config/tests/config.rs`, 718 | high |
| 2 | `d9aec3c..cdad7fd` | +5,277 −31 | `device-network/rust-anything.json`, 725 | medium |
| 3 | `cdad7fd..ef83a35` | +5,523 −7 | `device-limits/src/port/limits.rs`, 909 | medium |
| 4 | `ef83a35..8b04036` | +3,985 −3 | `device-discovery/tests/discovery.rs`, 664 | medium |
| 5 | `8b04036..da8e98c` | +1,708 −1 | `airos-tui-io/tests/debug.rs`, 431 | medium |
| 6 | `da8e98c..8a18006` | +3,344 −15 | `airos-tui-io/tests/airos.rs`, 752 | high |
| 7 | `8a18006..a1f6639` | +3,025 −120 | `airos-tui/tests/cli.rs`, 650 | high |
| 8 | `a1f6639..fe9aa23` | +1,718 −97 | `airos-tui-io/tests/active.rs`, 655 | medium |
| 9 | `fe9aa23..5fa54e5` | +1,236 −176 | `tests/test_compare_journals.py`, 548 | medium |
| 10 | `5fa54e5..7f2a3c7` | +746 −11 | `tests/test_release.py`, 276 | medium |

- **Trace** (`tickets.py trace`): 65 of 65 requirements covered, OKR-1 and OKR-4 mapped, no dangling id, every ticket with its plan. It reports `clean: false` only because story 5's plan leaves `airos_tui/screens/app.py` and `docs/design.md` out of its `context:`.
- **Evidence read:** the epic, its architecture and contract, the 10 tickets and plans, the CI runs, the code at `7f2a3c7`, and the published release `rust-v0.1.0`.
- **Who looked:** six read-only agents with no part in the stories: size and order, duplication, requirements, and `bmad-review`'s three code lenses. The behavior check ran apart from them. Each finding below was checked again in the code, the documents or a run.
- **What was left out:** the three lenses read the product crates, the Python tools and the workflows (12,884 lines). The units' ports, which `gate` proves, were only their context.

## Findings

`io/` is `rust/crates/airos-tui-io/`, and `app/` is `rust/airos-tui/`. Sources: size and order (A), duplication (D), requirements (R), adversarial (V), edge cases (E), verification gaps (G), the behavior check (B), the plans and CI (S). Dispositions: **fix** (its action in brackets), **defer** (with who picks it up), **accept**.

### Code: size and order

No file repeats E01's `device.rs` (1,678 lines): the largest is `limits.rs`, 909, which mirrors one Python module. The risk is in what E03 adds next.

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F1 | **`io/src/airos.rs` is set to become the next `device.rs`.** It has 449 lines and carries the first few methods of the Python class `AirOS`, which has 78 in 1,065 lines. The contract says that E04 to E08 add each page's requests to it (C9), and no document says in which files. | A | fix [1] | An epic's architecture says where the code of each page goes |
| F2 | E01's rules of order (one copy of each helper, no module cycles, no file over 900 lines) bind only the simulator (E01-REQ-64, E01's `Done when`). Nothing binds `airos-tui-io`, `airos-tui` or the future `airos-tui-flows`. | A | fix [1] | Those rules in the spine, for every product crate |
| F3 | **`discover::run` does ten things in 141 lines** (`app/src/discover.rs:59-199`): it reads the target, plans, checks, takes Ctrl+C, opens the sockets, says what it will do, builds three searches, waits, joins the results and shows them. | A | fix [2] | — |
| F4 | `discover.rs` also holds what is not a search: `USER_AGENT`, `stop_at_ctrl_c`, `is_ignored`, `wait_for` and `failed`. It imports `close_log`, `say` and `write` from `lib.rs`, which imports it: a cycle. E03 needs `USER_AGENT` and the stop for its screens. | A | fix [2] | F2's rule |
| F5 | Two more cycles: `http.rs` with `tls.rs` (`Failure` and `Source` one way, `rustls_error` and `failed` the other), and `device.rs`, `packets.rs` and `plans.rs` in `device-discovery`. | A | fix [2] for the first; accept the second: it is inside one gated unit | F2's rule |
| F6 | `io/src/discovery.rs` is also the base of the other two searches: `Found`, `if_names` and `ready` are used by `neighbors.rs` and `active.rs`. | A | fix [2] | — |
| F7 | The `Clock` reaches only the active search. `discover` and `listen_neighbors` call `SystemClock` directly, so their tests wait for real time (E02-REQ-27). | A, R | defer: to E03, whose discovery screen runs them | — |
| F8 | `stop_at_ctrl_c` serves one search for each process: its thread ends the program at the second Ctrl+C, whichever search it belongs to. E03 will search more than once. | A, E | defer: to E03 | — |
| F9 | `fmt_g` lives in `device-limits` (`limits.rs:736-761`) and is all that `airos-tui` takes from that unit. Its natural place is `core-config`, which is at 756 lines of 785: 29 are left for every helper that E03 needs. | A | fix [1]: the architecture decides where E03's helpers go | The budget is looked at when an epic is designed, not when it runs out |
| F10 | Public code that nothing in the product calls yet: `AirOS`, `recent`, `DataDir::backups`, and the timeouts for support files and firmware. | A | accept: E03 and E04 use them | — |

### Code: the same thing written again

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F11 | **`tests/common/mod.rs` is copied into six program units** (677 lines; four copies are identical), besides the simulator's two. E03 gates 11 more units. | D | fix [2] | A test helper that a second unit needs goes to a shared dev crate |
| F12 | A request with its debug-log entry is written twice: `io/src/airos.rs` (`raw`) and `io/src/active.rs` (`get`). | D | fix [2] | — |
| F13 | A web's address, with its brackets and its port, is built in `recent.rs:67-74`, `http.rs:240-247`, `active.rs:177` and `:395`, and `airos.rs:201-208`. | D | fix [2] | — |
| F14 | `discover.rs`'s `antennas` filters with `is_airos` in a loop: `device-discovery` already exports `airos_only`. | D | fix [2] | — |
| F15 | Test helpers: `Scratch` four times (`app/tests/catalog.rs:397`, `app/tests/cli.rs:37`, `io/tests/common/mod.rs:36`, `core-config/tests/config.rs:467`), `journal()` twice (`active.rs:354`, `airos.rs:495`) and `get()` twice (`http.rs:21`, `tls.rs:22`). | D | fix [2], with F11 | — |
| F16 | `tests.yml` and `release-rust.yml` repeat the steps that install the toolchain and run the three comparisons. | D | accept: the second runs them on other binaries | — |
| F17 | Two functions called `https_port`, with different rules (`airos.rs:440`, `plans.rs:402`). | D | accept: the Python has both, one for each caller | — |

### Behavior

F18 to F20 are the same in the Python program.

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F18 | **An interface's second IPv4 network is never searched, and nothing says so.** With `10.0.0.5/30` and `192.168.1.2/29` on one interface, both programs ask one address. A second address is the usual way to reach an antenna with factory settings. | E, B | fix [6], in both programs | — |
| F19 | With no IPv4 address at all (a cable with no DHCP), both say "asking 0 addresses" and then blame the antenna, its network or a firewall. | E, B | fix [6], in both programs | — |
| F20 | **One web that sends its answer byte by byte holds the active search for as long as it goes on.** The 8 s limit is for each read. In a run, the antenna beside it was listed only after Ctrl+C. | V, B | fix [6], in both programs | A limit for the whole exchange, where a request is designed |
| F21 | Ctrl+C while a name is being resolved ends the Rust program at once and does not say where `debug.log` is. The Python says it, but obeys only when the resolver gives up (10.8 s in the run) and then shows a traceback. | E, B | fix [4]: one line in `docs/design.md` | — |
| F22 | The command line words some errors differently, and `docs/design.md` does not list it: a flag with a value (`--json=1`), the quotes in `--lang`'s choices, argparse's "maybe you meant", which arguments are named as unknown, and which of several errors is told. `-hx` prints the help in the Python and is an error in the Rust. | B | fix [4]: list them | A plan's accepted differences go to `docs/design.md` in the same commit |
| F23 | `AirOS::raw` reads a body of any size, a request cannot be cancelled, and `Transport::Timeout` does not say whether the request had been sent. A write with test mode needs the last one. | V, E | defer: the first two to E03, the last to E04 | The contract says what each later epic needs from the client |
| F24 | Any TLS alert in the handshake is told as a TLS that is too old (`tls.rs`, `failed`). | V | accept: it is AD-39's table | — |

### Proof: what would let a difference through

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F25 | **CI runs `cargo test` with the runner's Python 3.12 and installs 3.15.3 only afterwards.** The HTTP answers marked for exactly 3.15.3 (`io/tests/http.rs:61-70`) and the halves that need Unicode 17 (`core-config/tests/py.rs:258`, `device-client/tests/client.rs:700`) never run there. | G | fix [3] | A test that skips part of itself says so, and CI counts it |
| F26 | The random comparison of whole programs did not exist until this retrospective. Stories 2 and 3 also compared with fresh seeds and did not keep those runs as tests, against E01's rule. | G, S | fix [3]: keep this one | The rule of E01's action 7, checked when a story closes |
| F27 | Nothing builds for musl when `Cargo.lock` or the code changes: `release-rust.yml` runs on a tag, or when itself or `check_release.py` changes. A dependency that breaks the static build is seen on the day of the release. | G | fix [3] | — |
| F28 | No kept test compares the list that both programs print for an antenna over HTTPS; `compare_journals.py` compares only what they send. | G | fix [3], with F26 | — |
| F29 | Without a test: a write that times out, a connection reset in the middle of a body, the program's own limits (1.5 s, 8 s, 64 workers) against the Python's, and that `main` installs the panic hook. | G | fix [3] where it is cheap | — |

### The release

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F30 | **The release carries no licenses of what it links.** Its five files are four static binaries and `SHA256SUMS`; the binaries hold third-party crates and musl, whose licenses ask for their notice. | V | fix [5], before the next 0.x | — |
| F31 | `docs/design.md:621-626` has `rust-v0.1.0` in its commands, and no test looks at it, as one does with `README.md` and the notes. `rust/release-notes.md` opens with "The first version". | V | fix [5] | — |
| F32 | A tag releases its commit whatever its tests said: `release-rust.yml` does not look at `tests.yml`'s result. | V | fix [5] | — |
| F33 | Nothing warns of a published advisory on a dependency. | V | fix [5] | — |

### Specification against what was built

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F34 | **Documents that would mislead E03.** The list is below. | R | fix [4] | The commit that deviates amends the document (E01's F22) |
| F35 | **Work that E02 left to others and no later epic names:** `forget_devices`, the search's progress, `reachable`, the lock for calls that log in again, and the `__all__` that E03's 11 modules lack; from E04, multipart uploads and the files that the program dates (C12). | R | fix [4]: each in its epic's file | A hand-off is written in the ticket that receives it |
| F36 | E02-REQ-11 was not met as written: no `[[size]]` was signed, because `core-config` fitted the normal budget. The maintainer decided it, and AD-34's note says so. | R | accept | — |

**The statements of F34.** SP is the spine, AR this epic's architecture, CT its `contract.yaml`.

| Where | It says | True today |
| --- | --- | --- |
| CT, C9 | one lock for each client | only the session has one, held to read or write it |
| CT, C10 | `Auth` has the device's detail | `from_unit` always leaves it empty |
| CT, C15 | `parse_arp` takes a text | it takes bytes |
| SP:47, AR:182, AR:196, AR:378 | `core-config`'s `size` is signed | it is not (AR:218) |
| SP:179 | `core-config` has 735 lines | 756 |
| SP:384, AR:214 | `DECISIONS.md` and `obligations-decisions.toml` exist | neither does |
| SP, Stack | no `jiff` | `airos-tui-io` uses it |
| AR:115 | `airos-tui-io` depends on `device-limits` | `airos-tui` does |
| The epic:169, the initiative:113 | `publish.yml` fails on each Rust tag | it builds nothing for one |
| PRD:124 | the catalog is `locales/es.json` | the Rust one is in `airos-tui-catalog` |
| PRD:278, PRD:281 | OQ-2 and OQ-5 are open | AD-15 and AD-13 answer them |
| `device-discovery/README.md` | 14 line numbers of `discovery.py` | all 14 have moved |
| `io/Cargo.toml`, `description` | Data folder, debug log, errors and clock | also HTTP, TLS, the client and the searches |
| `tests/test_layers.py:123` | the contract has exactly seven modules | it fails as soon as E03 adds one |

### The way of working

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F37 | Two pushes of 18 left CI red: run 50347728422 (a text of Python 3.12 that differs) and run 50440929653 (a new version, with two units not recorded again). Both were Python-side effects that no local check covered. | S | fix [7] | A version bump lists the units to record again |
| F38 | Long runs went without the charger in stories 1, 3 and 10, against the maintainer's rule. In story 10 nobody had looked. The maintainer was told each time. | S | fix [7] | The command that starts a long run checks the charger itself |
| F39 | Plans still state things that are not so: stories 1, 4, 5, 7 and 8 each corrected one. Reviews or implementers caught them all. | S | accept: E01's rule stays, and it works late rather than never | — |

**What worked, with evidence.** `AGENTS.md` and E01's rules held: one copy of the HTTP code, `gate` before `done`, no traffic outside namespaces. The four lenses on the three high-risk stories found 21 faults of medium weight. And 219 random searches against the released binary found no difference.

## Behavior verification

Exercised on 2026-12-19, on the uConsole (aarch64, Python 3.15.3), with the published `airos-tui-aarch64` against the Python program, each in its own network namespace with no way out:

- **Random searches:** 90 of webs (airOS 8 and 6, HTTP and HTTPS, redirects, refused and cut connections, malformed HTTP), 45 with discovery at the same time, and 84 of random datagrams: 219. They compare the exit code, both outputs, `debug.log` and every request sent. **No difference.** The same harness with the Python in the Rust's place, 32 searches, gave none either.
- **Random command lines:** 284, most of them wrong on purpose. 70 differ. In 65 both end with the same exit code and only the text of the error changes (F22). The other five: `-hx` (three times, F22), a target in full-width digits (listed in `docs/design.md`), and one that asks for the screens, which the Rust does not have yet.
- **Situations of a real network:** a second network on one interface (F18), no IPv4 (F19), a web that never ends its answer (F20), and Ctrl+C while a name resolves (F21). After Ctrl+C beside the web of F20, the Rust showed its list in 0.05 s; the Python needed a second Ctrl+C and ended with a traceback.
- **Harness faults found and corrected on the way:** random TLS bytes compared as text, and Ctrl+C ignored because a shell's background jobs inherit it ignored.
- **Not exercised:** a real antenna or network (INV-3); the x86_64 binary, which only CI has run.

## Previous-retro follow-through

[E01's retrospective](../epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md) left 12 actions. All landed:

| # | Action | Owner | Evidence |
| --- | --- | --- | --- |
| 1 | The journal keeps its order | Amelia, Winston | `ae1da4d` (story 13) |
| 2 | The comparison that stays | Amelia | `dda78f0` (story 14); CI runs `compare_sims.py` |
| 3 | `airos-tui-sim` in order | Amelia | `cfdee84` (story 15) |
| 4 | The shim, the battery and the two parsers | Amelia | `ae1da4d`, `68c9e40` (stories 13 and 17) |
| 5 | rust-anything 6.1.0 | Amelia, Sofia | `461551a` (story 16) |
| 6 | E02's architecture starts from what E01 measured | Winston, Sofia | this epic's architecture |
| 7 | Four rules for the next epics | the maintainer | `8524807`; F26 and F38 show where two of them slipped |
| 8 | Say yes or no to the recorded differences | the maintainer | settled on 2026-12-15 |
| 9 | The nets fail when they catch nothing | Sofia, Amelia | `2302edc` (story 18) |
| 10 | `AGENTS.md` names what CI's `rust` job runs | the maintainer | `AGENTS.md`, Running and verifying |
| 11 | One list of the simulator's differences | the maintainer | `docs/design.md` |
| 12 | Two rules for `bmad-build` | the maintainer | `_bmad/custom/rules.toml` |

## Action items

The maintainer answered on 2026-12-19: actions 2 and 3 close E02, as two stories of its own before E03, the proof first; and action 6 goes in both programs. Nothing here was applied. Each remediation goes through the normal development loop.

| # | Action | Findings | Kind | Owner |
| --- | --- | --- | --- | --- |
| 1 | **E03's architecture says where the code goes**: the client's files, one for each group of pages; the rules of order for every product crate; where Python's helpers go when `core-config` is full. Before E03's first story. | F1, F2, F9 | architecture | Winston |
| 2 | **A closing story: `airos-tui` and `airos-tui-io` in order.** `run` in parts, the process's own code out of `discover.rs`, no cycle, one copy of each helper, and one crate for the tests' helpers. No change of behavior, proved against the binary of before. | F3 to F6, F11 to F15 | remediation | Sofia for the ticket; Amelia |
| 3 | **A closing story: the proof has no blind half.** Python 3.15.3 before `cargo test`; this retrospective's random comparison kept as a test, with HTTPS; a musl build when `Cargo.lock` changes; the cheap tests of F29. Before action 2, which leans on it. | F25 to F29 | remediation | Sofia for the ticket; Amelia |
| 4 | **The documents say what is true**: F34's list, F35's hand-offs in the epics that receive them, and F21 and F22 in `docs/design.md`. Before E03's design. | F21, F22, F34, F35 | spec reconciliation | Winston; Sofia for the epics |
| 5 | **The next release**: third-party licenses beside the binaries, commands with no fixed version, no release of a commit with red tests, and a check of advisories. | F30 to F33 | remediation | Amelia |
| 6 | **Both programs handle three situations well**: they search every network of an interface, they say that this computer has no IPv4 address, and a web that never ends its answer does not hold the search. First in the Python, on `main`, with its release 2.1.3; then in `rust-port`, with the units recorded again. | F18 to F20 | remediation | Sofia for the ticket; Amelia |
| 7 | **Two rules**: a version bump names the units to record again; a long run checks the charger before it starts. | F37, F38 | process | the maintainer |
| 8 | Look at four hardening points, kept in the project's private notes as its policy asks. None gives access to anything. | — | remediation | the maintainer |

## Decision records

One decision passed the test (hard to reverse, surprising without context, a real trade-off), and no `adr-*.md` recorded it. The maintainer approved it on 2026-12-19:

- **The Rust program does not open an antenna that only speaks an old TLS, and sends its user to the Python version.** AD-13 and AD-39; E02-REQ-24; plans of stories 6 and 8, commits `ea6207f` and `f0fdd0c`. Written: [adr-no-old-tls.md](../../../../docs/decisions/adr-no-old-tls.md).

## Acceptance verdict

**Accepted-with-open-items** (criteria declared). The maintainer decided it on 2026-12-19, as the evidence proposed.

- **`Done when`:** its seven points hold. The release exists with its checksums, both searches find the simulator, the journals match locally and in CI, the seven units passed `gate`, Start and Size were measured and recorded, and the private files have their modes.
- **Requirements:** of 65, 58 met; 4 met with a deviation: 24 (an antenna that also answers over HTTP is opened there), 27 (F7), 40 (F21) and 62 (measured on battery, with the maintainer's yes). 11 was not met as written (F36). 12 and 60 cannot be shown by the repository alone.
- **Invariants:** INV-1 to INV-9 hold where they apply.
- **OKRs:** OKR-1, 1 ms (its best grade is under 10 ms); OKR-4, 3.1 MB (its best grade is 4 MB or less).
- **Tickets:** 10 of 10 done.
- **Why not plainly accepted:** F25 leaves part of the proof unrun in CI, F30 should not go out in another release, and F1 and F34 would cost E03 more than they cost now. None of them makes the program do something other than what the epic asked.

## Open questions

- How long may one web hold the active search (F20)? The limit for the whole exchange is chosen with action 6.
- Does `core-config` grow with a signed `[[size]]`, or do E03's helpers go to another crate (F9)? Action 1 answers it.
