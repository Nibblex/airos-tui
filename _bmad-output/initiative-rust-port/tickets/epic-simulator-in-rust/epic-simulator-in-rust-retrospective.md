---
epic: epic-simulator-in-rust
date: 2026-12-16
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Retrospective: Simulator in Rust (E01)

Two passes. The first, on 2026-12-15 at `54741e1`, covers the first 12 stories; its text stays as it was. The second, on 2026-12-16 at `b2d4dcb`, covers the five closing stories that came out of it: each section has a part with that date.

## Epic summary

- **Epic:** [Simulator in Rust](epic-simulator-in-rust.md), 12 tickets, every one `done`; none at `built`, none unfinished.
- **The maintainer's going-in concerns:** the size and order of the Rust code; the way of working.
- **Ranges** (each from its plan's `baseline_revision` to the next one's; the last to `54741e1`, inferred). Lines are added and deleted without planning documents, recorded cases and lock files:

| Story | Range | Lines | Story | Range | Lines |
| --- | --- | --- | --- | --- | --- |
| 1 | `9c1e1b2..b19b27d` | +133 −20 | 7 | `839361b..a7956f4` | +2,577 −305 |
| 2 | `b19b27d..d5e68a6` | +919 −41 | 8 | `a7956f4..4339bd1` | +2,487 −64 |
| 3 | `d5e68a6..740d2e1` | +3,740 −1 | 9 | `4339bd1..be0478a` | +1,729 −68 |
| 4 | `740d2e1..128540a` | +5,343 −49 | 10 | `be0478a..69e1604` | +1,590 −50 |
| 5 | `128540a..1dfd8ed` | +6,503 −0 | 11 | `69e1604..56733c5` | +1,253 −164 |
| 6 | `1dfd8ed..839361b` | +7,146 −30 | 12 | `56733c5..54741e1` | +2,425 −183 |

- **Trace** (`tickets.py trace`): 49 of 49 requirements covered, no dangling id, no OKR declared (the epic moves none), every ticket with its plan. It reports `clean: false` only because six plans (stories 6, 7, 8, 9, 11, 12) leave out of their `context:` a file that their ticket lists.
- **Evidence read:** the epic, its architecture and contract, the 12 story files and plans, `deferred-work.md`, `rust/audit.jsonl`, the two walkthroughs, the CI runs of the branch, the code at `54741e1`, and the session in which stories 6 to 12 were built. **Not available:** the session logs of stories 1 to 5; their process lessons come only from their plans. No run folder exists in the epic folder.

### Second pass, 2026-12-16

- **Tickets:** 17, every one `done`; none at `built`, none unfinished. **Trace:** 70 of 70 requirements covered, no dangling id. It still reports `clean: false` for the same six plans as in the first pass.
- **Ranges**, without planning documents, generated bindings, recorded cases and lock files; in build order:

| Story | Range | Lines | Risk, reviews | Findings (patched) |
| --- | --- | --- | --- | --- |
| 13 | `8524807..badfd67` | +1,821 −218 | medium, quick | 3 (1) |
| 14 | `badfd67..bcffaec` | +1,629 −334 | medium, quick | 4 (4) |
| 17 | `bcffaec..8669cd9` | +517 −34 | medium, quick | 3 (3) |
| 15 | `8669cd9..dc72593` | +2,520 −1,862 | medium, quick | 5 (4) |
| 16 | `dc72593..b2d4dcb` | +172 −55 | high, four lenses | 26 in 17 rows (14 rows) |

- **Evidence read:** the five tickets and plans, `rust/audit.jsonl`, CI run 49911813500 (on `461551a`; `b2d4dcb` adds only documents), the code at `b2d4dcb`, and the session of stories 15 and 16. **Not available:** the scratch folders of the long local runs, deleted with each story; their results come from the plans.
- **Who looked:** four agents with no part in the stories: one reconciled F1 to F28, the requirements and `Done when` with the code (R2), and three ran `bmad-review`'s lenses on the code of the five stories together, 11,786 lines (V2, E2, G2). The agent that built stories 15 and 16 ran the behavior check (B2) and checked again each finding below in the code.

## Findings

File names without a folder are in `rust/crates/airos-tui-sim/src/`; `T/` is that crate's `tests/`. Sources: the aggregate views (A), the requirements' reconciliation (R), `bmad-review`'s lenses on the epic's diff, 11,954 lines (adversarial V, edge cases E, verification gaps G), the behavior check (B), and the session of stories 6 to 12 (S). Each was checked again in the code, or is marked as the finder's reading. Dispositions: **fix** (an action item, its number in brackets), **defer** (with who picks it up), **accept**.

### Code: defects

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F1 | **The journal can put a request before the one that came first.** Refused heads (the HTTPS probe that airos-tui makes at every connection, `client.py:323`) and UDP datagrams are journaled after their answer and outside the device's lock (`server.rs:408-433`, `discovery.rs:44-59`). Measured: 6 swapped pairs of 1,500 with the cores busy, 0 of 3,000 idle. E02 to E09 compare journals in order (AD-12). | V, B | fix [1] | C2's order stated as something a test can break, and a test under load |
| F2 | The journal is not opened for appending, and is emptied before the listener opens (`journal.rs:77-82`, `cli.rs:491-523`): a second start by mistake empties the journal of the one that runs, which goes on after a hole. | V | fix [1] | — |
| F3 | C2 does not describe two entries that exist: a request whose handler failed reads as one sent during a restart, and a refused head has no method or path. | V, R | fix [1] | A contract's list of entries checked against the code when a story adds one |
| F4 | Multipart differs from Python's: a UTF-8 file name is garbled in the journal (`copia-ñ.cfg` → `copia-Ã±.cfg`, `http.rs:606`), and unquoted boundaries such as `a(b)c`, or a quote that never closes, are read the other way (`http.rs:575`). Run against both. | E | fix [4] | Action 2's comparison, kept |
| F5 | The shared password file gives a hash's first password, not the last, and a missing file leaves `/apply.cgi` unanswered with half the backup applied (`passwords.rs:55-57`, `device.rs:704-718`). | V, E | fix [4] | — |
| F6 | `tests/sim_rust.py` lets a suite believe something that is not so: `sessions[sid]["csrf"] = x` changes a copy; a changed `PPPOE_SESSION` or `SURVEY_APS` never reaches the binary; a simulator that died is only a line on standard error at exit. No suite does any of it today. | V, E | fix [4] | — |
| F7 | `tests/_common.py:31` takes a bare `AIROS_SIM_BIN` name from `PATH`; `run.py` never says which simulator it ran on nor how many cases it skipped, so a battery that forgot the variable looks like proof for the Rust. | V, E | fix [4] | — |
| F8 | Smaller, as read by the lenses: C3 takes an airOS 6 session on an airOS 8 (`control.rs:241`); `Infinity` goes out of C3 and cannot come in; the uptime's plain sum can overflow (`device.rs:1532`, `:1561`); a head cut short leaves no trace (`server.rs:454`). | V | defer: with [4] if it is cheap | — |

### Code: size and order

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F9 | **`device.rs` is seven things in 1,678 lines** (947 after story 6, a little more in each story since): Python's integers (219-392), life cycle (516-761), backups and firmware (763-938), first setup (940-1055), addresses (1057-1197), `status.cgi` (1199-1629), discovery. `tools.rs` and `listings.rs` show the way out: they extend `Device` from outside. | A | fix [3] | A plan that adds to a file over about 800 lines says where the new code goes |
| F10 | **The same thing written again in each story:** two types for an integer past `i64` (`argparse.rs:79`, `device.rs:221`) with two `saturated` of different limits (`device.rs:246`, `tools.rs:336`); `strip()` twice; hex twice; "keep a missing password" twice (`device.rs:820`, `web8.rs:514`); "a test is pending" once as a function (`web6.rs:188`) and three times by hand (`web8.rs:499`, `:534`, `:546`). | A, V | fix [3] | The implementer searches the crate and the units before writing a helper |
| F11 | Modules in circles: `server` with `control`, `discovery` and `announce`; `device` with `tools` and `support`. The device and airOS 8's web take `int_text` from the command line's parser (`device.rs:32`, `web8.rs:269`). | A | fix [3] | — |
| F12 | About 2,800 of 8,300 lines reproduce Python, not a device: the argparse clone 1,120, HTTP, e-mail, URL and cookie parsing 1,060, numbers 600. | A | accept: the price of C1 and INV-1, until E09 | Fidelity weighed against cost when a contract is written |
| F13 | Messages reused because a unit could not change: a failed announcement says "The timer failed" (`announce.rs:66`), an unreadable password file "Could not save" (`cli.rs:511`). Stale comments: `rust/Cargo.toml:6-8`, `catalog.rs:4`, `T/maintenance.rs:5-6`. Six regexes are `.ok()` statics that would match nothing if they failed to compile (a test guards them). | A | fix [3] | — |
| F14 | References to Python by line number: story 11's commit has 74 changed lines that only renumber them, and three in gated units are stale (`sim-cfgfile/src/port/passwords.rs:2`, its `tests/passwords.rs:2`, `sim-frames/tests/announcements.rs:3`). | A, S | fix [3], the units' with [5] | Name the Python function, not its line [7] |

### Proof: what would let a difference through

The behavior check found none of these differences today. They are holes in the tests that stay.

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F15 | **The comparisons that proved stories 6 to 8 were thrown away:** 20,000 random inputs for the HTTP parsers (which found bugs), 124 maintenance requests, 400 live ones. What stays is a few literal cases (`http.rs:1208-1274`), and airOS 8's flags and odd configurations are checked against constants. Story 9 was the first to keep its comparison. | G, S | fix [2] | A comparison that proves a story is committed as a test [7] |
| F16 | `T/control.rs:463-470` varies the power in `saved`, but `effective_power` reads `running`: its three rounds compare the same default. | G | fix [2] | A test is seen to fail once for each thing it names |
| F17 | Local time is never really checked: `T/seed.rs:207` takes 4 h of difference, so a wrong zone passes at UTC−3. The same margin hides a wrong rate of `tx_bytes`. | G, R | fix [2] | — |
| F18 | Nobody checks: the command line's defaults with no flags; that the CLI goldens still match `cli.py`; the journal's `files`; that `S` is the simulator `AIROS_SIM` names (the `/bin/false` run was by hand). | G | fix [2] | — |
| F19 | Tests of stories 7 and 8 still need a request within 0.5 s (`T/maintenance.rs:289-317`, `:425`, `:801`; `T/live.rs:502`). That kind of margin turned CI red once (run 49451900617). | G, S | fix [2] | The rule story 9 set for itself, made general [7] |

### Specification against what was built

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F20 | **`core-config`'s budget is about 764 lines, not 995** (spine AD-4, E02's open question). `gate` counts lines that are neither blank nor comments: that rule gives the four units' recorded counts, and 238 for `core/config.py`. The Python helpers it needs take 719 lines in the simulator's own copy (`sim-data`'s `py.rs`, `pyfloat.rs`). | R, A | fix [6] | Budgets measured with `gate`'s own rule |
| F21 | E02 cannot use what E01 wrote: AD-19 keeps the program off the simulator's crates, and the helpers, local time, the in-process test harness and the CDP/LLDP constants live there; `argparse.rs` has no positionals, groups or `--version`; an in-process simulator never stops; nothing is ready for crates.io (`publish = false`, paths with no version). | A | fix [6] | An epic's architecture lists what the next one takes from it |
| F22 | About 18 statements in the architecture, the contract, the spine, E02's epic and `README.md` are no longer true: lexopt and httparse in the simulator, `[workspace.dependencies]` (recorded nowhere), the `tar` crate, where helpers live, "seven cases skipped", "any address", E02's discovery with no `--target`, the journal's order in a diagram, E09's fixtures (a dozen Rust test files also run Python). | R | fix [6] | The commit that deviates amends the document, as stories 11 and 12 did |
| F23 | Differences with the Python that the build recorded and nobody approved: the discovery and announcement threads go on where Python's die; `--announce` refuses alternative and cut names; SIGINT's exit status; e-mail parsing corners; the gzip bytes; and the rest of the plans' "known differences". `RULES.md` asks for a yes only for integers. | R | accept: the maintainer accepted them all as known differences (2026-12-15) | A plan's checkpoint lists the differences it knows, for a yes |
| F24 | `sim-cfgfile`, `sim-frames` and `sim-data` did not pass `gate` again after a unit under them changed; CI's `diff` covers the present combination (INV-2 asks for the gate). | R | fix [5] | `RULES.md` says when a dependent unit is gated again |

### The way of working

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F25 | **Plans state things about the code that are not so**, in five of the last six: "no regex crate" against `RULES.md` (story 7), "`http.rs` has the latin-1 check" (9), a discovery command that no simulator answers (10), "those tests check the hidden keys" (11), the copied claim that `BOARD` changes "while a simulator runs" (12; it is set before). Each was caught, by the implementer, the review or this retrospective. | S, R, E | fix [7] | The planner runs or reads what it states, and says how |
| F26 | The quick review (one reviewer) fits most stories: 59 findings in stories 3 to 12, one of them false. On the two high-risk ones it is thin: story 6's review read the journal's order and missed F1. | S, V | fix [7] | The three code lenses for a story of high risk |
| F27 | The uConsole's power. It went from 47 % to 22 % over story 12's checks and was next seen just restarted, at 1 %; nothing was lost, because the commit was already made. Separately, the orchestrator once started two batteries together and one failed for it (story 10). | S | fix [7] | Charger before a battery; one battery at a time, in `AGENTS.md` |
| F28 | `gh run list --limit 1` right after a push gave the previous run; the commit's hash in the output showed it in time (story 12). | S | accept: in the project's wiki | — |

**What worked, with evidence.** `tests/web6.rs`, the recording, the suites and the random sequences agree from four sides. CI ran after every push and only one of the story pushes was red. The maintainer's yes before each push and each deviation left a trail that this reconciliation could follow. Notes left on later tickets carried the hand-offs of five stories to story 12. Trying story 11's recording on a scratch copy before planning showed that the architecture's command could not work.

### Second pass, 2026-12-16

**What became of the first pass's findings** (R2, each with its file and line in HEAD):

| Findings | State at `b2d4dcb` |
| --- | --- |
| F1 to F11, F13 to F19 | settled by stories 13 to 17. The six `.ok()` regexes of F13 stay, each with its test, as ticket 15 says. F15's 20,000 inputs for the HTTP parsers did not come back as such: the random comparison sends some 20 malformed forms |
| F24 to F27 | settled: the four units gated in order on 6.1.0, the rules in `_bmad/custom/rules.toml` and `AGENTS.md` |
| F12, F23, F28 | accepted, as they were |
| F20, F21, F22 | open: action 6. F36 measures F22 again |

**New findings.** None is a difference between the simulators, or a wrong answer.

| ID | Finding | Source | Disposition | What would prevent the next one |
| --- | --- | --- | --- | --- |
| F29 | **The random comparison can go blind and stay green.** Nothing requires that the seeds get past the login or reach a page: `report` prints the counts and the exit code ignores them (`tests/compare_sims.py:850`, `:929`). A panic in a request of the Rust one is `no answer`, so it equals a Python that raises there (`:522`, `:679`); its standard error is read only when its process ends. Its own tolerances (`CLOCK`, the 5 minutes, `Content-Length`) have no test, and it never says which binary it compared. Checked: CI's 200 seeds again, reading the simulator's standard error: no panic, and the pages are reached today. | V2, G2 | fix [9] | F15's lesson, one step further: a net says what it caught, and fails when it catches nothing |
| F30 | **A battery can still prove less than it says.** A binary older than the sources gives a green battery for the old code: its build time is printed and nobody compares it (`tests/run.py:150`). A suite that prints `FAIL` and exits 0 leaves the battery green (`:218`); no suite does it today. The line of a skipped QEMU suite is checked against a copy of its text (`:203`). | V2, E2, G2 | fix [9] | — |
| F31 | **Two helpers are still written twice** (E01-REQ-63.1): `split_lines` and `byte_lines` are one algorithm (`http.rs:179`, `:724`), and the uptime's sum is in `status.rs:15` and `advertise.rs:60`, with different limits. The planner of story 15 saw the first pair and did not write it in the plan. | R2 | fix [9]: the first pair; accept the second, which the Python repeats too | A plan lists also the copies that it leaves, with the reason |
| F32 | `AGENTS.md` names the battery as the last check, and not `cargo test`, `capture.py --check` or `compare_sims.py`, which CI's `rust` job runs: who follows it can push a red CI. | V2 | fix [10] | The story that adds a check to CI adds it there |
| F33 | The differences with the Python that the maintainer accepted are told in six comments (`--test-time` and `--seed` past 64 bits, the uptime, airView, RFC 2231 names, the discovery thread) and in this document, with no one list. | V2 | fix [11] | — |
| F34 | Rare ends: the system refuses a thread after the journal was emptied, or a file descriptor (the connection closes with no line); a start that fails leaves an empty journal where there was none; a full disk cuts a line; `set_password` keeps the new password when its hash cannot be shared; a datagram with no answer has no `cause`. | V2, E2, R2 | accept: a test tool on loopback, and nobody met one | — |
| F35 | Tests that are missing for code that is right: the order of unanswered requests with the cores busy; the journal kept when `--announce` fails, and the one that cannot be emptied; the late requests (`AIROS_SIM_TEST_LATE`), which CI never runs. | G2 | defer: with [9] where it is cheap; the late run by hand when the crate's tests change | — |
| F36 | **32 statements of the documents are false today**, not about 18; two of them since the closing stories. The list is below. | R2 | fix [6] | The commit that deviates amends the document (F22) |
| F37 | Known limits that the stories wrote down and nobody settled: a table changed after a suite's last start goes unseen, a simulator that hangs at the end only leaves a line, and the Python simulator started as a process is not refused. | V2, E2, G2 | accept: in story 17's plan or in `docs/design.md`; every caller uses `SIM_CMD` | — |

**The statements of F36.** SP is the spine, AR the architecture of this epic, CT its `contract.yaml`, E02 the next epic's file. Seven were checked twice.

| Where | It says | True today |
| --- | --- | --- |
| SP:60 | `client.py` and `firmware.py` import `__version__` from the root | from `core.version` |
| SP:63, AR:88 | 1,814 entries in `es.json` | 1,815 |
| SP:101, 143, 400, 405, 460 | E01 decides `device.py` and the webs, `enable`, and CI's checks | decided: AD-22, AD-23, AD-32 |
| SP:160 | the units come through `[workspace.dependencies]` | by path, in `airos-tui-sim`'s `Cargo.toml` |
| SP:164 | a unit on another "is not verified yet" | verified; two units do it |
| SP:171, AR:120, 233, 235 | the simulator's Python helpers live in `sim-data` | also in `pyint.rs`, `pyfloat.rs` and `pytext.rs` |
| SP:173, E02:83 | `core-config`'s budget is about 995 lines | 764 (F20) |
| SP:173, AR:37, 348 | `sim-data`: a budget of 1,427, about 810 lines | 1,211 and 1,127 |
| AR:236 | about 600 lines free in `sim-data` | 84 |
| SP:208 | E01 will check `--sandbox` | it works, with bubblewrap |
| SP:277, 356, AR:29, 328, CT:11 | the simulator parses with lexopt | `argparse.rs` does; lexopt gives the raw arguments |
| SP:352, AR:325 | httparse reads its request heads | `http.rs` does |
| AR:324 | `tar` 0.4.46 writes the support file | `support.rs` does |
| SP:312 | 27 unit crates in the Capability map | the map names 26 |
| SP:324, `RULES.md:11`, AR:109 | JSON, white space, `isdigit` and number texts go through `core-config` | it does not exist yet, and AD-19 keeps it from the simulator |
| SP:338, `RULES.md:25` | Spanish only in the catalog | `sim-data` copies the device's own Spanish texts |
| SP:372 | `exclude: units/*` | `exclude = ["units"]` |
| SP:373 | `rust/` has `MAP.md` and `DECISIONS.md` | neither |
| SP:381 | `crates/sim/` | `crates/airos-tui-sim/` |
| AR:43, 354 | the embedded `es.json` passes `runtime` | only while no recorded value is a text of the catalog |
| AR:48, 55, 58 | 2,538, 906 and 235 lines | 2,555, 917 and 243 |
| AR:68 | the scenarios use `SIM`, and `bench.py` always starts the Python one | `SIM_CMD`; it reads `AIROS_SIM` |
| AR:73 | the webs call `secrets.token_hex(16)` | `dev.token()` |
| AR:83 | an unknown path gives 404 | only with a session: 403 on airOS 8 and 302 on airOS 6 without one |
| AR:156 (since story 13) | it closes, and then journals | it journals, and then closes |
| AR:245, 370 | in E09 only the fingerprints become fixtures | 13 Rust test files run Python |
| AR:250, CT:48 | the ids come from `random.Random(N)` | not for an N past 64 bits |
| AR:300 | local time is `Zoned::now()` | it converts a given time |
| CT:159 | `serve_discovery` answers as the Python's | it refuses what is out of 127.0.0.0/8 |
| E02:55 | discovery finds the simulator's announcements | Ubiquiti discovery needs `--target 127.0.0.1`: no broadcast gets there |
| E02:88 (since story 16) | it inherits a patched rust-anything | the released 6.1.0 |
| `README.md:207` | every test uses the simulator on 127.0.0.x | not the `test_emu*` ones; older than this epic |

### The way of working, second pass

- **A scratch script is no proof, also when the rule exists.** Story 15's matrix had a row (integers past 64 bits) that only a deleted script would have proved; the orchestrator saw it when auditing the matrix, after the long runs, and it became a test. The plan did not say which test keeps each row.
- **Trying the whole migration first paid.** Story 16 was tried in a scratch clone before its plan was written: it showed the `struct.error` case, and the files generated later were the same byte for byte. Story 15 kept the binary of before, and the journals of 200 devices proved that nothing had changed.
- **Measuring again paid.** The first pass said that three pairs of modules were in circles; story 15 found ten modules in one, as story 13 had added one since.
- **A lens that read the tool's own source** found that story 16's new rule broke with how 6.1.0 takes a gate as stale; it was reproduced before it was believed. The three lenses on the five stories together found F29, which no story's own review saw.

## Behavior verification

Exercised on 2026-12-15, on the uConsole (aarch64, Python 3.15.3), only on 127.0.0.0/8:

- **Random sequences to both simulators.** With the same `--seed`, 150 devices of random flags (airOS 8 and 6, bridge, router, station, first setup, factory password, update offered or offline, emergency) got the same 80 requests each: logins, configurations with keys taken away or set to values such as `x`, `1_0`, `٣`, a 20-digit number or `999.1.1.1`, firewall rules, uploads, test mode, flash, reset, and malformed HTTP. **12,000 requests of 47 kinds, 3,498 of them left unanswered by both, and no difference** in status, headers (but `Date`, `Server`) or body once the clock's values are set aside. Two earlier runs, with a harness that gave both simulators one address or wrote one's address into the other, did report differences, so the comparison sees them.
- **2026-12-16, what that comparison did not cover:** airOS 6 almost not at all (its script never logged in with the cookie, so nearly every request there was a `GET /cfg.cgi` answered with a redirection, and it left `cfgupload` out of its uploads, so no configuration was ever applied), `--user`, `--password`, `--test-time`, `--dhcp-ip` and `--web-follow`; and about a third of its requests went to devices that no longer answered. Story 14's `tests/compare_sims.py` covers them, and runs in CI.
- **The journal's order.** A refused request head (what an HTTPS probe leaves) followed by a request: in order 3,000 times of 3,000 on an idle machine, but swapped 6 times of 1,500 with the four cores busy (finding F1).
- **Already recorded by the build, at the same code:** the battery with e2e on both simulators (2,262 and 2,248 OK, the 14 missing checks being those of the six skipped cases), the recording (402 of 402 on both), and CI run 49613250874.
- **Not exercised:** the release build; a real antenna (INV-3).

### Second pass, 2026-12-16

On the uConsole, at `b2d4dcb`, only on 127.0.0.0/8 and in network namespaces:

- **Devices that no run had used:** seeds 9000 to 9079, 5,328 requests (1,419 to airOS 6), no difference. The journals gave the three causes but `restarting`, which `--restart 0` rules out.
- **CI's 200 seeds, reading the Rust simulator's standard error:** 13,009 requests, the usual digest, no panic; 152 lines, each the failure of a request that the Python does not answer either.
- **The journal's order with four busy loops beside it:** the seven tests of `tests/journal.rs` pass, 3,000 pairs in each of the two on order. F1 does not come back.
- **The Python program against the Rust simulator:** `--discover --target 127.0.0.1` lists the device, and its datagram is in the journal.
- **The new messages:** a password file that cannot be opened says so in English and in Spanish.
- **Not exercised:** the release build; a real antenna (INV-3).

## Previous-retro follow-through

There was nothing to follow through on: E01 is the initiative's first epic and no earlier retrospective file exists.

## Action items

As of 2026-12-15: 1 to 5 are E01's stories 13, 14, 17, 15 and 16; 6 is open; 7 and 8 are settled. Proposed; nothing here was applied. Each remediation goes through the normal development loop.

| # | Action | Findings | Kind | Owner |
| --- | --- | --- | --- | --- |
| 1 | **The journal keeps its order**: every entry written in the order the simulator answered, opened for appending, emptied only once it serves; C2 says what a failed handler and a refused head leave; a test under load. Before E02. | F1–F3 | remediation, and C2 | Amelia; Winston for C2 |
| 2 | **The comparison that stays**: the random sequences of this retrospective become a test in CI (both versions, all flags, odd configurations, malformed HTTP), with the weak tests F16 to F19 corrected. Before action 3, which leans on it. | F15–F19 | remediation | Amelia |
| 3 | **`airos-tui-sim` in order**: one module for Python's integers, one copy of each helper, no circles, `device.rs` split along its seams; messages and comments corrected. No change of behavior. | F9–F11, F13, F14 | remediation | Amelia |
| 4 | **The shim, the battery and the two parsers**: `run.py` names its simulator and counts what it skips, the shim refuses what it cannot carry, the password file, multipart. | F4–F8 | remediation | Amelia |
| 5 | **rust-anything 6.1.0**: its own story (already noted on story 12): install, retire the patches, refresh, record and gate the four units again. | F14, F24 | remediation | Amelia; Sofia for the ticket |
| 6 | **E02's architecture starts from what E01 measured**: `core-config`'s budget and where Python's helpers live under AD-19, the command line's parser, the test harness, publishing; and the 18 outdated statements reconciled. | F20–F22 | spec reconciliation | Winston; Sofia for the tickets |
| 7 | **Four rules for the next epics**: a comparison that proves a story is committed as a test; a plan says how each fact about the code was checked; no test needs a request in under a few seconds; a story of high risk gets the three code lenses. And in `AGENTS.md`: one battery at a time, on the charger; Python named by function, not by line. Applied on 2026-12-15 in `_bmad/custom/rules.toml` and `AGENTS.md`; the charger, which is this machine's, in the maintainer's personal rules. | F14, F15, F19, F25–F27 | process | the maintainer; `bmad-customize` and `bmad-project-context` |
| 8 | ~~Say yes or no to the recorded differences with the Python simulator that nobody approved.~~ Settled on 2026-12-15: all accepted. F4's two multipart faults stay in action 4: the build had not recorded them. | F23 | decision | the maintainer |

### Second pass, 2026-12-16

**The first eight:** 1 landed in `ae1da4d` (story 13), 2 in `dda78f0` (14), 3 in `cfdee84` (15), 4 in `ae1da4d` and `68c9e40` (13 and 17), 5 in `461551a` (16). 6 is open, and belongs to E02's architecture. 7 landed in `8524807`. 8 was settled on 2026-12-15.

The maintainer answered each of these on 2026-12-16:

| # | Action | Findings | Kind | Owner |
| --- | --- | --- | --- | --- |
| 6 | **E02's architecture**, as in the first pass, with F36's list of 32 statements in the place of "the 18". E02's two are the product owner's. **Done on 2026-12-17:** [E02's design](../epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md), and the other 30 statements corrected; E02's two wait for its slicing. | F20–F22, F36 | spec reconciliation | Winston; Sofia for E02's epic |
| 9 | **The nets fail when they catch nothing**, as a story of its own before E02: `compare_sims.py` requires the pages it must reach, sees a panic, names its binary, and has its tolerances tested; `run.py` fails on a `FAIL` whatever the exit code, on a binary older than its sources, and on a suite that checks nothing; one line splitter in `http.rs`; F35's tests where they are cheap. **Done on 2026-12-17:** story 18, commit `2302edc`, CI run 49965255561. | F29–F31, F35 | remediation | Sofia for the ticket; Amelia |
| 10 | `AGENTS.md` names what CI's `rust` job runs and the battery does not. **Applied.** | F32 | process | the maintainer |
| 11 | `docs/design.md`, "Where the Rust simulator differs from the Python one": the one list. **Applied.** | F33 | remediation | the maintainer |
| 12 | Two rules for `bmad-build`, in `_bmad/custom/rules.toml`: each row of a plan's matrix names the test that keeps it; a migration is tried whole in a scratch clone before its plan, and a change that must alter nothing is compared with the binary of before. **Applied.** | F31, the way of working | process | the maintainer |
## Decision records

Two decisions pass the test (hard to reverse, surprising without context, a real trade-off), and no `adr-*.md` existed in the repository. The maintainer approved both on 2026-12-15:

- **The simulator parses its command line with a clone of argparse, not with lexopt.** Plan of story 6 (review, decision a), commit `72cf186`; E01-REQ-28, AD-16. Written: [adr-simulator-argparse-clone.md](../../../../docs/decisions/adr-simulator-argparse-clone.md).
- **The Python suites test the Rust simulator through a control API and a stand-in module, and are not rewritten.** Plan of story 12, commit `3864b38`; E01-REQ-43 to E01-REQ-46, AD-29. Written: [adr-suites-drive-the-rust-simulator.md](../../../../docs/decisions/adr-suites-drive-the-rust-simulator.md).

**Second pass, 2026-12-16:** none proposed. The decisions of stories 13 to 17 that bind later work are already in the contract (C2's order and causes), in `docs/design.md` (a network namespace for each simulator) and in AD-21's note (the released binary, not compiled).

## Acceptance verdict

**Accepted-with-open-items** (criteria declared). The maintainer decided it on 2026-12-15, as the evidence proposed.

- **`Done when`:** its six points hold. The version lives in core and `analyze` shows no false cycle; the four units passed `gate`; the recording replays at 100 % and the journal exists; every suite and scenario passes with `AIROS_SIM=rust` but for the named cases, which pass on the Python simulator; CI runs all of it on both architectures; the catalog test fails on a text with no Spanish.
- **Requirements:** of 49, 40 met, 7 met with a deviation (12, 28, 35, 39, 41, 43, 45), and 2 that the repository alone cannot show (09, the independent review of the patches; 10, the maintainer's yes to send them upstream: the documents and commit `d5e68a6` say so).
- **Invariants:** INV-1 to INV-4, INV-7, INV-8 and INV-9 hold where they apply; INV-5 and INV-6 have nothing to bind yet.
- **Tickets:** 12 of 12 done.
- **Why not plainly accepted:** F1 breaks C2's order under load, and the next epics build on it; F15 to F19 leave differences that no test would see; F20 and F22 would mislead E02. None stops the simulator from doing what the epic asked, and the behavior check found no difference in 12,000 requests.

### Second pass, 2026-12-16

**Accepted-with-open-items**, again: the maintainer decided it, as the evidence proposed. What is open does not hold E02's architecture; action 9 comes before E02's first story.

- **`Done when`:** its ten points hold, two with a deviation. Six cases are skipped with `AIROS_SIM=rust`, not seven, as `test_discovery`'s device stays the Python one; and two helpers are still written twice (F31).
- **Requirements 50 to 70:** met, with these deviations: 51 (a thread refused after the journal was emptied, F34), 53 (RFC 2231 names), 63.1 (F31), 66 (a frame that cannot be sent is silent, as in the Python) and 67 (the released binary, not compiled from the tag: the maintainer's choice).
- **Invariants:** INV-1 to INV-4 and INV-7 to INV-9 hold where they apply; INV-5 and INV-6 have nothing to bind yet.
- **Tickets:** 17 of 17 done.
- **Why not plainly accepted:** F29 and F30 are holes in the proof that every later epic leans on, though nothing hides in them today; and F36 would mislead E02.

## Open questions

- Should E02 share Python's helpers with the simulator (amending AD-19 and AD-4) or write its own? The answer decides whether `core-config` fits its budget (F20).
- Are actions 1 to 4 one closing story of E01's, or several, and does rust-anything 6.1.0 (5) go before or after them?
