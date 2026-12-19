---
title: "The first 0.x is on GitHub"
type: feature
ticket: '10'
created: '2026-12-19'
status: done
baseline_revision: '5fa54e59becf317ab2578949dbd3e3c24250a4f4'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-the-first-0-x-is-on-github.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, .github/workflows/publish.yml, .github/workflows/tests.yml, tests/bench/bench.py, tests/_binary.py, tests/test_harness.py, tests/run.py, rust/Cargo.toml, rust/airos-tui/Cargo.toml, README.md, docs/design.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-55, E02-REQ-56, E02-REQ-57, E02-REQ-58, E02-REQ-59, E02-REQ-60, E02-REQ-61, E02-REQ-62, E02-REQ-63, E02-REQ-64, E02-REQ-65, OKR-1, OKR-4, INV-3, INV-4, INV-6, INV-7

**Problem:** The Rust program finds antennas, but only whoever builds it can run it, and a Rust release on GitHub would start the Python's PyPI workflow.

**Approach:** A workflow that a `rust-v` tag starts builds both programs as static binaries on GitHub, proves each one against the Python, and leaves them in a draft. The maintainer measures the aarch64 one on the uConsole and publishes 0.1.0.

## Boundaries & Constraints

**Always:** INV-3 — searches only in network namespaces or 127.0.0.0/8, in CI too. INV-4 — no path of a person's home in a binary. INV-6 — one file, with nothing else to install. INV-7 — no `unsafe`. The maintainer's yes just before each push, each tag (the throwaway one and its deletion too) and the publication.

**Never:** a released binary built by hand; a change in what the program does or sends; how the Python is released (`v<version>`, `publish.yml` for those tags, PyPI at 2.1.2); `bench.py` without `--only`; `main`; crates.io and the crates' names (E09); `bench.py`'s steps through the new screens (E03).

**Decided (the maintainer, 2026-12-19):**
- What differs with the static binary's C library (musl) is accepted, and written in `docs/design.md`: the texts of some failures, a name with capitals in `/etc/hosts` that is not found, and the 5 s that a name takes to fail with no network.
- A 0.x is marked as a pre-release on GitHub, which never makes one the latest, besides AD-45's `--latest=false`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-55, 55.1, 56 | the release | the tag `rust-v0.1.0` | a draft with `airos-tui-aarch64`, `airos-tui-x86_64`, the same two of `airos-tui-simulator`, and `SHA256SUMS`, marked as a pre-release; nothing published | the workflow; `gh release view` (only GitHub can show it) |
| E02-REQ-57 | another version | the throwaway tag `rust-v0.0.1`; in the battery, that tag, one with no version and `v0.1.0` | it fails in its first job: no build, no draft | `test_release.py`; CI |
| E02-REQ-58 | a bad binary | a dynamic one; one that says another version; one that does not run; one with `/home/somebody` in it | exit 1, with the file and every reason | `test_release.py`; the workflow |
| E02-REQ-58.1 | the simulator | its `--help` ends with another status | exit 1, and it says so | `test_release.py`; the workflow |
| INV-1, INV-3 | the same as the Python | both release binaries, on each architecture | `compare_programs.py`, `compare_journals.py` and `test_neighbors_netns.py` pass, and so do the interfaces with labels | the workflow |
| E02-REQ-59, 60 | the 0.x published | `gh run list --workflow publish.yml`, `gh release list` | its `build` and `publish` skipped; 2.1.2 is the latest | a look: only GitHub can show it |
| E02-REQ-55.2, 61 | the manifests | every `Cargo.toml` under `rust/` | AD-20's five values; `publish = false` in each package | `test_release.py` |
| E02-REQ-62, 63, 63.1 | `bench.py --only start,size` | a binary; no tmux and no simulator there | Start and Size, and nothing else started; another word in `--only`: exit 2 | `test_release.py` |
| E02-REQ-65 | both ways to install | README's lines, to the letter, in empty folders | `airos-tui --version` says 0.1.0 and `airos-tui-simulator --help` ends with 0 | a look, once it is published |

</frozen-after-approval>

## Code Map

Tried on 2026-12-19 in a clone, with rustup's 1.99.1 and Kali's musl 1.2.6 under `/var/tmp/airos-tui-story2-10` (`env.sh` puts them in the PATH). **[run]**: run there; **[read]**: read.

- **The release build works with no change in the code** **[run]**: `cargo build --release -p airos-tui --target aarch64-unknown-linux-musl --locked`, with AD-20's profile in `rust/Cargo.toml`, in 5 min 53 s on the uConsole. 3.09 MB (the simulator, 2.63 MB) and `--version` in 1 ms. Both static; `bwrap` runs the file alone. The warnings about `cdylib` are harmless. `mimalloc` and `ring` need a C compiler for musl: `musl-tools`.
- **It does what the Python does** **[run]**: with both release binaries, `compare_programs.py` (53 cases), `compare_journals.py` (12) and `test_neighbors_netns.py` pass. `_binary.py` takes them by `AIROS_TUI_BIN` and `AIROS_SIM_BIN`, with the `.d` that cargo leaves beside each.
- **What differs with musl** **[run]**: the crates' tests, built for it, fail in three: the texts of a failure (84 of 145 differ: `Network unreachable`, `Host is unreachable`, `No file descriptors available`); a name with capitals in `/etc/hosts` is not found, as musl looks for it in small letters only; a name takes 5 s to fail with no network, where glibc fails at once. `the_interfaces_are_the_pythons`, with the labels, passes.
- **A local build has the builder's home in it** **[run]**: `/home/kali` 173 times, after `strip`.
- **`cargo install --locked --git … --branch rust-port airos-tui`** **[run, from the clone, with `--debug`]**: installs both programs.
- `publish.yml` **[read]**: `on: release: published`, with no condition; `publish` needs `build`, so it is skipped with it. A release's event runs the file of the tag's commit.
- `tests.yml` **[read: `on: push`]**: a tag starts it too. The steps to copy: the toolchain, the namespaces' `sysctl`, Python 3.15.3, the actions' commits.
- `bench.py` **[read: `main`, `start`]**: `start()` needs no simulator; Size is printed before it starts.
- `rust/airos-tui/Cargo.toml` and `rust/Cargo.lock` **[read]**: 0.0.0. The tests read `CARGO_PKG_VERSION`, and the comparisons leave the version out.

## Tasks & Acceptance

**Execution:**
- [x] `rust/Cargo.toml`, `rust/airos-tui/Cargo.toml`, `rust/Cargo.lock` -- AD-20's profile; 0.1.0 -- E02-REQ-55.2
- [x] `tests/check_release.py` (new) -- `tag TAG`, and `binaries FOLDER`: every reason, not only the first -- E02-REQ-57, 58
- [x] `tests/bench/bench.py` -- `--only start,size` -- E02-REQ-62, 63
- [x] `tests/test_release.py` (new), `tests/run.py` -- its rows, in the battery
- [x] `.github/workflows/release-rust.yml` (new), `.github/workflows/publish.yml` -- the release; `build` only for a tag that starts with `v` -- E02-REQ-55 to 59
- [x] `rust/release-notes.md` (new), `README.md`, `docs/design.md`, `AGENTS.md` -- what this version does and does not, both ways to install, what differs with the static binary, how to release -- E02-REQ-64, 65
- [x] (orchestrator, each with the maintainer's yes) push; the throwaway tag, and its deletion; `rust-v0.1.0`; download, measure on the uConsole, put both measures in the notes; publish; the two looks of the matrix

**Acceptance Criteria:**
- E02-REQ-55: WHEN `release-rust.yml` or `check_release.py` changes in a push to `rust-port`, the workflow shall build and prove the binaries, and make no draft.
- E02-REQ-64: The published notes shall have Start and Size, with their date and computer.
- E02-REQ-65.1: The notes and README.md shall say that this version only searches, and that 2.x has the screens.
- OKR-1, OKR-4: The measures shall be of the aarch64 binary downloaded from the draft, with its sum checked.

## Implementation Notes

- **Implementer (2026-12-19):** as the Design Notes have it. Two things of the workflow that the plan did not say:
  - `CC_<target>=musl-gcc`: on arm64, Ubuntu's `musl-tools` has no `aarch64-linux-musl-gcc`, which is what `ring` and `mimalloc` look for there. Run on the uConsole: with no such name it fails, and with the variable it builds.
  - It fails when there is a release or a draft of that tag already, as GitHub would take a second draft.
  - `bench.py` without `--only` now stops too when the program's `--version` fails: its warm-up runs look at how it ends.
- **A deviation:** the implementer built and ran Rust's tests for some 7.5 minutes with no charger, without looking at it, against this plan. The final checks below ran on battery, with the maintainer's yes for this story alone.
- **Orchestrator (2026-12-19), on the final code:** fmt, clippy, `cargo test --workspace --locked` (213 passed, 8 ignored); the namespace suite with the Rust program; `compare_programs.py` (53 cases) and `compare_journals.py` (12), no difference; `compare_sims.py` and the goldens; `bench.py --seconds 5`, with no `--only`; `test_release.py` on 3.10, and its stand-in for x86_64 under QEMU; ruff, zizmor and actionlint; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2639 OK, 0 FAIL.
- Commit `9d29527`, pushed with the maintainer's yes. The release's run with no tag, 50528218842, green on both architectures, with no draft: on each one's own binaries, `check_release.py`, `compare_programs.py` (53 cases), `compare_journals.py` (12), the namespace suite and the interfaces with labels. Downloaded, their sums are those of the log: `airos-tui` is 3,085,400 bytes on aarch64 and 3,638,928 on x86_64; the first runs alone in an empty root, and the second says its version under QEMU.
- The throwaway tag `rust-v0.0.1`, with the maintainer's yes: run 50529846765 failed in its first job, with both versions, and the other two were skipped: no artifact and no draft. The tag is deleted, here and on GitHub. A tag also starts `tests.yml`: that run, 50529846776, was cancelled.
- CI run 50528218732 of `9d29527`, green in its five jobs (`suites-rust-sim`: 2570 OK, 0 FAIL, 6 cases skipped).
- The tag `rust-v0.1.0` on `9d29527`, with the maintainer's yes: run 50530680839, green in its four jobs, left the draft, marked as a pre-release, with the four binaries and `SHA256SUMS`; 2.1.2 was still the latest. The binaries are, byte for byte, those of the run with no tag. The tag's `tests.yml`, 50530680916, was cancelled, as it was the same commit.
- **Measured on the uConsole** with `bench.py --only start,size`, on the draft's `airos-tui-aarch64` with its sum checked: Start, 1 ms (OKR-1, under 10 ms: the best grade); Size, 3.1 MB (OKR-4, 4 MB or less: the best grade). Three runs gave the same. It was on battery (64 %), and not on the charger as `docs/design.md` asks, with the processor at its full 1,500 MHz and a load of 0.3; the notes say so.
- With the draft's binaries, in a network namespace: `--discover --target 127.0.0.1` and `--active-scan` list the simulator's antenna.
- README's `cargo install` line, as it is, from GitHub at `9d29527` (with cargo's folders elsewhere): both programs installed, `airos-tui 0.1.0` and the simulator's `--help` with 0, in 618 s on the uConsole.
- **Published on 2026-12-19, with the maintainer's yes:** https://github.com/Nibblex/airos-tui/releases/tag/rust-v0.1.0, a pre-release. GitHub's latest is still 2.1.2, and so is PyPI's; `publish.yml`'s run, 50534418610, was skipped. README's download lines, to the letter in an empty folder and with no login: both sums right, `airos-tui 0.1.0`, the simulator's `--help` with 0, and the same file that was measured.

## Plan Change Log

## Review Triage Log

One lens, quick (the risk is medium): 7 findings, 2 medium and 5 low; 6 patches, 1 rejected.

| # | Finding | Verdict | Route | Evidence |
|---|---------|---------|-------|----------|
| 1 | The next release's draft can carry 0.1.0's measures, and install lines of another version | medium | patch | Read: the measures are written in the file that every draft takes, and nothing checks the version in the notes or in README.md. The measures go in a copy; a test keeps the version. |
| 2 | `bench.py --only start` gives a Start for a program that fails | medium | patch | Run: a script that only does `exit 7` is measured at 2 ms, exit code 0. A key result could be of a broken binary. |
| 3 | `--program` with a file that is not executable: an error that says something else, or a traceback | low | patch | Run: "--only size measures a binary: give it with --program", and it was given. A downloaded asset comes so, until its `chmod`. |
| 4 | A relative `--program` is measured for Size and not found for Start | low | patch | Run: `./good` ends in `FileNotFoundError`, as `start()` runs it from the repository. Same fix as the one above; without `--only` nothing changes. |
| 5 | `test_release.py` fails for a folder left in `rust/units/` with no `Cargo.toml` | low | patch | Read: it compares `os.listdir` with the packages, and git leaves a unit's ignored `target/` when it goes to a commit without it. The fix takes the comparison out. |
| 6 | The guard against a second draft takes any failure of `gh release view` for "there is none"; a failed upload leaves a draft | low | rejected | It needs a network failure in that call, none in the next ones, and a draft of the same tag; the harm is a second draft, which is seen and deleted. A failed upload ends in red, and the next run says what to do: correct behavior. |
| 7 | `docs/design.md` names three of musl's texts as if they were all | low | patch | Run: of those that a search can meet, also 12, 90, 98, 99 and 110 differ. The words must say that they are examples. |

## Design Notes

- **The workflow tries itself before any tag.** Its build would otherwise run for the first time with the real tag, as the throwaway one stops before it. So a push to `rust-port` that changes the workflow or its check runs all but the draft, which is only for a tag.
- **Three jobs:** `tag` (only for a tag), `build` (one for each architecture, on its own runner) and `draft`, the only one that may write (`contents: write`). The binary that is proved is the file that is uploaded: the comparisons run on it, and not on another build.
- **`check_release.py` reads the version from `rust/airos-tui/Cargo.toml`** with a regular expression (`tomllib` is of Python 3.11), and whether a file is static from its ELF headers (no `PT_INTERP`). `/home/runner` is GitHub's, and passes.
- **The notes are a file**, which the draft takes. The measures come after it, with `gh release edit --notes-file`, as they are of the downloaded file.
- **One suite for the story**, and not more groups in `test_harness.py`, which is about the battery itself.

## Verification

**Commands:**
- `python3 tests/test_release.py`, also on 3.10; `test_layers.py`, `test_harness.py` -- `FAILURES: none`
- `python3 tests/check_release.py binaries rust/target/debug` -- 1: the debug build is dynamic
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, in `rust/` -- pass
- `uvx ruff check` on the files touched; `uvx zizmor --offline` and `uvx --from actionlint-py actionlint` on the workflows -- no new finding
- `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- both workflows green

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and neither commits, nor pushes, nor makes a tag. It may build in debug and run the suites that it touches, one at a time, while `/sys/class/power_supply/axp22x-ac/online` is 1. It runs no battery. IF something does not behave as this plan says, THEN it stops at that point and reports it.
