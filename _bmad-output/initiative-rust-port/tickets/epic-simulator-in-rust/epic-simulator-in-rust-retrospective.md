---
epic: epic-simulator-in-rust
date: 2026-12-15
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Retrospective: Simulator in Rust (E01)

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

## Behavior verification

Exercised on 2026-12-15, on the uConsole (aarch64, Python 3.15.3), only on 127.0.0.0/8:

- **Random sequences to both simulators.** With the same `--seed`, 150 devices of random flags (airOS 8 and 6, bridge, router, station, first setup, factory password, update offered or offline, emergency) got the same 80 requests each: logins, configurations with keys taken away or set to values such as `x`, `1_0`, `٣`, a 20-digit number or `999.1.1.1`, firewall rules, uploads, test mode, flash, reset, and malformed HTTP. **12,000 requests of 47 kinds, 3,498 of them left unanswered by both, and no difference** in status, headers (but `Date`, `Server`) or body once the clock's values are set aside. Two earlier runs, with a harness that gave both simulators one address or wrote one's address into the other, did report differences, so the comparison sees them.
- **2026-12-16, what that comparison did not cover:** airOS 6 almost not at all (its script never logged in with the cookie, so nearly every request there was a `GET /cfg.cgi` answered with a redirection, and it left `cfgupload` out of its uploads, so no configuration was ever applied), `--user`, `--password`, `--test-time`, `--dhcp-ip` and `--web-follow`; and about a third of its requests went to devices that no longer answered. Story 14's `tests/compare_sims.py` covers them, and runs in CI.
- **The journal's order.** A refused request head (what an HTTPS probe leaves) followed by a request: in order 3,000 times of 3,000 on an idle machine, but swapped 6 times of 1,500 with the four cores busy (finding F1).
- **Already recorded by the build, at the same code:** the battery with e2e on both simulators (2,262 and 2,248 OK, the 14 missing checks being those of the six skipped cases), the recording (402 of 402 on both), and CI run 49613250874.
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

## Decision records

Two decisions pass the test (hard to reverse, surprising without context, a real trade-off), and no `adr-*.md` existed in the repository. The maintainer approved both on 2026-12-15:

- **The simulator parses its command line with a clone of argparse, not with lexopt.** Plan of story 6 (review, decision a), commit `72cf186`; E01-REQ-28, AD-16. Written: [adr-simulator-argparse-clone.md](../../../../docs/decisions/adr-simulator-argparse-clone.md).
- **The Python suites test the Rust simulator through a control API and a stand-in module, and are not rewritten.** Plan of story 12, commit `3864b38`; E01-REQ-43 to E01-REQ-46, AD-29. Written: [adr-suites-drive-the-rust-simulator.md](../../../../docs/decisions/adr-suites-drive-the-rust-simulator.md).

## Acceptance verdict

**Accepted-with-open-items** (criteria declared). The maintainer decided it on 2026-12-15, as the evidence proposed.

- **`Done when`:** its six points hold. The version lives in core and `analyze` shows no false cycle; the four units passed `gate`; the recording replays at 100 % and the journal exists; every suite and scenario passes with `AIROS_SIM=rust` but for the named cases, which pass on the Python simulator; CI runs all of it on both architectures; the catalog test fails on a text with no Spanish.
- **Requirements:** of 49, 40 met, 7 met with a deviation (12, 28, 35, 39, 41, 43, 45), and 2 that the repository alone cannot show (09, the independent review of the patches; 10, the maintainer's yes to send them upstream: the documents and commit `d5e68a6` say so).
- **Invariants:** INV-1 to INV-4, INV-7, INV-8 and INV-9 hold where they apply; INV-5 and INV-6 have nothing to bind yet.
- **Tickets:** 12 of 12 done.
- **Why not plainly accepted:** F1 breaks C2's order under load, and the next epics build on it; F15 to F19 leave differences that no test would see; F20 and F22 would mislead E02. None stops the simulator from doing what the epic asked, and the behavior check found no difference in 12,000 requests.

## Open questions

- Should E02 share Python's helpers with the simulator (amending AD-19 and AD-4) or write its own? The answer decides whether `core-config` fits its budget (F20).
- Are actions 1 to 4 one closing story of E01's, or several, and does rust-anything 6.1.0 (5) go before or after them?
