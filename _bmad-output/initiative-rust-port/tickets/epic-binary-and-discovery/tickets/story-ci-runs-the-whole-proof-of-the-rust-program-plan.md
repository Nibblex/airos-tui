---
title: 'CI runs the whole proof of the Rust program'
type: chore
ticket: '11'
created: '2026-12-19'
status: done
baseline_revision: '981fa57d9024ef06535cf73c45c458f86b683818'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-ci-runs-the-whole-proof-of-the-rust-program.md, _bmad-output/initiative-rust-port/research/random-searches.py, .github/workflows/tests.yml, .github/workflows/release-rust.yml, rust/RULES.md, docs/design.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-66, E02-REQ-67, E02-REQ-68, E02-REQ-69, E02-REQ-70, E02-REQ-71, E02-REQ-72, E02-REQ-73, E02-REQ-74, E02-REQ-75; INV-1, INV-3, INV-4, INV-7

**Problem:** CI runs the Rust tests with Python 3.12, where some leave out a part in silence. It compares the two programs only on cases written by hand, and builds the static binaries only for a release.

**Approach:** CI installs Python 3.15.3 before the first test, and a test that leaves something out fails there. The retrospective's random comparison becomes `tests/compare_random.py`. Any change of `rust/` but its documents starts the static build. The gaps of F29 get their tests.

## Boundaries & Constraints

**Always:** INV-1: what both programs send is compared. INV-3: each seed runs in a network namespace with only 127.0.0.0/8. INV-4: the certificate and its key are made at each run, in a temporary folder that it deletes. INV-7. What passes as equal is in `docs/design.md`.

**Never:** Change what a program prints, sends or writes, or a unit's port. Add a tolerance so that a seed passes: a real difference goes to the maintainer. Touch the three situations of stories 2.13 and 2.14, or move code for story 2.12. Licenses, advisories and the release's other points.

**Decided (the maintainer, 2026-12-19):** an argument such as `-5` or `-.5` stays different. The Python takes it as DEVICE, as argparse does when no option looks like a negative number, and the Rust says that it does not know it; with `--target` too, the Python searches, and the Rust exits with 2. It goes in `docs/design.md`, and the generator leaves it out.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-67 | Another Python | `cargo test` with CI's variable and 3.12 first in `PATH` | Each test that leaves out a part fails | It names the part; by hand, once |
| E02-REQ-68, 68.1, 68.2, 70 | Both programs | CI's fixed seeds | Exit 0; antennas listed over HTTP, HTTPS, datagrams and both | CI |
| E02-REQ-68.3, 69.1 | One differs | A changed copy of the Python program, in the Rust one's place | Exit 1: the seed, its command line, both values | `test_compare_random.py` |
| E02-REQ-68.4 | Two Rust builds | `--rust` twice: 0.1.0 and today's; one with another error's text | 0; 1 | By hand, once; its rule, in the same suite |
| E02-REQ-68.5 | Inside a seed | `ip -br addr` | Only `lo` | Same suite |
| E02-REQ-69 | Nothing listed | `--timeout 0` in both places, datagrams | Exit 2, with the kind | Same suite |
| E02-REQ-71, 71.1 | Two pushes | `rust/Cargo.lock`; a `.md` of `rust/` alone | Builds, with no draft; does not run | CI |
| E02-REQ-72 | Peer stops reading | A body of several MB | `Transport::Timeout` | `airos-tui-io/tests/http.rs` |
| E02-REQ-72.1 | Reset in a body | A web that resets, beside an antenna | Its reason in `debug.log`, and the antenna listed | `airos-tui-io/tests/active.rs` |
| E02-REQ-73 | Limits | Python's four constants | Equal | `airos-tui-io/tests/active.rs` |
| E02-REQ-74 | Panic | What `main` calls, with work that panics | The report, and exit 1 | `airos-tui/tests/cli.rs` |

</frozen-after-approval>

## Code Map

- `research/random-searches.py` -- its generators and small webs go to the new script; it stays as evidence, and its header points there. Run on 2026-12-19, three at a time: 60 web seeds in 47 s, 30 of datagrams in 55, 30 of both in 59, none differs; 300 command lines in 331 s, 78 differ, all within F22, the `-5`, a target in full-width digits (already in `docs/design.md`) or a `--` before `--discover`.
- `tests/_apart.py` -- `result_of`, `start`, `finish`, `run`: reuse (read). `verdict` takes cases by name, not seeds.
- `tests/compare_programs.py:284-299,386` -- `LOG`, `entries`, `USAGE` (read): what passes between the two languages must be apart from times and version, for `--rust` twice.
- `tests/tls_front.py`, `context(folder)` -- makes the key and certificate (read).
- `airos_tui/device/discovery.py:851-855` and `io/src/http.rs:204-210` -- the TLS handshake counts in the 8 s of a read, so no seed depends on less than 5 s once `--timeout` is 5 for datagrams (read).
- Parts left out by Python's version (searched): `airos-tui-io/tests/http.rs:61-70`; `core-config/tests/py.rs:215-258`; `device-client/tests/client.rs:422,484,700`; `sim-data/tests/py.rs:148`.
- `rust/airos-tui/src/lib.rs:31-43` -- `main` calls `panic::install`, then `guarded`; the tests call both by themselves (read).
- `io/src/active.rs:36-42` -- four private constants; `told` gives a reset its reason alone (read).

## Tasks & Acceptance

**Execution:**
- [x] `tests/compare_random.py` -- new: `[--rust COMMAND]… [--kind KIND] [--seed N] [--count N]`; exit 0, 1 or 2 -- REQ-68 to 70
- [x] `tests/test_compare_random.py`, `tests/run.py` -- the suite, in `SUITES` -- the matrix's rows
- [x] `tests/compare_programs.py` -- `LOG` in two lists -- strict mode reuses one
- [x] `airos-tui-io/tests/{http,active}.rs`, `src/active.rs` -- the three tests; the constants, `pub`
- [x] `airos-tui/src/lib.rs`, `tests/cli.rs` -- one function installs the hook and guards the work; `main` and the panic's tests call it
- [x] The four tests that leave out a part -- say it, and fail if `AIROS_WHOLE_PROOF` is set
- [x] `.github/workflows/tests.yml` -- 3.15.3 first, that variable, the new step, header
- [x] `.github/workflows/release-rust.yml` -- `rust/**` and `!rust/**/*.md`, header
- [x] `docs/design.md`, `rust/RULES.md`, `AGENTS.md`, `random-searches.py`'s header -- what this makes false, F22's list, the new script

**Acceptance Criteria:**
- E02-REQ-66: WHEN the `rust` job runs, it shall show Python 3.15.3 before its first `cargo test`, on both architectures.
- E02-REQ-68: The random comparison shall take 5 minutes of the job at most.
- E02-REQ-75, 75.1: Each difference that the script lets pass shall be a line of `docs/design.md`.
- E02-REQ-75.2: AGENTS.md shall name the script.

## Implementation Notes

From the prototype, before the first change (2026-12-19):

- The parser's errors for part of a line come from `airos_tui.cli.main` in a process of its own, with `cli_discover`, `_run` and `start_debug` replaced, and `detect_language` fixed to what the whole line gives: without that, a line whose `--lang` is left out answers in another language. An option and its value stay together; after a `--`, each argument is apart. The slowest line took 1.4 s.
- `-h=x` is also a flag with a value: the Python says `argument -h/--help: ignored explicit argument 'x'`, the Rust `unrecognized arguments: -h=x`.
- A target that means every network (`--target ''`) listens for 65 s (`NEIGHBOR_LISTEN`) in each program: give every line a `--listen`, so that the run does not wait for it.
- Debug builds of both programs are up to date in `rust/target/debug/`. The published 0.1.0 for aarch64 is in `/tmp/opencode/story2-11/release/airos-tui-aarch64`.
- Long runs one at a time, and only with the charger on (`/sys/class/power_supply/axp22x-ac/online` is 1): look before each one. Temporary files go under `/tmp/opencode/story2-11`. No commit, no push.

From the build (2026-12-19):

- **Found by the generator, for the maintainer:** two differences that the plan did not know. Neither passes as equal: the generator leaves them out, and `docs/design.md` lists them.
  - `--=x`: the Python says `ambiguous option: --=x could match --help, …`, the Rust `unrecognized arguments: --`. It is a case of the shortened options (`--disc`), which the Python takes and the Rust does not (AD-44); `docs/design.md` did not say so.
  - A `--` with nothing after it, where an option stands between it and DEVICE (`--discover 127.0.0.9 --json --`): the Python ends with 2 and `unrecognized arguments: --`; the Rust searches. With something after it, both end with 2: the Python names the `--` first, and the Rust what follows it (found by the stricter rule of the review, in CI's `cli` seed 34). The maintainer accepted this form too.
  - **Decided (the maintainer, 2026-12-19):** the last `--` stays different, as `docs/design.md` has it. `--=x` is a case of the shortened options, which AD-44 already leaves out of the Rust.
- CI's seeds: 60 web, 30 of datagrams, 30 of both and 150 command lines, 155 s on this computer. Before those two were left out, 650 command lines gave no other difference.
- "Sent nothing", for a line that both refuse, is read from the namespace's own counters (`/proc/net/snmp`), not only from what the small webs heard.
- The published 0.1.0 and today's build: 0 of 270 seeds differ. The build with another error's text was a copy of today's binary with that text changed in place, of the same length: exit 1.
- With the hook's line taken out, `a_panic_ends_in_a_report` fails; the line is back.
- Three comments of other units' tests said that CI has Python 3.12 (`core-validation`, `device-network`, `device-discovery`). They are corrected, and those units gated again, as they depend on `core-config` anyway.
- With Python 3.12.16 first in `PATH` and `AIROS_WHOLE_PROOF` set, the six tests that leave out a part fail and name it; without the variable they pass and say it. Run on the four test files alone, not on the whole workspace.
- `left_out` is in `core-config`'s and `sim-data`'s `tests/py.rs`, not in their `common`: a unit's clippy takes a function that one test binary does not use for dead code, and `core-config`'s first gate failed for it (it is in `rust/audit.jsonl`).
- Verified at the end, on the final tree: the 10 gates (the three units and all that depend on them), fmt, clippy, `cargo test --workspace --locked` with `AIROS_WHOLE_PROOF`, the goldens, `test_neighbors_netns.py` with the Rust program, `compare_programs.py`, `compare_journals.py`, `compare_sims.py`, `compare_random.py` (155 s) and the battery with `--e2e` (2717 OK, 0 FAIL, 516 s).
- Not seen yet, since it needs a push: the `rust` job's Python and time on both architectures, and the release workflow starting on `rust/**` with no draft, and not on a `.md` alone.

Verified after the review's patches, on the final tree (2026-12-19): `compare_random.py`, 0 of 270 seeds differ, 160 s here, with 41 antennas listed over HTTP, 26 over HTTPS, 31 by datagrams and 55 by both; `compare_programs.py`, no difference; the battery with `--e2e`, 2729 OK, 0 FAIL, 0 skipped, 458 s.

By hand, with the final script: the published 0.1.0 and today's build, 0 of 270 seeds differ; today's and a copy with one word of an error changed, exit 1, with the seed, its command line and both texts; and with Python 3.12.16 first in `PATH` and `AIROS_WHOLE_PROOF`, the six tests that leave out a part fail, each naming it.

On GitHub (2026-12-19), after the push of `c6d5361` with the maintainer's yes:

- **CI run 50558033534, green in its five jobs.** Both `Rust` jobs, x86_64 and aarch64, show Python 3.15.3 before their first `cargo test` (E02-REQ-66), and no test says that it left out a part (E02-REQ-67). `compare_random.py`: 0 of 270 seeds differ, 0 could not be run, in 99 s on x86_64 and 94 s on aarch64 (E02-REQ-68: 5 minutes at most), with 41 antennas listed over HTTP, 26 over HTTPS, 31 by datagrams and 55 by both. The 25 `DIFFERENCE` lines of each log are of the two steps that must see one.
- **The release workflow's run 50558033602**, started by `rust/**` with no tag: it built and proved the binaries on both architectures, and left no draft (E02-REQ-71).
- `rust/RULES.md` went apart, in `f696c0a`: pushed with the commit of this note, with no other change in `rust/`, it is the proof that a `.md` alone does not start that workflow (E02-REQ-71.1). Seen after that push (`f1020cf`): the only run of the commit is the tests', 50560203447, green in its five jobs.

## Plan Change Log

- **2026-12-19, review pass 1, finding 4 (a patch, with no loopback):** Design Notes let pass any error that the Python's parser gives for one, two or three of the line's arguments, where `docs/design.md` says the first one. Now the error must be that of the shortest start of the line that the Python's parser refuses. Avoided: a Rust program that tells another of several errors and passes. KEEP: the rewrites of `rust_words`, the language of the whole line, and that both send nothing.

## Review Triage Log

**Pass 1, quick (2026-12-19):** high 0, medium 4, low 4, false 0, maybe-false 0. All of them patches.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | `docs/design.md`: "the first three checks" of a release are now the wrong ones | medium | patch | The new bullet went in third place, so the sentence leaves out `test_neighbors_netns.py` and has the random one |
| 2 | `release-rust.yml`'s header: "the three checks that tests.yml runs" | low | patch | `tests.yml` runs four; the ticket asks this change to correct both headers |
| 3 | What a `cli` seed sends is never compared (E02-REQ-68.1) | medium | patch | `case_of("cli")` has no webs, so `sent` is `{}`; `_probe_port` logs nothing of a refused connection; `left` is read only in `refused` |
| 4 | More passes than `docs/design.md` lists: any of several errors, not the first one (E02-REQ-75.1) | medium | patch | `cli.rs`'s `command` stops at the first thing wrong, so the error is that of the shortest start of the line that the Python's parser refuses. It comes from this plan's Design Notes, amended here: one rule, and less code |
| 5 | Nothing proves that `compare_random.py` refuses an old binary | medium | patch | `PROGRAM_CHECKS` in `test_harness.py` lacks it, and its own suite always gives `--rust` |
| 6 | `ROOT` is imported and not used | low | patch | One use in the file, the import; `ruff.toml` selects `F` |
| 7 | 27 lines of more than 100 characters | low | patch | Counted again: 27; `ruff.toml` selects `E` |
| 8 | The criteria that need a push, and a step that may take 10 minutes | low | patch | The step's limit becomes the 5 minutes of E02-REQ-68. The rest is no defect: it is looked at after the push |

**After the patches:** the stricter rule found the other form of the last `--` (Implementation Notes). The implementer told of one more gap, closed here with its check: a line refused with the very same text, after something was sent where no web hears it, passed as equal (low, patch). `rust/` did not change, so its tests, run before the patches with `AIROS_WHOLE_PROOF`, stand: 273 passed.

## Design Notes

**One rule for wrong command lines.** Both must exit with 2, print nothing on standard output and send nothing; and the Rust's error must be the one that the Python's parser gives for the shortest start of the line that it refuses, in the line's language, after three rewrites: no quotes in `--lang`'s choices nor "maybe you meant", `--json=1` as an unknown argument, and `--nope=1` without its value. (Amended in review: see the Plan Change Log.)

**What the generator leaves out**, since the programs do different things there: `-hx`, `--` before `--discover`, a host in full-width digits and `-5`. The script's docstring and `docs/design.md` say so.

**`--rust` twice** puts a Rust build in each place. Then only times, uptimes, the Data folder and the version pass. One flag is enough, with no mode to forget. The battery uses it with two Python programs.

## Verification

**Commands:**
- `python3 tests/compare_random.py` -- expected: 0
- `python3 tests/test_compare_random.py`, `test_release.py`, `test_harness.py` -- expected: no FAIL
- `cargo test --workspace --locked`, `cargo clippy` and `cargo fmt --check`, in `rust/` -- expected: green
- `sh rust/unit.sh UNIT build diff gate`, for core-config, device-client and sim-data -- expected: passed
- `python3 -u tests/run.py --e2e`, once at the end -- expected: no FAIL

**Manual checks (if no CLI):**
- CI's log: the Python's version, the script's time, and no draft after the push.
- With the line that installs the hook taken out, `cli.rs`'s test fails.
